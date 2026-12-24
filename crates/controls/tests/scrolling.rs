//! ScrollViewer, ScrollBar, PipsPager, and PagerControl behavior.

use std::{cell::Cell, rc::Rc};

use gpui::{
    AppContext, Context, ElementId, IntoElement, Modifiers, Render, TestAppContext,
    VisualTestContext, Window, div, point, prelude::*, px,
};
use gpui_base::Root;
use gpui_winui_controls::scrolling::{
    PagerControl, PagerControlDisplayMode, PipsPager, PipsPagerButtonVisibility, ScrollView,
    ScrollViewHandle, ScrollViewer,
};
use gpui_winui_theme::keys;

const VIEWPORT: f32 = 200.0;
const CONTENT: f32 = 1000.0;

struct Scroller {
    handle: ScrollViewHandle,
}

impl Render for Scroller {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child(
            ScrollViewer::new("viewer")
                .track_scroll(&self.handle)
                .tab_stop(true)
                .w(px(VIEWPORT))
                .h(px(VIEWPORT))
                .child(div().w_full().h(px(CONTENT))),
        )
    }
}

fn open<V: Render + 'static>(
    cx: &mut TestAppContext,
    view: impl FnOnce() -> V + 'static,
) -> &mut VisualTestContext {
    cx.update(gpui_winui_core::init);
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| view());
        Root::new(view, window, cx)
    });
    cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });
    cx.run_until_parked();
    cx
}

fn key(cx: &mut VisualTestContext, key: &str) {
    let keystroke =
        cx.update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap());
    cx.simulate_event(gpui::KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
    cx.run_until_parked();
}

#[gpui::test]
fn keyboard_focus_scrolls_into_view(cx: &mut TestAppContext) {
    struct Buttons(ScrollViewHandle);
    impl Render for Buttons {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().child(
                ScrollViewer::new("viewer")
                    .track_scroll(&self.0)
                    .w(px(VIEWPORT))
                    .h(px(VIEWPORT))
                    .child(
                        div()
                            .h(px(CONTENT / 2.0))
                            .child(gpui_winui_controls::basic_input::Button::new("one")),
                    )
                    .child(
                        div()
                            .h(px(CONTENT / 2.0))
                            .child(gpui_winui_controls::basic_input::Button::new("two")),
                    )
                    // A text box has no focus visual.
                    .child(gpui_winui_controls::text::TextBox::new("three")),
            )
        }
    }
    let handle = ScrollViewHandle::new();
    let view_handle = handle.clone();
    let cx = open(cx, move || Buttons(view_handle));
    cx.simulate_keystrokes("tab");
    cx.run_until_parked();
    assert_eq!(handle.vertical_offset(), 0.0);
    cx.simulate_keystrokes("tab");
    cx.run_until_parked();
    let shown = handle.vertical_offset();
    assert!(
        shown > CONTENT / 2.0 - VIEWPORT && shown <= CONTENT / 2.0,
        "{shown}"
    );
    // Scrolling away does not jump back while focus stays.
    handle.scroll_handle().set_offset(point(px(0.0), px(0.0)));
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    assert_eq!(handle.vertical_offset(), 0.0);
    cx.simulate_keystrokes("tab");
    cx.run_until_parked();
    assert_eq!(handle.vertical_offset(), handle.scrollable_height());
}

#[gpui::test]
fn keyboard_scrolls_by_line_page_and_end(cx: &mut TestAppContext) {
    let handle = ScrollViewHandle::new();
    let view_handle = handle.clone();
    let cx = open(cx, move || Scroller {
        handle: view_handle,
    });
    assert_eq!(handle.scrollable_height(), CONTENT - VIEWPORT);
    cx.simulate_keystrokes("tab");
    key(cx, "down");
    // ScrollViewerLineDelta.
    assert_eq!(handle.vertical_offset(), 16.0);
    key(cx, "pagedown");
    assert_eq!(handle.vertical_offset(), 16.0 + VIEWPORT);
    key(cx, "end");
    assert_eq!(handle.vertical_offset(), CONTENT - VIEWPORT);
    key(cx, "home");
    assert_eq!(handle.vertical_offset(), 0.0);
}

