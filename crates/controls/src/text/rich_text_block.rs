//! `RichTextBlock`.
//!
//! Port of the `RichTextBlock` element (`BaseRichTextBlockStyle` and
//! `BodyRichTextBlockStyle` in `dxaml/xcp/dxaml/themes/generic.xaml`,
//! microsoft-ui-xaml `winui3/release/2.5.4-experimental`). Content is a list of
//! `Paragraph`s of inlines. Text selection is enabled by default and spans all
//! paragraphs; `TextHighlighters` paint backgrounds behind character ranges.
//!
//! Hyperlinks are clickable only while text selection is disabled: `gpui-base`'s
//! selectable text does not report clicks on ranges.

use std::ops::Range;

use gpui::{
    App, ElementId, HighlightStyle, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, px,
};
use gpui_winui_core::{paint::hsla, theme};
use gpui_winui_theme::{Color, Thickness};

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

/// A WinUI `RichTextBlock`.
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
    /// (in document order). Hyperlinks are clickable while text selection is
    /// disabled. A hyperlink with an empty `NavigateUri` only raises `Click`.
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

/// Adds highlighter backgrounds for the paragraph whose text starts at character
/// `start` of the block.
fn apply_highlighters(flat: &mut FlatText, start: usize, highlighters: &[TextHighlighter]) {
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
            apply_highlighters(&mut flat, start, &self.highlighters);
            start += count;
            let id: ElementId = (
                self.id.clone(),
                SharedString::from(format!("paragraph-{index}")),
            )
                .into();
            let selection = self
                .selection
                .as_ref()
                .map(|_| (id.clone(), self.selection_highlight, handle.clone()));
            let margin = paragraph.margin;
            let content = if let Some((id, color, handle)) = selection {
                let mut text = match handle {
                    Some(handle) => gpui_base::SelectableText::with_handle(id, handle, flat.text)
                        .document_order(index as u64),
                    None => gpui_base::SelectableText::new(id, flat.text),
                };
                text = text.highlights(flat.highlights);
                if let Some(color) = color {
                    text = text.selection_color(hsla(color));
                }
                text.into_any_element()
            } else {
                render_flat(flat, None, move || id, on_link_click)
            };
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
        let theme = Theme::new(ThemeVariant::Light);
        let mut flat = FlatText::new(&[Inline::text("ab\u{e9}cd")], &theme);
        let red = Color::from_argb(0xFFFF_0000);
        apply_highlighters(
            &mut flat,
            1,
            &[TextHighlighter {
                background: red,
                ranges: std::iter::once(2..4).collect(),
            }],
        );
        // Block characters 2..4 are paragraph characters 1..3: "b\u{e9}".
        assert_eq!(flat.highlights.len(), 1);
        assert_eq!(flat.highlights[0].0, 1..4);
    }
}
