//! Focus, keyboard, and accessibility of dialogs and popups.

mod support;

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui::{ElementId, IntoElement, Modifiers, Role, TestAppContext, div, point, prelude::*, px};
use gpui_winui_controls::{
    basic_input::Button,
    dialogs_flyouts::{
        ContentDialog, ContentDialogButton, ContentDialogResult, Flyout, FlyoutPlacementMode,
        FlyoutShowMode, Popup, TeachingTip,
    },
};
use support::{bounds, click, open_element, press, settle, snapshot, try_snapshot};

fn focused(cx: &mut gpui::VisualTestContext, id: &'static str) -> bool {
    snapshot(cx, id).focused() == Some(true)
}

fn button(id: &'static str) -> Button {
    Button::new(id).content(id)
}

#[gpui::test]
fn enter_on_a_dialog_button_presses_that_button(cx: &mut TestAppContext) {
    let results: Rc<RefCell<Vec<ContentDialogResult>>> = Rc::default();
    let log = results.clone();
    let cx = open_element(cx, move |_, _| {
        let log = log.clone();
        ContentDialog::new("dialog")
            .open(true)
            .title("Save your work?")
            .primary_button_text("Save")
            .close_button_text("Cancel")
            .default_button(ContentDialogButton::Primary)
            .on_result(move |result, _, _| log.borrow_mut().push(result))
    });
    assert!(focused(cx, "PrimaryButton"));
    press(cx, "tab");
    assert!(focused(cx, "CloseButton"));
    press(cx, "enter");
    assert_eq!(&*results.borrow(), &[ContentDialogResult::None]);
}

#[gpui::test]
fn a_dialog_focuses_its_content_first(cx: &mut TestAppContext) {
    let cx = open_element(cx, |_, _| {
        ContentDialog::new("dialog")
            .open(true)
            .content(button("in-content"))
            .primary_button_text("Save")
            .default_button(ContentDialogButton::Primary)
    });
    assert!(focused(cx, "in-content"));
}

#[gpui::test]
fn a_dialog_is_named_by_its_title(cx: &mut TestAppContext) {
    let cx = open_element(cx, |_, _| {
        ContentDialog::new("dialog")
            .open(true)
            .title("Delete file?")
    });
    let dialog = snapshot(cx, (ElementId::from("dialog"), "trap"));
    assert_eq!(dialog.role(), Some(Role::Dialog));
    assert_eq!(dialog.label(), Some("Delete file?"));
}

/// The second dialog takes focus from the first, and returns it to the page.
#[gpui::test]
fn a_dialog_that_follows_another_keeps_focus(cx: &mut TestAppContext) {
    let step = Rc::new(Cell::new(0));
    let shown = step.clone();
    let cx = open_element(cx, move |_, _| {
        let dialog = |id: &'static str, index| {
            let step = shown.clone();
            ContentDialog::new(id)
                .open(shown.get() == index)
                .close_button_text("Close")
                .on_result(move |_, window, _| {
                    step.set((step.get() + 1) % 3);
                    window.refresh();
                })
        };
        let step = shown.clone();
        div()
            .child(button("show").on_click(move |_, window, _| {
                step.set(1);
                window.refresh();
            }))
            // The one that opens renders before the one that closes, then after it.
            .child(dialog("second", 2))
            .child(dialog("first", 1))
    });
    let show = bounds(cx, "show").center();
    click(cx, show);
    settle(cx);
    for _ in 0..2 {
        assert!(focused(cx, "CloseButton"), "step {}", step.get());
        press(cx, "enter");
        settle(cx);
    }
    assert_eq!(step.get(), 0);
    assert!(try_snapshot(cx, "CloseButton").is_none());
    assert!(focused(cx, "show"));
}

#[gpui::test]
fn a_dialog_fading_out_has_no_second_result(cx: &mut TestAppContext) {
    let results: Rc<RefCell<Vec<ContentDialogResult>>> = Rc::default();
    let open = Rc::new(Cell::new(true));
    let (log, view_open) = (results.clone(), open.clone());
    let cx = open_element(cx, move |_, _| {
        let (log, open) = (log.clone(), view_open.clone());
        ContentDialog::new("dialog")
            .open(view_open.get())
            .primary_button_text("Save")
            .on_result(move |result, window, _| {
                log.borrow_mut().push(result);
                open.set(false);
                window.refresh();
            })
    });
    cx.update(|_, cx| {
        gpui_base::set_reduce_motion_preference(gpui_base::ReduceMotionPreference::Allow, cx)
    });
    let save = bounds(cx, "PrimaryButton").center();
    click(cx, save);
    assert!(
        try_snapshot(cx, "PrimaryButton").is_some(),
        "the dialog fades out"
    );
    click(cx, save);
    assert_eq!(&*results.borrow(), &[ContentDialogResult::Primary]);
}

#[gpui::test]
fn escape_closes_a_popup_only_with_light_dismiss(cx: &mut TestAppContext) {
    for light_dismiss in [false, true] {
        let closed = Rc::new(Cell::new(0));
        let count = closed.clone();
        let cx = open_element(cx, move |_, _| {
            let count = count.clone();
            Popup::new("popup")
                .open(true)
                .light_dismiss(light_dismiss)
                .on_closed(move |_, _| count.set(count.get() + 1))
                .child(button("inside"))
        });
        let inside = bounds(cx, "inside").center();
        click(cx, inside);
        press(cx, "escape");
        assert_eq!(closed.get(), usize::from(light_dismiss));
    }
}

#[gpui::test]
fn a_teaching_tip_is_named_by_its_title(cx: &mut TestAppContext) {
    let cx = open_element(cx, |_, _| {
        TeachingTip::new("tip")
            .open(true)
            .title("Saving automatically")
            .target(button("target"))
    });
    let tip = snapshot(cx, (ElementId::from("tip"), "trap"));
    assert_eq!(tip.role(), Some(Role::Dialog));
    assert_eq!(tip.label(), Some("Saving automatically"));
}

#[gpui::test]
fn a_transient_flyout_closes_when_the_pointer_moves_away(cx: &mut TestAppContext) {
    let cx = open_element(cx, |_, _| {
        div().p(px(200.0)).child(
            Flyout::new("flyout")
                .placement(FlyoutPlacementMode::Bottom)
                .show_mode(FlyoutShowMode::TransientWithDismissOnPointerMoveAway)
                .target(|handle, _, _| {
                    let handle = handle.clone();
                    button("open").on_click(move |_, window, cx| handle.show(window, cx))
                })
                .content(|_, _, _| button("content").into_any_element()),
        )
    });
    let open = bounds(cx, "open").center();
    click(cx, open);
    settle(cx);
    let popup = bounds(cx, (ElementId::from("flyout"), "trap"));
    let mut move_to = |x| {
        cx.simulate_mouse_move(point(x, popup.center().y), None, Modifiers::none());
        settle(cx);
        try_snapshot(cx, "content").is_some()
    };
    assert!(move_to(popup.right() + px(79.0)));
    assert!(!move_to(popup.right() + px(81.0)));
}