#[gpui::test]
fn scroll_bar_arrows_and_track_scroll(cx: &mut TestAppContext) {
    let handle = ScrollViewHandle::new();
    let view_handle = handle.clone();
    let cx = open(cx, move || Scroller {
        handle: view_handle,
    });
    let (bounds, size, margin) = cx.update(|_, cx| {
        let theme = gpui_winui_core::theme(cx);
        (
            handle.scroll_handle().bounds(),
            theme.double(keys::SCROLL_BAR_SIZE) as f32,
            theme.thickness(keys::SCROLL_VIEWER_SCROLL_BAR_MARGIN),
        )
    });
    // Moving the mouse over the viewer shows the indicators.
    let center = bounds.center();
    cx.simulate_mouse_move(center, None, Modifiers::none());
    cx.run_until_parked();
    // The increase arrow is the bottom ScrollBarSize square of the bar, inside the margin.
    let bar_x = bounds.right() - px(margin.right + size / 2.0);
    let increase = point(bar_x, bounds.bottom() - px(margin.bottom + size / 2.0));
    cx.simulate_click(increase, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(handle.vertical_offset(), 16.0);
    // Clicking the track below the thumb pages down by the viewport.
    let below_thumb = point(bar_x, bounds.bottom() - px(margin.bottom + size * 2.0));
    cx.simulate_click(below_thumb, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(handle.vertical_offset(), 16.0 + VIEWPORT);
}

struct Pips {
    selected: Rc<Cell<usize>>,
}

impl Render for Pips {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let selected = self.selected.clone();
        div().child(
            PipsPager::new("pips")
                .number_of_pages(Some(10))
                .selected_page_index(self.selected.get())
                .previous_button_visibility(PipsPagerButtonVisibility::Visible)
                .next_button_visibility(PipsPagerButtonVisibility::Visible)
                .on_selected_index_changed(move |index, _, _| selected.set(index)),
        )
    }
}

fn find(cx: &mut VisualTestContext, id: ElementId) -> gpui_base::test_support::ElementSnapshot {
    cx.update(|window, _| {
        gpui_base::test_support::find(window, &[], &id).unwrap_or_else(|| panic!("{id:?}"))
    })
}

#[gpui::test]
fn pips_select_pages_and_edges_disable_buttons(cx: &mut TestAppContext) {
    let selected = Rc::new(Cell::new(0));
    let view_selected = selected.clone();
    let cx = open(cx, move || Pips {
        selected: view_selected,
    });
    let pip = find(cx, ElementId::from((ElementId::from("pips"), "pip-3")));
    let previous = find(
        cx,
        ElementId::from((ElementId::from("pips"), "PreviousPageButton")),
    );
    // PreviousPageButtonHidden + PreviousPageButtonDisabled at the first page.
    assert_eq!(previous.disabled(), Some(true));
    assert_eq!(pip.label(), Some("Page 4"));
    cx.simulate_click(pip.bounds().center(), Modifiers::none());
    assert_eq!(selected.get(), 3);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let next = find(
        cx,
        ElementId::from((ElementId::from("pips"), "NextPageButton")),
    );
    cx.simulate_click(next.bounds().center(), Modifiers::none());
    assert_eq!(selected.get(), 4);
}

struct Pager {
    selected: Rc<Cell<usize>>,
    mode: PagerControlDisplayMode,
    pages: usize,
}

impl Render for Pager {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let selected = self.selected.clone();
        div().child(
            PagerControl::new("pager")
                .display_mode(self.mode)
                .number_of_pages(Some(self.pages))
                .selected_page_index(self.selected.get())
                .on_selected_index_changed(move |index, _, _| selected.set(index)),
        )
    }
}

