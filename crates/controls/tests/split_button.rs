//! SplitButton and ToggleSplitButton behavior.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AppContext, Context, ElementId, IntoElement, Modifiers, Render, TestAppContext,
    VisualTestContext, Window, div, prelude::*, px,
};
use gpui_base::Root;
use gpui_winui_controls::{
    basic_input::{Button, SplitButton, ToggleSplitButton},
    dialogs_flyouts::Flyout,
};
use gpui_winui_theme::keys;

type Log = Rc<RefCell<Vec<String>>>;

struct View {
    log: Log,
    checked: bool,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let click = self.log.clone();
        let toggle_click = self.log.clone();
        let entity = cx.entity();
        div()
            .p(px(100.0))
            .flex()
            .gap(px(40.0))
            .child(
                SplitButton::new("split")
                    .content("Choose color")
                    .on_click(move |_, _| click.borrow_mut().push("click".into()))
                    .flyout(Flyout::new("split-flyout").content(|handle, _, _| {
                        let handle = handle.clone();
                        Button::new("swatch")
                            .content("Red")
                            .on_click(move |_, window, cx| handle.hide(window, cx))
                    })),
            )
            .child(
                ToggleSplitButton::new("toggle")
                    .content("List")
                    .checked(self.checked)
                    .on_click(move |_, _| toggle_click.borrow_mut().push("toggle".into()))
                    .on_checked_change(move |checked, _, cx| {
                        entity.update(cx, |view, cx| {
                            view.checked = checked;
                            cx.notify();
                        })
                    }),
            )
    }
}

fn open(cx: &mut TestAppContext) -> (Log, gpui::Entity<View>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_winui_core::init(cx);
        gpui_base::set_reduce_motion_preference(gpui_base::ReduceMotionPreference::Reduce, cx);
    });
    let log = Log::default();
    let view_log = log.clone();
    let slot = Rc::new(RefCell::new(None));
    let view_slot = slot.clone();
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| View {
            log: view_log,
            checked: false,
        });
        *view_slot.borrow_mut() = Some(view.clone());
        Root::new(view, window, cx)
    });
    cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });
    let view = slot.borrow().clone().unwrap();
    (log, view, cx)
}

fn redraw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn snapshot(
    cx: &mut VisualTestContext,
    id: &str,
) -> Option<gpui_base::test_support::ElementSnapshot> {
    cx.update(|window, _| gpui_base::test_support::find(window, &[], &id.to_string().into()))
}

/// The `primary`/`secondary` part of the split button `owner`.
fn part(cx: &mut VisualTestContext, owner: &str, part: &str) -> gpui::Bounds<gpui::Pixels> {
    let owner = ElementId::from(owner.to_string());
    cx.update(|window, _| {
        gpui_base::test_support::find_all(window, &[], &part.to_string().into())
            .into_iter()
            .find(|snapshot| snapshot.path().contains(&owner))
            .expect("part")
            .bounds()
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
fn parts_click_and_open_the_flyout(cx: &mut TestAppContext) {
    let (log, _, cx) = open(cx);
    let theme = cx.update(|_, cx| gpui_winui_core::theme(cx).clone());
    let root = snapshot(cx, "split").expect("split button").bounds();
    let primary = part(cx, "split", "primary");
    let secondary = part(cx, "split", "secondary");
    // Columns: primary, the 1 px divider, and SplitButtonSecondaryButtonSize.
    let size = theme.double(keys::SPLIT_BUTTON_SECONDARY_BUTTON_SIZE) as f32;
    assert_eq!(secondary.size.width, px(size));
    assert_eq!(secondary.left() - primary.right(), px(1.0));
    assert_eq!(root.right(), secondary.right());

    cx.simulate_click(primary.center(), Modifiers::none());
    redraw(cx);
    assert_eq!(&*log.borrow(), &["click".to_string()]);
    assert!(snapshot(cx, "swatch").is_none());

    cx.simulate_click(secondary.center(), Modifiers::none());
    redraw(cx);
    assert_eq!(snapshot(cx, "split").and_then(|s| s.expanded()), Some(true));
    let swatch = snapshot(cx, "swatch").expect("flyout opens").bounds();
    // OpenFlyout: BottomEdgeAlignedLeft.
    assert!(swatch.top() > root.bottom());
    assert_eq!(log.borrow().len(), 1);
    cx.simulate_click(swatch.center(), Modifiers::none());
    redraw(cx);
    assert!(snapshot(cx, "swatch").is_none());
}

#[gpui::test]
fn keyboard_clicks_primary_and_f4_opens(cx: &mut TestAppContext) {
    let (log, _, cx) = open(cx);
    let primary = part(cx, "split", "primary");
    // Pointer focus, then keyboard.
    cx.simulate_click(primary.center(), Modifiers::none());
    redraw(cx);
    log.borrow_mut().clear();
    key(cx, "space");
    key(cx, "enter");
    assert_eq!(&*log.borrow(), &["click".to_string(), "click".to_string()]);
    key(cx, "f4");
    assert!(snapshot(cx, "swatch").is_some());
    key(cx, "escape");
    assert!(snapshot(cx, "swatch").is_none());
    key(cx, "alt-down");
    assert!(snapshot(cx, "swatch").is_some());
}

#[gpui::test]
fn toggle_split_button_toggles_on_primary_click(cx: &mut TestAppContext) {
    let (log, view, cx) = open(cx);
    assert_eq!(
        snapshot(cx, "toggle").and_then(|s| s.checked()),
        Some(false)
    );
    let primary = part(cx, "toggle", "primary");
    cx.simulate_click(primary.center(), Modifiers::none());
    redraw(cx);
    assert!(cx.update(|_, cx| view.read(cx).checked));
    assert_eq!(&*log.borrow(), &["toggle".to_string()]);
    assert_eq!(snapshot(cx, "toggle").and_then(|s| s.checked()), Some(true));
}
