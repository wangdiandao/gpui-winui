#![cfg(feature = "test-support")]

use std::{
    cell::RefCell,
    f32::consts::{FRAC_PI_2, TAU},
    rc::Rc,
    time::Duration,
};

use gpui::{
    AppContext as _, Context, ElementId, Entity, IntoElement, ParentElement as _, Render, Role,
    SharedString, Styled, TestAppContext, Window, WindowOptions, div, px,
};
use gpui_base::Button as BaseButton;
use gpui_winui_components::{
    feedback::{ProgressBar, ProgressRing, ProgressState, ToolTip},
    navigation::{Pivot, PivotItem, SelectorBar, SelectorBarItem},
    surfaces::{
        ExpandDirection, Expander, ScrollBar, ScrollViewer, SplitView, SplitViewDisplayMode,
        SplitViewPanePlacement,
    },
};
use gpui_winui_foundation::{
    Direction, ReduceMotionPreference, ThemeScope, TooltipPlacement, WinUiRoot, WinUiTheme,
    set_reduce_motion_preference, test::TestWindowExt as _,
};

fn child_id(root: &'static str, suffix: &'static str) -> ElementId {
    (ElementId::from(root), suffix).into()
}

fn nested_id(root: &'static str, kind: &'static str, key: &str) -> ElementId {
    (
        ElementId::from((ElementId::from(root), kind)),
        SharedString::from(key.to_owned()),
    )
        .into()
}

// ---------------------------------------------------------------------------
// 1. ProgressBar & ProgressRing KeyframeTrack unit tests
// ---------------------------------------------------------------------------

#[test]
fn progress_bar_indeterminate_uses_two_bar_staggered_chase_keyframes() {
    // Early phase (25% of 2000ms = 500ms): Bar 1 sweeping mid-track, Bar 2 not yet visible.
    let [b1_early, b2_early] =
        ProgressBar::indeterminate_segments(Duration::from_millis(500), false);
    assert!(
        b1_early.1 - b1_early.0 > 0.25,
        "bar 1 visible early: {b1_early:?}"
    );
    assert!(
        b2_early.1 - b2_early.0 < 0.01,
        "bar 2 idle early: {b2_early:?}"
    );

    // Staggered overlap phase (52% of 2000ms = 1040ms): BOTH bars simultaneously visible & disjoint.
    let [b1_overlap, b2_overlap] =
        ProgressBar::indeterminate_segments(Duration::from_millis(1040), false);
    assert!(
        b1_overlap.1 - b1_overlap.0 > 0.05,
        "bar 1 exiting during overlap: {b1_overlap:?}"
    );
    assert!(
        b2_overlap.1 - b2_overlap.0 > 0.05,
        "bar 2 entering during overlap: {b2_overlap:?}"
    );
    assert!(
        b2_overlap.1 < b1_overlap.0,
        "bar 2 trails behind bar 1: b1={b1_overlap:?}, b2={b2_overlap:?}"
    );

    // Late phase (80% of 2000ms = 1600ms): Bar 1 finished, Bar 2 sweeping track.
    let [b1_late, b2_late] =
        ProgressBar::indeterminate_segments(Duration::from_millis(1600), false);
    assert!(
        b1_late.1 - b1_late.0 < 0.01,
        "bar 1 exited late: {b1_late:?}"
    );
    assert!(
        b2_late.1 - b2_late.0 > 0.20,
        "bar 2 visible late: {b2_late:?}"
    );

    // Periodic wrap at 2000ms matches 0ms seamlessly.
    let at_zero = ProgressBar::indeterminate_segments(Duration::ZERO, false);
    let at_period = ProgressBar::indeterminate_segments(Duration::from_millis(2000), false);
    assert!((at_zero[0].0 - at_period[0].0).abs() < 1e-4);
    assert!((at_zero[1].1 - at_period[1].1).abs() < 1e-4);

    // Reduced motion collapses to a single static centered bar regardless of elapsed time.
    let reduced = ProgressBar::indeterminate_segments(Duration::from_millis(1040), true);
    assert_eq!(reduced, [(0.32, 0.68), (0.0, 0.0)]);
}

