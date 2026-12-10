//! Port of WinUI-Gallery `Samples/TextBox/TextBoxPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div,
};
use gpui_winui::{TextBox, TextWrapping, theme::Color};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| TextBoxPage).into()
}

/// `Foreground="#5178BE"`.
const READ_ONLY_FOREGROUND: Color = Color::from_argb(0xFF51_78BE);
/// `Colors.Green`.
const GREEN: Color = Color::from_argb(0xFF00_8000);

struct TextBoxPage;

impl Render for TextBoxPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new("Example1", sample_definition!("TextBox/SimpleTextbox.txt"))
                    .example(TextBox::new("simple").accessibility_label("simple TextBox"))
                    .source(include_str!("text_box.rs")),
            )
            .child(
                ControlExample::new(
                    "Example2",
                    sample_definition!("TextBox/TextboxHeaderPlaceholderText.txt"),
                )
                .example(
                    TextBox::new("header")
                        .header("Enter your name:")
                        .placeholder("Name"),
                ),
            )
            .child(
                ControlExample::new(
                    "Example3",
                    sample_definition!("TextBox/ReadOnlyTextboxVarious.txt"),
                )
                .example(
                    TextBox::new("customized")
                        .accessibility_label("customized TextBox")
                        .font_family("Arial")
                        .font_size(24.0)
                        .italic()
                        .foreground(READ_ONLY_FOREGROUND)
                        .read_only(true)
                        .text("I am super excited to be here!"),
                ),
            )
            .child(
                ControlExample::new(
                    "Example4",
                    sample_definition!("TextBox/MultiLineTextboxSpell.txt"),
                )
                .example(
                    TextBox::new("multi-line")
                        .min_width(400.0)
                        .accepts_return(true)
                        .accessibility_label("multi-line TextBox")
                        .selection_highlight_color(GREEN)
                        .wrapping(TextWrapping::Wrap),
                ),
            )
    }
}
