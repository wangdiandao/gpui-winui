//! Flyout, MenuFlyout, and Popup behavior.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AppContext, Context, IntoElement, Modifiers, Render, TestAppContext, VisualTestContext, Window,
    div, point, prelude::*, px,
};
use gpui_base::Root;
use gpui_winui_controls::{
    basic_input::Button,
    dialogs_flyouts::{
        Flyout, FlyoutPlacementMode, MenuFlyout, MenuFlyoutItem, MenuFlyoutSeparator,
        MenuFlyoutSubItem, ToggleMenuFlyoutItem,
    },
};

type Log = Rc<RefCell<Vec<String>>>;

struct View {
    log: Log,
    repeat: bool,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let log = self.log.clone();
        let entity = cx.entity();
        let repeat = self.repeat;
        div()
            .p(px(200.0))
            .flex()
            .gap(px(20.0))
            .child(
                Flyout::new("flyout")
                    .placement(FlyoutPlacementMode::Bottom)
                    .target(|handle, _, _| {
                        let handle = handle.clone();
                        Button::new("open-flyout")
                            .content("Empty cart")
                            .on_click(move |_, window, cx| handle.show(window, cx))
                    })
                    .content(|handle, _, _| {
                        let handle = handle.clone();
                        div().child(
                            Button::new("confirm")
                                .content("Yes, empty my cart")
                                .on_click(move |_, window, cx| handle.hide(window, cx)),
                        )
                    }),
            )
            .child({
                let log_a = log.clone();
                let log_b = log.clone();
                MenuFlyout::new("menu")
                    .placement(FlyoutPlacementMode::Bottom)
                    .target(|handle, _, _| {
                        let handle = handle.clone();
                        Button::new("open-menu")
                            .content("Options")
                            .on_click(move |_, window, cx| handle.show(window, cx))
                    })
                    .item(
                        MenuFlyoutItem::new("Reset")
                            .on_click(move |_, _| log_a.borrow_mut().push("Reset".into())),
                    )
                    .item(MenuFlyoutSeparator)
                    .item(
                        ToggleMenuFlyoutItem::new("Repeat")
                            .checked(repeat)
                            .on_change(move |checked, _, cx| {
                                log_b.borrow_mut().push(format!("Repeat={checked}"));
                                entity.update(cx, |view, cx| {
                                    view.repeat = checked;
                                    cx.notify();
                                });
                            }),
                    )
                    .item(
                        MenuFlyoutSubItem::new("Send to")
                            .item(MenuFlyoutItem::new("Bluetooth"))
                            .item(MenuFlyoutItem::new("Desktop (shortcut)")),
                    )
            })
    }
}

fn open(cx: &mut TestAppContext) -> (Log, gpui::Entity<View>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_winui_core::init(cx);
        // Assertions read final positions; transitions are covered by reduced motion.
        gpui_base::set_reduce_motion_preference(gpui_base::ReduceMotionPreference::Reduce, cx);
    });
    let log = Log::default();
    let view_log = log.clone();
    let view = Rc::new(RefCell::new(None));
    let slot = view.clone();
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| View {
            log: view_log,
            repeat: true,
        });
        *slot.borrow_mut() = Some(view.clone());
        Root::new(view, window, cx)
    });
    cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });
    let view = view.borrow().clone().unwrap();
    (log, view, cx)
}

