//! Port of WinUI-Gallery `Samples/StackPanel/StackPanelPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{Shape, StackPanel};

use crate::{control_example::ControlExample, resources::named, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| StackPanelPage).into()
}

struct StackPanelPage;

fn rectangle(color: &str) -> Shape {
    Shape::rectangle()
        .w(px(40.0))
        .h(px(40.0))
        .fill(named(color))
}

impl Render for StackPanelPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_col().child(
            ControlExample::new(
                "stackpanel-1",
                sample_definition!("StackPanel/StackpanelControl.txt"),
            )
            .example(
                // Spacing bound to a slider whose value is 8.
                StackPanel::new()
                    .spacing(8.0)
                    .child(rectangle("Red"))
                    .child(rectangle("Blue"))
                    .child(rectangle("Green"))
                    .child(rectangle("Yellow")),
            )
            .source(include_str!("stack_panel.rs")),
        )
    }
}
