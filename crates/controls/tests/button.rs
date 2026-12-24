//! Button behavior.

use std::{cell::Cell, rc::Rc};

use gpui::{AppContext, Context, IntoElement, Render, TestAppContext, Window, div, prelude::*};
use gpui_base::Root;
use gpui_winui_controls::basic_input::{Button, RepeatButton};

struct View {
    clicks: Rc<Cell<u32>>,
    disabled: bool,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.clicks.clone();
        div().child(
            Button::new("save")
                .content("Save")
                .disabled(self.disabled)
                .on_click(move |_, _, _| clicks.set(clicks.get() + 1)),
        )
    }
}

fn open(cx: &mut TestAppContext, disabled: bool) -> (Rc<Cell<u32>>, &mut gpui::VisualTestContext) {
    cx.update(gpui_winui_core::init);
    let clicks = Rc::new(Cell::new(0));
    let view_clicks = clicks.clone();
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| View {
            clicks: view_clicks,
            disabled,
        });
        Root::new(view, window, cx)
    });
    cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });
    (clicks, cx)
}

fn bounds(cx: &mut gpui::VisualTestContext) -> gpui::Bounds<gpui::Pixels> {
    cx.update(|window, _| {
        gpui_base::test_support::find(window, &[], &"save".into())
            .expect("button is rendered")
            .bounds()
    })
}

#[gpui::test]
fn click_and_keyboard_activate(cx: &mut TestAppContext) {
    let (clicks, cx) = open(cx, false);
    let b = bounds(cx);
    // DefaultButtonStyle: 11,5,11,6 padding and a 1px border around one line of text
    // (32px with Segoe UI Variable on Windows; the test platform has its own metrics).
    let line = cx.update(|window, cx| {
        gpui_winui_core::text::TextSpec::control(gpui_winui_core::theme(cx)).line_height(window)
    });
    assert_eq!(b.size.height, line + gpui::px(5.0 + 6.0 + 2.0));
    cx.simulate_click(b.center(), gpui::Modifiers::none());
    assert_eq!(clicks.get(), 1);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    for key in ["space", "enter"] {
        let keystroke =
            cx.update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap());
        cx.simulate_event(gpui::KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        cx.simulate_event(gpui::KeyUpEvent { keystroke });
    }
    assert_eq!(clicks.get(), 3);
}

#[gpui::test]
fn disabled_ignores_input(cx: &mut TestAppContext) {
    let (clicks, cx) = open(cx, true);
    let b = bounds(cx);
    cx.simulate_click(b.center(), gpui::Modifiers::none());
    assert_eq!(clicks.get(), 0);
    let disabled = cx.update(|window, _| {
        gpui_base::test_support::find(window, &[], &"save".into()).and_then(|s| s.disabled())
    });
    assert_eq!(disabled, Some(true));
}

struct TabOrderView {
    handles: [gpui::FocusHandle; 3],
}

impl Render for TabOrderView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // XAML order: "Second" (TabIndex 2), "First" (TabIndex 1), "Skipped" (IsTabStop False).
        div()
            .tab_group()
            .child(
                Button::new("second")
                    .content("Second")
                    .tab_index(2)
                    .track_focus(&self.handles[0]),
            )
            .child(
                Button::new("first")
                    .content("First")
                    .tab_index(1)
                    .track_focus(&self.handles[1]),
            )
            .child(
                Button::new("skipped")
                    .content("Skipped")
                    .tab_stop(false)
                    .track_focus(&self.handles[2]),
            )
    }
}

#[gpui::test]
fn tab_index_and_tab_stop_order_focus(cx: &mut TestAppContext) {
    cx.update(gpui_winui_core::init);
    let (view, cx) = cx.add_window_view(|_, cx| TabOrderView {
        handles: [cx.focus_handle(), cx.focus_handle(), cx.focus_handle()],
    });
    cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });
    let focused = |cx: &mut gpui::VisualTestContext| {
        let handles = view.read_with(cx, |view, _| view.handles.clone());
        cx.update(|window, _| handles.iter().position(|handle| handle.is_focused(window)))
    };
    cx.update(|window, cx| window.focus_next(cx));
    assert_eq!(focused(cx), Some(1));
    cx.update(|window, cx| window.focus_next(cx));
    assert_eq!(focused(cx), Some(0));
    cx.update(|window, cx| window.focus_next(cx));
    assert_eq!(focused(cx), Some(1));
}

