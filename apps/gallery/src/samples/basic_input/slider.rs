//! Port of WinUI-Gallery `Samples/Slider/SliderPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{RadioButtons, Slider, SnapsTo, TickPlacement};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| SliderPage {
        slider1: 0.0,
        slider2: 800.0,
        slider3: 0.0,
        slider4: 0.0,
        snaps_to: 0,
    })
    .into()
}

struct SliderPage {
    slider1: f64,
    slider2: f64,
    slider3: f64,
    slider4: f64,
    snaps_to: usize,
}

/// `{x:Bind SliderN.Value.ToString()}`.
fn format(value: f64) -> String {
    format!("{value}")
}

impl Render for SliderPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let set = |apply: fn(&mut SliderPage, f64)| {
            let entity = entity.clone();
            move |value: f64, _: &mut Window, cx: &mut App| {
                entity.update(cx, |page, cx| {
                    apply(page, value);
                    cx.notify();
                })
            }
        };
        let snaps = entity.clone();
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new("slider-1", sample_definition!("Slider/SliderSimple.txt"))
                    .example(
                        Slider::new("Slider1")
                            .accessibility_label("Simple example")
                            .w(px(200.0))
                            .value(self.slider1)
                            .on_change(set(|page, value| page.slider1 = value)),
                    )
                    .output(div().child(format(self.slider1)))
                    .source(include_str!("slider.rs")),
            )
            .child(
                // The Minimum/Maximum/StepFrequency/SmallChange options use NumberBox,
                // which is not ported yet; the slider keeps their initial values.
                ControlExample::new("slider-2", sample_definition!("Slider/SliderRange.txt"))
                    .example(
                        Slider::new("Slider2")
                            .header("Control header")
                            .w(px(200.0))
                            .mr(px(10.0))
                            .range(500.0, 1000.0)
                            .step_frequency(10.0)
                            .small_change(10.0)
                            .value(self.slider2)
                            .on_change(set(|page, value| page.slider2 = value)),
                    )
                    .output(div().child(format(self.slider2))),
            )
            .child(
                ControlExample::new("slider-3", sample_definition!("Slider/SliderTicks.txt"))
                    .example(
                        Slider::new("Slider3")
                            .accessibility_label("Example with ticks")
                            .w(px(290.0))
                            .tick_frequency(20.0)
                            .tick_placement(TickPlacement::Outside)
                            .snaps_to(if self.snaps_to == 0 {
                                SnapsTo::StepValues
                            } else {
                                SnapsTo::Ticks
                            })
                            .value(self.slider3)
                            .on_change(set(|page, value| page.slider3 = value)),
                    )
                    .output(div().child(format(self.slider3)))
                    .options(
                        RadioButtons::new("SnapsToRadioButtons")
                            .header("Snaps to:")
                            .items(["StepValues", "Ticks"])
                            .selected_index(Some(self.snaps_to))
                            .on_change(move |index, _, cx| {
                                snaps.update(cx, |page, cx| {
                                    page.snaps_to = index;
                                    cx.notify();
                                })
                            }),
                    ),
            )
            .child(
                ControlExample::new("slider-4", sample_definition!("Slider/SliderVertical.txt"))
                    .example(
                        Slider::new("Slider4")
                            .accessibility_label("Vertical example")
                            .vertical(true)
                            .w(px(100.0))
                            .h(px(100.0))
                            .range(-50.0, 50.0)
                            .tick_frequency(10.0)
                            .tick_placement(TickPlacement::Outside)
                            .value(self.slider4)
                            .on_change(set(|page, value| page.slider4 = value)),
                    )
                    .output(div().child(format(self.slider4))),
            )
    }
}
