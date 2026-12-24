//! AppBarButton, AppBarToggleButton, CommandBar, CommandBarFlyout, MenuBar,
//! SwipeControl, and XamlUICommand behavior.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AppContext, Context, IntoElement, Modifiers, MouseButton, Render, TestAppContext,
    VisualTestContext, Window, div, point, prelude::*, px,
};
use gpui_base::{Root, TestSupportExt};
use gpui_winui_controls::{
    dialogs_flyouts::{FlyoutPlacementMode, FlyoutShowMode, KeyboardAccelerator, MenuFlyoutItem},
    menus_toolbars::{
        AppBarButton, AppBarSeparator, AppBarToggleButton, CommandBar,
        CommandBarDefaultLabelPosition, CommandBarFlyout, MenuBar, MenuBarItem, StandardUICommand,
        StandardUICommandKind, SwipeControl, SwipeItem, SwipeItems, SwipeMode,
    },
};
use gpui_winui_theme::keys;

type Log = Rc<RefCell<Vec<String>>>;

struct View {
    log: Log,
    checked: Option<bool>,
}

fn logger(log: &Log, text: &'static str) -> impl Fn(&mut Window, &mut gpui::App) + 'static {
    let log = log.clone();
    move |_, _| log.borrow_mut().push(text.into())
}

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let log = self.log.clone();
        let entity = cx.entity();
        let toggle_log = log.clone();
        let delete = StandardUICommand::new(StandardUICommandKind::Delete).on_execute_requested({
            let log = log.clone();
            move |_, _, _| log.borrow_mut().push("Delete".into())
        });
        div()
            .p(px(20.0))
            .flex()
            .flex_col()
            .items_start()
            .gap(px(20.0))
            .child(
                div()
                    .flex()
                    .child(
                        AppBarButton::new("like")
                            .icon(gpui_winui_icons::glyphs::LIKE)
                            .label("Like")
                            .keyboard_accelerator(KeyboardAccelerator::control("L"))
                            .on_click(logger(&log, "Like")),
                    )
                    .child(
                        AppBarToggleButton::new("shuffle")
                            .label("Shuffle")
                            .is_checked(self.checked)
                            .three_state(true)
                            .on_change(move |checked, _, cx| {
                                toggle_log.borrow_mut().push(format!("{checked:?}"));
                                entity.update(cx, |view, cx| {
                                    view.checked = checked;
                                    cx.notify();
                                });
                            }),
                    )
                    .child(AppBarButton::new("delete-command").command(&delete)),
            )
            .child(
                CommandBar::new("bar")
                    .default_label_position(CommandBarDefaultLabelPosition::Right)
                    .primary(
                        AppBarButton::new("add")
                            .label("Add")
                            .on_click(logger(&log, "Add")),
                    )
                    .primary(AppBarSeparator::new("sep"))
                    .primary(AppBarButton::new("edit").label("Edit"))
                    .secondary(
                        AppBarButton::new("settings")
                            .label("Settings")
                            .keyboard_accelerator(KeyboardAccelerator::control("I"))
                            .on_click(logger(&log, "Settings")),
                    ),
            )
            .child(
                MenuBar::new("menubar")
                    .item(
                        MenuBarItem::new("File")
                            .item(MenuFlyoutItem::new("New").on_click(logger(&log, "New"))),
                    )
                    .item(
                        MenuBarItem::new("Edit").item(
                            MenuFlyoutItem::new("Undo")
                                .keyboard_accelerator(KeyboardAccelerator::control("Z"))
                                .on_click(logger(&log, "Undo")),
                        ),
                    ),
            )
            .child(
                CommandBarFlyout::new("cbf")
                    .placement(FlyoutPlacementMode::Bottom)
                    .primary(
                        AppBarButton::new("cbf-share")
                            .label("Share")
                            .on_click(logger(&log, "Share")),
                    )
                    .secondary(
                        AppBarButton::new("cbf-move")
                            .label("Move")
                            .on_click(logger(&log, "Move")),
                    )
                    .target(|handle, _, _| {
                        let transient = handle.clone();
                        let standard = handle.clone();
                        div()
                            .id("cbf-target")
                            .test_support()
                            .size(px(40.0))
                            .on_click(move |_, window, cx| {
                                transient.show(FlyoutShowMode::Transient, window, cx)
                            })
                            .on_mouse_up(MouseButton::Right, move |_, window, cx| {
                                standard.show(FlyoutShowMode::Standard, window, cx)
                            })
                    }),
            )
            .child(
                SwipeControl::new("swipe")
                    .w(px(300.0))
                    .h(px(60.0))
                    .left_items(
                        SwipeItems::new(SwipeMode::Reveal)
                            .item(SwipeItem::new("Accept").on_invoked(logger(&log, "Accept"))),
                    )
                    .right_items(
                        SwipeItems::new(SwipeMode::Execute)
                            .item(SwipeItem::new("Archive").on_invoked(logger(&log, "Archive"))),
                    )
                    .content(div().child("Swipe")),
            )
    }
}

