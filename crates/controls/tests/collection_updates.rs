//! Collections whose items change, and keyboard scrolling.

mod support;

use std::{cell::RefCell, rc::Rc};

use gpui::{
    Context, ElementId, IntoElement, Modifiers, Render, TestAppContext, VisualTestContext, Window,
    div, prelude::*, px,
};
use gpui_winui_controls::collections::{
    ItemContainer, ItemsView, ListBox, ListView, ListViewItem, ListViewScrollHandle,
    SelectionChangedEvent, SelectionMode,
};
use support::{bounds, open, press, redraw, snapshot};

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    List,
    Items,
    Box,
}

struct Host {
    kind: Kind,
    count: usize,
    mode: SelectionMode,
    selected: Rc<RefCell<Vec<usize>>>,
    invoked: Rc<RefCell<Vec<usize>>>,
    scroll: ListViewScrollHandle,
}

const VIEWPORT: f32 = 200.0;

impl Render for Host {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let store = self.selected.clone();
        let changed = move |event: &SelectionChangedEvent, _: &mut Window, cx: &mut gpui::App| {
            *store.borrow_mut() = event.selected.clone();
            entity.update(cx, |_, cx| cx.notify());
        };
        let template = |ix: usize, _: &mut Window, _: &mut gpui::App| {
            div()
                .h(px(40.0))
                .child(format!("Item {ix}"))
                .into_any_element()
        };
        let selected = self.selected.borrow().clone();
        let invoked = self.invoked.clone();
        div().size_full().child(match self.kind {
            Kind::List => ListView::new("list", self.count, template)
                .selection_mode(self.mode)
                .selected(selected)
                .on_selection_changed(changed)
                .track_scroll(&self.scroll)
                .w(px(300.0))
                .h(px(VIEWPORT))
                .into_any_element(),
            Kind::Items => ItemsView::new("list", self.count, template)
                .selection_mode(self.mode)
                .selected(selected)
                .on_selection_changed(changed)
                .item_invoked_enabled(true)
                .on_item_invoked(move |ix, _, _| invoked.borrow_mut().push(ix))
                .w(px(300.0))
                .h(px(VIEWPORT))
                .into_any_element(),
            Kind::Box => ListBox::new("list", self.count, template)
                .selection_mode(self.mode)
                .selected(selected)
                .on_selection_changed(changed)
                .w(px(300.0))
                .h(px(VIEWPORT))
                .into_any_element(),
        })
    }
}

struct Harness<'a> {
    view: gpui::Entity<Host>,
    cx: &'a mut VisualTestContext,
}

fn host(cx: &mut TestAppContext, kind: Kind, mode: SelectionMode, count: usize) -> Harness<'_> {
    let (view, cx) = open(cx, move || Host {
        kind,
        count,
        mode,
        selected: Default::default(),
        invoked: Default::default(),
        scroll: ListViewScrollHandle::new(),
    });
    redraw(cx);
    Harness { view, cx }
}

fn item(ix: usize) -> ElementId {
    (ElementId::from("list"), format!("item-{ix}")).into()
}

impl Harness<'_> {
    fn click(&mut self, ix: usize, modifiers: Modifiers) {
        let center = bounds(self.cx, item(ix)).center();
        self.cx.simulate_click(center, modifiers);
        redraw(self.cx);
    }

    fn resize(&mut self, count: usize) {
        self.view.update(self.cx, |host, cx| {
            host.count = count;
            cx.notify();
        });
        redraw(self.cx);
        redraw(self.cx);
    }

    fn selected(&mut self) -> Vec<usize> {
        self.view
            .read_with(self.cx, |host, _| host.selected.borrow().clone())
    }

    fn in_view(&mut self, ix: usize) -> bool {
        let list = bounds(self.cx, "list");
        let item = bounds(self.cx, item(ix));
        item.top() >= list.top() - px(1.0) && item.bottom() <= list.bottom() + px(1.0)
    }
}

/// Shift+click after the anchor item was removed selects only items that exist.
#[gpui::test]
fn ranges_do_not_reach_removed_items(cx: &mut TestAppContext) {
    for kind in [Kind::List, Kind::Items, Kind::Box] {
        let mut host = host(cx, kind, SelectionMode::Extended, 5);
        host.click(3, Modifiers::none());
        host.resize(3);
        host.click(1, Modifiers::shift());
        assert!(host.selected().iter().all(|&ix| ix < 3));
        assert!(host.selected().contains(&1));
    }
}

#[gpui::test]
fn a_list_view_keeps_its_position_when_items_are_added(cx: &mut TestAppContext) {
    let host = &mut host(cx, Kind::List, SelectionMode::Single, 50);
    host.click(0, Modifiers::none());
    press(host.cx, "end");
    redraw(host.cx);
    let position = |host: &mut Harness| {
        host.view
            .read_with(host.cx, |host, _| host.scroll.position())
    };
    assert!(host.in_view(49), "End reaches the last item");
    let before = position(host).expect("a position");
    host.resize(60);
    assert_eq!(position(host), Some(before));
}

#[gpui::test]
fn list_box_keys_scroll_page_and_select_all(cx: &mut TestAppContext) {
    let host = &mut host(cx, Kind::Box, SelectionMode::Extended, 30);
    host.click(0, Modifiers::none());
    press(host.cx, "end");
    redraw(host.cx);
    assert_eq!(host.selected(), [29]);
    assert!(host.in_view(29));
    press(host.cx, "home");
    redraw(host.cx);
    assert!(host.in_view(0));
    press(host.cx, "pagedown");
    redraw(host.cx);
    let page = host.selected()[0];
    assert!(page > 1 && page < 6, "{page}");
    assert!(host.in_view(page));
    press(host.cx, "ctrl-a");
    assert_eq!(host.selected().len(), 30);
    press(host.cx, "ctrl-a");
    assert!(host.selected().is_empty());
}

#[gpui::test]
fn items_view_pages_and_invokes_once_per_double_click(cx: &mut TestAppContext) {
    let host = &mut host(cx, Kind::Items, SelectionMode::Single, 30);
    host.click(0, Modifiers::none());
    press(host.cx, "pagedown");
    redraw(host.cx);
    let page = host.selected()[0];
    assert!(page > 1 && page < 8, "{page}");
    assert!(host.in_view(page));
    press(host.cx, "pageup");
    assert_eq!(host.selected(), [0]);
    redraw(host.cx);
    let position = bounds(host.cx, item(0)).center();
    for click_count in 1..=3 {
        host.cx.simulate_event(gpui::MouseDownEvent {
            position,
            click_count,
            button: gpui::MouseButton::Left,
            modifiers: Modifiers::none(),
            first_mouse: false,
        });
        host.cx.simulate_event(gpui::MouseUpEvent {
            position,
            click_count,
            button: gpui::MouseButton::Left,
            modifiers: Modifiers::none(),
        });
        redraw(host.cx);
    }
    let invoked = host
        .view
        .read_with(host.cx, |host, _| host.invoked.borrow().clone());
    assert_eq!(invoked, [0]);
}

#[gpui::test]
fn disabled_containers_say_so(cx: &mut TestAppContext) {
    struct Containers;
    impl Render for Containers {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .child(ItemContainer::new("container").disabled(true))
                .child(ListViewItem::new("item").disabled(true))
        }
    }
    let (_, cx) = open(cx, || Containers);
    for id in ["container", "item"] {
        assert_eq!(snapshot(cx, id).disabled(), Some(true), "{id}");
    }
}
