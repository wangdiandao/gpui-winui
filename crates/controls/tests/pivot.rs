//! Pivot behavior.

use gpui::{
    AppContext, Context, ElementId, IntoElement, Render, TestAppContext, VisualTestContext, Window,
    div, prelude::*,
};
use gpui_base::Root;
use gpui_winui_controls::{
    common::style::StyleExt,
    navigation::{Pivot, PivotItem},
};

const HEADERS: [&str; 4] = ["All", "Unread", "Flagged", "Urgent"];

struct View {
    selected: usize,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let mut pivot = Pivot::new("pivot")
            .selected_index(self.selected)
            .on_selection_changed(move |index, _, cx| {
                entity.update(cx, |view, cx| {
                    view.selected = index;
                    cx.notify();
                })
            });
        for header in HEADERS {
            pivot = pivot.item(PivotItem::new(header).content(div().child(header)));
        }
        div().child(pivot)
    }
}

fn open(cx: &mut TestAppContext) -> (gpui::Entity<View>, &mut VisualTestContext) {
    cx.update(gpui_winui_core::init);
    let mut view = None;
    let (_root, cx) = cx.add_window_view(|window, cx| {
        let v = cx.new(|_| View { selected: 0 });
        view = Some(v.clone());
        Root::new(v, window, cx)
    });
    cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });
    (view.unwrap(), cx)
}

fn header_id(index: usize) -> ElementId {
    ElementId::from((ElementId::from("pivot"), format!("header-{index}")))
}

fn header(cx: &mut VisualTestContext, index: usize) -> gpui_base::test_support::ElementSnapshot {
    cx.update(|window, _| {
        gpui_base::test_support::find(window, &[], &header_id(index)).expect("header is rendered")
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
    cx.run_until_parked();
}

#[gpui::test]
fn click_selects_and_headers_follow_style(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let first = header(cx, 0);
    assert_eq!(first.role(), Some(gpui::Role::Tab));
    assert_eq!(first.selected(), Some(true));
    assert_eq!(first.label(), Some("All"));
    // DefaultPivotHeaderItemStyle: Height setter.
    let height = cx.update(|_, cx| {
        gpui_winui_core::theme(cx)
            .control_style("PivotHeaderItem", None)
            .number("Height")
            .unwrap() as f32
    });
    assert_eq!(first.bounds().size.height, gpui::px(height));

    let third = header(cx, 2).bounds();
    cx.simulate_click(third.center(), gpui::Modifiers::none());
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| v.selected), 2);
    assert_eq!(header(cx, 2).selected(), Some(true));
    assert_eq!(header(cx, 0).selected(), Some(false));
}

#[gpui::test]
fn arrow_keys_wrap(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    cx.simulate_keystrokes("tab");
    cx.run_until_parked();
    key(cx, "left");
    assert_eq!(view.read_with(cx, |v, _| v.selected), 3);
    key(cx, "right");
    assert_eq!(view.read_with(cx, |v, _| v.selected), 0);
    key(cx, "right");
    assert_eq!(view.read_with(cx, |v, _| v.selected), 1);
}