#[test]
fn progress_ring_indeterminate_uses_dual_phase_growing_shrinking_arc_keyframes() {
    let (start0, sweep0) = ProgressRing::indeterminate_arc(Duration::ZERO, false);
    let (_start_mid, sweep_mid) =
        ProgressRing::indeterminate_arc(Duration::from_millis(500), false);
    let (_start_peak, sweep_peak) =
        ProgressRing::indeterminate_arc(Duration::from_millis(1000), false);
    let (_start_shrink, sweep_shrink) =
        ProgressRing::indeterminate_arc(Duration::from_millis(1500), false);
    let (start_end, sweep_end) =
        ProgressRing::indeterminate_arc(Duration::from_millis(2000), false);

    // Growing phase (0ms -> 500ms -> 1000ms).
    assert!(sweep0 < sweep_mid && sweep_mid < sweep_peak);
    assert!(
        sweep_peak > TAU * 0.65,
        "peak sweep grows wide: {sweep_peak}"
    );
    // Shrinking phase (1000ms -> 1500ms -> 2000ms).
    assert!(sweep_peak > sweep_shrink && sweep_shrink > sweep_end);
    // Seamless periodic wrap.
    assert!((start0 - start_end).abs() < 1e-4);
    assert!((sweep0 - sweep_end).abs() < 1e-4);

    // Reduced motion holds static 35% sweep at 12 o'clock.
    let (r_start, r_sweep) = ProgressRing::indeterminate_arc(Duration::from_millis(1000), true);
    assert_eq!(r_start, -FRAC_PI_2);
    assert!((r_sweep - TAU * 0.35).abs() < 1e-5);
}

#[test]
fn scrollbar_expand_metrics_interpolate_from_2_epx_indicator_to_12_epx_track() {
    let (track0, thumb0, rad0) = ScrollBar::expand_metrics(0.0);
    assert_eq!(track0, px(2.0));
    assert_eq!(thumb0, px(2.0));
    assert_eq!(rad0, px(1.0));

    let (track_mid, thumb_mid, rad_mid) = ScrollBar::expand_metrics(0.5);
    assert_eq!(track_mid, px(7.0));
    assert_eq!(thumb_mid, px(4.0));
    assert_eq!(rad_mid, px(2.0));

    let (track1, thumb1, rad1) = ScrollBar::expand_metrics(1.0);
    assert_eq!(track1, px(12.0));
    assert_eq!(thumb1, px(6.0));
    assert_eq!(rad1, px(3.0));

    // Non-finite and out-of-range values clamp safely.
    assert_eq!(
        ScrollBar::expand_metrics(f32::NAN),
        (px(2.0), px(2.0), px(1.0))
    );
    assert_eq!(ScrollBar::expand_metrics(2.5), (px(12.0), px(6.0), px(3.0)));
}

// ---------------------------------------------------------------------------
// 2. ProgressBar / ProgressRing / ToolTip live GPUI motion tests
// ---------------------------------------------------------------------------

struct ProgressMotionHarness {
    bar_state: ProgressState,
    ring_state: ProgressState,
    tooltip_open: bool,
}

impl Render for ProgressMotionHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p(px(24.0))
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(
                ProgressBar::new("motion-bar")
                    .state(self.bar_state)
                    .width(px(240.0))
                    .accessibility_label("Upload Progress"),
            )
            .child(
                ProgressRing::new("motion-ring")
                    .state(self.ring_state)
                    .size(px(36.0))
                    .accessibility_label("Sync Progress"),
            )
            .child(
                ToolTip::new(
                    "motion-tip",
                    BaseButton::new("motion-tip-trigger")
                        .w(px(100.0))
                        .h(px(32.0))
                        .child("Hover me"),
                )
                .text("Acrylic popup tooltip")
                .placement(TooltipPlacement::Bottom)
                .open(self.tooltip_open),
            )
    }
}

