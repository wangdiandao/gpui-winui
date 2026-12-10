//! Port of WinUI-Gallery `Samples/CheckBox/CheckBoxPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, SharedString, Styled,
    Window, div, px,
};
use gpui_winui::{CheckBox, ToggleState};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| CheckBoxPage {
        options: [false, true, false],
        ..Default::default()
    })
    .into()
}

#[derive(Default)]
struct CheckBoxPage {
    two_state: ToggleState,
    two_state_output: SharedString,
    three_state: ToggleState,
    three_state_output: SharedString,
    options: [bool; 3],
}

impl CheckBoxPage {
    /// `SetCheckedState`: the "Select all" box mirrors the options.
    fn select_all_state(&self) -> ToggleState {
        if self.options.iter().all(|&checked| checked) {
            ToggleState::Checked
        } else if self.options.iter().all(|&checked| !checked) {
            ToggleState::Unchecked
        } else {
            ToggleState::Indeterminate
        }
    }
}

impl Render for CheckBoxPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let two = entity.clone();
        let three = entity.clone();
        let all = entity.clone();
        let mut options = div().flex().flex_col();
        for (index, name) in ["Option 1", "Option 2", "Option 3"].into_iter().enumerate() {
            let entity = entity.clone();
            options = options.child(
                CheckBox::new(SharedString::from(format!("Option{}CheckBox", index + 1)))
                    .content(name)
                    .checked(self.options[index])
                    .ml(px(24.0))
                    .on_change(move |state: ToggleState, _, cx| {
                        entity.update(cx, |page, cx| {
                            page.options[index] = state.is_checked();
                            cx.notify();
                        })
                    }),
            );
        }
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "checkbox-1",
                    sample_definition!("CheckBox/CheckBoxTwoState.txt"),
                )
                .example(
                    crate::control_example::horizontal_stack().child(
                        CheckBox::new("two-state")
                            .accessibility_label("Two-state")
                            .content("Two-state CheckBox")
                            .checked(self.two_state)
                            .on_change(move |state, _, cx| {
                                two.update(cx, |page, cx| {
                                    page.two_state = state;
                                    page.two_state_output = if state.is_checked() {
                                        "You checked the box."
                                    } else {
                                        "You unchecked the box."
                                    }
                                    .into();
                                    cx.notify();
                                })
                            }),
                    ),
                )
                .output(div().child(self.two_state_output.clone()))
                .source(include_str!("check_box.rs")),
            )
            .child(
                ControlExample::new(
                    "checkbox-2",
                    sample_definition!("CheckBox/CheckBoxThreeState.txt"),
                )
                .example(
                    crate::control_example::horizontal_stack().child(
                        CheckBox::new("three-state")
                            .accessibility_label("Three-state")
                            .content("Three-state CheckBox")
                            .three_state(true)
                            .checked(self.three_state)
                            .on_change(move |state, _, cx| {
                                three.update(cx, |page, cx| {
                                    page.three_state = state;
                                    page.three_state_output = match state {
                                        ToggleState::Checked => "CheckBox is checked.",
                                        ToggleState::Unchecked => "CheckBox is unchecked.",
                                        ToggleState::Indeterminate => {
                                            "CheckBox state is indeterminate."
                                        }
                                    }
                                    .into();
                                    cx.notify();
                                })
                            }),
                    ),
                )
                .output(div().child(self.three_state_output.clone())),
            )
            .child(
                ControlExample::new(
                    "checkbox-3",
                    sample_definition!("CheckBox/CheckBoxSelectAll.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            CheckBox::new("OptionsAllCheckBox")
                                .content("Select all")
                                .three_state(true)
                                .checked(self.select_all_state())
                                .on_change(move |state, _, cx| {
                                    all.update(cx, |page, cx| {
                                        // SelectAll_Checked/Unchecked set every option;
                                        // SelectAll_Indeterminate unchecks when all were set.
                                        page.options = [state == ToggleState::Checked; 3];
                                        cx.notify();
                                    })
                                }),
                        )
                        .child(options),
                ),
            )
    }
}
