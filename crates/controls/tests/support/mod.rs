//! Shared test harness: a window with a `Root` around one view.

#![allow(dead_code)]

use gpui::{
    AppContext, Bounds, ElementId, Entity, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, Pixels,
    Point, Render, TestAppContext, VisualTestContext,
};
use gpui_base::Root;

/// Opens `view` in an active window and draws one frame.
pub fn open<V: Render + 'static>(
    cx: &mut TestAppContext,
    view: impl FnOnce() -> V + 'static,
) -> (Entity<V>, &mut VisualTestContext) {
    cx.update(gpui_winui_core::init);
    let slot = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner = slot.clone();
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| view());
        *inner.borrow_mut() = Some(view.clone());
        Root::new(view, window, cx)
    });
    cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });
    let view = slot.borrow_mut().take().expect("view created");
    (view, cx)
}

/// Redraws the window.
pub fn redraw(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

/// The bounds of the observed element `id`.
pub fn bounds(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> Bounds<Pixels> {
    let id = id.into();
    cx.update(|window, _| {
        gpui_base::test_support::find(window, &[], &id)
            .unwrap_or_else(|| panic!("{id:?} is rendered"))
            .bounds()
    })
}

/// The snapshot of the observed element `id`.
pub fn snapshot(
    cx: &mut VisualTestContext,
    id: impl Into<ElementId>,
) -> gpui_base::test_support::ElementSnapshot {
    let id = id.into();
    cx.update(|window, _| {
        gpui_base::test_support::find(window, &[], &id)
            .unwrap_or_else(|| panic!("{id:?} is rendered"))
    })
}

/// Presses and releases `key`.
pub fn press(cx: &mut VisualTestContext, key: &str) {
    let keystroke =
        cx.update(|_, cx| Keystroke::parse_with_os(key, cx.platform_info().os).unwrap());
    cx.simulate_event(KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(KeyUpEvent { keystroke });
    redraw(cx);
}

/// Clicks at `point`.
pub fn click(cx: &mut VisualTestContext, point: Point<Pixels>) {
    cx.simulate_click(point, Modifiers::none());
    redraw(cx);
}