#[gpui::test]
fn progress_determinate_interpolation_states_and_tooltip_popup_transition(cx: &mut TestAppContext) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light(), cx);
        set_reduce_motion_preference(ReduceMotionPreference::Allow, cx);
    });

    let view_slot: Rc<RefCell<Option<Entity<ProgressMotionHarness>>>> = Rc::new(RefCell::new(None));
    let view_slot_clone = view_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let entity = cx.new(|_| ProgressMotionHarness {
                    bar_state: ProgressState::Determinate(0.2),
                    ring_state: ProgressState::Determinate(0.25),
                    tooltip_open: false,
                });
                *view_slot_clone.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let view = view_slot.borrow().clone().unwrap();

        // Update determinate values -> triggers smooth RetargetTransition interpolation.
        view.update(cx, |v, cx| {
            v.bar_state = ProgressState::Determinate(0.8);
            v.ring_state = ProgressState::Determinate(0.75);
            v.tooltip_open = true;
            cx.notify();
        });
        window.render_frame(cx);
        window.render_frame(cx);
        assert!(window.try_find(child_id("motion-tip", "popup")).is_some());

        // Indeterminate 2-bar & dual-chase ring render cleanly across frames.
        view.update(cx, |v, cx| {
            v.bar_state = ProgressState::Indeterminate;
            v.ring_state = ProgressState::Indeterminate;
            cx.notify();
        });
        window.render_frame(cx);
        window.render_frame(cx);

        // Paused and Error states settle immediately without spinning frames.
        for state in [ProgressState::Paused, ProgressState::Error] {
            view.update(cx, |v, cx| {
                v.bar_state = state;
                v.ring_state = state;
                cx.notify();
            });
            window.render_frame(cx);
        }

        // Reduced motion snaps determinate and indeterminate cleanly.
        set_reduce_motion_preference(ReduceMotionPreference::Reduce, cx);
        view.update(cx, |v, cx| {
            v.bar_state = ProgressState::Determinate(1.0);
            v.ring_state = ProgressState::Indeterminate;
            v.tooltip_open = false;
            cx.notify();
        });
        window.render_frame(cx);
        assert!(window.try_find(child_id("motion-tip", "popup")).is_none());
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// 3. Expander, SplitView, ScrollViewer & SelectorBar/Pivot motion tests
// ---------------------------------------------------------------------------

struct SurfaceMotionHarness {
    expanded: bool,
    expand_dir: ExpandDirection,
    split_mode: SplitViewDisplayMode,
    split_open: bool,
    selector_key: SharedString,
    pivot_key: SharedString,
    rtl: bool,
    dismiss_count: Rc<RefCell<usize>>,
    inner_clicks: Rc<RefCell<usize>>,
}

impl Render for SurfaceMotionHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let e_exp = cx.entity();
        let e_sel = cx.entity();
        let e_piv = cx.entity();
        let e_dismiss = cx.entity();
        let dismiss_count = self.dismiss_count.clone();
        let inner_clicks = self.inner_clicks.clone();

        let body = div()
            .size_full()
            .p(px(12.0))
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                Expander::new("motion-expander")
                    .title("Advanced Motion")
                    .subtitle("250 ms reveal + chevron rotation")
                    .expand_direction(self.expand_dir)
                    .expanded(self.expanded)
                    .on_change(move |next, _, cx| {
                        e_exp.update(cx, |this, cx| {
                            this.expanded = next;
                            cx.notify();
                        });
                    })
                    .content(div().child("Expanded details")),
            )
            .child(
                SplitView::new("motion-split")
                    .h(px(140.0))
                    .display_mode(self.split_mode)
                    .pane_placement(SplitViewPanePlacement::Start)
                    .open(self.split_open)
                    .open_pane_length(px(180.0))
                    .compact_pane_length(px(44.0))
                    .on_dismiss(move |_, cx| {
                        *dismiss_count.borrow_mut() += 1;
                        e_dismiss.update(cx, |this, cx| {
                            this.split_open = false;
                            cx.notify();
                        });
                    })
                    .pane(div().p(px(8.0)).child("Split Pane"))
                    .content(div().p(px(8.0)).child("Split Content")),
            )
            .child(
                ScrollViewer::new("motion-scroll")
                    .h(px(90.0))
                    .w(px(240.0))
                    .child(
                        div().h(px(280.0)).p(px(8.0)).child(
                            BaseButton::new("scroll-inner-btn")
                                .w(px(100.0))
                                .h(px(28.0))
                                .on_click(move |_, _, _| {
                                    *inner_clicks.borrow_mut() += 1;
                                })
                                .child("Inside Scroll"),
                        ),
                    ),
            )
            .child(
                SelectorBar::new("motion-selector")
                    .selected_key(self.selector_key.clone())
                    .item(SelectorBarItem::new("a", "Alpha"))
                    .item(SelectorBarItem::new("b", "Beta"))
                    .on_select(move |key, _, cx| {
                        let key = key.clone();
                        e_sel.update(cx, |this, cx| {
                            this.selector_key = key;
                            cx.notify();
                        });
                    }),
            )
            .child(
                Pivot::new("motion-pivot")
                    .selected_key(self.pivot_key.clone())
                    .item(PivotItem::new("p1", "Overview"))
                    .item(PivotItem::new("p2", "Details"))
                    .on_select(move |key, _, cx| {
                        let key = key.clone();
                        e_piv.update(cx, |this, cx| {
                            this.pivot_key = key;
                            cx.notify();
                        });
                    }),
            );

        if self.rtl {
            ThemeScope::new(body)
                .direction(Direction::Rtl)
                .into_any_element()
        } else {
            body.into_any_element()
        }
    }
}

