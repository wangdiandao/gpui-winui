//! Port of WinUI-Gallery `Samples/Border/BorderPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{Border, theme::Thickness};

use crate::{control_example::ControlExample, resources::named, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| BorderPage).into()
}

struct BorderPage;

impl Render for BorderPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let black = gpui_winui::paint::hsla(named("Black").representative_color());
        div().flex().flex_col().child(
            ControlExample::new(
                "border-1",
                sample_definition!("Border/BorderAroundTextblock.txt"),
            )
            .example(
                Border::new()
                    .background(named("White"))
                    .border_brush(named("Gold"))
                    .border_thickness(Thickness::uniform(2.0))
                    .child(
                        // TextBlock Margin="8,5" FontSize="18" Foreground="Black".
                        div()
                            .mx(px(8.0))
                            .my(px(5.0))
                            .text_size(px(18.0))
                            .text_color(black)
                            .child("Text inside a border"),
                    ),
            )
            .source(include_str!("border.rs")),
        )
    }
}
