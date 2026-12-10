//! Inline text elements shared by `TextBlock` and `RichTextBlock`.
//!
//! XAML's `Run`, `Bold`, `Italic`, `Underline`, `Span`, `LineBreak`, and
//! `Hyperlink` (`Microsoft.UI.Xaml.Documents`). Spans are flattened: a `Run`
//! carries the formatting its enclosing spans would apply.

use std::ops::Range;

use gpui::{FontStyle, FontWeight, HighlightStyle, Hsla, SharedString, UnderlineStyle, px};
use gpui_winui_core::paint::hsla;
use gpui_winui_theme::{Color, Theme, keys};

/// A run of text with optional character formatting (`Run`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Run {
    text: SharedString,
    font_family: Option<SharedString>,
    font_weight: Option<f32>,
    italic: bool,
    underline: bool,
    foreground: Option<Color>,
}

impl Run {
    /// A run of `text`.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    /// Sets `FontFamily`.
    pub fn font_family(mut self, family: impl Into<SharedString>) -> Self {
        self.font_family = Some(family.into());
        self
    }

    /// Sets `FontWeight` (100–900).
    pub fn font_weight(mut self, weight: f32) -> Self {
        self.font_weight = Some(weight);
        self
    }

    /// `Bold`: `FontWeight="Bold"` (700).
    pub fn bold(self) -> Self {
        self.font_weight(FontWeight::BOLD.0)
    }

    /// `Italic`: `FontStyle="Italic"`.
    pub fn italic(mut self) -> Self {
        self.italic = true;
        self
    }

    /// `Underline`: `TextDecorations="Underline"`.
    pub fn underline(mut self) -> Self {
        self.underline = true;
        self
    }

    /// Sets `Foreground`.
    pub fn foreground(mut self, color: Color) -> Self {
        self.foreground = Some(color);
        self
    }
}

/// An inline element of a text block.
#[derive(Clone, Debug, PartialEq)]
pub enum Inline {
    /// A run of formatted text.
    Run(Run),
    /// `LineBreak`.
    LineBreak,
    /// `Hyperlink` with its `NavigateUri` and text.
    Hyperlink {
        /// The link text.
        text: SharedString,
        /// `NavigateUri`.
        uri: SharedString,
    },
}

impl Inline {
    /// A plain run.
    pub fn text(text: impl Into<SharedString>) -> Self {
        Self::Run(Run::new(text))
    }

    /// A hyperlink.
    pub fn hyperlink(text: impl Into<SharedString>, uri: impl Into<SharedString>) -> Self {
        Self::Hyperlink {
            text: text.into(),
            uri: uri.into(),
        }
    }
}

impl From<Run> for Inline {
    fn from(run: Run) -> Self {
        Self::Run(run)
    }
}

impl From<&'static str> for Inline {
    fn from(text: &'static str) -> Self {
        Self::text(text)
    }
}

/// Inlines flattened into one string with the styling GPUI applies per range.
#[derive(Clone, Debug, Default)]
pub(crate) struct FlatText {
    pub text: SharedString,
    pub highlights: Vec<(Range<usize>, HighlightStyle)>,
    pub families: Vec<(Range<usize>, SharedString)>,
    pub links: Vec<(Range<usize>, SharedString)>,
}

impl FlatText {
    /// Flattens `inlines`. Hyperlinks use `HyperlinkForeground` and are underlined
    /// (`Hyperlink.UnderlineStyle="Single"`).
    pub fn new(inlines: &[Inline], theme: &Theme) -> Self {
        let mut text = String::new();
        let mut flat = Self::default();
        let underline = |color: Option<Hsla>| UnderlineStyle {
            thickness: px(1.0),
            color,
            wavy: false,
        };
        for inline in inlines {
            let start = text.len();
            match inline {
                Inline::Run(run) => {
                    text.push_str(&run.text);
                    let range = start..text.len();
                    let highlight = HighlightStyle {
                        color: run.foreground.map(hsla),
                        font_weight: run.font_weight.map(FontWeight),
                        font_style: run.italic.then_some(FontStyle::Italic),
                        underline: run.underline.then(|| underline(None)),
                        ..HighlightStyle::default()
                    };
                    if highlight != HighlightStyle::default() && !range.is_empty() {
                        flat.highlights.push((range.clone(), highlight));
                    }
                    if let Some(family) = &run.font_family {
                        flat.families.push((range, family.clone()));
                    }
                }
                Inline::LineBreak => text.push('\n'),
                Inline::Hyperlink { text: link, uri } => {
                    text.push_str(link);
                    let range = start..text.len();
                    let color = hsla(theme.color(keys::HYPERLINK_FOREGROUND));
                    flat.highlights.push((
                        range.clone(),
                        HighlightStyle {
                            color: Some(color),
                            underline: Some(underline(Some(color))),
                            ..HighlightStyle::default()
                        },
                    ));
                    flat.links.push((range, uri.clone()));
                }
            }
        }
        flat.text = text.into();
        flat
    }
}

#[cfg(test)]
mod tests {
    use gpui_winui_theme::ThemeVariant;

    use super::*;

    #[test]
    fn flattens_runs_breaks_and_links() {
        let theme = Theme::new(ThemeVariant::Light);
        let flat = FlatText::new(
            &[
                Run::new("a").font_family("Arial").into(),
                Inline::LineBreak,
                Run::new("b").bold().into(),
                Inline::hyperlink("c", "https://example.com"),
            ],
            &theme,
        );
        assert_eq!(flat.text.as_ref(), "a\nbc");
        assert_eq!(flat.families, vec![(0..1, "Arial".into())]);
        assert_eq!(flat.highlights.len(), 2);
        assert_eq!(flat.highlights[0].0, 2..3);
        assert_eq!(flat.links, vec![(3..4, "https://example.com".into())]);
    }
}
