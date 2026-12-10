//! BreadcrumbBar behavior.

use gpui::{
    AppContext, Context, ElementId, IntoElement, Render, TestAppContext, VisualTestContext, Window,
    div, prelude::*, px,
};
use gpui_base::Root;
use gpui_winui_controls::navigation::BreadcrumbBar;

struct View {
    width: Option<f32>,
    clicked: Vec<usize>,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let bar = BreadcrumbBar::new("bar")
            .items(["Home", "Documents", "Design", "Northwind"])
            .on_item_clicked(move |index, _, cx| {
                entity.update(cx, |view, _| view.clicked.push(index))
            });
        let container = div().flex();
        match self.width {
            Some(width) => container.w(px(width)).child(bar),
            None => container.w(px(800.0)).child(bar),
        }
    }
}

fn open(
    cx: &mut TestAppContext,
    width: Option<f32>,
) -> (gpui::Entity<View>, &mut VisualTestContext) {
    cx.update(gpui_winui_core::init);
    let mut view = None;
    let (_root, cx) = cx.add_window_view(|window, cx| {
        let v = cx.new(|_| View {
            width,
            clicked: Vec::new(),
        });
        view = Some(v.clone());
        Root::new(v, window, cx)
    });
    cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });
    // The first frame measures the available width.
    cx.run_until_parked();
    (view.unwrap(), cx)
}

fn id(part: &str) -> ElementId {
    ElementId::from((ElementId::from("bar"), part.to_string()))
}

fn find(
    cx: &mut VisualTestContext,
    part: &str,
) -> Option<gpui_base::test_support::ElementSnapshot> {
    cx.update(|window, _| gpui_base::test_support::find(window, &[], &id(part)))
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
fn click_raises_item_clicked_except_on_last_item(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, None);
    assert!(find(cx, "ellipsis-button").is_none());
    let documents = find(cx, "item-1").expect("item");
    assert_eq!(documents.label(), Some("Documents"));
    cx.simulate_click(documents.bounds().center(), gpui::Modifiers::none());
    // The current (last) item is not a button for the pointer.
    let last = find(cx, "item-3").expect("item").bounds();
    cx.simulate_click(last.center(), gpui::Modifiers::none());
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| v.clicked.clone()), vec![1]);
}

#[gpui::test]
fn arrows_move_focus_and_enter_invokes(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, None);
    cx.simulate_keystrokes("tab");
    cx.run_until_parked();
    assert_eq!(find(cx, "item-0").unwrap().focused(), Some(true));
    key(cx, "right");
    key(cx, "right");
    assert_eq!(find(cx, "item-2").unwrap().focused(), Some(true));
    key(cx, "left");
    key(cx, "enter");
    key(cx, "right");
    key(cx, "right");
    key(cx, "space");
    assert_eq!(view.read_with(cx, |v, _| v.clicked.clone()), vec![1, 3]);
}

#[gpui::test]
fn overflow_shows_ellipsis_before_the_last_items(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, Some(120.0));
    assert!(find(cx, "ellipsis-button").is_some());
    assert!(find(cx, "item-0").is_none());
    assert!(find(cx, "item-3").is_some());
}
