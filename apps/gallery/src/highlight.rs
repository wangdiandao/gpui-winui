//! Syntax highlighting of the Rust sources shown under "Source code".
//!
//! WinUI-Gallery's `SampleCodePresenter` colors its samples with ColorCode, which has
//! no Rust grammar. This is a small Rust lexer whose token kinds take the colors of
//! ColorCode's `DefaultLight` and `DefaultDark` styles.

use std::ops::Range;

use gpui::SharedString;
use gpui_winui::theme::{Color, ThemeVariant};

/// What a highlighted token is. Everything else is plain text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenKind {
    /// Line, block, and doc comments.
    Comment,
    /// String, byte string, C string, and character literals.
    String,
    Number,
    Keyword,
    /// Type names, enum variants, primitive types, and lifetimes.
    Type,
    /// A called or declared function.
    Function,
    /// `name!`.
    Macro,
    /// `#[...]` and `#![...]`, except the literals and comments inside.
    Attribute,
}

/// A highlighted byte range of the source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub range: Range<usize>,
    pub kind: TokenKind,
}

impl TokenKind {
    /// The token's color, or `None` for the text color. High Contrast keeps the text color.
    pub fn color(self, variant: ThemeVariant) -> Option<Color> {
        let (light, dark) = match self {
            // ColorCode `Comment`.
            Self::Comment => (0x008000, 0x57A64A),
            // ColorCode `String`.
            Self::String => (0xA31515, 0xD69D85),
            // ColorCode `Number` has no light color; this is a light counterpart.
            Self::Number => (0x096D48, 0xB5CEA8),
            // ColorCode `Keyword` and `PreprocessorKeyword`.
            Self::Keyword | Self::Attribute => (0x0000FF, 0x569CD6),
            // ColorCode `Type` (darkened to read on the card) and dark `ClassName`.
            Self::Type => (0x007070, 0x4EC9B0),
            // ColorCode leaves functions plain; these are Visual Studio Code's colors.
            Self::Function | Self::Macro => (0x795E26, 0xDCDCAA),
        };
        let rgb: u32 = match variant {
            ThemeVariant::Light => light,
            ThemeVariant::Dark => dark,
            ThemeVariant::HighContrast => return None,
        };
        let [_, r, g, b] = rgb.to_be_bytes();
        Some(Color { a: 255, r, g, b })
    }
}

/// One line of a [`HighlightedSource`]; the token ranges are relative to `text`.
#[derive(Clone, Debug)]
pub struct Line {
    pub text: SharedString,
    pub tokens: Vec<Token>,
}

/// A source split into highlighted lines.
#[derive(Clone, Debug)]
pub struct HighlightedSource {
    /// The displayed text, which the copy button copies.
    pub text: SharedString,
    /// At least one line.
    pub lines: Vec<Line>,
    /// The index of the line with the most characters.
    pub widest: usize,
}

impl HighlightedSource {
    /// Trims `source` as `FormatAndRenderSampleFromString` does (blank lines at the start
    /// and end, and spaces at the end of each line) and highlights it.
    pub fn new(source: &str) -> Self {
        let text = source
            .trim_start_matches(['\r', '\n'])
            .trim_end()
            .lines()
            .map(str::trim_end)
            .collect::<Vec<_>>()
            .join("\n");
        let tokens = tokenize(&text);
        let mut lines = Vec::new();
        let mut start = 0;
        let mut first = 0;
        for line in text.split('\n') {
            let end = start + line.len();
            while tokens.get(first).is_some_and(|t| t.range.end <= start) {
                first += 1;
            }
            // A token over several lines (a block comment, a string) is in each of them.
            let line_tokens = tokens[first..]
                .iter()
                .take_while(|token| token.range.start < end)
                .map(|token| Token {
                    range: token.range.start.max(start) - start..token.range.end.min(end) - start,
                    kind: token.kind,
                })
                // Blank lines inside a token.
                .filter(|token| !token.range.is_empty())
                .collect();
            lines.push(Line {
                text: line.to_owned().into(),
                tokens: line_tokens,
            });
            start = end + 1;
        }
        let widest = (0..lines.len())
            .max_by_key(|&index| lines[index].text.chars().count())
            .unwrap_or(0);
        Self {
            text: text.into(),
            lines,
            widest,
        }
    }
}

const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "where", "while",
];

const PRIMITIVES: &[&str] = &[
    "bool", "char", "f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize", "str", "u8", "u16",
    "u32", "u64", "u128", "usize",
];

/// The highlighted tokens of Rust `source`: sorted, not overlapping, and on character
/// boundaries. Unterminated comments and literals run to the end.
pub fn tokenize(source: &str) -> Vec<Token> {
    let mut lexer = Lexer {
        source,
        position: 0,
        tokens: Vec::new(),
    };
    lexer.run();
    lexer.tokens
}

