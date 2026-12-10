//! Port of WinUI-Gallery `Samples/Canvas/CanvasPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window,
    div, px,
};
use gpui_winui::{Canvas, CanvasItem, Shape, Slider};

use crate::{control_example::ControlExample, resources::named, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| CanvasPage::default()).into()
}

/// `TopSlider`, `LeftSlider`, and `ZSlider`, all starting at their minimum (0).
#[derive(Default)]
struct CanvasPage {
    top: f64,
    left: f64,
    z: f64,
}

/// The canvas style: `Rectangle` 40×40.
fn rectangle(color: &str) -> Shape {
    Shape::rectangle()
        .w(px(40.0))
        .h(px(40.0))
        .fill(named(color))
}

/// A `StepFrequency="1"` slider bound to one of the red rectangle's attached properties.
fn slider(
    page: &Entity<CanvasPage>,
    id: &'static str,
    maximum: f64,
    value: f64,
    set: fn(&mut CanvasPage, f64),
) -> Slider {
    let page = page.clone();
    Slider::new(id)
        .range(0.0, maximum)
        .step_frequency(1.0)
        .value(value)
        .on_change(move |value, _, cx| {
            page.update(cx, |page, cx| {
                set(page, value);
                cx.notify();
            })
        })
}

impl Render for CanvasPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        div().flex().flex_col().child(
            ControlExample::new("canvas-1", sample_definition!("Canvas/CanvasControl.txt"))
                .example(
                    Canvas::new()
                        .w(px(140.0))
                        .h(px(140.0))
                        .background(named("Gray"))
                        .item(
                            CanvasItem::new(self.left as f32, self.top as f32, rectangle("Red"))
                                .z_index(self.z as i32),
                        )
                        .item(CanvasItem::new(20.0, 20.0, rectangle("Blue")).z_index(1))
                        .item(CanvasItem::new(40.0, 40.0, rectangle("Green")).z_index(2))
                        .item(CanvasItem::new(60.0, 60.0, rectangle("Yellow")).z_index(3)),
                )
                .options(
                    div()
                        .flex()
                        .flex_row()
                        .items_start()
                        .child(
                            // Orientation="Vertical" Height="110" IsDirectionReversed="True",
                            // with a header TextBlock Margin="0,0,0,10".
                            slider(&entity, "TopSlider", 100.0, self.top, |page, value| {
                                page.top = value
                            })
                            .vertical(true)
                            .direction_reversed(true)
                            .h(px(110.0))
                            .header(div().mb(px(10.0)).child("Canvas.Top").into_any_element()),
                        )
                        .child(
                            div()
                                .ml(px(16.0))
                                .flex()
                                .flex_col()
                                .child(
                                    slider(
                                        &entity,
                                        "LeftSlider",
                                        100.0,
                                        self.left,
                                        |page, value| page.left = value,
                                    )
                                    .w(px(100.0))
                                    .header("Canvas.Left"),
                                )
                                .child(
                                    slider(&entity, "ZSlider", 4.0, self.z, |page, value| {
                                        page.z = value
                                    })
                                    .w(px(100.0))
                                    .header("Canvas.ZIndex"),
                                ),
                        ),
                )
                .source(include_str!("canvas.rs")),
        )
    }
}
