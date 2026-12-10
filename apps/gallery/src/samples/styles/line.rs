//! Port of WinUI-Gallery `Samples/Line/LinePage.xaml`. Values bound to the Options
//! sliders use the sliders' initial (minimum) values; the point labels are hidden
//! as their toggle switches start off.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{Canvas, CanvasItem, Geometry, Shape};

use crate::{control_example::ControlExample, resources::named, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| LinePage).into()
}

struct LinePage;

fn described(text: &'static str, margin: f32, shape: Shape) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .child(div().mb(px(margin)).child(text))
        .child(shape)
}

impl Render for LinePage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let path = Geometry::parse("M 10,100 C 100,25 300,250 400,75 H 200").unwrap_or_default();
        let group = Geometry::group(
            [
                Geometry::line([10.0, 10.0], [50.0, 30.0]),
                Geometry::ellipse([40.0, 70.0], 30.0, 30.0),
                Geometry::rectangle([30.0, 55.0], [100.0, 30.0], [0.0, 0.0]),
            ],
            false,
        );
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new("line-1", sample_definition!("Line/Line.txt"))
                    .example(Canvas::new().w(px(100.0)).h(px(200.0)).item(CanvasItem::new(
                        0.0,
                        50.0,
                        Shape::line(0.0, 0.0, 200.0, 0.0)
                            .stroke(named("SteelBlue"))
                            .stroke_thickness(5.0),
                    )))
                    .source(include_str!("line.rs")),
            )
            .child(
                ControlExample::new("line-2", sample_definition!("Line/Polyline.txt"))
                    .example(Canvas::new().w(px(320.0)).h(px(170.0)).item(CanvasItem::new(
                        0.0,
                        0.0,
                        described(
                            "Draws a series of connected straight lines.",
                            10.0,
                            Shape::polyline(&[
                                [10.0, 100.0],
                                [60.0, 40.0],
                                [200.0, 40.0],
                                [250.0, 100.0],
                            ])
                            .stroke(named("Black"))
                            .stroke_thickness(2.0),
                        ),
                    )))
                    .source(include_str!("line.rs")),
            )
            .child(
                ControlExample::new("line-3", sample_definition!("Line/LinePath.txt"))
                    .example(Canvas::new().w(px(320.0)).h(px(200.0)).item(CanvasItem::new(
                        0.0,
                        0.0,
                        described(
                            "Draws a series of connected lines and curves.",
                            0.0,
                            Shape::path(path)
                                .stroke(named("DarkGoldenRod"))
                                .stroke_thickness(2.0),
                        ),
                    )))
                    .source(include_str!("line.rs")),
            )
            .child(
                ControlExample::new("line-4", sample_definition!("Line/LineGeometrygroup.txt"))
                    .example(Canvas::new().w(px(100.0)).h(px(170.0)).item(CanvasItem::new(
                        0.0,
                        0.0,
                        described(
                            "Composite geometry objects can be created using a GeometryGroup.",
                            15.0,
                            Shape::path(group)
                                .fill(gpui_winui::theme::Brush::Solid(
                                    gpui_winui::theme::Color::from_argb(0xFFCC_CCFF),
                                ))
                                .stroke(named("Black"))
                                .stroke_thickness(4.0),
                        ),
                    )))
                    .source(include_str!("line.rs")),
            )
    }
}