fn open(cx: &mut TestAppContext) -> (Log, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_winui_core::init(cx);
        gpui_base::set_reduce_motion_preference(gpui_base::ReduceMotionPreference::Reduce, cx);
    });
    let log = Log::default();
    let view_log = log.clone();
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| View {
            log: view_log,
            checked: Some(false),
        });
        Root::new(view, window, cx)
    });
    cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });
    redraw(cx);
    (log, cx)
}

fn redraw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn bounds(cx: &mut VisualTestContext, id: &str) -> Option<gpui::Bounds<gpui::Pixels>> {
    let id: gpui::ElementId = match id.strip_prefix("MenuBarItem") {
        Some(index) => ("MenuBarItem", index.parse::<usize>().unwrap()).into(),
        None => id.to_string().into(),
    };
    cx.update(|window, _| gpui_base::test_support::find(window, &[], &id).map(|s| s.bounds()))
}

fn click(cx: &mut VisualTestContext, id: &str) {
    let b = bounds(cx, id).unwrap_or_else(|| panic!("{id} is rendered"));
    cx.simulate_click(b.center(), Modifiers::none());
    redraw(cx);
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
    redraw(cx);
}

fn take(log: &Log) -> Vec<String> {
    std::mem::take(&mut *log.borrow_mut())
}

#[gpui::test]
fn app_bar_button_geometry_click_and_accelerator(cx: &mut TestAppContext) {
    let (log, cx) = open(cx);
    let like = bounds(cx, "like").expect("button");
    // `DefaultAppBarButtonStyle`: Width 68 and `AppBarThemeMinHeight` (64) in `FullSize`.
    let theme = cx.update(|_, cx| gpui_winui_core::theme(cx).clone());
    assert_eq!(like.size.width, px(68.0));
    assert!(like.size.height >= px(theme.double(keys::APP_BAR_THEME_MIN_HEIGHT) as f32));
    click(cx, "like");
    key(cx, "ctrl-l");
    assert_eq!(take(&log), ["Like", "Like"]);
    // The command supplies the label and runs on click and on its accelerator.
    let label = cx.update(|window, _| {
        gpui_base::test_support::find(window, &[], &"delete-command".into())
            .and_then(|s| s.label().map(|l| l.to_string()))
    });
    assert_eq!(label.as_deref(), Some("Delete"));
    click(cx, "delete-command");
    key(cx, "delete");
    assert_eq!(take(&log), ["Delete", "Delete"]);
}

#[gpui::test]
fn escape_closes_a_transient_command_bar_flyout(cx: &mut TestAppContext) {
    let (_, cx) = open(cx);
    click(cx, "cbf-target");
    assert!(bounds(cx, "cbf-share").is_some());
    key(cx, "escape");
    assert!(bounds(cx, "cbf-share").is_none());
}

