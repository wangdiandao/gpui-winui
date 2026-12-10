//! Port of WinUI-Gallery `Samples/ProgressRing/ProgressRingPage.xaml`.
//!
//! The background options use `ComboBox` and the determinate value uses
//! `NumberBox`; both wait for their ports.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{ProgressRing, ToggleSwitch};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ProgressRingPage { active: true }).into()
}

struct ProgressRingPage {
    active: bool,
}

impl Render for ProgressRingPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "progressring-1",
                    sample_definition!("ProgressRing/IndeterminateProgressRing.txt"),
                )
                .example(
                    ProgressRing::new("ProgressRing1")
                        .accessibility_label("Progress image")
                        .active(self.active)
                        .size(px(60.0))
                        .ml(px(10.0))
                        .mt(px(10.0)),
                )
                .options(
                    ToggleSwitch::new("ProgressToggle")
                        .accessibility_label("Progress Options")
                        .header("Progress Options")
                        .is_on(self.active)
                        .off_content("Do work")
                        .on_content("Working")
                        .on_change(move |on, _, cx| {
                            entity.update(cx, |page, cx| {
                                page.active = on;
                                cx.notify();
                            })
                        }),
                )
                .source(include_str!("progress_ring.rs")),
            )
            .child(
                ControlExample::new(
                    "progressring-2",
                    sample_definition!("ProgressRing/DeterminateProgressRing.txt"),
                )
                .example(
                    crate::control_example::horizontal_stack().child(
                        div().flex().flex_row().child(
                            ProgressRing::new("ProgressRing2")
                                .accessibility_label("Progress image")
                                .indeterminate(false)
                                .size(px(60.0))
                                .mr(px(60.0)),
                        ),
                    ),
                ),
            )
    }
}
