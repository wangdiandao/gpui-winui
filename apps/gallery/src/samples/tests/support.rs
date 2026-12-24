//! Shared test harness: one sample page in a window.

use crate::{samples, settings::Settings};
use gpui::{
    AnyView, AppContext, Bounds, Context, ElementId, InteractiveElement, IntoElement, KeyDownEvent,
    KeyUpEvent, Keystroke, Modifiers, ParentElement, Pixels, Render, Size,
    StatefulInteractiveElement, Styled, TestAppContext, VisualTestContext, Window, div,
};
use gpui_base::Root;

struct Host {
    page: AnyView,
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("page-scroll")
            .size_full()
            .overflow_y_scroll()
            .child(self.page.clone())
    }
}

/// Opens the page of the catalog item `id` in an active window of `size`.
pub fn open<'a>(
    cx: &'a mut TestAppContext,
    id: &str,
    size: Size<Pixels>,
) -> &'a mut VisualTestContext {
    cx.update(|cx| {
        gpui_winui::init(cx);
        cx.set_global(Settings::default());
        gpui_base::set_reduce_motion_preference(gpui_base::ReduceMotionPreference::Reduce, cx);
    });
    let (_, page) = samples::pages()
        .find(|(page, _)| *page == id)
        .unwrap_or_else(|| panic!("{id} has a page"));
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let page = page(window, cx);
        let host = cx.new(|_| Host { page });
        Root::new(host, window, cx)
    });
    cx.simulate_resize(size);
    cx.update(|window, _| window.activate_window());
    redraw(cx);
    cx
}

/// Settles pending work and draws twice, so measurements from the first frame apply.
pub fn redraw(cx: &mut VisualTestContext) {
    for _ in 0..2 {
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }
}

/// The snapshot of the observed element `id`.
pub fn find(
    cx: &mut VisualTestContext,
    id: impl Into<ElementId>,
) -> gpui_base::test_support::ElementSnapshot {
    let id = id.into();
    cx.update(|window, _| {
        gpui_base::test_support::find(window, &[], &id)
            .unwrap_or_else(|| panic!("{id:?} is rendered"))
    })
}

/// The bounds of the observed element `id`.
pub fn bounds(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> Bounds<Pixels> {
    find(cx, id).bounds()
}

/// Clicks the center of the observed element `id`.
pub fn click(cx: &mut VisualTestContext, id: impl Into<ElementId>) {
    let center = bounds(cx, id).center();
    cx.simulate_click(center, Modifiers::none());
    redraw(cx);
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
