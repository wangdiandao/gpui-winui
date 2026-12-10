//! Port of WinUI-Gallery `Samples/Shape/ShapePage.xaml`. Values bound to the
//! Options sliders use the sliders' initial (minimum) values.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{Canvas, CanvasItem, Shape};

use crate::{control_example::ControlExample, resources::named, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ShapePage).into()
}

struct ShapePage;

impl Render for ShapePage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new("shape-1", sample_definition!("Shape/ShapeEllipse.txt"))
                    .example(
                        Shape::ellipse()
                            .w(px(100.0))
                            .h(px(100.0))
                            .fill(named("SteelBlue"))
                            .stroke(named("Black"))
                            .stroke_thickness(2.0),
                    )
                    .source(include_str!("shape.rs")),
            )
            .child(
                ControlExample::new("shape-2", sample_definition!("Shape/ShapeRectangle.txt"))
                    .example(
                        Shape::rectangle()
                            .w(px(100.0))
                            .h(px(100.0))
                            .fill(named("SteelBlue"))
                            .stroke(named("Black"))
                            .stroke_thickness(2.0),
                    )
                    .source(include_str!("shape.rs")),
            )
            .child(
                ControlExample::new("shape-3", sample_definition!("Shape/ShapePolygon.txt"))
                    .example(
                        Canvas::new().w(px(320.0)).h(px(200.0)).item(CanvasItem::new(
                            0.0,
                            0.0,
                            div()
                                .flex()
                                .flex_col()
                                .child(div().mb(px(15.0)).child(
                                    "A polygon is a connected series of lines that form a closed shape.",
                                ))
                                .child(
                                    Shape::polygon(&[
                                        [10.0, 100.0],
                                        [60.0, 40.0],
                                        [200.0, 40.0],
                                        [250.0, 100.0],
                                    ])
                                    .fill(named("SteelBlue"))
                                    .stroke(named("Black"))
                                    .stroke_thickness(2.0),
                                ),
                        )),
                    )
                    .source(include_str!("shape.rs")),
            )
    }
}
