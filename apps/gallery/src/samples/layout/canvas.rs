//! Port of WinUI-Gallery `Samples/Canvas/CanvasPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{Canvas, CanvasItem, Shape};

use crate::{control_example::ControlExample, resources::named, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| CanvasPage).into()
}

struct CanvasPage;

/// The canvas style: `Rectangle` 40×40.
fn rectangle(color: &str) -> Shape {
    Shape::rectangle()
        .w(px(40.0))
        .h(px(40.0))
        .fill(named(color))
}

impl Render for CanvasPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_col().child(
            ControlExample::new("canvas-1", sample_definition!("Canvas/CanvasControl.txt"))
                .example(
                    Canvas::new()
                        .w(px(140.0))
                        .h(px(140.0))
                        .background(named("Gray"))
                        // Canvas.Left/Top/ZIndex bound to sliders at their minimum (0).
                        .item(CanvasItem::new(0.0, 0.0, rectangle("Red")))
                        .item(CanvasItem::new(20.0, 20.0, rectangle("Blue")).z_index(1))
                        .item(CanvasItem::new(40.0, 40.0, rectangle("Green")).z_index(2))
                        .item(CanvasItem::new(60.0, 60.0, rectangle("Yellow")).z_index(3)),
                )
                .source(include_str!("canvas.rs")),
        )
    }
}
