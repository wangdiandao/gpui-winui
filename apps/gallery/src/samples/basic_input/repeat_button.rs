//! Port of WinUI-Gallery `Samples/RepeatButton/RepeatButtonPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, SharedString, Styled,
    Window, div, px,
};
use gpui_winui::{CheckBox, RepeatButton, ToggleState};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| RepeatButtonPage::default()).into()
}

#[derive(Default)]
struct RepeatButtonPage {
    clicks: u32,
    output: SharedString,
    disable_control1: bool,
}

impl Render for RepeatButtonPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let click = cx.entity();
        let disable = cx.entity();
        div().flex().flex_col().child(
            ControlExample::new(
                "repeat-1",
                sample_definition!("RepeatButton/RepeatButtonSimple.txt"),
            )
            .example(
                crate::control_example::horizontal_stack()
                    .child(
                        RepeatButton::new("Control1")
                            .content("Click and hold")
                            .disabled(self.disable_control1)
                            .on_click(move |_, cx| {
                                click.update(cx, |page, cx| {
                                    page.clicks += 1;
                                    page.output =
                                        format!("Number of clicks: {}", page.clicks).into();
                                    cx.notify();
                                })
                            }),
                    )
                    .child(
                        // Margin="8,0,0,0" VerticalAlignment="Center".
                        div().ml(px(8.0)).self_center().child(self.output.clone()),
                    ),
            )
            .options(
                CheckBox::new("DisableControl1")
                    .content("Disable RepeatButton")
                    .checked(self.disable_control1)
                    .on_change(move |state: ToggleState, _, cx| {
                        disable.update(cx, |page, cx| {
                            page.disable_control1 = state.is_checked();
                            cx.notify();
                        })
                    }),
            )
            .source(include_str!("repeat_button.rs")),
        )
    }
}
