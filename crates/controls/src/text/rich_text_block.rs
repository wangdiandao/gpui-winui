//! `RichTextBlock`.
//!
//! Port of the `RichTextBlock` element (`BaseRichTextBlockStyle` and
//! `BodyRichTextBlockStyle` in `dxaml/xcp/dxaml/themes/generic.xaml`,
//! microsoft-ui-xaml `winui3/release/2.5.4-experimental`). Content is a list of
//! `Paragraph`s of inlines. Text selection is enabled by default and spans all
//! paragraphs; `TextHighlighters` color the background and text of character ranges.

use std::ops::Range;

use gpui::{
    App, ElementId, HighlightStyle, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, px,
};
use gpui_winui_core::{paint::hsla, theme};
use gpui_winui_theme::{Color, Thickness, keys};

use super::{
    inline::{FlatText, Inline},
    text_block::{LinkClickHandler, TextProperties, TextWrapping, render_flat, text_properties},
};

/// A `Paragraph`: inlines and a `Margin`.
#[derive(Clone, Debug, PartialEq)]
pub struct Paragraph {
    inlines: Vec<Inline>,
    margin: Thickness,
}

impl Paragraph {
    /// A paragraph of `inlines`.
    pub fn new(inlines: impl IntoIterator<Item = impl Into<Inline>>) -> Self {
        Self {
            inlines: inlines.into_iter().map(Into::into).collect(),
            margin: Thickness::default(),
        }
    }

    /// Sets `Margin`.
    pub fn margin(mut self, margin: Thickness) -> Self {
        self.margin = margin;
        self
    }
}

/// A `TextHighlighter`: a background over character ranges (`TextRange`
/// `StartIndex`/`Length`, counted over the text of all paragraphs).
#[derive(Clone, Debug, PartialEq)]
pub struct TextHighlighter {
    /// `Background`.
    pub background: Color,
    /// `Ranges`, in characters.
    pub ranges: Vec<Range<usize>>,
}

/// A WinUI `RichTextBlock`: read-only text in paragraphs, with links and highlighted
/// ranges.
///
/// ```
/// use gpui_winui_controls::text::{Paragraph, RichTextBlock};
///
/// let about = RichTextBlock::new("about")
///     .paragraph(Paragraph::new(["The first paragraph."]))
///     .paragraph(Paragraph::new(["The second paragraph."]));
/// ```
#[derive(IntoElement)]
pub struct RichTextBlock {
    id: ElementId,
    paragraphs: Vec<Paragraph>,
    highlighters: Vec<TextHighlighter>,
    props: TextProperties,
    selection: Option<ElementId>,
    selection_highlight: Option<Color>,
    on_hyperlink_click: Option<LinkClickHandler>,
}

impl RichTextBlock {
    /// Creates a rich text block; `id` keys its selection.
    pub fn new(id: impl Into<ElementId>) -> Self {
        let id = id.into();
        Self {
            selection: Some(id.clone()),
            id,
            paragraphs: Vec::new(),
            highlighters: Vec::new(),
            props: TextProperties {
                wrapping: Some(TextWrapping::Wrap),
                ..TextProperties::default()
            },
            selection_highlight: None,
            on_hyperlink_click: None,
        }
    }

    /// `Hyperlink.Click`, with the index of the clicked hyperlink in the block
    /// (in document order). A hyperlink with an empty `NavigateUri` only raises `Click`.
    pub fn on_hyperlink_click(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_hyperlink_click = Some(std::rc::Rc::new(handler));
        self
    }

    /// Adds a paragraph.
    pub fn paragraph(mut self, paragraph: Paragraph) -> Self {
        self.paragraphs.push(paragraph);
        self
    }

    /// Adds a `TextHighlighter`.
    pub fn highlighter(mut self, highlighter: TextHighlighter) -> Self {
        self.highlighters.push(highlighter);
        self
    }

    /// Sets `IsTextSelectionEnabled` (default `true`).
    pub fn text_selection_enabled(mut self, enabled: bool) -> Self {
        self.selection = enabled.then(|| self.id.clone());
        self
    }

    text_properties!();
}

