//! TitleBar behavior.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AppContext, Context, ElementId, IntoElement, Render, TestAppContext, VisualTestContext, Window,
    div, prelude::*, px,
};
use gpui_base::Root;
use gpui_winui_controls::windowing::TitleBar;
use gpui_winui_theme::keys;

struct View {
    content: bool,
    log: Rc<RefCell<Vec<&'static str>>>,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let back = self.log.clone();
        let toggle = self.log.clone();
        let mut bar = TitleBar::new("bar")
            .title("WinUI Gallery")
            .subtitle("Preview")
            .back_button_visible(true)
            .pane_toggle_button_visible(true)
            .window_title_bar(true)
            .on_back_requested(move |_, _| back.borrow_mut().push("back"))
            .on_pane_toggle_requested(move |_, _| toggle.borrow_mut().push("toggle"));
        if self.content {
            bar = bar.content(div().w(px(100.0)).h(px(20.0)));
        }
        div().w_full().child(bar)
    }
}

fn open(
    cx: &mut TestAppContext,
    content: bool,
) -> (Rc<RefCell<Vec<&'static str>>>, &mut VisualTestContext) {
    cx.update(gpui_winui_core::init);
    let log = Rc::new(RefCell::new(Vec::new()));
    let view_log = log.clone();
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| View {
            content,
            log: view_log,
        });
        Root::new(view, window, cx)
    });
    cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });
    (log, cx)
}

fn find(cx: &mut VisualTestContext, id: ElementId) -> gpui_base::test_support::ElementSnapshot {
    cx.update(|window, _| gpui_base::test_support::find(window, &[], &id).expect("element"))
}

fn double(cx: &mut VisualTestContext, key: gpui_winui_theme::ResourceKey) -> f32 {
    cx.update(|_, cx| gpui_winui_core::theme(cx).double(key) as f32)
}

#[gpui::test]
fn height_follows_content(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, false);
    let compact = double(cx, keys::TITLE_BAR_COMPACT_HEIGHT);
    assert_eq!(find(cx, "bar".into()).bounds().size.height, px(compact));
}

#[gpui::test]
fn expanded_height_with_content(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, true);
    let expanded = double(cx, keys::TITLE_BAR_EXPANDED_HEIGHT);
    assert_eq!(find(cx, "bar".into()).bounds().size.height, px(expanded));
}

#[gpui::test]
fn back_and_pane_toggle_raise_requests(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, false);
    let back = find(cx, (ElementId::from("bar"), "back").into());
    assert_eq!(back.label(), Some("Back"));
    // `TitleBarBackButtonWidth` and `Margin="2"` after `TitleBarLeftPaddingWidth`.
    let width = double(cx, keys::TITLE_BAR_BACK_BUTTON_WIDTH);
    let left = double(cx, keys::TITLE_BAR_LEFT_PADDING_WIDTH);
    assert_eq!(back.bounds().size.width, px(width));
    assert_eq!(back.bounds().origin.x, px(left + 2.0));
    cx.simulate_click(back.bounds().center(), gpui::Modifiers::none());
    let toggle = find(cx, (ElementId::from("bar"), "pane-toggle").into());
    assert_eq!(toggle.label(), Some("Navigation"));
    cx.simulate_click(toggle.bounds().center(), gpui::Modifiers::none());
    assert_eq!(*log.borrow(), vec!["back", "toggle"]);
}

#[gpui::test]
fn caption_buttons_are_drawn_at_the_right(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, false);
    let bar = find(cx, "bar".into()).bounds();
    let close = find(cx, (ElementId::from("bar"), "close").into());
    assert_eq!(close.label(), Some("Close"));
    assert_eq!(
        close.bounds().origin.x + close.bounds().size.width,
        bar.origin.x + bar.size.width
    );
    assert_eq!(close.bounds().size.height, bar.size.height);
}
