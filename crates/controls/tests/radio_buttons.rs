//! RadioButtons and ToggleSwitch.

mod support;

use gpui::{Context, IntoElement, Render, TestAppContext, Window, div, prelude::*};
use gpui_winui_controls::basic_input::{RadioButtons, ToggleSwitch};
use support::{bounds, click, open, press, snapshot};

struct View {
    selected: Option<usize>,
    on: bool,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let select = cx.entity();
        let toggle = cx.entity();
        div()
            .flex()
            .flex_col()
            .child(
                RadioButtons::new("group")
                    .header("Options:")
                    .items(["One", "Two", "Three"])
                    .selected_index(self.selected)
                    .on_change(move |index, _, cx| {
                        select.update(cx, |view, cx| {
                            view.selected = Some(index);
                            cx.notify();
                        })
                    }),
            )
            .child(
                ToggleSwitch::new("switch")
                    .header("Header")
                    .is_on(self.on)
                    .on_change(move |on, _, cx| {
                        toggle.update(cx, |view, cx| {
                            view.on = on;
                            cx.notify();
                        })
                    }),
            )
    }
}

fn view() -> View {
    View {
        selected: None,
        on: false,
    }
}

#[gpui::test]
fn clicking_and_arrows_select_items(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, view);
    let second = gpui::ElementId::NamedInteger("group-item".into(), 1);
    let b = bounds(cx, second.clone());
    click(cx, b.center());
    assert_eq!(view.read_with(cx, |v, _| v.selected), Some(1));
    assert_eq!(snapshot(cx, second).checked(), Some(true));
    // Selection follows focus with the arrow keys.
    press(cx, "down");
    assert_eq!(view.read_with(cx, |v, _| v.selected), Some(2));
}

#[gpui::test]
fn toggle_switch_toggles_on_click(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, view);
    let b = bounds(cx, "switch");
    click(cx, b.center());
    assert!(view.read_with(cx, |v, _| v.on));
    assert_eq!(snapshot(cx, "switch").checked(), Some(true));
}