#[derive(Default)]
struct RepeatView {
    clicks: Rc<Cell<u32>>,
}

impl Render for RepeatView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.clicks.clone();
        div().child(
            RepeatButton::new("save")
                .content("Repeat")
                .on_click(move |_, _| clicks.set(clicks.get() + 1)),
        )
    }
}

/// Moving the held pointer inside the button keeps it pressed; moving it out stops
/// the repeats until it returns.
#[gpui::test]
fn repeat_button_keeps_repeating_while_the_held_pointer_moves(cx: &mut TestAppContext) {
    cx.update(gpui_winui_core::init);
    let clicks = Rc::new(Cell::new(0));
    let view_clicks = clicks.clone();
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| RepeatView {
            clicks: view_clicks,
        });
        Root::new(view, window, cx)
    });
    let draw = |cx: &mut gpui::VisualTestContext| {
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
    };
    draw(cx);
    let center = bounds(cx).center();
    let left = Some(gpui::MouseButton::Left);
    let none = gpui::Modifiers::none();
    let elapse = |cx: &mut gpui::VisualTestContext| {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(600));
        draw(cx);
    };
    cx.simulate_mouse_move(center, None, none);
    draw(cx);
    cx.simulate_mouse_down(center, gpui::MouseButton::Left, none);
    draw(cx);
    assert_eq!(clicks.get(), 1);
    for step in 1..4 {
        cx.simulate_mouse_move(
            center + gpui::point(gpui::px(step as f32), gpui::px(0.0)),
            left,
            none,
        );
        draw(cx);
    }
    elapse(cx);
    let held = clicks.get();
    assert!(held > 1, "repeats after the pointer moved");

    cx.simulate_mouse_move(
        center + gpui::point(gpui::px(0.0), gpui::px(200.0)),
        left,
        none,
    );
    draw(cx);
    elapse(cx);
    assert_eq!(
        clicks.get(),
        held,
        "no repeats while the pointer is outside"
    );

    cx.simulate_mouse_move(center, left, none);
    draw(cx);
    elapse(cx);
    let returned = clicks.get();
    assert!(returned > held, "repeats resume over the button");

    cx.simulate_mouse_up(center, gpui::MouseButton::Left, none);
    draw(cx);
    elapse(cx);
    assert_eq!(clicks.get(), returned);
}

/// `RepeatButton::OnKeyDown`: a held Space clicks on press and repeats; Enter clicks once.
#[gpui::test]
fn repeat_button_repeats_while_space_is_held(cx: &mut TestAppContext) {
    cx.update(gpui_winui_core::init);
    let clicks = Rc::new(Cell::new(0));
    let view_clicks = clicks.clone();
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| RepeatView {
            clicks: view_clicks,
        });
        Root::new(view, window, cx)
    });
    cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
        window.focus_next(cx);
        window.draw(cx).clear(cx);
    });
    let key = |cx: &mut gpui::VisualTestContext, key: &str, down: bool| {
        let keystroke =
            cx.update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap());
        if down {
            cx.simulate_event(gpui::KeyDownEvent {
                keystroke,
                is_held: false,
                prefer_character_input: false,
            });
        } else {
            cx.simulate_event(gpui::KeyUpEvent { keystroke });
        }
    };
    key(cx, "enter", true);
    key(cx, "enter", false);
    assert_eq!(clicks.get(), 1);
    key(cx, "space", true);
    assert_eq!(clicks.get(), 2);
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(600));
    cx.run_until_parked();
    let held = clicks.get();
    assert!(held > 2);
    key(cx, "space", false);
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(600));
    cx.run_until_parked();
    assert_eq!(clicks.get(), held);
}
