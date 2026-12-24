//! Port of WinUI-Gallery `Samples/Slider/SliderPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{NumberBox, RadioButtons, Slider, SnapsTo, SpinButtonPlacement, TickPlacement};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| SliderPage {
        slider1: 0.0,
        slider2: 800.0,
        range: [500.0, 1000.0, 10.0, 10.0],
        slider3: 0.0,
        slider4: 0.0,
        snaps_to: 0,
    })
    .into()
}

struct SliderPage {
    slider1: f64,
    slider2: f64,
    /// MinimumValue, MaximumValue, StepFrequencyValue, SmallChangeValue.
    range: [f64; 4],
    slider3: f64,
    slider4: f64,
    snaps_to: usize,
}

/// `{x:Bind SliderN.Value.ToString()}`.
fn format(value: f64) -> String {
    format!("{value}")
}

/// The Minimum/Maximum/StepFrequency/SmallChange grid: a label column and a
/// `NumberBox` column (MinWidth="80", Margin="10,…").
fn range_options(entity: &gpui::Entity<SliderPage>, range: [f64; 4]) -> impl IntoElement {
    let labels = ["Minimum:", "Maximum:", "StepFrequency:", "SmallChange:"];
    let names = ["Minimum", "Maximum", "Step Frequency", "Small Change"];
    let mut grid = div().flex().flex_col().gap(px(5.0));
    for (index, label) in labels.into_iter().enumerate() {
        let entity = entity.clone();
        let mut number = NumberBox::new(("range-option", index))
            .accessibility_label(names[index])
            .spin_button_placement(SpinButtonPlacement::Compact)
            .value(range[index])
            .on_value_changed(move |value, _, cx| {
                entity.update(cx, |page, cx| {
                    if !value.is_nan() {
                        page.range[index] = value;
                        // `RangeBase` coerces Maximum to Minimum and Value to the range.
                        page.range[1] = page.range[1].max(page.range[0]);
                        page.slider2 = page.slider2.clamp(page.range[0], page.range[1]);
                    }
                    cx.notify();
                })
            });
        if index == 2 {
            number = number.minimum(1.0);
        }
        grid = grid.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .child(div().flex_1().child(label))
                .child(div().ml(px(10.0)).min_w(px(80.0)).child(number)),
        );
    }
    grid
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
                ControlExample::new("slider-2", sample_definition!("Slider/SliderRange.txt"))
                    // StackPanel VerticalAlignment="Center".
                    .example(
                        crate::control_example::horizontal_stack().child(
                            Slider::new("Slider2")
                                .header("Control header")
                                .w(px(200.0))
                                .mr(px(10.0))
                                .range(self.range[0], self.range[1])
                                .step_frequency(self.range[2])
                                .small_change(self.range[3])
                                .value(self.slider2)
                                .on_change(set(|page, value| page.slider2 = value)),
                        ),
                    )
                    .output(div().child(format(self.slider2)))
                    .options(range_options(&entity, self.range)),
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
