//! Collection controls: selection, keyboard, focus, and geometry.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AppContext, Context, ElementId, IntoElement, Modifiers, Render, SharedString, TestAppContext,
    VisualTestContext, Window, div, prelude::*, px,
};
use gpui_base::Root;
use gpui_winui_controls::collections::{
    FlipView, GridView, ItemsView, Layout, ListView, SelectionMode, TreeView, TreeViewNode,
    UniformGridLayout,
};

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    List,
    Grid,
    Items,
}

struct View {
    kind: Kind,
    mode: SelectionMode,
    selected: Rc<RefCell<Vec<usize>>>,
    clicks: Rc<RefCell<Vec<usize>>>,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let selected = self.selected.borrow().clone();
        let store = self.selected.clone();
        let on_change = move |event: &gpui_winui_controls::collections::SelectionChangedEvent,
                              _: &mut Window,
                              cx: &mut gpui::App| {
            *store.borrow_mut() = event.selected.clone();
            entity.update(cx, |_, cx| cx.notify());
        };
        let clicks = self.clicks.clone();
        let template = |ix: usize, _: &mut Window, _: &mut gpui::App| {
            div()
                .w(px(60.0))
                .h(px(20.0))
                .child(format!("Item {ix}"))
                .into_any_element()
        };
        let element = match self.kind {
            Kind::List => ListView::new("list", 5, template)
                .selection_mode(self.mode)
                .selected(selected)
                .on_selection_changed(on_change)
                .item_click_enabled(true)
                .on_item_click(move |ix, _, _| clicks.borrow_mut().push(ix))
                .w(px(300.0))
                .h(px(400.0))
                .into_any_element(),
            Kind::Grid => GridView::new("list", 5, template)
                .selection_mode(self.mode)
                .selected(selected)
                .on_selection_changed(on_change)
                .w(px(300.0))
                .h(px(400.0))
                .into_any_element(),
            Kind::Items => ItemsView::new("list", 5, template)
                .selection_mode(self.mode)
                .selected(selected)
                .on_selection_changed(on_change)
                .item_invoked_enabled(true)
                .on_item_invoked(move |ix, _, _| clicks.borrow_mut().push(ix))
                .w(px(300.0))
                .h(px(400.0))
                .into_any_element(),
        };
        div().size_full().child(element)
    }
}

struct Harness<'a> {
    cx: &'a mut VisualTestContext,
    selected: Rc<RefCell<Vec<usize>>>,
    clicks: Rc<RefCell<Vec<usize>>>,
}

fn open(cx: &mut TestAppContext, kind: Kind, mode: SelectionMode) -> Harness<'_> {
    cx.update(gpui_winui_core::init);
    let selected = Rc::new(RefCell::new(Vec::new()));
    let clicks = Rc::new(RefCell::new(Vec::new()));
    let (view_selected, view_clicks) = (selected.clone(), clicks.clone());
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| View {
            kind,
            mode,
            selected: view_selected,
            clicks: view_clicks,
        });
        Root::new(view, window, cx)
    });
    cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });
    cx.run_until_parked();
    Harness {
        cx,
        selected,
        clicks,
    }
}

fn item_id(ix: usize) -> ElementId {
    (ElementId::from("list"), format!("item-{ix}")).into()
}

impl Harness<'_> {
    fn redraw(&mut self) {
        self.cx.update(|window, cx| window.draw(cx).clear(cx));
        self.cx.run_until_parked();
    }

    fn item(&mut self, ix: usize) -> gpui_base::test_support::ElementSnapshot {
        self.cx.update(|window, _| {
            gpui_base::test_support::find(window, &[], &item_id(ix)).expect("item is rendered")
        })
    }

    fn click(&mut self, ix: usize, modifiers: Modifiers) {
        let center = self.item(ix).bounds().center();
        self.cx.simulate_click(center, modifiers);
        self.redraw();
    }

    fn key(&mut self, key: &str) {
        let keystroke = self
            .cx
            .update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap());
        self.cx.simulate_event(gpui::KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        self.cx.simulate_event(gpui::KeyUpEvent { keystroke });
        self.redraw();
    }

    fn selected(&self) -> Vec<usize> {
        self.selected.borrow().clone()
    }
}

