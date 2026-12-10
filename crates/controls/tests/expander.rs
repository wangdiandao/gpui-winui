//! Expander behavior.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AppContext, Context, ElementId, IntoElement, Render, TestAppContext, Window, div, prelude::*,
};
use gpui_base::Root;
use gpui_winui_controls::layout::{ExpandDirection, Expander};

struct View {
    events: Rc<RefCell<Vec<&'static str>>>,
    direction: ExpandDirection,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let expanding = self.events.clone();
        let collapsed = self.events.clone();
        div().flex().flex_col().items_start().child(
            Expander::new("exp")
                .expand_direction(self.direction)
                .header("Header")
                .content(
                    div()
                        .debug_selector(|| "body".into())
                        .child("Body")
                        .into_any_element(),
                )
                .on_expanding(move |_, _| expanding.borrow_mut().push("expanding"))
                .on_collapsed(move |_, _| collapsed.borrow_mut().push("collapsed")),
        )
    }
}

fn open(
    cx: &mut TestAppContext,
    direction: ExpandDirection,
) -> (Rc<RefCell<Vec<&'static str>>>, &mut gpui::VisualTestContext) {
    cx.update(gpui_winui_core::init);
    // Finish storyboards immediately.
    cx.update(|cx| {
        gpui_base::set_reduce_motion_preference(gpui_base::ReduceMotionPreference::Reduce, cx)
    });
    let events = Rc::new(RefCell::new(Vec::new()));
    let view_events = events.clone();
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| View {
            events: view_events,
            direction,
        });
        Root::new(view, window, cx)
    });
    cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });
    (events, cx)
}

fn header_id() -> ElementId {
    ElementId::from((ElementId::from("exp"), "header"))
}

fn header(cx: &mut gpui::VisualTestContext) -> gpui_base::test_support::ElementSnapshot {
    cx.update(|window, _| {
        gpui_base::test_support::find(window, &[], &header_id()).expect("header is rendered")
    })
}

fn body_bounds(cx: &mut gpui::VisualTestContext) -> Option<gpui::Bounds<gpui::Pixels>> {
    cx.debug_bounds("body")
}

#[gpui::test]
fn click_toggles_and_raises_events(cx: &mut TestAppContext) {
    let (events, cx) = open(cx, ExpandDirection::Down);
    let collapsed = header(cx);
    assert_eq!(collapsed.expanded(), Some(false));
    assert_eq!(collapsed.label(), Some("Header"));
    assert!(body_bounds(cx).is_none());

    cx.simulate_click(collapsed.bounds().center(), gpui::Modifiers::none());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let expanded = header(cx);
    assert_eq!(expanded.expanded(), Some(true));
    let body = body_bounds(cx).expect("content is shown");
    // ExpandDown: the content sits below the header.
    assert!(body.origin.y >= expanded.bounds().bottom());

    cx.simulate_click(expanded.bounds().center(), gpui::Modifiers::none());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(header(cx).expanded(), Some(false));
    assert!(body_bounds(cx).is_none());
    assert_eq!(*events.borrow(), vec!["expanding", "collapsed"]);
}

#[gpui::test]
fn keyboard_toggles(cx: &mut TestAppContext) {
    let (events, cx) = open(cx, ExpandDirection::Down);
    cx.simulate_keystrokes("tab");
    for key in ["space", "enter"] {
        let keystroke =
            cx.update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap());
        cx.simulate_event(gpui::KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        cx.simulate_event(gpui::KeyUpEvent { keystroke });
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }
    assert_eq!(*events.borrow(), vec!["expanding", "collapsed"]);
}

#[gpui::test]
fn header_geometry_follows_resources(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, ExpandDirection::Down);
    let bounds = header(cx).bounds();
    let theme = cx.update(|_, cx| gpui_winui_core::theme(cx).clone());
    let min_height = theme.double(gpui_winui_theme::keys::EXPANDER_MIN_HEIGHT) as f32;
    assert_eq!(bounds.size.height, gpui::px(min_height));
    // MinWidth="{ThemeResource FlyoutThemeMinWidth}".
    let min_width = theme.double(gpui_winui_theme::keys::FLYOUT_THEME_MIN_WIDTH) as f32;
    assert!(bounds.size.width >= gpui::px(min_width));
}

#[gpui::test]
fn expand_up_places_content_above(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, ExpandDirection::Up);
    let collapsed = header(cx);
    cx.simulate_click(collapsed.bounds().center(), gpui::Modifiers::none());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let header = header(cx);
    let body = body_bounds(cx).expect("content is shown");
    assert!(body.bottom() <= header.bounds().origin.y);
}
