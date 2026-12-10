//! Port of WinUI-Gallery `Samples/Viewbox/ViewboxPage.xaml`.

use std::path::Path;

use gpui::{
    AnyElement, AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled,
    Window, div, px,
};
use gpui_winui::{
    Image, RadioButtons, Slider, Stretch, StretchDirection, Viewbox, ViewboxScale, active_theme,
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

/// The `Stretch` radio buttons (`Tag` parsed as the enum).
const STRETCHES: [(&str, Stretch); 4] = [
    ("None", Stretch::None),
    ("Fill", Stretch::Fill),
    ("Uniform", Stretch::Uniform),
    ("UniformToFill", Stretch::UniformToFill),
];

/// The `StretchDirection` radio buttons.
const DIRECTIONS: [(&str, StretchDirection); 3] = [
    ("UpOnly", StretchDirection::UpOnly),
    ("DownOnly", StretchDirection::DownOnly),
    ("Both", StretchDirection::Both),
];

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
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = cx.entity();
        let size_page = page.clone();
        let stretch_page = page.clone();
        let stretch_index = STRETCHES
            .iter()
            .position(|(_, stretch)| *stretch == self.stretch);
        let direction_index = DIRECTIONS
            .iter()
            .position(|(_, direction)| *direction == self.direction);
        // StackPanel Width="200".
        let options = div()
            .w(px(200.0))
            .flex()
            .flex_col()
            .child(
                Slider::new("SizeSlider")
                    .header("Width/Height")
                    .range(20.0, 300.0)
                    .value(f64::from(self.size))
                    .on_change(move |value, _, cx| {
                        size_page.update(cx, |page, cx| {
                            page.size = value as f32;
                            cx.notify();
                        })
                    }),
            )
            .child(
                RadioButtons::new("Stretch")
                    .header("Stretch")
                    .items(STRETCHES.map(|(name, _)| name))
                    .selected_index(stretch_index)
                    .on_change(move |index, _, cx| {
                        stretch_page.update(cx, |page, cx| {
                            page.stretch = STRETCHES[index].1;
                            cx.notify();
                        })
                    }),
            )
            .child(
                RadioButtons::new("StretchDirection")
                    .header("StretchDirection")
                    .items(DIRECTIONS.map(|(name, _)| name))
                    .selected_index(direction_index)
                    .on_change(move |index, _, cx| {
                        page.update(cx, |page, cx| {
                            page.direction = DIRECTIONS[index].1;
                            cx.notify();
                        })
                    }),
            );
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
            .options(options)
            .source(include_str!("viewbox.rs")),
        )
    }
}