#[gpui::test]
fn list_view_single_selection_follows_clicks_and_keys(cx: &mut TestAppContext) {
    let mut h = open(cx, Kind::List, SelectionMode::Single);
    h.click(1, Modifiers::none());
    assert_eq!(h.selected(), vec![1]);
    assert_eq!(*h.clicks.borrow(), vec![1]);
    assert_eq!(h.item(1).selected(), Some(true));
    assert_eq!(h.item(1).role(), Some(gpui::Role::ListItem));
    h.key("down");
    assert_eq!(h.selected(), vec![2]);
    assert_eq!(h.item(2).focused(), Some(true));
    h.key("end");
    assert_eq!(h.selected(), vec![4]);
    h.key("home");
    assert_eq!(h.selected(), vec![0]);
}

#[gpui::test]
fn list_view_item_geometry_follows_resources(cx: &mut TestAppContext) {
    let mut h = open(cx, Kind::List, SelectionMode::Single);
    let item = h.item(0);
    // ListViewItemMinHeight is 40; the content is 20 px tall.
    assert_eq!(item.bounds().size.height, px(40.0));
    assert_eq!(item.bounds().size.width, px(300.0));
}

#[gpui::test]
fn list_view_multiple_toggles_and_extended_ranges(cx: &mut TestAppContext) {
    let mut h = open(cx, Kind::List, SelectionMode::Multiple);
    h.click(0, Modifiers::none());
    h.click(3, Modifiers::none());
    assert_eq!(h.selected(), vec![0, 3]);
    h.click(0, Modifiers::none());
    assert_eq!(h.selected(), vec![3]);
    // Arrows move focus only; Space toggles.
    h.key("down");
    assert_eq!(h.selected(), vec![3]);
    h.key("space");
    assert_eq!(h.selected(), vec![1, 3]);
}

#[gpui::test]
fn list_view_extended_ranges_with_shift_and_ctrl(cx: &mut TestAppContext) {
    let mut h = open(cx, Kind::List, SelectionMode::Extended);
    h.click(1, Modifiers::none());
    h.click(3, Modifiers::shift());
    assert_eq!(h.selected(), vec![1, 2, 3]);
    h.click(4, Modifiers::control());
    assert_eq!(h.selected(), vec![1, 2, 3, 4]);
}

#[gpui::test]
fn list_view_none_mode_does_not_select(cx: &mut TestAppContext) {
    let mut h = open(cx, Kind::List, SelectionMode::None);
    h.click(2, Modifiers::none());
    assert!(h.selected().is_empty());
    assert_eq!(*h.clicks.borrow(), vec![2]);
}

#[gpui::test]
fn grid_view_selects_and_navigates_by_position(cx: &mut TestAppContext) {
    let mut h = open(cx, Kind::Grid, SelectionMode::Single);
    h.click(0, Modifiers::none());
    assert_eq!(h.selected(), vec![0]);
    h.key("right");
    assert_eq!(h.selected(), vec![1]);
    assert_eq!(h.item(1).role(), Some(gpui::Role::ListItem));
}

#[gpui::test]
fn items_view_selects_and_invokes(cx: &mut TestAppContext) {
    let mut h = open(cx, Kind::Items, SelectionMode::Single);
    h.click(2, Modifiers::none());
    assert_eq!(h.selected(), vec![2]);
    h.key("down");
    assert_eq!(h.selected(), vec![3]);
    h.key("enter");
    assert_eq!(*h.clicks.borrow(), vec![3]);
}

struct FlipHost {
    index: Rc<RefCell<usize>>,
}

