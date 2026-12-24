//! Focus and light dismiss of SplitView and NavigationView panes, and keyboard
//! selection of SelectorBar and TabView.

mod support;

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui::{ElementId, TestAppContext, VisualTestContext, div, prelude::*, px};
use gpui_winui_controls::{
    basic_input::Button,
    layout::{SplitView, SplitViewDisplayMode},
    navigation::{
        NavigationView, NavigationViewItem, NavigationViewPaneDisplayMode, SelectorBar,
        SelectorBarItem, TabView, TabViewItem,
    },
};
use support::{bounds, click, open_element, press, settle, snapshot, try_snapshot};

fn focused(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> bool {
    try_snapshot(cx, id).is_some_and(|s| s.focused() == Some(true))
}

/// A split view whose content button opens the pane; counts the content's clicks.
fn split_view(
    cx: &mut TestAppContext,
    mode: SplitViewDisplayMode,
) -> (Rc<Cell<usize>>, &mut VisualTestContext) {
    let open = Rc::new(Cell::new(false));
    let clicks = Rc::new(Cell::new(0));
    let view_clicks = clicks.clone();
    let cx = open_element(cx, move |_, _| {
        let (show, close, clicks) = (open.clone(), open.clone(), view_clicks.clone());
        div().size_full().flex().child(
            SplitView::new("split")
                .w(px(600.0))
                .h(px(300.0))
                .display_mode(mode)
                .pane_open(open.get())
                .on_pane_open_change(move |value, window, _| {
                    close.set(value);
                    window.refresh();
                })
                .pane(Button::new("in-pane").content("in-pane"))
                .content(
                    div()
                        .flex()
                        .justify_end()
                        .child(Button::new("show").content("show").on_click(
                            move |_, window, _| {
                                clicks.set(clicks.get() + 1);
                                show.set(true);
                                window.refresh();
                            },
                        )),
                ),
        )
    });
    (clicks, cx)
}

#[gpui::test]
fn an_overlay_pane_takes_focus_and_returns_it(cx: &mut TestAppContext) {
    let (_, cx) = split_view(cx, SplitViewDisplayMode::Overlay);
    press(cx, "tab");
    assert!(focused(cx, "show"), "the closed pane takes no focus");
    press(cx, "enter");
    settle(cx);
    assert!(focused(cx, "in-pane"));
    press(cx, "escape");
    settle(cx);
    assert!(focused(cx, "show"));
}

#[gpui::test]
fn a_press_that_dismisses_the_pane_does_not_reach_the_content(cx: &mut TestAppContext) {
    let (clicks, cx) = split_view(cx, SplitViewDisplayMode::Overlay);
    let show = bounds(cx, "show").center();
    click(cx, show);
    settle(cx);
    assert!(focused(cx, "in-pane"));
    click(cx, show);
    settle(cx);
    assert_eq!(clicks.get(), 1);
    assert!(!focused(cx, "in-pane"));
}

#[gpui::test]
fn an_inline_pane_leaves_focus_alone(cx: &mut TestAppContext) {
    let (_, cx) = split_view(cx, SplitViewDisplayMode::Inline);
    let show = bounds(cx, "show").center();
    click(cx, show);
    settle(cx);
    assert!(focused(cx, "show"));
}

#[gpui::test]
fn a_navigation_pane_returns_focus_when_it_closes(cx: &mut TestAppContext) {
    let toggle = || -> ElementId { (ElementId::from("nav"), "toggle").into() };
    let cx = open_element(cx, |_, _| {
        NavigationView::new("nav")
            .pane_display_mode(NavigationViewPaneDisplayMode::LeftMinimal)
            .settings_visible(false)
            .menu_items([NavigationViewItem::new("home", "Home")])
    });
    for close in ["escape", "enter"] {
        let center = bounds(cx, toggle()).center();
        click(cx, center);
        settle(cx);
        assert_eq!(snapshot(cx, toggle()).expanded(), Some(true));
        assert!(!focused(cx, toggle()), "focus moves into the pane");
        press(cx, close);
        settle(cx);
        assert_eq!(snapshot(cx, toggle()).expanded(), Some(false), "{close}");
        assert!(focused(cx, toggle()), "{close}");
    }
}

#[gpui::test]
fn an_arrow_onto_the_selected_item_raises_no_change(cx: &mut TestAppContext) {
    let changes: Rc<RefCell<Vec<usize>>> = Rc::default();
    let log = changes.clone();
    let cx = open_element(cx, move |_, _| {
        let log = log.clone();
        SelectorBar::new("bar")
            .items([SelectorBarItem::new("a"), SelectorBarItem::new("b")])
            .selected_index(Some(1))
            .on_selection_changed(move |index, _, _| log.borrow_mut().push(index))
    });
    let first = bounds(cx, (ElementId::from("bar"), "item-0")).center();
    click(cx, first);
    changes.borrow_mut().clear();
    press(cx, "right");
    assert!(focused(cx, (ElementId::from("bar"), "item-1")));
    assert!(changes.borrow().is_empty());
}

fn tabs(
    cx: &mut TestAppContext,
    selected: Option<usize>,
) -> (Rc<RefCell<Vec<usize>>>, &mut VisualTestContext) {
    let changes: Rc<RefCell<Vec<usize>>> = Rc::default();
    let log = changes.clone();
    let cx = open_element(cx, move |_, _| {
        let log = log.clone();
        TabView::new("tabs")
            .item(TabViewItem::new("a").header("a").disabled(true))
            .item(TabViewItem::new("b").header("b"))
            .item(TabViewItem::new("c").header("c"))
            .selected_index(selected)
            .on_selection_changed(move |index, _, _| log.borrow_mut().push(index))
    });
    (changes, cx)
}

#[gpui::test]
fn enter_selects_the_focused_tab_once(cx: &mut TestAppContext) {
    for selected in [None, Some(0)] {
        // Tab 0 is disabled, so the first enabled tab is the tab stop.
        let (changes, cx) = tabs(cx, selected);
        press(cx, "tab");
        press(cx, "enter");
        assert_eq!(&*changes.borrow(), &[1]);
    }
}

#[gpui::test]
fn degenerate_rectangles_do_not_panic(_: &mut TestAppContext) {
    use gpui_winui_controls::styles::Geometry;
    for size in [[-1.0, 10.0], [f32::NAN, 10.0], [0.0, 0.0]] {
        Geometry::rectangle([0.0; 2], size, [4.0; 2]);
    }
}
