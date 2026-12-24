//! HyperlinkButton, RepeatButton, and the status controls.

mod support;

use std::{cell::Cell, rc::Rc};

use gpui::{Context, IntoElement, Render, TestAppContext, Window, div, prelude::*};
use gpui_winui_controls::{
    basic_input::{HyperlinkButton, RepeatButton},
    status_info::{InfoBadge, InfoBar, InfoBarSeverity, ProgressBar, ProgressRing},
};
use support::{bounds, click, open, snapshot};

struct View {
    clicks: Rc<Cell<u32>>,
    repeats: Rc<Cell<u32>>,
    open: bool,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.clicks.clone();
        let repeats = self.repeats.clone();
        let close = cx.entity();
        div()
            .flex()
            .flex_col()
            .child(
                HyperlinkButton::new("link")
                    .content("Link")
                    .on_click(move |_, _, _| clicks.set(clicks.get() + 1)),
            )
            .child(
                RepeatButton::new("repeat")
                    .content("Repeat")
                    .on_click(move |_, _| repeats.set(repeats.get() + 1)),
            )
            .child(
                InfoBar::new("bar")
                    .title("Title")
                    .message("Message")
                    .severity(InfoBarSeverity::Warning)
                    .is_open(self.open)
                    .on_close(move |_, cx| {
                        close.update(cx, |view, cx| {
                            view.open = false;
                            cx.notify();
                        })
                    }),
            )
            .child(InfoBadge::new("badge").value(Some(5)))
            .child(ProgressBar::new("progress").value(30.0))
            .child(ProgressRing::new("ring"))
    }
}

fn view() -> View {
    View {
        clicks: Rc::default(),
        repeats: Rc::default(),
        open: true,
    }
}

#[gpui::test]
fn hyperlink_clicks_and_exposes_link_role(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, view);
    let b = bounds(cx, "link");
    click(cx, b.center());
    assert_eq!(view.read_with(cx, |v, _| v.clicks.get()), 1);
    assert_eq!(snapshot(cx, "link").role(), Some(gpui::Role::Link));
}

#[gpui::test]
fn repeat_button_clicks_on_press(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, view);
    let b = bounds(cx, "repeat");
    cx.simulate_mouse_down(b.center(), gpui::MouseButton::Left, gpui::Modifiers::none());
    assert_eq!(view.read_with(cx, |v, _| v.repeats.get()), 1);
    cx.simulate_mouse_up(b.center(), gpui::MouseButton::Left, gpui::Modifiers::none());
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| v.repeats.get()), 1);
}

#[gpui::test]
fn info_bar_close_button_closes(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, view);
    let close = bounds(
        cx,
        gpui::ElementId::from((gpui::ElementId::from("bar"), "close")),
    );
    click(cx, close.center());
    assert!(!view.read_with(cx, |v, _| v.open));
    let close_id = gpui::ElementId::from((gpui::ElementId::from("bar"), "close"));
    let still_rendered =
        cx.update(|window, _| gpui_base::test_support::find(window, &[], &close_id).is_some());
    assert!(!still_rendered);
}

#[gpui::test]
fn progress_bar_is_as_tall_as_its_min_height(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, view);
    // ProgressBarMinHeight: the indicators fill this height.
    assert_eq!(bounds(cx, "progress").size.height, gpui::px(3.0));
}
