//! Port of WinUI-Gallery `Samples/Viewbox/ViewboxPage.xaml`. The `Viewbox` uses
//! the Options' initial values: `Width`/`Height` 200, `Stretch="Uniform"`,
//! `StretchDirection="Both"`.

use std::path::Path;

use gpui::{
    AnyElement, AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled,
    Window, div, px,
};
use gpui_winui::{
    Image, Stretch, StretchDirection, Viewbox, ViewboxScale, active_theme,
    paint::hsla,
    text::{TextSpec, TypeRamp},
};

use crate::{
    catalog::GALLERY_ROOT, control_example::ControlExample, resources::named, sample_definition,
};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ViewboxPage {
        size: 200.0,
        stretch: Stretch::Uniform,
        direction: StretchDirection::Both,
    })
    .into()
}

struct ViewboxPage {
    size: f32,
    stretch: Stretch,
    direction: StretchDirection,
}

/// `Slices.png` is 90 × 90 pixels.
const IMAGE_SIZE: f32 = 90.0;

fn color(name: &str) -> gpui::Hsla {
    hsla(named(name).representative_color())
}

/// The Viewbox child at `scale`: a 15 px `Gray` border around a `DarkGray`
/// StackPanel of four 40 × 10 rectangles, an image, and a line of text.
fn content(scale: ViewboxScale, window: &mut Window, cx: &mut App) -> AnyElement {
    let (x, y) = (scale.x, scale.y);
    let body = TextSpec::ramp(active_theme(cx), TypeRamp::Body);
    let text_scale = scale.uniform();
    let line_height = f32::from(body.line_height(window)) * text_scale;
    let rectangle = |name: &str| div().w(px(40.0 * x)).h(px(10.0 * y)).bg(color(name));
    div()
        .flex()
        .flex_col()
        .bg(color("DarkGray"))
        .border_color(color("Gray"))
        .border_l(px(15.0 * x))
        .border_r(px(15.0 * x))
        .border_t(px(15.0 * y))
        .border_b(px(15.0 * y))
        .child(
            div()
                .flex()
                .child(rectangle("Blue"))
                .child(rectangle("Green"))
                .child(rectangle("Red"))
                .child(rectangle("Yellow")),
        )
        .child(
            div().flex().justify_center().child(
                Image::new(Path::new(GALLERY_ROOT).join("Assets/SampleMedia/Slices.png"))
                    .stretch(Stretch::Fill)
                    .w(px(IMAGE_SIZE * x))
                    .h(px(IMAGE_SIZE * y)),
            ),
        )
        .child(
            div()
                .flex()
                .justify_center()
                .font(body.font())
                .text_size(px(f32::from(body.size) * text_scale))
                .line_height(px(line_height))
                .child("This is text."),
        )
        .into_any_element()
}

impl Render for ViewboxPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_col().child(
            ControlExample::new(
                "Example1",
                sample_definition!("Viewbox/ContentInsideViewbox.txt"),
            )
            .example(
                Viewbox::new(self.size, self.size, content)
                    .stretch(self.stretch)
                    .stretch_direction(self.direction),
            )
            .source(include_str!("viewbox.rs")),
        )
    }
}
