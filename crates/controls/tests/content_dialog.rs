//! ContentDialog behavior.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AppContext, Context, IntoElement, Modifiers, Render, TestAppContext, VisualTestContext, Window,
    div, prelude::*, px,
};
use gpui_base::Root;
use gpui_winui_controls::{
    basic_input::Button,
    dialogs_flyouts::{ContentDialog, ContentDialogButton, ContentDialogResult},
};

/// Clicks on the button in the dialog's content.
#[derive(Default)]
struct InsideClicks(usize);

impl gpui::Global for InsideClicks {}

type Log = Rc<RefCell<Vec<ContentDialogResult>>>;

struct View {
    log: Log,
    open: bool,
    default: ContentDialogButton,
    /// Adds a button to the content.
    content_button: bool,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let open_entity = cx.entity();
        let result_entity = cx.entity();
        let log = self.log.clone();
        div()
            .size_full()
            .child(
                Button::new("show")
                    .content("Show dialog")
                    .on_click(move |_, _, cx| {
                        open_entity.update(cx, |view, cx| {
                            view.open = true;
                            cx.notify();
                        })
                    }),
            )
            .child(
                ContentDialog::new("dialog")
                    .open(self.open)
                    .title("Save your work?")
                    .content(
                        div()
                            .child("Lorem ipsum dolor sit amet, adipisicing elit.")
                            .when(self.content_button, |content| {
                                content.child(Button::new("inside").content("Copy").on_click(
                                    |_, _, cx| cx.default_global::<InsideClicks>().0 += 1,
                                ))
                            }),
                    )
                    .primary_button_text("Save")
                    .secondary_button_text("Don't Save")
                    .close_button_text("Cancel")
                    .default_button(self.default)
                    .on_result(move |result, _, cx| {
                        log.borrow_mut().push(result);
                        result_entity.update(cx, |view, cx| {
                            view.open = false;
                            cx.notify();
                        });
                    }),
            )
    }
}

fn open(cx: &mut TestAppContext, default: ContentDialogButton) -> (Log, &mut VisualTestContext) {
    open_with(cx, default, false)
}

fn open_with(
    cx: &mut TestAppContext,
    default: ContentDialogButton,
    content_button: bool,
) -> (Log, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_winui_core::init(cx);
        gpui_base::set_reduce_motion_preference(gpui_base::ReduceMotionPreference::Reduce, cx);
    });
    let log = Log::default();
    let view_log = log.clone();
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| View {
            log: view_log,
            open: false,
            default,
            content_button,
        });
        Root::new(view, window, cx)
    });
    cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });
    (log, cx)
}

fn redraw(cx: &mut VisualTestContext) {
    for _ in 0..2 {
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    }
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

fn show(cx: &mut VisualTestContext) {
    let show = bounds(cx, "show").expect("show button");
    cx.simulate_click(show.center(), Modifiers::none());
    redraw(cx);
}

#[gpui::test]
fn buttons_share_the_command_space(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, ContentDialogButton::Primary);
    assert!(bounds(cx, "PrimaryButton").is_none());
    show(cx);
    let primary = bounds(cx, "PrimaryButton").expect("dialog is shown");
    let secondary = bounds(cx, "SecondaryButton").expect("secondary");
    let close = bounds(cx, "CloseButton").expect("close");
    // `AllVisible`: three star columns with `ContentDialogButtonSpacing` between them.
    // Equal star columns, up to layout rounding.
    let close_enough = |a: gpui::Pixels, b: gpui::Pixels| (a - b).abs() <= px(1.0);
    assert!(close_enough(primary.size.width, secondary.size.width));
    assert!(close_enough(secondary.size.width, close.size.width));
    assert!(close_enough(secondary.left() - primary.right(), px(8.0)));
    cx.simulate_click(secondary.center(), Modifiers::none());
    redraw(cx);
    assert_eq!(&*log.borrow(), &[ContentDialogResult::Secondary]);
    assert!(bounds(cx, "PrimaryButton").is_none(), "the dialog closes");
}

#[gpui::test]
fn enter_invokes_the_default_button_and_escape_closes(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, ContentDialogButton::Primary);
    show(cx);
    key(cx, "enter");
    assert_eq!(&*log.borrow(), &[ContentDialogResult::Primary]);
    show(cx);
    key(cx, "escape");
    assert_eq!(
        &*log.borrow(),
        &[ContentDialogResult::Primary, ContentDialogResult::None]
    );
}

#[gpui::test]
fn enter_on_a_content_button_does_not_invoke_the_default_button(cx: &mut TestAppContext) {
    let (log, cx) = open_with(cx, ContentDialogButton::Primary, true);
    show(cx);
    // The first focusable element of the content has the focus.
    key(cx, "enter");
    assert_eq!(cx.update(|_, cx| cx.default_global::<InsideClicks>().0), 1);
    assert!(log.borrow().is_empty());
    assert!(
        bounds(cx, "PrimaryButton").is_some(),
        "the dialog stays open"
    );
}

#[gpui::test]
fn dialog_blocks_the_page_below(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, ContentDialogButton::None);
    show(cx);
    let show_button = bounds(cx, "show").expect("show button");
    cx.simulate_click(show_button.center(), Modifiers::none());
    redraw(cx);
    assert!(log.borrow().is_empty());
    assert!(bounds(cx, "PrimaryButton").is_some());
}