#[gpui::test]
fn expander_split_view_scroll_viewer_and_pill_transitions(cx: &mut TestAppContext) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light(), cx);
        set_reduce_motion_preference(ReduceMotionPreference::Allow, cx);
    });

    let dismiss_count = Rc::new(RefCell::new(0));
    let inner_clicks = Rc::new(RefCell::new(0));
    let view_slot: Rc<RefCell<Option<Entity<SurfaceMotionHarness>>>> = Rc::new(RefCell::new(None));
    let view_slot_clone = view_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, {
                let dismiss_count = dismiss_count.clone();
                let inner_clicks = inner_clicks.clone();
                move |_, cx| {
                    let entity = cx.new(|_| SurfaceMotionHarness {
                        expanded: false,
                        expand_dir: ExpandDirection::Down,
                        split_mode: SplitViewDisplayMode::Inline,
                        split_open: true,
                        selector_key: SharedString::from("a"),
                        pivot_key: SharedString::from("p1"),
                        rtl: false,
                        dismiss_count,
                        inner_clicks,
                    });
                    *view_slot_clone.borrow_mut() = Some(entity.clone());
                    entity
                }
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let view = view_slot.borrow().clone().unwrap();

        // Expander toggles open and animates reveal + chevron rotation.
        assert_eq!(window.find("motion-expander").expanded(), Some(false));
        window.click("motion-expander", cx);
        window.render_frame(cx);
        window.render_frame(cx);
        assert_eq!(window.find("motion-expander").expanded(), Some(true));

        // ScrollBar hover observer does not occlude inner clickable elements in ScrollViewer.
        window.click("scroll-inner-btn", cx);
        assert_eq!(*inner_clicks.borrow(), 1);

        // SelectorBar and Pivot animate PointToPoint pill glide under normal motion.
        window.click(nested_id("motion-selector", "item", "b"), cx);
        window.click(nested_id("motion-pivot", "header", "p2"), cx);
        window.render_frame(cx);
        window.render_frame(cx);
        assert_eq!(
            window
                .find(nested_id("motion-selector", "item", "b"))
                .selected(),
            Some(true)
        );
        assert_eq!(
            window
                .find(nested_id("motion-pivot", "header", "p2"))
                .selected(),
            Some(true)
        );

        // SplitView Inline close animates width cleanly; Overlay scrim dismisses on click.
        view.update(cx, |v, cx| {
            v.split_open = false;
            cx.notify();
        });
        window.render_frame(cx);
        window.render_frame(cx);

        set_reduce_motion_preference(ReduceMotionPreference::Reduce, cx);
        view.update(cx, |v, cx| {
            v.split_mode = SplitViewDisplayMode::Overlay;
            v.split_open = true;
            v.expand_dir = ExpandDirection::Up;
            v.rtl = true;
            cx.notify();
        });
        window.render_frame(cx);
        let scrim = window.find(child_id("motion-split", "scrim"));
        assert_eq!(scrim.role(), Some(Role::Button));
        window.click(child_id("motion-split", "scrim"), cx);
        window.render_frame(cx);
        assert_eq!(*dismiss_count.borrow(), 1);
        assert!(window.try_find(child_id("motion-split", "scrim")).is_none());

        // CompactOverlay mode renders cleanly in RTL and reduced motion.
        view.update(cx, |v, cx| {
            v.split_mode = SplitViewDisplayMode::CompactOverlay;
            v.split_open = true;
            cx.notify();
        });
        window.render_frame(cx);
        assert!(window.try_find(child_id("motion-split", "pane")).is_some());
    })
    .unwrap();
}