#[gpui::test]
fn three_state_toggle_cycles(cx: &mut TestAppContext) {
    let (log, cx) = open(cx);
    click(cx, "shuffle");
    click(cx, "shuffle");
    click(cx, "shuffle");
    assert_eq!(take(&log), ["Some(true)", "None", "Some(false)"]);
}

#[gpui::test]
fn command_bar_overflow_opens_invokes_and_closes(cx: &mut TestAppContext) {
    let (log, cx) = open(cx);
    assert!(
        bounds(cx, "settings").is_none(),
        "secondary commands start hidden"
    );
    // Labels on the right: buttons size to content, `AppBarThemeCompactHeight` tall.
    let add = bounds(cx, "add").expect("primary command");
    let theme = cx.update(|_, cx| gpui_winui_core::theme(cx).clone());
    assert_eq!(
        add.size.height,
        px(theme.double(keys::APP_BAR_THEME_COMPACT_HEIGHT) as f32)
    );
    click(cx, "MoreButton");
    let settings = bounds(cx, "settings").expect("overflow opens");
    let more = bounds(cx, "MoreButton").expect("more");
    assert!(
        settings.top() >= more.bottom() - px(1.0),
        "overflow opens below the bar"
    );
    click(cx, "settings");
    assert_eq!(take(&log), ["Settings"]);
    assert!(
        bounds(cx, "settings").is_none(),
        "invoking a command closes the bar"
    );
    // Accelerators of secondary commands work while the bar is closed.
    key(cx, "ctrl-i");
    assert_eq!(take(&log), ["Settings"]);
    // Light dismiss.
    click(cx, "MoreButton");
    assert!(bounds(cx, "settings").is_some());
    cx.simulate_click(point(px(600.0), px(590.0)), Modifiers::none());
    redraw(cx);
    assert!(bounds(cx, "settings").is_none());
}

#[gpui::test]
fn command_bar_keyboard_moves_along_the_bar(cx: &mut TestAppContext) {
    let (log, cx) = open(cx);
    click(cx, "add");
    assert_eq!(take(&log), ["Add"]);
    let focused = |cx: &mut VisualTestContext, id: &str| {
        let id: gpui::ElementId = id.to_string().into();
        cx.update(|window, _| {
            gpui_base::test_support::find(window, &[], &id).and_then(|s| s.focused())
        })
    };
    assert_eq!(focused(cx, "add"), Some(true));
    // The separator is skipped.
    key(cx, "right");
    assert_eq!(focused(cx, "edit"), Some(true));
    key(cx, "right");
    assert_eq!(focused(cx, "MoreButton"), Some(true));
    // Focus is on the "See more" button: Enter opens the overflow menu.
    key(cx, "enter");
    assert!(bounds(cx, "settings").is_some());
    key(cx, "escape");
    assert!(bounds(cx, "settings").is_none());
}

#[gpui::test]
fn menu_bar_opens_switches_and_accelerates(cx: &mut TestAppContext) {
    let (log, cx) = open(cx);
    click(cx, "MenuBarItem0");
    let new = bounds(cx, "item-0-0").expect("File menu opens");
    let file = bounds(cx, "MenuBarItem0").expect("item");
    assert!(new.top() >= file.bottom(), "menu opens under its item");
    // Pointing at another item switches menus.
    let edit = bounds(cx, "MenuBarItem1").expect("item");
    cx.simulate_mouse_move(edit.center(), None, Modifiers::none());
    redraw(cx);
    redraw(cx);
    assert!(bounds(cx, "item-0-0").is_some(), "the Edit menu is open");
    // Right moves to the adjacent menu from the keyboard.
    key(cx, "escape");
    click(cx, "MenuBarItem0");
    key(cx, "right");
    redraw(cx);
    key(cx, "down");
    key(cx, "enter");
    assert_eq!(take(&log), ["Undo"]);
    // Accelerators of menu items work while the menu is closed.
    key(cx, "ctrl-z");
    assert_eq!(take(&log), ["Undo"]);
}

