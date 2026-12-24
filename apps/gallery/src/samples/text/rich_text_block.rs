//! Port of WinUI-Gallery `Samples/RichTextBlock/RichTextBlockPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div,
};
use gpui_winui::{ComboBox, Inline, Paragraph, RichTextBlock, Run, TextHighlighter, theme::Color};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| RichTextBlockPage {
        // The ComboBox's initially selected "Yellow" item applies the highlighter on load.
        highlight: YELLOW,
    })
    .into()
}

/// `Colors.Green`.
const GREEN: Color = Color::from_argb(0xFF00_8000);
/// `Colors.Yellow`.
const YELLOW: Color = Color::from_argb(0xFFFF_FF00);
/// `HighlightColorCombobox_SelectionChanged`: `Colors.Yellow`, `Red`, and `Blue`.
const HIGHLIGHTS: [(&str, Color); 3] = [
    ("Yellow", YELLOW),
    ("Red", Color::from_argb(0xFFFF_0000)),
    ("Blue", Color::from_argb(0xFF00_00FF)),
];

struct RichTextBlockPage {
    highlight: Color,
}

impl Render for RichTextBlockPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let selected = HIGHLIGHTS
            .iter()
            .position(|(_, color)| *color == self.highlight);
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "Example1",
                    sample_definition!("RichTextBlock/SimpleRichtextblock.txt"),
                )
                .example(
                    RichTextBlock::new("simple")
                        .paragraph(Paragraph::new([Inline::text("I am a RichTextBlock.")])),
                )
                .source(include_str!("rich_text_block.rs")),
            )
            .child(
                ControlExample::new(
                    "Example2",
                    sample_definition!("RichTextBlock/RichtextblockCustomSelectionHighlight.txt"),
                )
                .example(
                    RichTextBlock::new("selection")
                        .selection_highlight_color(GREEN)
                        .paragraph(Paragraph::new([
                            Inline::text(
                                "RichTextBlock provides a rich text display container that supports",
                            ),
                            Run::new("formatted text").italic().bold().into(),
                            Inline::text(" , "),
                            Inline::hyperlink(
                                "hyperlinks",
                                "https://learn.microsoft.com/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.Documents.Hyperlink",
                            ),
                            Inline::text(" , inline images, and other rich content."),
                        ]))
                        .paragraph(Paragraph::new([Inline::text(
                            "RichTextBlock also supports a built-in overflow model.",
                        )])),
                ),
            )
            .child(
                ControlExample::new(
                    "Example4",
                    sample_definition!("RichTextBlock/RichtextblockCustomTexthighlighting.txt"),
                )
                .example(
                    RichTextBlock::new("TextHighlightingRichTextBlock")
                        .paragraph(Paragraph::new([Inline::text(
                            "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua",
                        )]))
                        // TextRange StartIndex="28" Length="11".
                        .highlighter(TextHighlighter {
                            background: self.highlight,
                            ranges: std::iter::once(28..39).collect(),
                        }),
                )
                .options(
                    ComboBox::new("HighlightColorCombobox")
                        .header("Text highlighting color")
                        .items(HIGHLIGHTS.map(|(name, _)| name))
                        .selected_index(selected)
                        .on_selection_changed(move |index, _, cx| {
                            if let Some(index) = index {
                                entity.update(cx, |page, cx| {
                                    page.highlight = HIGHLIGHTS[index].1;
                                    cx.notify();
                                })
                            }
                        }),
                ),
            )
    }
}