impl Render for FlipHost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let store = self.index.clone();
        div().child(
            FlipView::new("flip", 3, |ix, _, _| {
                div().child(format!("Page {ix}")).into_any_element()
            })
            .selected_index(*self.index.borrow())
            .on_selection_changed(move |ix, _, cx| {
                *store.borrow_mut() = ix;
                entity.update(cx, |_, cx| cx.notify());
            })
            .w(px(200.0))
            .h(px(100.0)),
        )
    }
}

#[gpui::test]
fn flip_view_flips_with_arrow_keys(cx: &mut TestAppContext) {
    cx.update(gpui_winui_core::init);
    let index = Rc::new(RefCell::new(0));
    let view_index = index.clone();
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| FlipHost { index: view_index });
        Root::new(view, window, cx)
    });
    cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });
    cx.simulate_keystrokes("tab");
    for key in ["right", "right", "right", "left"] {
        cx.simulate_keystrokes(key);
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }
    assert_eq!(*index.borrow(), 1);
    // `Selector`: Home and End go to the first and last items.
    for (key, expected) in [("end", 2), ("home", 0)] {
        cx.simulate_keystrokes(key);
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(*index.borrow(), expected);
    }
}

#[gpui::test]
fn flip_view_flips_once_per_wheel_gesture(cx: &mut TestAppContext) {
    cx.update(gpui_winui_core::init);
    let index = Rc::new(RefCell::new(0));
    let view_index = index.clone();
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| FlipHost { index: view_index });
        Root::new(view, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    for (lines, expected) in [(-3.0, 1), (-3.0, 1), (3.0, 0)] {
        cx.simulate_event(gpui::ScrollEvent {
            position: gpui::point(px(100.0), px(50.0)),
            delta: gpui::ScrollDelta::Lines(gpui::point(0.0, lines)),
            ..Default::default()
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(*index.borrow(), expected);
    }
}

struct TreeHost {
    selected: Rc<RefCell<Vec<SharedString>>>,
    mode: SelectionMode,
}

impl Render for TreeHost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let store = self.selected.clone();
        div().w(px(300.0)).child(
            TreeView::new(
                "tree",
                [
                    TreeViewNode::new("a", "A")
                        .child(TreeViewNode::new("a1", "A1"))
                        .child(TreeViewNode::new("a2", "A2")),
                    TreeViewNode::new("b", "B"),
                ],
            )
            .selection_mode(self.mode)
            .selected(self.selected.borrow().clone())
            .on_selection_changed(move |keys, _, cx| {
                *store.borrow_mut() = keys.to_vec();
                entity.update(cx, |_, cx| cx.notify());
            }),
        )
    }
}

fn node(key: &str) -> ElementId {
    (ElementId::from("tree"), format!("node-{key}")).into()
}

#[gpui::test]
fn tree_view_expands_with_keys_and_selects(cx: &mut TestAppContext) {
    cx.update(gpui_winui_core::init);
    let selected = Rc::new(RefCell::new(Vec::new()));
    let view_selected = selected.clone();
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| TreeHost {
            selected: view_selected,
            mode: SelectionMode::Single,
        });
        Root::new(view, window, cx)
    });
    let redraw = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    };
    cx.update(|window, _| window.activate_window());
    redraw(cx);
    let find = |cx: &mut VisualTestContext, key: &str| {
        cx.update(|window, _| gpui_base::test_support::find(window, &[], &node(key)))
    };
    assert!(find(cx, "a1").is_none());
    let a = find(cx, "a").expect("root node");
    assert_eq!(a.role(), Some(gpui::Role::TreeItem));
    assert_eq!(a.expanded(), Some(false));
    cx.simulate_click(a.bounds().center(), Modifiers::none());
    redraw(cx);
    assert_eq!(*selected.borrow(), vec![SharedString::from("a")]);
    cx.simulate_keystrokes("right");
    redraw(cx);
    assert_eq!(find(cx, "a").and_then(|a| a.expanded()), Some(true));
    assert!(find(cx, "a1").is_some());
    cx.simulate_keystrokes("right");
    redraw(cx);
    assert_eq!(*selected.borrow(), vec![SharedString::from("a1")]);
    cx.simulate_keystrokes("left");
    redraw(cx);
    assert_eq!(*selected.borrow(), vec![SharedString::from("a")]);
    cx.simulate_keystrokes("left");
    redraw(cx);
    assert!(find(cx, "a1").is_none());

    // Collapsing with the chevron while a child has the focus: the node takes it.
    cx.simulate_keystrokes("right right");
    redraw(cx);
    assert_eq!(find(cx, "a1").and_then(|node| node.focused()), Some(true));
    let row = find(cx, "a").expect("root node").bounds();
    let chevron = gpui::point(row.left() + px(16.0), row.center().y);
    cx.simulate_click(chevron, gpui::Modifiers::none());
    redraw(cx);
    assert!(find(cx, "a1").is_none());
    assert_eq!(find(cx, "a").and_then(|node| node.focused()), Some(true));
}