fn redraw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn bounds(cx: &mut VisualTestContext, id: &str) -> Option<gpui::Bounds<gpui::Pixels>> {
    cx.update(|window, _| {
        gpui_base::test_support::find(window, &[], &id.to_string().into()).map(|s| s.bounds())
    })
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

#[gpui::test]
fn flyout_opens_below_and_light_dismisses(cx: &mut TestAppContext) {
    let (_, _, cx) = open(cx);
    let trigger = bounds(cx, "open-flyout").expect("trigger");
    cx.simulate_click(trigger.center(), Modifiers::none());
    redraw(cx);
    let confirm = bounds(cx, "confirm").expect("flyout content is shown");
    // Placement="Bottom": below the target with FlyoutMargin.
    assert!(confirm.top() >= trigger.bottom() + px(4.0));
    // A press outside closes it, and the press does not reach what is under it.
    cx.simulate_click(point(px(5.0), px(5.0)), Modifiers::none());
    redraw(cx);
    assert!(bounds(cx, "confirm").is_none());
    // Reopen, then close from inside the content.
    cx.simulate_click(trigger.center(), Modifiers::none());
    redraw(cx);
    let confirm = bounds(cx, "confirm").expect("reopened");
    cx.simulate_click(confirm.center(), Modifiers::none());
    redraw(cx);
    assert!(bounds(cx, "confirm").is_none());
}

#[gpui::test]
fn flyout_closes_with_escape(cx: &mut TestAppContext) {
    let (_, _, cx) = open(cx);
    let trigger = bounds(cx, "open-flyout").expect("trigger");
    cx.simulate_click(trigger.center(), Modifiers::none());
    redraw(cx);
    assert!(bounds(cx, "confirm").is_some());
    key(cx, "escape");
    assert!(bounds(cx, "confirm").is_none());
}

#[gpui::test]
fn menu_items_invoke_and_close(cx: &mut TestAppContext) {
    let (log, view, cx) = open(cx);
    let trigger = bounds(cx, "open-menu").expect("trigger");
    cx.simulate_click(trigger.center(), Modifiers::none());
    redraw(cx);
    let reset = bounds(cx, "item-0-0").expect("menu items are shown");
    assert!(reset.top() >= trigger.bottom());
    let repeat = bounds(cx, "item-0-2").expect("toggle item");
    let checked = cx.update(|window, _| {
        gpui_base::test_support::find(window, &[], &"item-0-2".into()).and_then(|s| s.checked())
    });
    assert_eq!(checked, Some(true));
    cx.simulate_click(repeat.center(), Modifiers::none());
    redraw(cx);
    assert_eq!(&*log.borrow(), &["Repeat=false".to_string()]);
    assert!(!cx.update(|_, cx| view.read(cx).repeat));
    assert!(
        bounds(cx, "item-0-0").is_none(),
        "invoking an item closes the menu"
    );
}

#[gpui::test]
fn menu_keyboard_navigation_and_submenu(cx: &mut TestAppContext) {
    let (log, _, cx) = open(cx);
    let trigger = bounds(cx, "open-menu").expect("trigger");
    cx.simulate_click(trigger.center(), Modifiers::none());
    redraw(cx);
    // Down from nothing focuses the first item; down again skips the separator.
    key(cx, "down");
    key(cx, "down");
    key(cx, "down");
    // Now on "Send to": Right opens the submenu with its first item focused.
    key(cx, "right");
    let sub = bounds(cx, "item-1-0").expect("submenu opens");
    let owner = bounds(cx, "item-0-3").expect("owner");
    assert!(sub.left() > owner.left());
    key(cx, "left");
    assert!(bounds(cx, "item-1-0").is_none(), "Left closes the submenu");
    // Up twice reaches Reset; Enter invokes it.
    key(cx, "up");
    key(cx, "up");
    key(cx, "enter");
    assert_eq!(&*log.borrow(), &["Reset".to_string()]);
    assert!(bounds(cx, "item-0-0").is_none());
}

#[gpui::test]
fn submenu_slides_in_and_fades_out(cx: &mut TestAppContext) {
    let (_, _, cx) = open(cx);
    cx.update(|_, cx| {
        gpui_base::set_reduce_motion_preference(gpui_base::ReduceMotionPreference::Allow, cx)
    });
    let trigger = bounds(cx, "open-menu").expect("trigger");
    cx.simulate_click(trigger.center(), Modifiers::none());
    redraw(cx);
    for step in ["down", "down", "down", "right"] {
        key(cx, step);
    }
    let start = bounds(cx, "item-1-0").expect("submenu opens");
    let wait = || std::thread::sleep(std::time::Duration::from_millis(300));
    wait();
    redraw(cx);
    let end = bounds(cx, "item-1-0").expect("submenu stays open");
    assert!(start.top() < end.top(), "slides down from above");
    // Closing it, alone or with the whole menu, leaves it to fade.
    key(cx, "left");
    assert!(bounds(cx, "item-1-0").is_some());
    wait();
    redraw(cx);
    assert!(bounds(cx, "item-1-0").is_none());
    key(cx, "right");
    key(cx, "escape");
    assert!(bounds(cx, "item-1-0").is_some());
    wait();
    redraw(cx);
    assert!(bounds(cx, "item-1-0").is_none());
}

#[gpui::test]
fn flyout_focuses_its_content(cx: &mut TestAppContext) {
    let (_, _, cx) = open(cx);
    key(cx, "tab");
    key(cx, "enter");
    assert!(bounds(cx, "confirm").is_some());
    // Enter presses the button in the flyout, and focus returns to its opener.
    key(cx, "enter");
    assert!(bounds(cx, "confirm").is_none());
    key(cx, "enter");
    assert!(bounds(cx, "confirm").is_some());
}
