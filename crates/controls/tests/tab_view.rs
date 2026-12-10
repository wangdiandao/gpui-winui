//! TabView behavior.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AppContext, Context, ElementId, IntoElement, Modifiers, Render, SharedString, TestAppContext,
    VisualTestContext, Window, div, prelude::*, px,
};
use gpui_base::{Root, TestSupportExt as _};
use gpui_winui_controls::navigation::{TabView, TabViewItem};
use gpui_winui_theme::{keys, styles};

#[derive(Default)]
struct Log {
    selected: Vec<usize>,
    closed: Vec<usize>,
    added: u32,
}

struct View {
    headers: Vec<&'static str>,
    selected: Option<usize>,
    log: Rc<RefCell<Log>>,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let (select, close) = (entity.clone(), entity);
        let (log_select, log_close, log_add) =
            (self.log.clone(), self.log.clone(), self.log.clone());
        div().w(px(800.0)).child(
            TabView::new("tabs")
                .items(self.headers.iter().map(|header| {
                    TabViewItem::new(*header).header(*header).content(
                        div()
                            .id(SharedString::from(format!("{header}-content")))
                            .test_support(),
                    )
                }))
                .selected_index(self.selected)
                .on_selection_changed(move |index, _, cx| {
                    log_select.borrow_mut().selected.push(index);
                    select.update(cx, |view, cx| {
                        view.selected = Some(index);
                        cx.notify();
                    });
                })
                .on_tab_close_requested(move |index, _, cx| {
                    log_close.borrow_mut().closed.push(index);
                    close.update(cx, |view, cx| {
                        view.headers.remove(index);
                        view.selected = TabView::selected_index_after_removal(
                            view.selected,
                            index,
                            view.headers.len(),
                        );
                        cx.notify();
                    });
                })
                .on_add_tab_button_click(move |_, _| log_add.borrow_mut().added += 1),
        )
    }
}

fn open(cx: &mut TestAppContext) -> (Rc<RefCell<Log>>, &mut VisualTestContext) {
    cx.update(gpui_winui_core::init);
    let log = Rc::new(RefCell::new(Log::default()));
    let view_log = log.clone();
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| View {
            headers: vec!["A", "B", "C"],
            selected: Some(0),
            log: view_log,
        });
        Root::new(view, window, cx)
    });
    redraw(cx);
    // `UpdateTabWidths` reads the sizes measured in the first frame.
    redraw(cx);
    (log, cx)
}

fn redraw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });
}

fn tab_id(key: &str) -> ElementId {
    ElementId::from((ElementId::from("tabs"), SharedString::from(key.to_owned())))
}

fn tab(cx: &mut VisualTestContext, key: &str) -> gpui_base::test_support::ElementSnapshot {
    cx.update(|window, _| {
        gpui_base::test_support::find(window, &[], &tab_id(key)).expect("tab is rendered")
    })
}

fn press(cx: &mut VisualTestContext, key: &str) {
    let keystroke =
        cx.update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap());
    cx.simulate_event(gpui::KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
    redraw(cx);
}

#[gpui::test]
fn tabs_expose_role_and_selection(cx: &mut TestAppContext) {
    let (_, cx) = open(cx);
    let a = tab(cx, "A");
    assert_eq!(a.role(), Some(gpui::Role::Tab));
    assert_eq!(a.label(), Some("A"));
    assert_eq!(a.selected(), Some(true));
    assert_eq!(tab(cx, "B").selected(), Some(false));
    // Only the selected tab's content is shown.
    let content = |cx: &mut VisualTestContext, id: &'static str| {
        cx.update(|window, _| gpui_base::test_support::find(window, &[], &id.into()).is_some())
    };
    assert!(content(cx, "A-content"));
    assert!(!content(cx, "B-content"));
}

#[gpui::test]
fn tab_geometry_follows_resources(cx: &mut TestAppContext) {
    let (_, cx) = open(cx);
    let theme = cx.update(|_, cx| gpui_winui_core::theme(cx).clone());
    let style = theme.control_style("TabViewItem", None);
    let min_height = style
        .get("MinHeight")
        .and_then(|v| v.double())
        .expect("TabViewItem MinHeight") as f32;
    let max_width = theme.double(keys::TAB_VIEW_ITEM_MAX_WIDTH) as f32;
    let min_width = theme.double(keys::TAB_VIEW_ITEM_MIN_WIDTH) as f32;
    let a = tab(cx, "A").bounds();
    let b = tab(cx, "B").bounds();
    assert!(a.size.height >= px(min_height));
    // Equal width mode: every tab has the same width within the resource bounds.
    assert_eq!(a.size.width, b.size.width);
    assert!(a.size.width <= px(max_width) && a.size.width >= px(min_width));
    // An 800px strip has room for three tabs of `TabViewItemMaxWidth`.
    assert_eq!(a.size.width, px(max_width));
    assert!(theme.style(styles::DEFAULT_TAB_VIEW_STYLE).is_some());
}