/// `SelectionMode="Multiple"`: a click on a row only invokes it; Space and the check box
/// select it.
#[gpui::test]
fn tree_view_multiple_selection_uses_the_check_box(cx: &mut TestAppContext) {
    cx.update(gpui_winui_core::init);
    let selected = Rc::new(RefCell::new(Vec::new()));
    let view_selected = selected.clone();
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| TreeHost {
            selected: view_selected,
            mode: SelectionMode::Multiple,
        });
        Root::new(view, window, cx)
    });
    let redraw = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    };
    cx.update(|window, _| window.activate_window());
    redraw(cx);
    let row = cx
        .update(|window, _| gpui_base::test_support::find(window, &[], &node("b")))
        .expect("the node is rendered")
        .bounds();
    cx.simulate_click(row.center(), gpui::Modifiers::none());
    redraw(cx);
    assert!(selected.borrow().is_empty());
    cx.simulate_keystrokes("space");
    redraw(cx);
    assert_eq!(*selected.borrow(), vec![SharedString::from("b")]);
    let check_box = gpui::point(row.left() + px(20.0), row.center().y);
    cx.simulate_click(check_box, gpui::Modifiers::none());
    redraw(cx);
    assert!(selected.borrow().is_empty());
}

struct GroupedGrid {
    scroll: gpui_winui_controls::collections::ListViewScrollHandle,
}

impl Render for GroupedGrid {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // Three groups of ten 100 x 100 items, three per row in a 300 px wide grid.
        div().size_full().child(
            GridView::new("grid", 30, |ix, _, _| {
                div()
                    .w(px(100.0))
                    // Item 5 is taller than the others.
                    .h(px(if ix == 5 { 150.0 } else { 100.0 }))
                    .child(format!("Item {ix}"))
                    .into_any_element()
            })
            .selection_mode(SelectionMode::None)
            .group_header(|ix, _, _| {
                (ix % 10 == 0).then(|| div().child(format!("Group {}", ix / 10)).into_any_element())
            })
            .track_scroll(&self.scroll)
            .w(px(340.0))
            // Tall enough to show the first item of the second group.
            .h(px(560.0)),
        )
    }
}

