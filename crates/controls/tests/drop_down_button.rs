//! DropDownButton behavior.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AppContext, Context, IntoElement, Modifiers, Render, TestAppContext, VisualTestContext, Window,
    div, point, prelude::*, px,
};
use gpui_base::Root;
use gpui_winui_controls::{
    basic_input::DropDownButton,
    dialogs_flyouts::{FlyoutPlacementMode, MenuFlyout, MenuFlyoutItem},
};
use gpui_winui_theme::keys;

type Log = Rc<RefCell<Vec<String>>>;

struct View {
    log: Log,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let log = self.log.clone();
        div().p(px(100.0)).flex().child(
            DropDownButton::new("email").content("Email").flyout(
                MenuFlyout::new("email-menu")
                    .placement(FlyoutPlacementMode::BottomEdgeAlignedLeft)
                    .item(
                        MenuFlyoutItem::new("Send")
                            .on_click(move |_, _| log.borrow_mut().push("Send".into())),
                    )
                    .item(MenuFlyoutItem::new("Reply")),
            ),
        )
    }
}

fn open(cx: &mut TestAppContext) -> (Log, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_winui_core::init(cx);
        gpui_base::set_reduce_motion_preference(gpui_base::ReduceMotionPreference::Reduce, cx);
    });
    let log = Log::default();
    let view_log = log.clone();
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| View { log: view_log });
        Root::new(view, window, cx)
    });
    cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });
    (log, cx)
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

#[gpui::test]
fn opens_its_menu_and_reports_expanded(cx: &mut TestAppContext) {
    let (log, cx) = open(cx);
    let button = snapshot(cx, "email").expect("button");
    assert_eq!(button.expanded(), Some(false));
    let b = button.bounds();
    // Padding, content, and the 12 px chevron with its 8 px margin.
    let theme = cx.update(|_, cx| gpui_winui_core::theme(cx).clone());
    let padding = theme.thickness(keys::BUTTON_PADDING);
    assert!(b.size.width > px(padding.left + padding.right + 12.0 + 8.0));

    cx.simulate_click(b.center(), Modifiers::none());
    redraw(cx);
    assert_eq!(snapshot(cx, "email").and_then(|s| s.expanded()), Some(true));
    let send = snapshot(cx, "item-0-0").expect("menu is open").bounds();
    // BottomEdgeAlignedLeft: below, left edges aligned.
    assert!(send.top() >= b.bottom());
    assert!((send.left() - b.left()).abs() < px(8.0));
    cx.simulate_click(send.center(), Modifiers::none());
    redraw(cx);
    assert_eq!(&*log.borrow(), &["Send".to_string()]);
    assert!(snapshot(cx, "item-0-0").is_none());

    // Light dismiss.
    cx.simulate_click(b.center(), Modifiers::none());
    redraw(cx);
    assert!(snapshot(cx, "item-0-0").is_some());
    cx.simulate_click(point(px(5.0), px(5.0)), Modifiers::none());
    redraw(cx);
    assert!(snapshot(cx, "item-0-0").is_none());
}
