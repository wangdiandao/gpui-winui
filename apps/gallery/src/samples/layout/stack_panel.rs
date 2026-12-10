//! Port of WinUI-Gallery `Samples/StackPanel/StackPanelPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{Orientation, RadioButtons, Shape, Slider, SnapsTo, StackPanel};

use crate::{control_example::ControlExample, resources::named, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    // OrientationGroup: "Vertical" is checked; SpacingSlider Value="8".
    cx.new(|_| StackPanelPage {
        horizontal: false,
        spacing: 8.0,
    })
    .into()
}

struct StackPanelPage {
    horizontal: bool,
    spacing: f64,
}

fn rectangle(color: &str) -> Shape {
    Shape::rectangle()
        .w(px(40.0))
        .h(px(40.0))
        .fill(named(color))
}

impl Render for StackPanelPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let orientation = cx.entity();
        let spacing = cx.entity();
        div().flex().flex_col().child(
            ControlExample::new(
                "stackpanel-1",
                sample_definition!("StackPanel/StackpanelControl.txt"),
            )
            .example(
                // Spacing is bound to SpacingSlider; OrientationGroup_SelectionChanged
                // sets Orientation.
                StackPanel::new()
                    .orientation(if self.horizontal {
                        Orientation::Horizontal
                    } else {
                        Orientation::Vertical
                    })
                    .spacing(self.spacing as f32)
                    .child(rectangle("Red"))
                    .child(rectangle("Blue"))
                    .child(rectangle("Green"))
                    .child(rectangle("Yellow")),
            )
            .options(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(
                        RadioButtons::new("OrientationGroup")
                            .header("Orientation")
                            .items(["Horizontal", "Vertical"])
                            .selected_index(Some(usize::from(!self.horizontal)))
                            .on_change(move |index, _, cx| {
                                orientation.update(cx, |page, cx| {
                                    page.horizontal = index == 0;
                                    cx.notify();
                                })
                            }),
                    )
                    .child(
                        Slider::new("SpacingSlider")
                            .header("Spacing")
                            .range(0.0, 16.0)
                            .snaps_to(SnapsTo::Ticks)
                            .step_frequency(1.0)
                            .tick_frequency(1.0)
                            .value(self.spacing)
                            .on_change(move |value, _, cx| {
                                spacing.update(cx, |page, cx| {
                                    page.spacing = value;
                                    cx.notify();
                                })
                            }),
                    ),
            )
            .source(include_str!("stack_panel.rs")),
        )
    }
}