#[gpui::test]
fn command_bar_flyout_transient_and_standard(cx: &mut TestAppContext) {
    let (log, cx) = open(cx);
    click(cx, "cbf-target");
    assert!(bounds(cx, "cbf-share").is_some(), "primary commands show");
    assert!(
        bounds(cx, "cbf-move").is_none(),
        "transient opens collapsed"
    );
    click(cx, "cbf-share");
    assert_eq!(take(&log), ["Share"]);
    assert!(
        bounds(cx, "cbf-share").is_none(),
        "invoking hides the flyout"
    );
    let target = bounds(cx, "cbf-target").expect("target");
    cx.simulate_event(gpui::MouseDownEvent {
        button: MouseButton::Right,
        position: target.center(),
        modifiers: Modifiers::none(),
        click_count: 1,
        first_mouse: false,
    });
    cx.simulate_event(gpui::MouseUpEvent {
        button: MouseButton::Right,
        position: target.center(),
        modifiers: Modifiers::none(),
        click_count: 1,
    });
    redraw(cx);
    redraw(cx);
    assert!(bounds(cx, "cbf-move").is_some(), "standard opens expanded");
}

#[gpui::test]
fn swipe_reveals_and_executes(cx: &mut TestAppContext) {
    let (log, cx) = open(cx);
    let content = bounds(cx, "ContentRoot").expect("content");
    let drag = |cx: &mut VisualTestContext, dx: f32| {
        let start = content.center();
        cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
        redraw(cx);
        for step in 1..=10 {
            let p = point(start.x + px(dx * step as f32 / 10.0), start.y);
            cx.simulate_mouse_move(p, MouseButton::Left, Modifiers::none());
        }
        let end = point(start.x + px(dx), start.y);
        cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
        redraw(cx);
    };
    // Dragging right past half of the 68 px item rests open on it.
    drag(cx, 60.0);
    let moved = bounds(cx, "ContentRoot").expect("content");
    assert_eq!(moved.left() - content.left(), px(68.0));
    // A press on the content closes it.
    cx.simulate_click(moved.center(), Modifiers::none());
    redraw(cx);
    assert_eq!(bounds(cx, "ContentRoot").unwrap().left(), content.left());
    // Dragging left past the threshold executes the right item.
    drag(cx, -150.0);
    assert_eq!(take(&log), ["Archive"]);
}

struct ToolTipView {
    command: gpui_winui_controls::menus_toolbars::XamlUICommand,
}

impl Render for ToolTipView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .p(px(100.0))
            .flex()
            .flex_row()
            .gap(px(40.0))
            .child(AppBarButton::new("tipped").label("Share").tool_tip("Share"))
            .child(AppBarButton::new("described").command(&self.command))
    }
}

#[gpui::test]
fn app_bar_button_tool_tips_and_command_descriptions(cx: &mut TestAppContext) {
    cx.update(gpui_winui_core::init);
    let (_root, cx) = cx.add_window_view(|window, cx| {
        let view = cx.new(|_| ToolTipView {
            command: gpui_winui_controls::menus_toolbars::XamlUICommand::new()
                .with_label("Custom")
                .with_description("This is a custom command"),
        });
        Root::new(view, window, cx)
    });
    redraw(cx);
    let tooltip = |cx: &mut VisualTestContext| {
        cx.update(|window, _| {
            gpui_base::test_support::find(window, &[], &"tooltip".into()).is_some()
        })
    };
    for (id, text) in [
        ("tipped", "Share"),
        // BindToDescriptionPropertiesIfUnset: the command's description.
        ("described", "This is a custom command"),
    ] {
        let center = bounds(cx, id).expect("button").center();
        cx.simulate_mouse_move(point(px(1.0), px(1.0)), None, Modifiers::none());
        redraw(cx);
        assert!(!tooltip(cx));
        cx.simulate_mouse_move(center, None, Modifiers::none());
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(2));
        redraw(cx);
        assert!(tooltip(cx), "{text}");
    }
}