fn is_ident_start(c: char) -> bool {
    c == '_' || c.is_alphabetic()
}

fn is_ident_continue(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

struct Lexer<'a> {
    source: &'a str,
    position: usize,
    tokens: Vec<Token>,
}

impl<'a> Lexer<'a> {
    fn rest(&self) -> &'a str {
        &self.source[self.position..]
    }

    fn eat_while(&mut self, accept: impl Fn(char) -> bool) {
        let rest = self.rest();
        self.position += rest.find(|c| !accept(c)).unwrap_or(rest.len());
    }

    /// Moves past the next `pattern`, or to the end without one.
    fn eat_through(&mut self, pattern: &str) {
        let rest = self.rest();
        self.position += rest
            .find(pattern)
            .map_or(rest.len(), |index| index + pattern.len());
    }

    /// Adds a token from `start` to the position, joined with an adjacent one of its kind.
    fn push(&mut self, start: usize, kind: TokenKind) {
        match self.tokens.last_mut() {
            Some(last) if last.kind == kind && last.range.end == start => {
                last.range.end = self.position;
            }
            _ => self.tokens.push(Token {
                range: start..self.position,
                kind,
            }),
        }
    }

    fn run(&mut self) {
        // Open brackets of the attribute the position is in.
        let mut attribute = 0usize;
        let mut after_fn = false;
        while let Some(c) = self.rest().chars().next() {
            let start = self.position;
            let rest = self.rest();
            if c.is_whitespace() {
                self.eat_while(char::is_whitespace);
                continue;
            }
            if rest.starts_with("//") {
                self.eat_while(|c| c != '\n');
                self.push(start, TokenKind::Comment);
                continue;
            }
            if rest.starts_with("/*") {
                self.eat_block_comment();
                self.push(start, TokenKind::Comment);
                continue;
            }
            let declares_function = std::mem::take(&mut after_fn);
            if self.eat_literal() {
                self.push(start, TokenKind::String);
            } else if c.is_ascii_digit() {
                // `pair.0` is a field, `0..10` a range.
                let before = &self.source[..start];
                if before.ends_with('.') && !before.ends_with("..") {
                    self.eat_while(|c| c.is_ascii_digit());
                } else {
                    self.eat_number();
                    self.push(start, TokenKind::Number);
                }
            } else if is_ident_start(c) {
                if rest.starts_with("r#") {
                    self.position += 2;
                }
                self.eat_while(is_ident_continue);
                let word = &self.source[start..self.position];
                let kind = if attribute > 0 {
                    Some(TokenKind::Attribute)
                } else {
                    self.classify(word, declares_function)
                };
                after_fn = word == "fn";
                if kind == Some(TokenKind::Macro) {
                    self.position += 1;
                }
                if let Some(kind) = kind {
                    self.push(start, kind);
                }
            } else if c == '\'' {
                // A lifetime or label; `eat_literal` took the character literals.
                self.position += 1;
                self.eat_while(is_ident_continue);
                if self.position > start + 1 {
                    self.push(start, TokenKind::Type);
                }
            } else if attribute == 0 && (rest.starts_with("#[") || rest.starts_with("#![")) {
                self.eat_through("[");
                attribute = 1;
                self.push(start, TokenKind::Attribute);
            } else {
                self.position += c.len_utf8();
                if attribute > 0 {
                    match c {
                        '[' => attribute += 1,
                        ']' => attribute -= 1,
                        _ => {}
                    }
                    self.push(start, TokenKind::Attribute);
                }
            }
        }
    }

    /// The kind of the identifier or keyword `word`, which ends at the position.
    fn classify(&self, word: &str, declares_function: bool) -> Option<TokenKind> {
        let rest = self.rest();
        if KEYWORDS.contains(&word) {
            Some(TokenKind::Keyword)
        } else if declares_function {
            Some(TokenKind::Function)
        } else if rest.starts_with('!') && !rest.starts_with("!=") {
            Some(TokenKind::Macro)
        } else if PRIMITIVES.contains(&word) || is_type_name(word) {
            Some(TokenKind::Type)
        } else if rest.starts_with('(') || rest.starts_with("::<") {
            Some(TokenKind::Function)
        } else {
            None
        }
    }

    fn eat_block_comment(&mut self) {
        self.position += 2;
        let mut depth = 1;
        while depth > 0 {
            let rest = self.rest();
            let Some(index) = rest.find("*/") else {
                self.position = self.source.len();
                return;
            };
            match rest[..index].find("/*") {
                Some(open) => {
                    depth += 1;
                    self.position += open + 2;
                }
                None => {
                    depth -= 1;
                    self.position += index + 2;
                }
            }
        }
    }

    /// Moves past a string, byte string, C string, raw string, or character literal.
    fn eat_literal(&mut self) -> bool {
        let rest = self.rest();
        let unprefixed = rest.strip_prefix(['b', 'c']).unwrap_or(rest);
        if let Some(raw) = unprefixed.strip_prefix('r') {
            let quote = raw.trim_start_matches('#');
            if quote.starts_with('"') {
                let hashes = &raw[..raw.len() - quote.len()];
                self.position = self.source.len() - quote.len() + 1;
                self.eat_through(&format!("\"{hashes}"));
                return true;
            }
        }
        if unprefixed.starts_with('"') {
            self.position = self.source.len() - unprefixed.len() + 1;
            self.eat_quoted('"');
            return true;
        }
        let quoted = rest.strip_prefix('b').unwrap_or(rest);
        if let Some(content) = quoted.strip_prefix('\'') {
            let mut chars = content.chars();
            // `'a'` is a character, `'a` a lifetime.
            if chars.next() == Some('\\') || chars.next() == Some('\'') {
                self.position = self.source.len() - content.len();
                self.eat_quoted('\'');
                return true;
            }
        }
        false
    }

    /// Moves past the closing `quote`, skipping escaped characters.
    fn eat_quoted(&mut self, quote: char) {
        let mut chars = self.rest().chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                chars.next();
            } else if c == quote {
                break;
            }
        }
        self.position = self.source.len() - chars.as_str().len();
    }

    fn eat_number(&mut self) {
        let start = self.position;
        self.eat_while(is_ident_continue);
        if let Some(fraction) = self.rest().strip_prefix('.') {
            // Not a range (`0..2`) or a method call (`1.max(2)`).
            if !fraction.starts_with(|c: char| c == '.' || is_ident_start(c)) {
                self.position += 1;
                self.eat_while(is_ident_continue);
            }
        }
        // The sign of an exponent: `1.5e-3`.
        let mantissa = self.source[start..self.position].strip_suffix(['e', 'E']);
        if mantissa.is_some_and(|m| m.chars().all(|c| matches!(c, '0'..='9' | '_' | '.')))
            && let Some(exponent) = self.rest().strip_prefix(['+', '-'])
            && exponent.starts_with(|c: char| c.is_ascii_digit())
        {
            self.position += 1;
            self.eat_while(is_ident_continue);
        }
    }
}