#[gpui::test]
fn pager_button_panel_and_navigation(cx: &mut TestAppContext) {
    let selected = Rc::new(Cell::new(4));
    let view_selected = selected.clone();
    let cx = open(cx, move || Pager {
        selected: view_selected,
        mode: PagerControlDisplayMode::ButtonPanel,
        pages: 20,
    });
    // 1 … 4 5 6 … 20 around the fifth page.
    let page = find(cx, ElementId::from((ElementId::from("pager"), "page-6")));
    assert_eq!(page.label(), Some("Page 6"));
    cx.simulate_click(page.bounds().center(), Modifiers::none());
    assert_eq!(selected.get(), 5);
    let last = find(
        cx,
        ElementId::from((ElementId::from("pager"), "LastPageButton")),
    );
    cx.simulate_click(last.bounds().center(), Modifiers::none());
    assert_eq!(selected.get(), 19);
    let first = find(
        cx,
        ElementId::from((ElementId::from("pager"), "FirstPageButton")),
    );
    cx.simulate_click(first.bounds().center(), Modifiers::none());
    assert_eq!(selected.get(), 0);
}

#[gpui::test]
fn pager_auto_mode_selects_pages_with_a_combo_box(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_base::set_reduce_motion_preference(gpui_base::ReduceMotionPreference::Reduce, cx)
    });
    let selected = Rc::new(Cell::new(1));
    let view_selected = selected.clone();
    // UpdateDisplayModeAutoState: fewer than 10 pages shows ComboBoxDisplay.
    let cx = open(cx, move || Pager {
        selected: view_selected,
        mode: PagerControlDisplayMode::Auto,
        pages: 5,
    });
    let combo = find(
        cx,
        ElementId::from((ElementId::from("pager"), "ComboBoxDisplay")),
    );
    assert_eq!(combo.role(), Some(gpui::Role::ComboBox));
    cx.simulate_click(combo.bounds().center(), Modifiers::none());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    // FillComboBoxCollectionToSize: one entry per page.
    let fourth = find(cx, ElementId::from("combo-item-3"));
    assert_eq!(fourth.label(), Some("4"));
    cx.simulate_click(fourth.bounds().center(), Modifiers::none());
    assert_eq!(selected.get(), 3);
}

/// The wheel scrolls the inner viewer, and the outer one once the inner one is at its end.
#[gpui::test]
fn wheel_scrolls_the_innermost_viewer(cx: &mut TestAppContext) {
    struct Nested(ScrollViewHandle, ScrollViewHandle);
    impl Render for Nested {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().child(
                ScrollViewer::new("outer")
                    .track_scroll(&self.0)
                    .w(px(VIEWPORT))
                    .h(px(VIEWPORT))
                    .child(
                        ScrollViewer::new("inner")
                            .track_scroll(&self.1)
                            .w_full()
                            .h(px(VIEWPORT))
                            .child(div().h(px(VIEWPORT + 100.0))),
                    )
                    .child(div().h(px(CONTENT))),
            )
        }
    }
    let (outer, inner) = (ScrollViewHandle::new(), ScrollViewHandle::new());
    let view = (outer.clone(), inner.clone());
    let cx = open(cx, move || Nested(view.0, view.1));
    let mut wheel = |y: f32| {
        cx.simulate_event(gpui::ScrollEvent {
            position: point(px(50.0), px(50.0)),
            delta: gpui::ScrollDelta::Pixels(point(px(0.0), px(y))),
            ..Default::default()
        });
        cx.run_until_parked();
        (inner.vertical_offset(), outer.vertical_offset())
    };
    assert_eq!(wheel(-60.0), (60.0, 0.0));
    assert_eq!(wheel(-60.0), (100.0, 0.0));
    assert_eq!(wheel(-60.0), (100.0, 60.0));
    assert_eq!(wheel(30.0), (70.0, 60.0));
}

#[cfg(feature = "collections")]
#[gpui::test]
fn wheel_over_a_list_does_not_scroll_the_page(cx: &mut TestAppContext) {
    use gpui_winui_controls::collections::ListView;
    struct Page(ScrollViewHandle);
    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().child(
                ScrollViewer::new("page")
                    .track_scroll(&self.0)
                    .w(px(VIEWPORT))
                    .h(px(VIEWPORT))
                    .child(
                        ListView::new("list", 50, |ix, _, _| {
                            div().h(px(40.0)).child(format!("{ix}")).into_any_element()
                        })
                        .h(px(VIEWPORT)),
                    )
                    .child(div().h(px(CONTENT))),
            )
        }
    }
    let page = ScrollViewHandle::new();
    let handle = page.clone();
    let cx = open(cx, move || Page(handle));
    cx.simulate_event(gpui::ScrollEvent {
        position: point(px(50.0), px(50.0)),
        delta: gpui::ScrollDelta::Pixels(point(px(0.0), px(-60.0))),
        ..Default::default()
    });
    cx.run_until_parked();
    assert_eq!(page.vertical_offset(), 0.0);
}