/// Adds highlighter backgrounds, with `foreground` text over them, for the paragraph
/// whose text starts at character `start` of the block.
fn apply_highlighters(
    flat: &mut FlatText,
    start: usize,
    highlighters: &[TextHighlighter],
    foreground: Color,
) {
    let chars: Vec<(usize, char)> = flat.text.char_indices().collect();
    let count = chars.len();
    let byte = |i: usize| chars.get(i).map_or(flat.text.len(), |(b, _)| *b);
    for highlighter in highlighters {
        for range in &highlighter.ranges {
            let from = range.start.max(start).saturating_sub(start);
            let to = range.end.min(start + count).saturating_sub(start);
            if from >= to {
                continue;
            }
            let bytes = byte(from)..byte(to);
            flat.highlights.push((
                bytes,
                HighlightStyle {
                    color: Some(hsla(foreground)),
                    background_color: Some(hsla(highlighter.background)),
                    ..HighlightStyle::default()
                },
            ));
        }
    }
    // GPUI needs ordered, non-overlapping highlights: split at every boundary.
    let mut cuts: Vec<usize> = flat
        .highlights
        .iter()
        .flat_map(|(r, _)| [r.start, r.end])
        .collect();
    cuts.sort_unstable();
    cuts.dedup();
    let mut merged = Vec::new();
    for pair in cuts.windows(2) {
        let segment = pair[0]..pair[1];
        let mut style = HighlightStyle::default();
        let mut any = false;
        for (range, highlight) in &flat.highlights {
            if range.start <= segment.start && segment.end <= range.end {
                style = style.highlight(*highlight);
                any = true;
            }
        }
        if any {
            merged.push((segment, style));
        }
    }
    flat.highlights = merged;
}

impl RenderOnce for RichTextBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let handle = self.selection.as_ref().map(|_| {
            let fallback: String = self
                .paragraphs
                .iter()
                .map(|p| FlatText::new(&p.inlines, &theme).text.to_string())
                .collect::<Vec<_>>()
                .join("\n");
            window
                .use_keyed_state((self.id.clone(), "selection"), cx, move |_, cx| {
                    gpui_base::TextSelectionHandle::new(fallback, cx)
                })
                .read(cx)
                .clone()
        });
        let mut block = self.props.apply(div(), &theme, window).flex().flex_col();
        let mut start = 0;
        let mut first_link = 0;
        for (index, paragraph) in self.paragraphs.iter().enumerate() {
            let mut flat = FlatText::new(&paragraph.inlines, &theme);
            let links = flat.links.len();
            let on_link_click = self.on_hyperlink_click.clone().map(|handler| {
                let offset = first_link;
                std::rc::Rc::new(move |link: usize, window: &mut Window, cx: &mut App| {
                    handler(offset + link, window, cx)
                }) as LinkClickHandler
            });
            first_link += links;
            let count = flat.text.chars().count();
            apply_highlighters(
                &mut flat,
                start,
                &self.highlighters,
                theme.color(keys::TEXT_CONTROL_HIGHLIGHTER_FOREGROUND),
            );
            start += count;
            let id: ElementId = (
                self.id.clone(),
                SharedString::from(format!("paragraph-{index}")),
            )
                .into();
            let selection = handle.clone().map(|handle| {
                (
                    id.clone(),
                    self.selection_highlight,
                    Some((handle, index as u64)),
                )
            });
            let margin = paragraph.margin;
            let content = render_flat(flat, selection, move || id, on_link_click);
            block = block.child(
                div()
                    .ml(px(margin.left))
                    .mt(px(margin.top))
                    .mr(px(margin.right))
                    .mb(px(margin.bottom))
                    .child(content),
            );
        }
        block
    }
}

#[cfg(test)]
mod tests {
    use gpui_winui_theme::{Theme, ThemeVariant};

    use super::*;

    #[test]
    fn highlighters_map_character_ranges_to_bytes() {
        // The text is black on a highlight in both themes.
        let theme = Theme::new(ThemeVariant::Dark);
        let foreground = theme.color(keys::TEXT_CONTROL_HIGHLIGHTER_FOREGROUND);
        assert_eq!(foreground.to_argb(), 0xFF00_0000);
        let mut flat = FlatText::new(&[Inline::text("ab\u{e9}cd")], &theme);
        let red = Color::from_argb(0xFFFF_0000);
        apply_highlighters(
            &mut flat,
            1,
            &[TextHighlighter {
                background: red,
                ranges: std::iter::once(2..4).collect(),
            }],
            foreground,
        );
        // Block characters 2..4 are paragraph characters 1..3: "b\u{e9}".
        assert_eq!(flat.highlights.len(), 1);
        assert_eq!(flat.highlights[0].0, 1..4);
        assert_eq!(flat.highlights[0].1.color, Some(hsla(foreground)));
    }
}
