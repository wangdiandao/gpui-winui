//! Port of WinUI-Gallery `Samples/ToggleSwitch/ToggleSwitchPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{ProgressRing, ToggleSwitch};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ToggleSwitchPage {
        simple: false,
        work: true,
    })
    .into()
}

struct ToggleSwitchPage {
    simple: bool,
    work: bool,
}

impl Render for ToggleSwitchPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let simple = cx.entity();
        let work = cx.entity();
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "toggleswitch-1",
                    sample_definition!("ToggleSwitch/ToggleSwitchSimple.txt"),
                )
                .example(
                    ToggleSwitch::new("simple")
                        .accessibility_label("simple ToggleSwitch")
                        .is_on(self.simple)
                        .on_change(move |on, _, cx| {
                            simple.update(cx, |page, cx| {
                                page.simple = on;
                                cx.notify();
                            })
                        }),
                )
                .source(include_str!("toggle_switch.rs")),
            )
            .child(
                ControlExample::new(
                    "toggleswitch-2",
                    sample_definition!("ToggleSwitch/ToggleSwitchCustom.txt"),
                )
                .example(
                    crate::control_example::horizontal_stack()
                        .child(
                            ToggleSwitch::new("ToggleSwitch2")
                                .header("Toggle work")
                                .is_on(self.work)
                                .off_content("Do work")
                                .on_content("Working")
                                .on_change(move |on, _, cx| {
                                    work.update(cx, |page, cx| {
                                        page.work = on;
                                        cx.notify();
                                    })
                                }),
                        )
                        // ProgressRing Width="32": the template's Height="32" stays.
                        .child(
                            ProgressRing::new("work-ring")
                                .active(self.work)
                                .size(px(32.0)),
                        ),
                ),
            )
    }
}