/// `UpperCamelCase`, or a single capital (a type parameter). `SCREAMING_CASE` is a constant.
fn is_type_name(word: &str) -> bool {
    word.starts_with(char::is_uppercase)
        && (word.chars().count() == 1 || word.contains(char::is_lowercase))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{TokenKind::*, *};

    fn tokens(source: &str) -> Vec<(&str, TokenKind)> {
        tokenize(source)
            .into_iter()
            .map(|token| (&source[token.range], token.kind))
            .collect()
    }

    #[test]
    fn comments() {
        assert_eq!(
            tokens("/// doc \"é\"\nx // '\n/* a /* b */ c */ y /*! open"),
            [
                ("/// doc \"é\"", Comment),
                ("// '", Comment),
                ("/* a /* b */ c */", Comment),
                ("/*! open", Comment),
            ]
        );
    }

    #[test]
    fn strings_and_characters() {
        for literal in [
            r#""a \" // b""#,
            r#""\\""#,
            "\"two\nlines\"",
            r##"r"\""##,
            r###"r#"a "quoted" b"#"###,
            r##"b"bytes""##,
            r###"br#"""#"###,
            r##"c"c""##,
            "'a'",
            "'é'",
            "'\"'",
            r"'\''",
            r"'\\'",
            r"'\u{1F600}'",
            r"b'\n'",
            "b'x'",
        ] {
            assert_eq!(tokens(literal), [(literal, String)], "{literal}");
            assert_eq!(tokens(&format!("({literal}, x)")), [(literal, String)]);
        }
        assert_eq!(tokens("\"open \\"), [("\"open \\", String)]);
    }

    #[test]
    fn lifetimes_are_not_characters() {
        assert_eq!(
            tokens("<'a, 'static> 'x' 'outer: r#type"),
            [
                ("'a", Type),
                ("'static", Type),
                ("'x'", String),
                ("'outer", Type),
            ]
        );
    }

    #[test]
    fn numbers() {
        for number in [
            "0",
            "1_000u64",
            "0xFFe",
            "0b01",
            "1.5",
            "2.",
            "1e10",
            "1.5e-3f32",
        ] {
            assert_eq!(tokens(number), [(number, Number)], "{number}");
        }
        assert_eq!(tokens("0..=9"), [("0", Number), ("9", Number)]);
        assert_eq!(
            tokens("1.max(2)"),
            [("1", Number), ("max", Function), ("2", Number)]
        );
        assert_eq!(tokens("0xe-1"), [("0xe", Number), ("1", Number)]);
        assert_eq!(tokens("1usize-1"), [("1usize", Number), ("1", Number)]);
        assert_eq!(tokens("pair.0.1"), []);
    }

    #[test]
    fn identifiers() {
        assert_eq!(
            tokens("pub fn page<T>(cx: &mut App) -> u8 { a != b; MAX; vec![Some(cx.new::<T>())] }"),
            [
                ("pub", Keyword),
                ("fn", Keyword),
                ("page", Function),
                ("T", Type),
                ("mut", Keyword),
                ("App", Type),
                ("u8", Type),
                ("vec!", Macro),
                ("Some", Type),
                ("new", Function),
                ("T", Type),
            ]
        );
    }

    #[test]
    fn attributes() {
        assert_eq!(
            tokens("#[cfg(feature = \"x\")] #![allow([a])] struct S;"),
            [
                ("#[cfg(feature", Attribute),
                ("=", Attribute),
                ("\"x\"", String),
                (")]", Attribute),
                ("#![allow([a])]", Attribute),
                ("struct", Keyword),
                ("S", Type),
            ]
        );
    }

    #[test]
    fn lines_split_tokens_and_trim() {
        let source = HighlightedSource::new("\r\n\nlet s = \"é  \r\n b\";  \r\n\n/* x\n\ny */\n\n");
        assert_eq!(source.text, "let s = \"é\n b\";\n\n/* x\n\ny */");
        let lines: Vec<_> = source
            .lines
            .iter()
            .map(|line| {
                line.tokens
                    .iter()
                    .map(|token| (&line.text[token.range.clone()], token.kind))
                    .collect::<Vec<_>>()
            })
            .collect();
        assert_eq!(
            lines,
            [
                vec![("let", Keyword), ("\"é", String)],
                vec![(" b\"", String)],
                vec![],
                vec![("/* x", Comment)],
                vec![],
                vec![("y */", Comment)],
            ]
        );
        assert_eq!(source.widest, 0);
        assert_eq!(HighlightedSource::new("").lines.len(), 1);
    }

    fn visit_sources(directory: &Path, visit: &mut impl FnMut(&Path, &str)) {
        for entry in std::fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                visit_sources(&path, visit);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                visit(&path, &std::fs::read_to_string(&path).unwrap());
            }
        }
    }

    /// The Gallery's own sources, which are what the samples show.
    #[test]
    fn gallery_sources() {
        let mut count = 0;
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        visit_sources(&root, &mut |path, source| {
            count += 1;
            let mut end = 0;
            let mut code = std::string::String::new();
            for token in tokenize(source) {
                assert!(token.range.start >= end, "{path:?} {token:?}");
                assert!(!token.range.is_empty(), "{path:?} {token:?}");
                let text = source.get(token.range.clone());
                assert!(text.is_some(), "{path:?} {token:?}");
                code.push_str(&source[end..token.range.start]);
                if !matches!(token.kind, Comment | String) {
                    code.push_str(text.unwrap());
                }
                end = token.range.end;
            }
            code.push_str(&source[end..]);
            // A literal or comment with a wrong end would leave these unbalanced.
            let mut open = Vec::new();
            for c in code.chars() {
                match c {
                    '(' => open.push(')'),
                    '[' => open.push(']'),
                    '{' => open.push('}'),
                    ')' | ']' | '}' => assert_eq!(open.pop(), Some(c), "{path:?}"),
                    '"' | '\\' => panic!("{path:?}: {c} outside a literal"),
                    _ => {}
                }
            }
            assert!(open.is_empty(), "{path:?}");
            for line in HighlightedSource::new(source).lines {
                for token in line.tokens {
                    assert!(line.text.get(token.range).is_some(), "{path:?}");
                }
            }
        });
        assert!(count > 100, "{count}");
    }

    #[test]
    fn colors_are_readable() {
        fn luminance(color: Color) -> f32 {
            let channel = |value: u8| {
                let value = f32::from(value) / 255.0;
                if value <= 0.04045 {
                    value / 12.92
                } else {
                    ((value + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * channel(color.r) + 0.7152 * channel(color.g) + 0.0722 * channel(color.b)
        }
        // About `CardBackgroundFillColorSecondaryBrush` over the page.
        for (variant, gray) in [(ThemeVariant::Light, 0xF3), (ThemeVariant::Dark, 0x2C)] {
            let background = luminance(Color {
                a: 255,
                r: gray,
                g: gray,
                b: gray,
            });
            for kind in [
                Comment, String, Number, Keyword, Type, Function, Macro, Attribute,
            ] {
                let text = luminance(kind.color(variant).unwrap());
                let contrast = (text.max(background) + 0.05) / (text.min(background) + 0.05);
                assert!(contrast >= 4.5, "{kind:?} in {variant:?}: {contrast}");
            }
        }
        assert_eq!(Keyword.color(ThemeVariant::HighContrast), None);
    }
}
