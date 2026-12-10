//! Port of WinUI-Gallery `Samples/ProgressBar/ProgressBarPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{NumberBox, ProgressBar, RadioButtons, SpinButtonPlacement};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ProgressBarPage {
        state: 0,
        value: 0.0,
    })
    .into()
}

struct ProgressBarPage {
    /// RunningRB, PausedRB, ErrorRB.
    state: usize,
    value: f64,
}

impl Render for ProgressBarPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "progressbar-1",
                    sample_definition!("ProgressBar/IndeterminateProgressBar.txt"),
                )
                .example(
                    ProgressBar::new("indeterminate")
                        .indeterminate(true)
                        .show_paused(self.state == 1)
                        .show_error(self.state == 2)
                        .w(px(130.0))
                        .ml(px(10.0))
                        .mt(px(10.0)),
                )
                .options(
                    RadioButtons::new("progress-state")
                        .header("Progress state")
                        .items(["Running", "Paused", "Error"])
                        .selected_index(Some(self.state))
                        .on_change(move |index, _, cx| {
                            entity.update(cx, |page, cx| {
                                page.state = index;
                                cx.notify();
                            })
                        }),
                )
                .source(include_str!("progress_bar.rs")),
            )
            .child(
                ControlExample::new(
                    "progressbar-2",
                    sample_definition!("ProgressBar/DeterminateProgressBar.txt"),
                )
                .example(
                    crate::control_example::horizontal_stack()
                        .child(
                            ProgressBar::new("ProgressBar2")
                                .accessibility_label("Determinate progress example")
                                .value(self.value)
                                .w(px(130.0)),
                        )
                        // Control2Output: Width="60", centered.
                        .child(div().w(px(60.0)).flex().justify_center())
                        .child(div().mr(px(10.0)).child("Progress"))
                        .child({
                            let entity = cx.entity();
                            NumberBox::new("ProgressValue")
                                .accessibility_label("NumberBox controlling ProgressBar2 value")
                                .minimum(0.0)
                                .maximum(100.0)
                                .spin_button_placement(SpinButtonPlacement::Inline)
                                .value(self.value)
                                .on_value_changed(move |value, _, cx| {
                                    // ProgressValue_ValueChanged: NaN resets to 0.
                                    entity.update(cx, |page, cx| {
                                        page.value = if value.is_nan() { 0.0 } else { value };
                                        cx.notify();
                                    })
                                })
                        }),
                ),
            )
    }
}
