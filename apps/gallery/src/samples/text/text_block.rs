//! Port of WinUI-Gallery `Samples/TextBlock/TextBlockPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div,
};
use gpui_winui::{Inline, Run, TextBlock, TextWrapping, ToggleSwitch, theme::Color};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| TextBlockPage::default()).into()
}

/// `Colors.CornflowerBlue`.
const CORNFLOWER_BLUE: Color = Color::from_argb(0xFF64_95ED);
/// `Colors.DarkGray`.
const DARK_GRAY: Color = Color::from_argb(0xFFA9_A9A9);
/// `Colors.DarkOrange`.
const DARK_ORANGE: Color = Color::from_argb(0xFFFF_8C00);

#[derive(Default)]
struct TextBlockPage {
    /// `SelectionEnabledSwitch.IsOn` (the ToggleSwitch option is off by default).
    selection_enabled: bool,
}

impl Render for TextBlockPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "Example1",
                    sample_definition!("TextBlock/SimpleTextblock.txt"),
                )
                .example(TextBlock::new("I am a TextBlock."))
                .source(include_str!("text_block.rs")),
            )
            .child(
                ControlExample::new(
                    "Example2",
                    sample_definition!("TextBlock/TextblockStyleApplied.txt"),
                )
                // CustomTextBlockStyle: FontFamily="Comic Sans MS", FontStyle="Italic".
                .example(
                    TextBlock::new("I am a styled TextBlock.")
                        .font_family("Comic Sans MS")
                        .italic(),
                ),
            )
            .child(
                ControlExample::new(
                    "Example3",
                    sample_definition!("TextBlock/TextblockVariousProperties.txt"),
                )
                .example(
                    TextBlock::new("I am super excited to be here!")
                        .font_family("Arial")
                        .font_size(24.0)
                        .italic()
                        .foreground(CORNFLOWER_BLUE)
                        .wrapping(TextWrapping::WrapWholeWords),
                ),
            )
            .child(
                ControlExample::new(
                    "Example4",
                    sample_definition!("TextBlock/TextblockInlineTextElements.txt"),
                )
                .example(TextBlock::inlines([
                    Inline::Run(
                        Run::new("Text in a TextBlock doesn't have to be a simple string.")
                            .font_family("Times New Roman")
                            .foreground(DARK_GRAY),
                    ),
                    Inline::LineBreak,
                    Inline::text("Text can be "),
                    Run::new("bold").bold().into(),
                    Inline::text(", "),
                    Run::new("italic").italic().into(),
                    Inline::text(", or "),
                    Run::new("underlined").underline().into(),
                    Inline::text("."),
                ])),
            )
            .child(
                ControlExample::new(
                    "Example5",
                    sample_definition!("TextBlock/SelectableTextblock.txt"),
                )
                .example(
                    TextBlock::new(
                        "I am a selectable TextBlock with custom SelectionHighlightColor.",
                    )
                    .selectable("SelectableTextBlock", self.selection_enabled)
                    .selection_highlight_color(DARK_ORANGE),
                )
                .options({
                    let entity = cx.entity();
                    ToggleSwitch::new("SelectionEnabledSwitch")
                        .header("IsTextSelectionEnabled")
                        .is_on(self.selection_enabled)
                        .on_change(move |on, _, cx| {
                            entity.update(cx, |page, cx| {
                                page.selection_enabled = on;
                                cx.notify();
                            })
                        })
                }),
            )
    }
}
