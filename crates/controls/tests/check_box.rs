//! CheckBox, ToggleButton, and the shared toggle state.

mod support;

use gpui::{Context, IntoElement, Render, TestAppContext, Window, div, prelude::*, px};
use gpui_winui_controls::basic_input::{CheckBox, ToggleButton, ToggleState};
use gpui_winui_theme::keys;
use support::{bounds, click, open, press, snapshot};

struct Boxes {
    two: ToggleState,
    three: ToggleState,
    toggle: ToggleState,
    disabled: bool,
}

impl Render for Boxes {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let two = cx.entity();
        let three = cx.entity();
        let toggle = cx.entity();
        div()
            .flex()
            .flex_col()
            .child(
                CheckBox::new("two")
                    .content("Two")
                    .checked(self.two)
                    .disabled(self.disabled)
                    .on_change(move |state, _, cx| {
                        two.update(cx, |view, cx| {
                            view.two = state;
                            cx.notify();
                        })
                    }),
            )
            .child(
                CheckBox::new("three")
                    .content("Three")
                    .three_state(true)
                    .checked(self.three)
                    .on_change(move |state, _, cx| {
                        three.update(cx, |view, cx| {
                            view.three = state;
                            cx.notify();
                        })
                    }),
            )
            .child(
                ToggleButton::new("toggle")
                    .content("Toggle")
                    .checked(self.toggle)
                    .on_change(move |state, _, cx| {
                        toggle.update(cx, |view, cx| {
                            view.toggle = state;
                            cx.notify();
                        })
                    }),
            )
    }
}

fn boxes(disabled: bool) -> impl FnOnce() -> Boxes {
    move || Boxes {
        two: ToggleState::Unchecked,
        three: ToggleState::Unchecked,
        toggle: ToggleState::Unchecked,
        disabled,
    }
}

#[test]
fn three_state_cycle_matches_toggle_button_on_toggle() {
    use ToggleState::*;
    assert_eq!(Unchecked.toggled(false), Checked);
    assert_eq!(Checked.toggled(false), Unchecked);
    assert_eq!(Checked.toggled(true), Indeterminate);
    assert_eq!(Indeterminate.toggled(true), Unchecked);
    assert_eq!(ToggleState::from(None), Indeterminate);
}

#[gpui::test]
fn click_toggles_and_three_state_cycles(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, boxes(false));
    let two = bounds(cx, "two");
    click(cx, two.center());
    assert_eq!(view.read_with(cx, |v, _| v.two), ToggleState::Checked);
    assert_eq!(snapshot(cx, "two").checked(), Some(true));

    let three = bounds(cx, "three");
    for expected in [
        ToggleState::Checked,
        ToggleState::Indeterminate,
        ToggleState::Unchecked,
    ] {
        click(cx, three.center());
        assert_eq!(view.read_with(cx, |v, _| v.three), expected);
    }
    assert_eq!(snapshot(cx, "three").indeterminate(), Some(false));

    let toggle = bounds(cx, "toggle");
    click(cx, toggle.center());
    assert_eq!(view.read_with(cx, |v, _| v.toggle), ToggleState::Checked);
}

#[gpui::test]
fn space_toggles_focused_check_box(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, boxes(false));
    press(cx, "tab");
    press(cx, "space");
    assert_eq!(view.read_with(cx, |v, _| v.two), ToggleState::Checked);
}

#[gpui::test]
fn disabled_check_box_ignores_clicks(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, boxes(true));
    let two = bounds(cx, "two");
    click(cx, two.center());
    assert_eq!(view.read_with(cx, |v, _| v.two), ToggleState::Unchecked);
    assert_eq!(snapshot(cx, "two").disabled(), Some(true));
}

#[gpui::test]
fn check_box_geometry_comes_from_resources(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, boxes(false));
    let b = bounds(cx, "two");
    let (min_width, height) = cx.update(|_, cx| {
        let theme = gpui_winui_core::theme(cx);
        (
            theme.double(keys::CHECK_BOX_MIN_WIDTH) as f32,
            theme.double(keys::CHECK_BOX_HEIGHT) as f32,
        )
    });
    assert!(b.size.width >= px(min_width));
    assert!(b.size.height >= px(height));
}
