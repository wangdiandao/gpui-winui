//! Port of WinUI-Gallery `Samples/ToggleButton/ToggleButtonPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div,
};
use gpui_winui::{CheckBox, ToggleButton, ToggleState};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ToggleButtonPage::default()).into()
}

#[derive(Default)]
struct ToggleButtonPage {
    toggle1: ToggleState,
    disable_toggle1: bool,
}

impl Render for ToggleButtonPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let toggle = cx.entity();
        let disable = cx.entity();
        div().flex().flex_col().child(
            ControlExample::new(
                "toggle-1",
                sample_definition!("ToggleButton/ToggleButtonSimple.txt"),
            )
            .example(
                ToggleButton::new("Toggle1")
                    .content("ToggleButton")
                    .checked(self.toggle1)
                    .disabled(self.disable_toggle1)
                    .on_change(move |state, _, cx| {
                        toggle.update(cx, |page, cx| {
                            page.toggle1 = state;
                            cx.notify();
                        })
                    }),
            )
            .output(div().child(if self.toggle1.is_checked() {
                "On"
            } else {
                "Off"
            }))
            .options(
                CheckBox::new("DisableToggle1")
                    .content("Disable ToggleButton")
                    .checked(self.disable_toggle1)
                    .on_change(move |state: ToggleState, _, cx| {
                        disable.update(cx, |page, cx| {
                            page.disable_toggle1 = state.is_checked();
                            cx.notify();
                        })
                    }),
            )
            .source(include_str!("toggle_button.rs")),
        )
    }
}