#[gpui::test]
fn grid_view_groups_start_new_rows_and_scroll_into_view(cx: &mut TestAppContext) {
    cx.update(gpui_winui_core::init);
    let scroll = gpui_winui_controls::collections::ListViewScrollHandle::new();
    let view_scroll = scroll.clone();
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| GroupedGrid {
            scroll: view_scroll,
        });
        Root::new(view, window, cx)
    });
    let redraw = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
    };
    redraw(cx);
    let bounds = |cx: &mut VisualTestContext, ix: usize| {
        cx.update(|window, _| {
            let id: ElementId = (ElementId::from("grid"), format!("item-{ix}")).into();
            gpui_base::test_support::find(window, &[], &id)
                .expect("item is rendered")
                .bounds()
        })
    };
    // ItemsWrapGrid arranges every item at the first item's size.
    assert_eq!(bounds(cx, 5).size, bounds(cx, 0).size);
    // Item 9 ends the first group alone on its row; item 10 starts the next group
    // below its GridViewHeaderItem, back in the first column.
    let last_of_first = bounds(cx, 9);
    let first_of_second = bounds(cx, 10);
    assert_eq!(first_of_second.left(), bounds(cx, 0).left());
    assert!(first_of_second.top() > last_of_first.bottom());

    // ScrollIntoView(Leading) on a group's first item brings its header to the top.
    let top = bounds(cx, 0).top();
    scroll.scroll_into_view(
        10,
        gpui_winui_controls::collections::ScrollIntoViewAlignment::Leading,
    );
    redraw(cx);
    // Item 0 also sits one group header below the top of the viewport.
    assert_eq!(bounds(cx, 10).top(), top);
}

struct LongCollection {
    items_view: bool,
    built: Rc<RefCell<Vec<usize>>>,
    scroll: gpui_winui_controls::collections::ListViewScrollHandle,
}

impl Render for LongCollection {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // 300 items, three per 100 px row, in a 300 px high viewport.
        let built = self.built.clone();
        let template = move |ix: usize, _: &mut Window, _: &mut gpui::App| {
            built.borrow_mut().push(ix);
            div()
                .w(px(100.0))
                .h(px(100.0))
                .child(format!("Item {ix}"))
                .into_any_element()
        };
        let collection = if self.items_view {
            ItemsView::new("list", 300, template)
                .layout(Layout::UniformGrid(UniformGridLayout {
                    min_item_width: 100.0,
                    min_item_height: 100.0,
                    ..Default::default()
                }))
                .w(px(340.0))
                .h(px(300.0))
                .into_any_element()
        } else {
            GridView::new("list", 300, template)
                .track_scroll(&self.scroll)
                .w(px(340.0))
                .h(px(300.0))
                .into_any_element()
        };
        div().size_full().child(collection)
    }
}

/// Only the items near the viewport are built, keys reach the others, and the focused
/// item stays built when it is scrolled out of view.
fn check_long_collection(cx: &mut TestAppContext, items_view: bool) {
    cx.update(gpui_winui_core::init);
    let built = Rc::new(RefCell::new(Vec::new()));
    let scroll = gpui_winui_controls::collections::ListViewScrollHandle::new();
    let (view_built, view_scroll) = (built.clone(), scroll.clone());
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| LongCollection {
            items_view,
            built: view_built,
            scroll: view_scroll,
        });
        Root::new(view, window, cx)
    });
    let redraw = |cx: &mut VisualTestContext| {
        for _ in 0..3 {
            built.borrow_mut().clear();
            cx.update(|window, cx| {
                window.refresh();
                window.draw(cx).clear(cx)
            });
            cx.run_until_parked();
        }
        let mut items = built.borrow().clone();
        items.sort();
        items.dedup();
        items
    };
    let find = |cx: &mut VisualTestContext, ix: usize| {
        cx.update(|window, _| gpui_base::test_support::find(window, &[], &item_id(ix)))
    };
    let items = redraw(cx);
    assert!(items.len() >= 9 && items.len() < 30, "{items:?}");
    assert!(find(cx, 299).is_none());

    let center = find(cx, 0).expect("item 0 is in view").bounds().center();
    cx.simulate_click(center, Modifiers::none());
    redraw(cx);
    cx.simulate_keystrokes("end");
    let items = redraw(cx);
    assert!(items.contains(&299) && items.len() < 30, "{items:?}");
    let last = find(cx, 299).expect("the last item is in view");
    assert_eq!(last.focused(), Some(true));

    if !items_view {
        scroll.scroll_into_view(
            0,
            gpui_winui_controls::collections::ScrollIntoViewAlignment::Leading,
        );
        let items = redraw(cx);
        assert!(items.contains(&0) && items.len() < 30, "{items:?}");
        let last = find(cx, 299).expect("the focused item stays built");
        assert_eq!(last.focused(), Some(true));
        cx.simulate_keystrokes("home");
        redraw(cx);
        let first = find(cx, 0).expect("the first item is in view");
        assert_eq!(first.focused(), Some(true));
    }
}

