//! SelectorBar behavior.

use gpui::{
    AppContext, Context, ElementId, IntoElement, Render, TestAppContext, VisualTestContext, Window,
    div, prelude::*,
};
use gpui_base::Root;
use gpui_winui_controls::navigation::{SelectorBar, SelectorBarItem};

struct View {
    selected: Option<usize>,
    changes: usize,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        div().child(
            SelectorBar::new("bar")
                .item(SelectorBarItem::new("Recent"))
                .item(SelectorBarItem::new("Shared").disabled(true))
                .item(SelectorBarItem::new("Favorites"))
                .item(SelectorBarItem::new("Archive"))
                .selected_index(self.selected)
                .on_selection_changed(move |index, _, cx| {
                    entity.update(cx, |view, cx| {
                        view.selected = Some(index);
                        view.changes += 1;
                        cx.notify();
                    })
                }),
        )
    }
}

fn open(cx: &mut TestAppContext) -> (gpui::Entity<View>, &mut VisualTestContext) {
    cx.update(gpui_winui_core::init);
    let mut view = None;
    let (_root, cx) = cx.add_window_view(|window, cx| {
        let v = cx.new(|_| View {
            selected: Some(0),
            changes: 0,
        });
        view = Some(v.clone());
        Root::new(v, window, cx)
    });
    cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });
    (view.unwrap(), cx)
}

fn item(cx: &mut VisualTestContext, index: usize) -> gpui_base::test_support::ElementSnapshot {
    let id = ElementId::from((ElementId::from("bar"), format!("item-{index}")));
    cx.update(|window, _| gpui_base::test_support::find(window, &[], &id).expect("item"))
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
fn click_selects_and_disabled_is_ignored(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    assert_eq!(item(cx, 0).selected(), Some(true));
    assert_eq!(item(cx, 0).label(), Some("Recent"));
    assert_eq!(item(cx, 1).disabled(), Some(true));

    let shared = item(cx, 1).bounds();
    cx.simulate_click(shared.center(), gpui::Modifiers::none());
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| v.selected), Some(0));

    let favorites = item(cx, 2).bounds();
    cx.simulate_click(favorites.center(), gpui::Modifiers::none());
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| v.selected), Some(2));
    assert_eq!(item(cx, 2).selected(), Some(true));
}

#[gpui::test]
fn selection_follows_focus_unless_ctrl(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    // One tab stop: the selected item.
    cx.simulate_keystrokes("tab");
    cx.run_until_parked();
    assert_eq!(item(cx, 0).focused(), Some(true));
    // Right skips the disabled item.
    key(cx, "right");
    assert_eq!(view.read_with(cx, |v, _| v.selected), Some(2));
    assert_eq!(item(cx, 2).focused(), Some(true));
    // Ctrl moves focus only; Space then selects.
    key(cx, "ctrl-right");
    assert_eq!(view.read_with(cx, |v, _| v.selected), Some(2));
    assert_eq!(item(cx, 3).focused(), Some(true));
    key(cx, "space");
    assert_eq!(view.read_with(cx, |v, _| v.selected), Some(3));
}
