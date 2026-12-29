//! TitleBar behavior.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AppContext, Context, ElementId, IntoElement, Render, TestAppContext, VisualTestContext, Window,
    div, prelude::*, px,
};
use gpui_base::{Root, TestSupportExt as _};
use gpui_winui_controls::windowing::{TitleBar, TitleBarContentAlignment};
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
    // macOS keeps its traffic lights before the buttons.
    let traffic_lights = if cfg!(target_os = "macos") { 72.0 } else { 0.0 };
    assert_eq!(back.bounds().origin.x, px(traffic_lights + left + 2.0));
    cx.simulate_click(back.bounds().center(), gpui::Modifiers::none());
    let toggle = find(cx, (ElementId::from("bar"), "pane-toggle").into());
    assert_eq!(toggle.label(), Some("Navigation"));
    cx.simulate_click(toggle.bounds().center(), gpui::Modifiers::none());
    assert_eq!(*log.borrow(), vec!["back", "toggle"]);
}

/// Pointer presses that reach the bar's background, which drag the window.
struct DragView {
    drag_region: bool,
    presses: Rc<RefCell<usize>>,
}

impl Render for DragView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let presses = self.presses.clone();
        div()
            .w_full()
            .on_mouse_down(gpui::MouseButton::Left, move |_, _, _| {
                *presses.borrow_mut() += 1
            })
            .child(
                TitleBar::new("bar")
                    .content_alignment(TitleBarContentAlignment::Stretch)
                    .content_is_drag_region(self.drag_region)
                    .content(div().w_full().child(TitleBar::interactive(
                        div().id("search").test_support().w(px(100.0)).h(px(20.0)),
                    ))),
            )
    }
}

fn drag_presses(cx: &mut TestAppContext, drag_region: bool) -> (usize, usize) {
    cx.update(gpui_winui_core::init);
    let presses = Rc::new(RefCell::new(0));
    let view_presses = presses.clone();
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| DragView {
            drag_region,
            presses: view_presses,
        });
        Root::new(view, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let search = find(cx, "search".into()).bounds();
    assert_eq!(search.size.width, px(100.0));
    cx.simulate_click(search.center(), gpui::Modifiers::none());
    let on_control = *presses.borrow();
    let beside = search.center() + gpui::point(px(150.0), px(0.0));
    cx.simulate_click(beside, gpui::Modifiers::none());
    (on_control, *presses.borrow() - on_control)
}

#[gpui::test]
fn content_is_interactive_by_default(cx: &mut TestAppContext) {
    assert_eq!(drag_presses(cx, false), (0, 0));
}

#[gpui::test]
fn drag_region_content_excludes_only_interactive_elements(cx: &mut TestAppContext) {
    assert_eq!(drag_presses(cx, true), (0, 1));
}

/// macOS and windows with server-side decorations have the system's caption buttons.
#[cfg(not(target_os = "macos"))]
#[gpui::test]
fn caption_buttons_are_drawn_at_the_right(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, false);
    let id: ElementId = (ElementId::from("bar"), "close").into();
    let drawn = cx.update(|window, _| gpui_base::test_support::find(window, &[], &id).is_some());
    assert_eq!(drawn, cfg!(windows));
    let window = cx.window_handle();
    cx.simulate_window_decorations_change(
        window,
        gpui::Decorations::Client {
            tiling: Default::default(),
        },
    );
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
    let bar = find(cx, "bar".into()).bounds();
    let close = find(cx, (ElementId::from("bar"), "close").into());
    assert_eq!(close.label(), Some("Close"));
    assert_eq!(
        close.bounds().origin.x + close.bounds().size.width,
        bar.origin.x + bar.size.width
    );
    assert_eq!(close.bounds().size.height, bar.size.height);
}

struct Fixed;

impl Render for Fixed {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let bar = TitleBar::new("bar").window_title_bar(true).height(40.0);
        div().w_full().child(bar.content(div()))
    }
}

#[gpui::test]
fn a_height_replaces_the_default_one(cx: &mut TestAppContext) {
    cx.update(gpui_winui_core::init);
    let (_root, cx) = cx.add_window_view(|window, cx| {
        let view = cx.new(|_| Fixed);
        Root::new(view, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(find(cx, "bar".into()).bounds().size.height, px(40.0));
    let close = ElementId::from((ElementId::from("bar"), "close"));
    assert_eq!(find(cx, close).bounds().size.height, px(40.0));
}
