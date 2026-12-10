//! TeachingTip behavior.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AppContext, Context, IntoElement, Modifiers, Render, TestAppContext, VisualTestContext, Window,
    div, point, prelude::*, px,
};
use gpui_base::Root;
use gpui_winui_controls::{basic_input::Button, dialogs_flyouts::TeachingTip};
use gpui_winui_theme::Thickness;

type Log = Rc<RefCell<Vec<String>>>;

struct View {
    log: Log,
    targeted: bool,
    untargeted: bool,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let open_targeted = entity.clone();
        let open_untargeted = entity.clone();
        let close_targeted = entity.clone();
        let close_untargeted = entity.clone();
        let log_a = self.log.clone();
        let log_b = self.log.clone();
        let log_c = self.log.clone();
        div()
            .size_full()
            .pt(px(300.0))
            .pl(px(300.0))
            .flex()
            .flex_col()
            .gap(px(20.0))
            .child(
                TeachingTip::new("targeted")
                    .open(self.targeted)
                    .title("This is the title")
                    .subtitle("And this is the subtitle")
                    .target(Button::new("target").content("Show TeachingTip").on_click(
                        move |_, _, cx| {
                            open_targeted.update(cx, |view, cx| {
                                view.targeted = true;
                                cx.notify();
                            })
                        },
                    ))
                    .on_closed(move |reason, _, cx| {
                        log_a.borrow_mut().push(format!("targeted {reason:?}"));
                        close_targeted.update(cx, |view, cx| {
                            view.targeted = false;
                            cx.notify();
                        });
                    }),
            )
            .child(
                Button::new("show-untargeted")
                    .content("Show TeachingTip")
                    .on_click(move |_, _, cx| {
                        open_untargeted.update(cx, |view, cx| {
                            view.untargeted = true;
                            cx.notify();
                        })
                    }),
            )
            .child(
                TeachingTip::new("untargeted")
                    .open(self.untargeted)
                    .title("This is the title")
                    .subtitle("And this is the subtitle")
                    .action_button_content("Action button")
                    .close_button_content("Close button")
                    .light_dismiss(true)
                    .placement_margin(Thickness::uniform(20.0))
                    .on_action_button_click(move |_, _| log_b.borrow_mut().push("action".into()))
                    .on_closed(move |reason, _, cx| {
                        log_c.borrow_mut().push(format!("untargeted {reason:?}"));
                        close_untargeted.update(cx, |view, cx| {
                            view.untargeted = false;
                            cx.notify();
                        });
                    }),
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
        let view = cx.new(|_| View {
            log: view_log,
            targeted: false,
            untargeted: false,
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
    for _ in 0..3 {
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    }
}

fn bounds(cx: &mut VisualTestContext, id: &str) -> Option<gpui::Bounds<gpui::Pixels>> {
    cx.update(|window, _| {
        gpui_base::test_support::find(window, &[], &id.to_string().into()).map(|s| s.bounds())
    })
}

#[gpui::test]
fn targeted_tip_points_at_its_target_and_closes_with_its_close_button(cx: &mut TestAppContext) {
    let (log, cx) = open(cx);
    let target = bounds(cx, "target").expect("target");
    cx.simulate_click(target.center(), Modifiers::none());
    redraw(cx);
    let close = bounds(cx, "AlternateCloseButton").expect("the tip shows the header close button");
    // `Auto` prefers the top: the tip sits above the target.
    assert!(close.bottom() <= target.top());
    cx.simulate_click(close.center(), Modifiers::none());
    redraw(cx);
    assert_eq!(&*log.borrow(), &["targeted CloseButton".to_string()]);
    assert!(bounds(cx, "AlternateCloseButton").is_none());
}

#[gpui::test]
fn untargeted_tip_light_dismisses(cx: &mut TestAppContext) {
    let (log, cx) = open(cx);
    let show = bounds(cx, "show-untargeted").expect("button");
    cx.simulate_click(show.center(), Modifiers::none());
    redraw(cx);
    let action = bounds(cx, "ActionButton").expect("action button");
    let close = bounds(cx, "CloseButton").expect("close button");
    assert_eq!(action.size.width, close.size.width);
    // Light-dismiss tips use footer buttons only.
    assert!(bounds(cx, "AlternateCloseButton").is_none());
    let viewport = cx.update(|window, _| window.viewport_size());
    // Untargeted `Auto`: at the bottom, `PlacementMargin` and 24 px from the window edge.
    assert!(close.bottom() <= viewport.height - px(24.0 + 20.0));
    cx.simulate_click(action.center(), Modifiers::none());
    redraw(cx);
    assert_eq!(&*log.borrow(), &["action".to_string()]);
    cx.simulate_click(point(px(5.0), px(5.0)), Modifiers::none());
    redraw(cx);
    assert_eq!(
        &*log.borrow(),
        &["action".to_string(), "untargeted LightDismiss".to_string()]
    );
    assert!(bounds(cx, "ActionButton").is_none());
}