/// `PagerControl` and `PipsPager` keep `SelectedPageIndex` inside the pages and raise
/// nothing for the page that is already selected.
#[gpui::test]
fn pagers_report_only_other_pages(cx: &mut TestAppContext) {
    struct Pagers(Rc<std::cell::RefCell<Vec<usize>>>);
    impl Render for Pagers {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (pager, pips) = (self.0.clone(), self.0.clone());
            div()
                .flex()
                .flex_col()
                .child(
                    PagerControl::new("pager")
                        .display_mode(PagerControlDisplayMode::ButtonPanel)
                        .number_of_pages(Some(5))
                        .selected_page_index(40)
                        .on_selected_index_changed(move |index, _, _| {
                            pager.borrow_mut().push(index)
                        }),
                )
                .child(
                    PipsPager::new("pips")
                        .number_of_pages(Some(5))
                        .selected_page_index(2)
                        .on_selected_index_changed(move |index, _, _| {
                            pips.borrow_mut().push(index)
                        }),
                )
                .child(PagerControl::new("none").number_of_pages(Some(0)))
        }
    }
    let log = Rc::new(std::cell::RefCell::new(Vec::new()));
    let view_log = log.clone();
    let cx = open(cx, move || Pagers(view_log));
    let page = |cx: &mut VisualTestContext, index: usize| {
        let id = ElementId::from((ElementId::from("pager"), format!("page-{index}")));
        find(cx, id)
    };
    let last = page(cx, 5);
    assert_eq!(last.selected(), Some(true));
    cx.simulate_click(last.bounds().center(), Modifiers::none());
    let pip = find(cx, ElementId::from((ElementId::from("pips"), "pip-2")));
    cx.simulate_click(pip.bounds().center(), Modifiers::none());
    assert!(log.borrow().is_empty(), "{:?}", log.borrow());
    let second = page(cx, 2);
    cx.simulate_click(second.bounds().center(), Modifiers::none());
    assert_eq!(*log.borrow(), [1]);
}

/// `ScrollViewer` and `ScrollView` without `track_scroll` keep their position when their
/// parent renders again.
#[gpui::test]
fn untracked_viewers_keep_their_position(cx: &mut TestAppContext) {
    check_untracked_position(cx, false);
}

#[gpui::test]
fn untracked_scroll_views_keep_their_position(cx: &mut TestAppContext) {
    check_untracked_position(cx, true);
}

fn check_untracked_position(cx: &mut TestAppContext, scroll_view: bool) {
    struct Untracked(bool);
    impl Render for Untracked {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            use gpui_base::TestSupportExt;
            let content = div().id("content").test_support().w_full().h(px(CONTENT));
            div().child(if self.0 {
                ScrollView::new("view")
                    .w(px(VIEWPORT))
                    .h(px(VIEWPORT))
                    .child(content)
                    .into_any_element()
            } else {
                ScrollViewer::new("view")
                    .w(px(VIEWPORT))
                    .h(px(VIEWPORT))
                    .child(content)
                    .into_any_element()
            })
        }
    }
    let cx = open(cx, move || Untracked(scroll_view));
    let top = |cx: &mut VisualTestContext| find(cx, "content".into()).bounds().top();
    let start = top(cx);
    cx.simulate_event(gpui::ScrollEvent {
        position: point(px(50.0), px(50.0)),
        delta: gpui::ScrollDelta::Pixels(point(px(0.0), px(-120.0))),
        ..Default::default()
    });
    for _ in 0..3 {
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx)
        });
        cx.run_until_parked();
    }
    assert_eq!(top(cx), start - px(120.0));
}