#[gpui::test]
fn click_selects_and_close_button_closes(cx: &mut TestAppContext) {
    let (log, cx) = open(cx);
    let b = tab(cx, "B").bounds();
    cx.simulate_click(b.center(), Modifiers::none());
    redraw(cx);
    assert_eq!(log.borrow().selected, vec![1]);
    assert_eq!(tab(cx, "B").selected(), Some(true));

    let close = cx.update(|window, _| {
        gpui_base::test_support::find(
            window,
            &[],
            &ElementId::from((tab_id("B"), SharedString::from("close"))),
        )
    });
    let close = close.expect("close button is rendered");
    assert_eq!(close.label(), Some("Close Tab"));
    cx.simulate_click(close.bounds().center(), Modifiers::none());
    redraw(cx);
    assert_eq!(log.borrow().closed, vec![1]);
    // The tab that took the closed tab's place is selected.
    assert_eq!(tab(cx, "C").selected(), Some(true));
}

#[gpui::test]
fn add_button_raises_add_tab_button_click(cx: &mut TestAppContext) {
    let (log, cx) = open(cx);
    let add = cx.update(|window, _| {
        gpui_base::test_support::find(
            window,
            &[],
            &ElementId::from((ElementId::from("tabs"), SharedString::from("add"))),
        )
    });
    let add = add.expect("add button is rendered");
    assert_eq!(add.label(), Some("Add New Tab"));
    cx.simulate_click(add.bounds().center(), Modifiers::none());
    assert_eq!(log.borrow().added, 1);
}

#[gpui::test]
fn keyboard_accelerators(cx: &mut TestAppContext) {
    let (log, cx) = open(cx);
    // Focus the selected tab.
    let a = tab(cx, "A").bounds();
    cx.simulate_click(a.center(), Modifiers::none());
    redraw(cx);
    assert_eq!(tab(cx, "A").focused(), Some(true));

    press(cx, "ctrl-tab");
    assert_eq!(log.borrow().selected, vec![1]);
    press(cx, "ctrl-shift-tab");
    assert_eq!(log.borrow().selected, vec![1, 0]);
    // Ctrl+Shift+Tab wraps to the last tab.
    press(cx, "ctrl-shift-tab");
    assert_eq!(log.borrow().selected, vec![1, 0, 2]);

    press(cx, "ctrl-f4");
    assert_eq!(log.borrow().closed, vec![2]);
    assert_eq!(tab(cx, "B").selected(), Some(true));
}

#[gpui::test]
fn arrow_keys_move_focus_through_tabs_and_close_buttons(cx: &mut TestAppContext) {
    let (_, cx) = open(cx);
    let a = tab(cx, "A").bounds();
    cx.simulate_click(a.center(), Modifiers::none());
    redraw(cx);
    // `TabView::MoveFocus`: tab, its close button, next tab, ...
    press(cx, "right");
    let close_a = cx.update(|window, _| {
        gpui_base::test_support::find(
            window,
            &[],
            &ElementId::from((tab_id("A"), SharedString::from("close"))),
        )
        .and_then(|s| s.focused())
    });
    assert_eq!(close_a, Some(true));
    press(cx, "right");
    assert_eq!(tab(cx, "B").focused(), Some(true));
    // Enter selects the focused tab.
    press(cx, "enter");
    assert_eq!(tab(cx, "B").selected(), Some(true));
    press(cx, "left");
    press(cx, "left");
    assert_eq!(tab(cx, "A").focused(), Some(true));
}

#[test]
fn selection_after_removal() {
    assert_eq!(
        TabView::selected_index_after_removal(Some(2), 0, 3),
        Some(1)
    );
    assert_eq!(
        TabView::selected_index_after_removal(Some(0), 2, 3),
        Some(0)
    );
    assert_eq!(
        TabView::selected_index_after_removal(Some(1), 1, 2),
        Some(1)
    );
    assert_eq!(
        TabView::selected_index_after_removal(Some(2), 2, 2),
        Some(1)
    );
    assert_eq!(TabView::selected_index_after_removal(Some(0), 0, 0), None);
}
