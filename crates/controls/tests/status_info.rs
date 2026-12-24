//! HyperlinkButton, RepeatButton, and the status controls.

mod support;

use std::{cell::Cell, rc::Rc, time::Duration};

use gpui::{Context, IntoElement, Render, TestAppContext, Window, div, prelude::*};
use gpui_winui_controls::{
    basic_input::{HyperlinkButton, RepeatButton},
    status_info::{
        InfoBadge, InfoBar, InfoBarSeverity, ProgressBar, ProgressRing, ToolTip, ToolTipService,
    },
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

#[gpui::test]
fn progress_and_info_bars_name_their_status(cx: &mut TestAppContext) {
    let cx = support::open_element(cx, |_, _| {
        let bar = |id| ProgressBar::new(id).accessibility_label("Upload");
        div()
            .child(bar("plain").value(f64::NAN))
            .child(bar("busy").indeterminate(true))
            .child(bar("paused").indeterminate(true).show_paused(true))
            .child(bar("error").show_paused(true).show_error(true))
            .child(ProgressRing::new("ring"))
            .child(
                ProgressRing::new("idle")
                    .indeterminate(false)
                    .value(f64::NAN),
            )
            .child(InfoBar::new("bar").title("Saved").message("All changes."))
    });
    for (id, name) in [
        ("plain", Some("Upload")),
        ("busy", Some("Busy Upload")),
        ("paused", Some("Paused Upload")),
        ("error", Some("Error Upload")),
        ("ring", Some("Busy")),
        ("idle", None),
        ("bar", Some("Saved All changes.")),
    ] {
        assert_eq!(snapshot(cx, id).label(), name, "{id}");
    }
}

#[gpui::test]
fn keyboard_focus_opens_a_tool_tip_until_it_moves_on(cx: &mut TestAppContext) {
    use gpui_winui_controls::basic_input::Button;
    let cx = support::open_element(cx, |_, _| {
        div()
            .p(gpui::px(100.0))
            .child(ToolTipService::new(
                "service",
                ToolTip::new("Saves the file"),
                Button::new("save").content("Save"),
            ))
            .child(Button::new("other").content("Other"))
    });
    let shown = |cx: &mut gpui::VisualTestContext| {
        cx.executor().advance_clock(Duration::from_secs(2));
        support::settle(cx);
        support::try_snapshot(cx, "tooltip").is_some()
    };
    support::press(cx, "tab");
    assert!(support::try_snapshot(cx, "tooltip").is_none(), "delayed");
    assert!(shown(cx));
    let (owner, tip) = (bounds(cx, "save"), bounds(cx, "tooltip"));
    // 12 px above the owner, up to pixel rounding.
    assert!((f32::from(owner.top() - tip.bottom()) - 12.0).abs() < 1.0);
    support::press(cx, "tab");
    assert!(!shown(cx));

    // A press focuses the button too, without the keyboard.
    click(cx, owner.center());
    cx.simulate_mouse_move(
        gpui::point(gpui::px(1.0), gpui::px(1.0)),
        None,
        Default::default(),
    );
    assert_eq!(snapshot(cx, "save").focused(), Some(true));
    assert!(!shown(cx));
}