#[gpui::test]
fn grid_view_builds_only_the_items_in_view(cx: &mut TestAppContext) {
    check_long_collection(cx, false);
}

#[gpui::test]
fn items_view_with_a_uniform_grid_builds_only_the_items_in_view(cx: &mut TestAppContext) {
    check_long_collection(cx, true);
}

struct RightToLeftGrid {
    selected: Rc<RefCell<Vec<usize>>>,
}

impl Render for RightToLeftGrid {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let store = self.selected.clone();
        div().size_full().child(
            GridView::new("rtl", 4, |ix, _, _| {
                div()
                    .w(px(60.0))
                    .h(px(40.0))
                    .child(format!("Item {ix}"))
                    .into_any_element()
            })
            .right_to_left(true)
            .selected(self.selected.borrow().clone())
            .on_selection_changed(move |event, _, _| *store.borrow_mut() = event.selected.clone())
            .w(px(400.0))
            .h(px(200.0)),
        )
    }
}

#[gpui::test]
fn grid_view_right_to_left_mirrors_layout_and_arrows(cx: &mut TestAppContext) {
    cx.update(gpui_winui_core::init);
    let selected = Rc::new(RefCell::new(Vec::new()));
    let view_selected = selected.clone();
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| RightToLeftGrid {
            selected: view_selected,
        });
        Root::new(view, window, cx)
    });
    cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });
    cx.run_until_parked();
    let item = |cx: &mut VisualTestContext, ix: usize| {
        cx.update(|window, _| {
            let id: ElementId = (ElementId::from("rtl"), format!("item-{ix}")).into();
            gpui_base::test_support::find(window, &[], &id).expect("item is rendered")
        })
    };
    // FlowDirection="RightToLeft": the first item is on the right.
    let first = item(cx, 0).bounds();
    let second = item(cx, 1).bounds();
    assert!(second.right() <= first.left());
    cx.simulate_click(first.center(), Modifiers::none());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let keystroke =
        cx.update(|_, cx| gpui::Keystroke::parse_with_os("left", cx.platform_info().os).unwrap());
    cx.simulate_event(gpui::KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
    cx.run_until_parked();
    // Left moves forward through the items.
    assert_eq!(*selected.borrow(), vec![1]);
}

struct LongList;

impl Render for LongList {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(
            ListView::new("long", 50, |ix, _, _| {
                div()
                    .h(px(40.0))
                    .child(format!("Item {ix}"))
                    .into_any_element()
            })
            .w(px(300.0))
            .h(px(200.0)),
        )
    }
}

#[gpui::test]
fn list_view_scroll_viewer_shows_a_vertical_scroll_bar(cx: &mut TestAppContext) {
    cx.update(gpui_winui_core::init);
    let (_root, cx) = cx.add_window_view(|window, cx| {
        let view = cx.new(|_| LongList);
        Root::new(view, window, cx)
    });
    for _ in 0..2 {
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    }
    let bar: ElementId = (
        ElementId::from((ElementId::from("long"), "ScrollViewer")),
        "VerticalScrollBar",
    )
        .into();
    let (bar, list) = cx.update(|window, _| {
        (
            gpui_base::test_support::find(window, &[], &bar).expect("the scroll bar is shown"),
            gpui_base::test_support::find(window, &[], &ElementId::from("long")).expect("list"),
        )
    });
    // At the right edge of the list, inside it.
    assert!(bar.bounds().right() <= list.bounds().right());
    assert!(bar.bounds().left() > list.bounds().center().x);
}
