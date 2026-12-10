//! Port of WinUI-Gallery `Samples/Expander/ExpanderPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{Expander, HorizontalAlignment, theme::Thickness};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ExpanderPage).into()
}

struct ExpanderPage;

impl Render for ExpanderPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "expander-1",
                    sample_definition!("Expander/ExpanderTextHeaderContent.txt"),
                )
                .example(
                    Expander::new("Expander1")
                        .header("This text is in the header")
                        .content("This is in the content"),
                )
                .source(include_str!("expander.rs")),
            )
            .child(
                ControlExample::new(
                    "expander-2",
                    sample_definition!("Expander/ModifyingExpandersContentAlignment.txt"),
                )
                .example(
                    Expander::new("Expander2")
                        .w(px(500.0))
                        .padding(Thickness::uniform(0.0))
                        .horizontal_content_alignment(HorizontalAlignment::Left)
                        .header(
                            div()
                                .flex()
                                .justify_center()
                                .child("This text is centered")
                                .into_any_element(),
                        )
                        .content(
                            div()
                                .m(px(4.0))
                                .child("And this text is left aligned")
                                .into_any_element(),
                        ),
                )
                .source(include_str!("expander.rs")),
            )
    }
}
