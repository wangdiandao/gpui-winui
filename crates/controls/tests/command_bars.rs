//! Keyboard, focus, and accessibility of command bars and menu bars.

mod support;

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui::{App, TestAppContext, VisualTestContext, Window, div, prelude::*, px};
use gpui_winui_controls::{
    basic_input::Button,
    dialogs_flyouts::{Flyout, FlyoutShowMode, MenuFlyoutItem},
    menus_toolbars::{
        AppBarButton, AppBarClosedDisplayMode, AppBarSeparator, AppBarToggleButton, CommandBar,
        CommandBarFlyout, MenuBar, MenuBarItem,
    },
};
use support::{bounds, click, open_element, press, settle, snapshot, try_snapshot};

type Log = Rc<RefCell<Vec<&'static str>>>;

fn log(log: &Log, text: &'static str) -> impl Fn(&mut Window, &mut App) + 'static {
    let log = log.clone();
    move |_, _| log.borrow_mut().push(text)
}

fn focused(cx: &mut VisualTestContext, id: &'static str) -> bool {
    try_snapshot(cx, id).is_some_and(|s| s.focused() == Some(true))
}

fn command(id: &'static str) -> AppBarButton {
    AppBarButton::new(id).label(id)
}

fn click_on(cx: &mut VisualTestContext, id: &'static str) {
    let center = bounds(cx, id).center();
    click(cx, center);
    settle(cx);
}

/// Focuses the "See more" button of a bar whose only other stop is `first`.
fn focus_more(cx: &mut VisualTestContext) {
    press(cx, "tab");
    press(cx, "right");
    assert!(focused(cx, "MoreButton"));
}

#[gpui::test]
fn down_and_up_move_through_the_overflow_and_the_more_button(cx: &mut TestAppContext) {
    let cx = open_element(cx, |_, _| {
        CommandBar::new("bar")
            .primary(command("first"))
            .secondary(command("off").disabled(true))
            .secondary(command("one"))
            .secondary(AppBarSeparator::new("line"))
            .secondary(command("two"))
    });
    focus_more(cx);
    press(cx, "down");
    settle(cx);
    assert!(focused(cx, "one"), "a disabled command is skipped");
    press(cx, "down");
    assert!(focused(cx, "two"), "a separator is skipped");
    press(cx, "down");
    assert!(focused(cx, "MoreButton"));
    press(cx, "up");
    assert!(focused(cx, "two"));
    press(cx, "up");
    press(cx, "up");
    assert!(focused(cx, "MoreButton"));
}

#[gpui::test]
fn a_sticky_command_bar_ignores_escape(cx: &mut TestAppContext) {
    for sticky in [false, true] {
        let cx = open_element(cx, move |_, _| {
            CommandBar::new("bar")
                .sticky(sticky)
                .primary(command("first"))
                .secondary(command("one"))
        });
        focus_more(cx);
        press(cx, "enter");
        settle(cx);
        assert!(focused(cx, "one"));
        press(cx, "escape");
        settle(cx);
        assert_eq!(try_snapshot(cx, "one").is_some(), sticky);
        assert!(focused(cx, "MoreButton"));
    }
}

#[gpui::test]
fn a_hidden_command_bar_shows_nothing_until_it_opens(cx: &mut TestAppContext) {
    let open = Rc::new(Cell::new(false));
    let view_open = open.clone();
    let cx = open_element(cx, move |_, _| {
        CommandBar::new("bar")
            .closed_display_mode(AppBarClosedDisplayMode::Hidden)
            .open(view_open.get())
            .primary(command("first"))
    });
    assert!(try_snapshot(cx, "MoreButton").is_none());
    open.set(true);
    cx.update(|window, _| window.refresh());
    settle(cx);
    assert!(try_snapshot(cx, "MoreButton").is_some());
}

/// Commands return to the bar when it grows, and the count follows the commands' widths.
#[gpui::test]
fn dynamic_overflow_follows_the_width_of_the_bar(cx: &mut TestAppContext) {
    let width = Rc::new(Cell::new(400.0));
    let view_width = width.clone();
    let cx = open_element(cx, move |_, _| {
        div().w(px(view_width.get())).child(
            CommandBar::new("bar")
                .primary(command("a"))
                .primary(command("b"))
                .primary(command("c")),
        )
    });
    for (w, last) in [(400.0, true), (180.0, false), (400.0, true)] {
        width.set(w);
        cx.update(|window, _| window.refresh());
        settle(cx);
        assert!(try_snapshot(cx, "a").is_some());
        assert_eq!(try_snapshot(cx, "c").is_some(), last, "width {w}");
    }
}

#[gpui::test]
fn an_overflow_button_with_a_flyout_keeps_the_bar_open(cx: &mut TestAppContext) {
    let events: Log = Rc::default();
    let view_log = events.clone();
    let cx =
        open_element(cx, move |_, _| {
            CommandBar::new("bar").primary(command("first")).secondary(
                command("more-options").flyout(Flyout::new("options").content({
                    let log_choice = view_log.clone();
                    move |_, _, _| {
                        let log_choice = log_choice.clone();
                        Button::new("choice")
                            .content("choice")
                            .on_click(move |_, _, _| log_choice.borrow_mut().push("choice"))
                            .into_any_element()
                    }
                })),
            )
        });
    click_on(cx, "MoreButton");
    click_on(cx, "more-options");
    assert!(try_snapshot(cx, "more-options").is_some());
    assert_eq!(snapshot(cx, "more-options").expanded(), Some(true));
    click_on(cx, "choice");
    assert_eq!(&*events.borrow(), &["choice"]);
    assert!(try_snapshot(cx, "more-options").is_some());
}

#[gpui::test]
fn an_indeterminate_app_bar_toggle_is_mixed(cx: &mut TestAppContext) {
    let cx = open_element(cx, |_, _| {
        AppBarToggleButton::new("toggle")
            .label("t")
            .is_checked(None)
    });
    assert_eq!(snapshot(cx, "toggle").indeterminate(), Some(true));
}

fn command_bar_flyout(
    cx: &mut TestAppContext,
    mode: FlyoutShowMode,
) -> (Log, &mut VisualTestContext) {
    let events: Log = Rc::default();
    let view_log = events.clone();
    let cx = open_element(cx, move |_, _| {
        let opened = view_log.clone();
        div().p(px(200.0)).child(
            CommandBarFlyout::new("flyout")
                .primary(command("cut"))
                .primary(command("off").disabled(true))
                .secondary(command("undo").on_click(log(&view_log, "undo")))
                .secondary(command("redo"))
                .on_open_change(move |open, _, _| {
                    opened
                        .borrow_mut()
                        .push(if open { "open" } else { "closed" })
                })
                .target(move |handle, _, _| {
                    let handle = handle.clone();
                    Button::new("show")
                        .content("show")
                        .on_click(move |_, window, cx| handle.show(mode, window, cx))
                }),
        )
    });
    click_on(cx, "show");
    (events, cx)
}

#[gpui::test]
fn a_command_bar_flyout_reports_opening_and_closing_once(cx: &mut TestAppContext) {
    let (events, cx) = command_bar_flyout(cx, FlyoutShowMode::Standard);
    assert_eq!(&*events.borrow(), &["open"]);
    click_on(cx, "undo");
    assert_eq!(&*events.borrow(), &["open", "undo", "closed"]);
}

#[gpui::test]
fn arrow_keys_reach_every_command_of_a_command_bar_flyout(cx: &mut TestAppContext) {
    let (_, cx) = command_bar_flyout(cx, FlyoutShowMode::Standard);
    click_on(cx, "MoreButton");
    assert!(try_snapshot(cx, "undo").is_none(), "collapsed");
    press(cx, "left");
    assert!(focused(cx, "cut"), "a disabled command is skipped");
    press(cx, "right");
    assert!(focused(cx, "MoreButton"));
    press(cx, "down");
    settle(cx);
    assert!(focused(cx, "undo"), "moving down expands the bar");
    press(cx, "down");
    press(cx, "down");
    assert!(focused(cx, "cut"), "wraps");
    press(cx, "up");
    assert!(focused(cx, "redo"));
}

#[gpui::test]
fn a_menu_bar_item_without_entries_does_not_open(cx: &mut TestAppContext) {
    let cx = open_element(cx, |_, _| {
        MenuBar::new("menu")
            .item(MenuBarItem::new("Empty"))
            .item(MenuBarItem::new("File").item(MenuFlyoutItem::new("New")))
    });
    let empty = bounds(cx, ("MenuBarItem", 0usize)).center();
    let file = bounds(cx, ("MenuBarItem", 1usize)).center();
    click(cx, empty);
    settle(cx);
    assert_eq!(
        snapshot(cx, ("MenuBarItem", 0usize)).expanded(),
        Some(false)
    );
    cx.simulate_mouse_move(file, None, gpui::Modifiers::none());
    settle(cx);
    assert_eq!(
        snapshot(cx, ("MenuBarItem", 1usize)).expanded(),
        Some(false),
        "hovering opens a menu only while another one is open"
    );
    click(cx, file);
    settle(cx);
    assert_eq!(snapshot(cx, ("MenuBarItem", 1usize)).expanded(), Some(true));
}
