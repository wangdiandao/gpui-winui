use std::{cell::RefCell, rc::Rc, time::Duration};

use gpui::{
    AppContext as _, Bounds, Context, Entity, IntoElement, ParentElement as _, Render,
    SharedString, Styled, TestAppContext, Window, WindowOptions, div, point, px, size,
};
use gpui_winui_foundation::{
    AddDeleteThemeTransition, ConnectedAnimationConfig, ConnectedAnimationService,
    ContentThemeTransition, Direction, EasingCurve, ElementSoundKind, ElementSoundPlayer,
    ElementSoundPlayerState, ElementSpatialAudioMode, ElevationLevel, EntranceThemeTransition,
    Instant, KeyframeTrack, MotionDuration, MotionKeyframe, MotionStatus, PageTransition,
    PageTransitionFrame, PageTransitionKind, PopupThemeTransition, ReduceMotionPreference,
    RepositionThemeTransition, RepositionTransitionState, RetargetTransition, SoundPlaybackEvent,
    SoundSettings, SpringSpec, SpringTransition, ThemeScope, TooltipPlacement, WinUiRoot,
    WinUiTheme, animate_spring_with_status, sample_easing, sample_page_transition,
    sample_reposition_transition, set_reduce_motion_preference, set_winui_theme,
    test::TestWindowExt as _, with_add_delete_transition, with_content_transition,
    with_entrance_transition, with_page_transition, with_popup_transition,
    with_reposition_transition,
};

#[test]
fn spring_transition_converges_retargets_with_velocity_and_honors_reduced_motion() {
    let t0 = Instant::now();

    // 1. Standard presets (underdamped), critically damped, and overdamped all converge cleanly.
    let specs = [
        SpringSpec::SNAPPY,
        SpringSpec::DEFAULT,
        SpringSpec::GENTLE,
        SpringSpec::new(400.0, 40.0, 1.0), // critically damped (zeta = 1.0)
        SpringSpec::new(200.0, 50.0, 1.0), // overdamped (zeta > 1.0)
    ];
    for spec in specs {
        let mut spring = SpringTransition::settled(0.0, spec);
        spring.animate_to(100.0, t0, false);
        assert!(spring.is_animating());

        let mut now = t0;
        let mut settled = false;
        for _ in 0..300 {
            now += Duration::from_millis(16);
            let (_, running) = spring.sample(now, false);
            if !running {
                settled = true;
                break;
            }
        }
        assert!(settled, "spring {spec:?} must settle within 4.8s");
        assert_eq!(spring.value(), 100.0);
        assert_eq!(spring.velocity(), 0.0);
    }

    // 2. Live retargeting preserves velocity across mid-flight target change.
    let mut spring = SpringTransition::settled(0.0, SpringSpec::DEFAULT);
    spring.animate_to(100.0, t0, false);
    let (mid_val, running) = spring.sample(t0 + Duration::from_millis(60), false);
    assert!(running);
    assert!(mid_val > 0.0 && mid_val < 100.0);
    let vel_before_retarget = spring.velocity();
    assert!(
        vel_before_retarget > 10.0,
        "expected strong positive velocity mid-flight, got {vel_before_retarget}"
    );

    // Reverse target back to 0.0 at t0 + 60ms: velocity must be preserved at the retarget instant.
    spring.animate_to(0.0, t0 + Duration::from_millis(60), false);
    assert!((spring.velocity() - vel_before_retarget).abs() < 1e-3);
    assert_eq!(spring.target(), 0.0);

    // Because of positive momentum, immediately after retargeting it moves slightly past mid_val before turning around.
    let (after_tiny_step, still_running) = spring.step_dt(Duration::from_millis(8), false);
    assert!(still_running);
    assert!(
        after_tiny_step > mid_val,
        "momentum should carry spring slightly forward ({after_tiny_step} > {mid_val}) before reversing"
    );

    // Eventually converges smoothly to 0.0.
    let (final_val, still_running) = spring.step_dt(Duration::from_secs(5), false);
    assert!(!still_running);
    assert_eq!(final_val, 0.0);
    assert_eq!(spring.velocity(), 0.0);

    // 3. Reduced motion snaps immediately both on start and mid-flight.
    let mut reduced_spring = SpringTransition::settled(0.0, SpringSpec::SNAPPY);
    reduced_spring.animate_to(50.0, t0, true);
    assert!(!reduced_spring.is_animating());
    assert_eq!(reduced_spring.value(), 50.0);

    reduced_spring.animate_to(100.0, t0, false);
    assert!(reduced_spring.is_animating());
    let (snapped, running) = reduced_spring.sample(t0 + Duration::from_millis(16), true);
    assert!(!running);
    assert_eq!(snapped, 100.0);
    assert_eq!(reduced_spring.velocity(), 0.0);
}

#[test]
fn retarget_transition_and_easing_support_all_winui_curves() {
    let t0 = Instant::now();
    let curves = [
        EasingCurve::FastOutSlowIn,
        EasingCurve::SlowOutFastIn,
        EasingCurve::PointToPoint,
        EasingCurve::Gravity,
        EasingCurve::Linear,
    ];

    for curve in curves {
        assert_eq!(sample_easing(curve, 0.0), 0.0);
        assert_eq!(sample_easing(curve, 1.0), 1.0);
        let mid = sample_easing(curve, 0.5);
        assert!(mid.is_finite() && (0.0..=1.0).contains(&mid));

        let mut rt = RetargetTransition::settled(0.0);
        rt.animate_curve(1.0, MotionDuration::Fast, curve, t0, false);
        assert!(rt.is_animating());
        let (v_mid, running) = rt.sample(t0 + Duration::from_millis(83), false);
        assert!(running);
        assert!(v_mid > 0.0 && v_mid < 1.0, "curve {curve:?} mid={v_mid}");
        let (v_end, running) = rt.sample(t0 + Duration::from_millis(167), false);
        assert!(!running);
        assert_eq!(v_end, 1.0);
    }

    // Semantic curve shape invariants.
    assert!(sample_easing(EasingCurve::FastOutSlowIn, 0.5) > 0.5);
    assert!(sample_easing(EasingCurve::SlowOutFastIn, 0.5) < 0.5);
    assert!(sample_easing(EasingCurve::Gravity, 0.5) < 0.5);
    assert!((sample_easing(EasingCurve::Linear, 0.5) - 0.5).abs() < 1e-5);
    // PointToPoint starts slowly (x1=0.55, y1=0.55) then decelerates smoothly (x2=0.0, y2=1.0).
    let p2p_mid = sample_easing(EasingCurve::PointToPoint, 0.5);
    assert!(p2p_mid > 0.55 && p2p_mid < 0.95);
}

#[test]
fn keyframe_track_handles_multi_stop_progress_curves_loops_and_reduced_motion() {
    // Empty track is safe.
    let empty = KeyframeTrack::default();
    assert!(empty.is_empty());
    assert_eq!(empty.sample(0.5), 0.0);

    // Unsorted stops get normalized and sorted; duplicate `at` models instantaneous bar reset.
    let track = KeyframeTrack::new([
        MotionKeyframe::linear(1.0, 1.0),
        MotionKeyframe::with_curve(0.5, 1.0, EasingCurve::FastOutSlowIn),
        MotionKeyframe::linear(0.0, 0.0),
        MotionKeyframe::linear(0.5, 0.0),
    ]);
    assert_eq!(track.len(), 4);
    assert_eq!(track.sample(-0.5), 0.0);
    assert_eq!(track.sample(0.0), 0.0);
    // First half uses FastOutSlowIn so midpoint at t=0.25 (local 0.5) is > 0.5.
    let q1 = track.sample(0.25);
    assert!(q1 > 0.5 && q1 < 1.0, "expected eased first half, got {q1}");
    // Exactly at 0.5 arrives at 1.0 before step reset.
    assert_eq!(track.sample(0.5), 1.0);
    // Second half ramps linearly from 0.0 to 1.0, so t=0.75 -> 0.5.
    assert!((track.sample(0.75) - 0.5).abs() < 1e-5);
    assert_eq!(track.sample(1.0), 1.0);
    assert_eq!(track.sample(2.0), 1.0);

    // Looping wraps cleanly across multiple periods.
    let period = Duration::from_millis(2000);
    let wrapped = track.sample_loop(Duration::from_millis(5500), period); // 1500ms / 2000ms = 0.75
    assert!((wrapped - 0.5).abs() < 1e-4);

    // One-shot respects reduced_motion.
    assert_eq!(
        track.sample_at(
            Duration::from_millis(200),
            Duration::from_millis(1000),
            true
        ),
        1.0
    );
}

#[test]
fn page_transitions_cover_all_four_kinds_rtl_slide_and_reduced_motion() {
    // 1. DrillIn: scale 0.95 -> 1.0, opacity 0 -> 1, zero offset.
    let drill = PageTransition::drill_in();
    let start = drill.evaluate(Duration::ZERO, Direction::Ltr, false);
    assert!(start.is_running());
    assert_eq!(start.opacity, 0.0);
    assert!((start.scale - 0.95).abs() < 1e-5);
    assert_eq!(start.offset, point(px(0.0), px(0.0)));

    let mid = drill.evaluate(Duration::from_millis(100), Direction::Ltr, false);
    assert!(mid.is_running());
    assert!(mid.opacity > 0.0 && mid.opacity < 1.0);
    assert!(mid.scale > 0.95 && mid.scale < 1.0);

    let end = drill.evaluate(Duration::from_millis(250), Direction::Ltr, false);
    assert!(end.is_settled());
    assert_eq!(end.opacity, 1.0);
    assert_eq!(end.scale, 1.0);

    // 2. Entrance: vertical slide +40 -> 0, opacity 0 -> 1, scale 1.0.
    let entrance = PageTransition::entrance();
    let e0 = entrance.evaluate(Duration::ZERO, Direction::Ltr, false);
    assert_eq!(e0.offset, point(px(0.0), px(40.0)));
    assert_eq!(e0.opacity, 0.0);
    assert_eq!(e0.scale, 1.0);
    let e_end = entrance.evaluate(Duration::from_millis(250), Direction::Ltr, false);
    assert!(e_end.is_settled());
    assert_eq!(e_end.offset, point(px(0.0), px(0.0)));

    // 3. Slide: RTL-aware horizontal offset for from_end=true and from_end=false.
    let slide_from_end = PageTransition::slide(true).with_duration(MotionDuration::Fast);
    let ltr_end = slide_from_end.evaluate(Duration::ZERO, Direction::Ltr, false);
    let rtl_end = slide_from_end.evaluate(Duration::ZERO, Direction::Rtl, false);
    assert_eq!(ltr_end.offset, point(px(48.0), px(0.0)));
    assert_eq!(rtl_end.offset, point(px(-48.0), px(0.0)));

    let slide_from_start = PageTransition::slide(false);
    let ltr_start = slide_from_start.evaluate(Duration::ZERO, Direction::Ltr, false);
    let rtl_start = slide_from_start.evaluate(Duration::ZERO, Direction::Rtl, false);
    assert_eq!(ltr_start.offset, point(px(-48.0), px(0.0)));
    assert_eq!(rtl_start.offset, point(px(48.0), px(0.0)));

    // Fast override settles at 167ms.
    assert!(
        slide_from_end
            .evaluate(Duration::from_millis(167), Direction::Ltr, false)
            .is_settled()
    );

    // 4. Suppress settles immediately even at elapsed=0.
    let suppress = PageTransition::suppress();
    let s0 = suppress.evaluate(Duration::ZERO, Direction::Ltr, false);
    assert!(s0.is_settled());
    assert_eq!(s0.opacity, 1.0);
    assert_eq!(s0.offset, point(px(0.0), px(0.0)));

    // 5. Reduced motion immediately settles every PageTransitionKind.
    for kind in [
        PageTransitionKind::DrillIn,
        PageTransitionKind::Entrance,
        PageTransitionKind::Slide,
        PageTransitionKind::Suppress,
    ] {
        let frame = PageTransition::from_kind(kind).evaluate(Duration::ZERO, Direction::Rtl, true);
        assert!(frame.is_settled());
        assert_eq!(frame.opacity, 1.0);
        assert_eq!(frame.scale, 1.0);
        assert_eq!(frame.offset, point(px(0.0), px(0.0)));
    }
}

#[test]
fn all_five_theme_transitions_evaluate_accurately_with_rtl_and_reduced_motion() {
    // 1. EntranceThemeTransition (with stagger + RTL horizontal offset).
    let entrance = EntranceThemeTransition::new()
        .with_offsets(20.0, 28.0)
        .with_stagger(true, 2)
        .with_stagger_delay(Duration::from_millis(30));
    // During stagger wait (elapsed 40ms < 60ms), remains at initial offset and opacity 0.
    let waiting_ltr = entrance.evaluate(Duration::from_millis(40), Direction::Ltr, false);
    let waiting_rtl = entrance.evaluate(Duration::from_millis(40), Direction::Rtl, false);
    assert!(waiting_ltr.is_running());
    assert_eq!(waiting_ltr.opacity, 0.0);
    assert_eq!(waiting_ltr.offset, point(px(20.0), px(28.0)));
    assert_eq!(waiting_rtl.offset, point(px(-20.0), px(28.0)));
    // Settles at delay (60ms) + 250ms = 310ms.
    let done = entrance.evaluate(Duration::from_millis(310), Direction::Ltr, false);
    assert!(done.is_settled());
    assert_eq!(done.opacity, 1.0);
    assert_eq!(done.offset, point(px(0.0), px(0.0)));
    // Reduced motion ignores stagger and settles immediately.
    let reduced = entrance.evaluate(Duration::ZERO, Direction::Ltr, true);
    assert!(reduced.is_settled());
    assert_eq!(reduced.opacity, 1.0);

    // 2. ContentThemeTransition (167ms Fast, RTL horizontal offset).
    let content = ContentThemeTransition::new().with_offsets(16.0, 20.0);
    let c0_rtl = content.evaluate(Duration::ZERO, Direction::Rtl, false);
    assert!(c0_rtl.is_running());
    assert_eq!(c0_rtl.offset, point(px(-16.0), px(20.0)));
    let c_end = content.evaluate(Duration::from_millis(167), Direction::Rtl, false);
    assert!(c_end.is_settled());
    assert_eq!(c_end.opacity, 1.0);

    // 3. PopupThemeTransition (enter 167ms, exit 83ms, placement + RTL).
    let popup_enter = PopupThemeTransition::from_placement(TooltipPlacement::Start);
    let p_ltr = popup_enter.evaluate(Duration::ZERO, Direction::Ltr, false);
    let p_rtl = popup_enter.evaluate(Duration::ZERO, Direction::Rtl, false);
    assert_eq!(p_ltr.offset, point(px(12.0), px(0.0)));
    assert_eq!(p_rtl.offset, point(px(-12.0), px(0.0)));
    assert!((p_ltr.scale - 0.96).abs() < 1e-5);
    assert!(
        popup_enter
            .evaluate(Duration::from_millis(167), Direction::Ltr, false)
            .is_settled()
    );

    let popup_exit =
        PopupThemeTransition::from_placement(TooltipPlacement::Top).with_entering(false);
    let px0 = popup_exit.evaluate(Duration::ZERO, Direction::Ltr, false);
    assert!(px0.is_running());
    assert_eq!(px0.opacity, 1.0);
    let px_end = popup_exit.evaluate(Duration::from_millis(83), Direction::Ltr, false);
    assert!(px_end.is_settled());
    assert_eq!(px_end.opacity, 0.0);
    let px_reduced = popup_exit.evaluate(Duration::ZERO, Direction::Ltr, true);
    assert!(px_reduced.is_settled());
    assert_eq!(px_reduced.opacity, 0.0);

    // 4. RepositionThemeTransition (250ms PointToPoint) + stateful tracker.
    let repo =
        RepositionThemeTransition::between(point(px(10.0), px(20.0)), point(px(110.0), px(70.0)));
    let r0 = repo.evaluate(Duration::ZERO, false);
    assert!(r0.is_running());
    assert_eq!(r0.offset, point(px(-100.0), px(-50.0)));
    assert_eq!(r0.opacity, 1.0);
    let r_mid = repo.evaluate(Duration::from_millis(125), false);
    assert!(r_mid.is_running());
    assert!(f32::from(r_mid.offset.x) > -100.0 && f32::from(r_mid.offset.x) < 0.0);
    let r_end = repo.evaluate(Duration::from_millis(250), false);
    assert!(r_end.is_settled());
    assert_eq!(r_end.offset, point(px(0.0), px(0.0)));
    let r_reduced = repo.evaluate(Duration::ZERO, true);
    assert!(r_reduced.is_settled());
    assert_eq!(r_reduced.offset, point(px(0.0), px(0.0)));

    let t0 = Instant::now();
    let mut state = RepositionTransitionState::settled(point(px(0.0), px(0.0)));
    let f0 = state.sample(point(px(0.0), px(0.0)), t0, false);
    assert!(f0.is_settled());
    let f_move = state.sample(
        point(px(100.0), px(0.0)),
        t0 + Duration::from_millis(10),
        false,
    );
    assert!(f_move.is_running());
    assert_eq!(f_move.offset, point(px(-100.0), px(0.0)));
    let f_done = state.sample(
        point(px(100.0), px(0.0)),
        t0 + Duration::from_millis(260),
        false,
    );
    assert!(f_done.is_settled());
    assert_eq!(f_done.offset, point(px(0.0), px(0.0)));

    // 5. AddDeleteThemeTransition (Add & Delete, 167ms, RTL & reduced motion).
    let add = AddDeleteThemeTransition::add().with_horizontal_offset(10.0);
    let a0 = add.evaluate(Duration::ZERO, Direction::Rtl, false);
    assert!(a0.is_running());
    assert_eq!(a0.opacity, 0.0);
    assert!((a0.scale - 0.92).abs() < 1e-5);
    assert_eq!(a0.offset, point(px(-10.0), px(12.0)));
    let a_end = add.evaluate(Duration::from_millis(167), Direction::Rtl, false);
    assert!(a_end.is_settled());
    assert_eq!(a_end.opacity, 1.0);
    assert_eq!(a_end.scale, 1.0);

    let del = AddDeleteThemeTransition::delete();
    let d0 = del.evaluate(Duration::ZERO, Direction::Ltr, false);
    assert!(d0.is_running());
    assert_eq!(d0.opacity, 1.0);
    let d_end = del.evaluate(Duration::from_millis(167), Direction::Ltr, false);
    assert!(d_end.is_settled());
    assert_eq!(d_end.opacity, 0.0);
    let d_reduced = del.evaluate(Duration::ZERO, Direction::Ltr, true);
    assert!(d_reduced.is_settled());
    assert_eq!(d_reduced.opacity, 0.0);
}

#[test]
fn connected_animation_service_lifecycle_configs_cancel_and_reduced_motion() {
    let t0 = Instant::now();
    let src = Bounds::new(point(px(20.0), px(40.0)), size(px(80.0), px(80.0)));
    let dst = Bounds::new(point(px(300.0), px(120.0)), size(px(240.0), px(180.0)));

    let mut service = ConnectedAnimationService::new();

    // 1. Gravity config with shadow: prepare -> try_start -> mid sample -> complete -> None.
    service.prepare_to_animate("hero", src, t0);
    assert!(service.has_prepared("hero"));
    assert!(!service.is_animating("hero"));

    let f0 = service
        .try_start("hero", dst, t0 + Duration::from_millis(10), false)
        .expect("prepared hero animation should start");
    assert!(!service.has_prepared("hero"));
    assert!(service.is_animating("hero"));
    assert!(f0.is_running());
    assert_eq!(f0.bounds, src);
    assert_eq!(f0.source_opacity, 1.0);
    assert_eq!(f0.destination_opacity, 0.0);
    assert_eq!(f0.elevation, Some(ElevationLevel::Card));

    // Mid-flight at 50% of Slow (367ms): bounds interpolated, crossfade active, gravity dip active.
    let mid = service
        .sample("hero", t0 + Duration::from_millis(10 + 183), false)
        .expect("active animation should sample");
    assert!(mid.is_running());
    assert!(mid.bounds.origin.x > src.origin.x && mid.bounds.origin.x < dst.origin.x);
    assert!(mid.bounds.size.width > src.size.width && mid.bounds.size.width < dst.size.width);
    assert!(mid.source_opacity > 0.0 && mid.source_opacity < 1.0);
    assert!(mid.destination_opacity > 0.0 && mid.destination_opacity < 1.0);
    assert_eq!(mid.elevation, Some(ElevationLevel::Card));

    // Completion at 367ms removes active animation and settles on exact destination bounds.
    let done = service
        .sample("hero", t0 + Duration::from_millis(10 + 367), false)
        .expect("completing sample returns final frame");
    assert_eq!(done.status, MotionStatus::Finished);
    assert_eq!(done.bounds, dst);
    assert_eq!(done.source_opacity, 0.0);
    assert_eq!(done.destination_opacity, 1.0);
    assert_eq!(done.elevation, None);
    assert!(!service.is_animating("hero"));
    assert!(
        service
            .sample("hero", t0 + Duration::from_millis(500), false)
            .is_none()
    );

    // 2. Direct (167ms) & Basic (250ms) configs have no flight shadow and exact durations.
    service.prepare_with_config("direct", src, ConnectedAnimationConfig::direct(), t0);
    let d0 = service.try_start("direct", dst, t0, false).unwrap();
    assert_eq!(d0.elevation, None);
    assert!(
        service
            .sample("direct", t0 + Duration::from_millis(167), false)
            .unwrap()
            .is_settled()
    );

    service.prepare_with_config("basic", src, ConnectedAnimationConfig::basic(), t0);
    let b0 = service.try_start("basic", dst, t0, false).unwrap();
    assert_eq!(b0.elevation, None);
    assert!(
        service
            .sample("basic", t0 + Duration::from_millis(167), false)
            .unwrap()
            .is_running()
    );
    assert!(
        service
            .sample("basic", t0 + Duration::from_millis(250), false)
            .unwrap()
            .is_settled()
    );

    // 3. Cancel works on both prepared and active animations.
    service.prepare_to_animate("cancel-prep", src, t0);
    assert!(service.cancel("cancel-prep"));
    assert!(!service.has_prepared("cancel-prep"));
    assert!(service.try_start("cancel-prep", dst, t0, false).is_none());

    service.prepare_to_animate("cancel-active", src, t0);
    assert!(service.try_start("cancel-active", dst, t0, false).is_some());
    assert!(service.cancel("cancel-active"));
    assert!(!service.is_animating("cancel-active"));
    assert!(!service.cancel("cancel-active"));

    // 4. Reduced motion completes immediately on try_start without keeping active state.
    service.prepare_to_animate("reduced", src, t0);
    let rf = service
        .try_start("reduced", dst, t0, true)
        .expect("reduced motion still returns final frame");
    assert!(rf.is_settled());
    assert_eq!(rf.bounds, dst);
    assert!(!service.is_animating("reduced"));

    // 5. Stale prepare expiration.
    service.prepare_to_animate("stale", src, t0);
    service.expire_stale(t0 + Duration::from_secs(10), Duration::from_secs(5));
    assert!(!service.has_prepared("stale"));
}

struct MotionEngineProbe {
    route_key: SharedString,
    spring_target: f32,
    repo_pos: gpui::Point<gpui::Pixels>,
    popup_open: bool,
    last_spring: Rc<RefCell<Option<(f32, MotionStatus)>>>,
    last_page: Rc<RefCell<Option<PageTransitionFrame>>>,
    last_repo_dx: Rc<RefCell<f32>>,
}

impl Render for MotionEngineProbe {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let spring = animate_spring_with_status(
            "probe-spring",
            self.spring_target,
            SpringSpec::SNAPPY,
            window,
            cx,
        );
        *self.last_spring.borrow_mut() = Some((spring.value, spring.status));

        let page_frame = sample_page_transition(
            "probe-page-sample",
            self.route_key.clone(),
            PageTransition::slide(true).with_duration(MotionDuration::Fast),
            true,
            window,
            cx,
        );
        *self.last_page.borrow_mut() = Some(page_frame);

        let repo_frame =
            sample_reposition_transition("probe-repo-sample", self.repo_pos, window, cx);
        *self.last_repo_dx.borrow_mut() = f32::from(repo_frame.offset.x);

        div()
            .size_full()
            .child(
                with_page_transition(
                    "probe-page-wrap",
                    self.route_key.clone(),
                    PageTransition::entrance(),
                    div().w_full().child("Page body"),
                )
                .w_full(),
            )
            .child(with_entrance_transition(
                "probe-entrance-wrap",
                EntranceThemeTransition::new(),
                div().child("Entrance"),
            ))
            .child(with_content_transition(
                "probe-content-wrap",
                self.route_key.clone(),
                ContentThemeTransition::new(),
                div().child("Content"),
            ))
            .child(with_popup_transition(
                "probe-popup-wrap",
                PopupThemeTransition::from_placement(TooltipPlacement::Bottom)
                    .with_entering(self.popup_open),
                div().child("Popup"),
            ))
            .child(with_reposition_transition(
                "probe-repo-wrap",
                self.repo_pos,
                div().child("Reposition"),
            ))
            .child(with_add_delete_transition(
                "probe-add-wrap",
                AddDeleteThemeTransition::add(),
                div().child("Added"),
            ))
    }
}

#[gpui::test]
async fn headless_gpui_spring_page_theme_and_connected_transitions(cx: &mut TestAppContext) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light(), cx);
        set_reduce_motion_preference(ReduceMotionPreference::Allow, cx);
    });

    let last_spring = Rc::new(RefCell::new(None));
    let last_page = Rc::new(RefCell::new(None));
    let last_repo_dx = Rc::new(RefCell::new(0.0));
    let view_slot: Rc<RefCell<Option<Entity<MotionEngineProbe>>>> = Rc::new(RefCell::new(None));

    let ls = last_spring.clone();
    let lp = last_page.clone();
    let lr = last_repo_dx.clone();
    let vs = view_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let entity = cx.new(|_| MotionEngineProbe {
                    route_key: SharedString::new_static("home"),
                    spring_target: 0.0,
                    repo_pos: point(px(0.0), px(0.0)),
                    popup_open: true,
                    last_spring: ls,
                    last_page: lp,
                    last_repo_dx: lr,
                });
                *vs.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open window");

    // Initial render: page transition starts running from +48px (LTR slide from_end).
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
    })
    .unwrap();
    let initial_page = last_page.borrow().expect("page sampled");
    assert!(initial_page.is_running());
    assert_eq!(initial_page.offset, point(px(48.0), px(0.0)));

    // Trigger spring, reposition, and route change in RTL mode.
    cx.update(|cx| {
        set_winui_theme(WinUiTheme::light().direction(Direction::Rtl), cx);
    });
    cx.update_window(handle.into(), |_, window, cx| {
        let view = view_slot.borrow().clone().unwrap();
        view.update(cx, |v, cx| {
            v.route_key = SharedString::new_static("settings");
            v.spring_target = 100.0;
            v.repo_pos = point(px(80.0), px(0.0));
            v.popup_open = false;
            cx.notify();
        });
        window.render_frame(cx);
    })
    .unwrap();

    // RTL slide from_end starts from -48px; reposition starts with -80px delta; spring is running.
    let rtl_page = last_page.borrow().expect("rtl page sampled");
    assert!(rtl_page.is_running());
    assert_eq!(rtl_page.offset, point(px(-48.0), px(0.0)));
    assert_eq!(*last_repo_dx.borrow(), -80.0);
    assert!(last_spring.borrow().unwrap().1.is_running());

    // Advance virtual clock past all transition durations and render frames.
    cx.executor().advance_clock(Duration::from_millis(800));
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
    })
    .unwrap();

    let settled_page = last_page.borrow().unwrap();
    assert!(settled_page.is_settled());
    assert_eq!(settled_page.opacity, 1.0);
    assert_eq!(settled_page.offset, point(px(0.0), px(0.0)));
    assert_eq!(*last_repo_dx.borrow(), 0.0);

    // Window-scoped ConnectedAnimationService lifecycle.
    let src = Bounds::new(point(px(10.0), px(20.0)), size(px(50.0), px(50.0)));
    let dst = Bounds::new(point(px(210.0), px(120.0)), size(px(150.0), px(100.0)));
    cx.update_window(handle.into(), |_, window, cx| {
        ConnectedAnimationService::prepare_for_window(
            "card-hero",
            src,
            ConnectedAnimationConfig::gravity(),
            window,
            cx,
        );
        assert!(ConnectedAnimationService::has_prepared_for_window(
            "card-hero",
            window,
            cx
        ));
        let started = ConnectedAnimationService::try_start_for_window("card-hero", dst, window, cx)
            .expect("started window connected animation");
        assert!(started.is_running());
        assert_eq!(started.bounds, src);
        assert!(ConnectedAnimationService::is_animating_for_window(
            "card-hero",
            window,
            cx
        ));
    })
    .unwrap();

    cx.executor().advance_clock(Duration::from_millis(400));
    cx.update_window(handle.into(), |_, window, cx| {
        let finished = ConnectedAnimationService::sample_for_window("card-hero", window, cx)
            .expect("completed sample");
        assert!(finished.is_settled());
        assert_eq!(finished.bounds, dst);
        assert!(!ConnectedAnimationService::is_animating_for_window(
            "card-hero",
            window,
            cx
        ));
    })
    .unwrap();

    // Reduced motion settles spring and window connected animations immediately.
    cx.update(|cx| {
        set_reduce_motion_preference(ReduceMotionPreference::Reduce, cx);
    });
    cx.update_window(handle.into(), |_, window, cx| {
        let view = view_slot.borrow().clone().unwrap();
        view.update(cx, |v, cx| {
            v.spring_target = 0.0;
            v.route_key = SharedString::new_static("about");
            cx.notify();
        });
        window.render_frame(cx);

        ConnectedAnimationService::prepare_for_window(
            "reduced-hero",
            src,
            ConnectedAnimationConfig::gravity(),
            window,
            cx,
        );
        let instant =
            ConnectedAnimationService::try_start_for_window("reduced-hero", dst, window, cx)
                .expect("instant completion");
        assert!(instant.is_settled());
        assert_eq!(instant.bounds, dst);
        assert!(!ConnectedAnimationService::is_animating_for_window(
            "reduced-hero",
            window,
            cx
        ));
    })
    .unwrap();

    assert_eq!(last_spring.borrow().unwrap().0, 0.0);
    assert!(last_spring.borrow().unwrap().1.is_settled());
    assert!(last_page.borrow().unwrap().is_settled());
}

#[gpui::test]
fn element_sound_player_respects_state_volume_theme_sync_and_sink(cx: &mut TestAppContext) {
    let recorded: Rc<RefCell<Vec<SoundPlaybackEvent>>> = Rc::new(RefCell::new(Vec::new()));
    let recorded_sink = recorded.clone();

    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light(), cx);

        // Silent no-op desktop default: Off state, volume 1.0, spatial Off, no sink.
        assert_eq!(ElementSoundPlayer::state(cx), ElementSoundPlayerState::Off);
        assert_eq!(ElementSoundPlayer::volume(cx), 1.0);
        assert_eq!(
            ElementSoundPlayer::spatial_audio_mode(cx),
            ElementSpatialAudioMode::Off
        );
        assert!(!ElementSoundPlayer::play(ElementSoundKind::Invoke, cx));

        // Even with a sink installed, Off and Auto remain silent on desktop.
        ElementSoundPlayer::set_sink(move |event| recorded_sink.borrow_mut().push(event), cx);
        assert!(!ElementSoundPlayer::play(ElementSoundKind::Invoke, cx));

        ElementSoundPlayer::set_state(ElementSoundPlayerState::Auto, cx);
        assert!(!ElementSoundPlayer::play(ElementSoundKind::Focus, cx));
        assert!(recorded.borrow().is_empty());

        // Enabling On with volume > 0 delivers events to the sink for all 7 kinds.
        ElementSoundPlayer::set_state(ElementSoundPlayerState::On, cx);
        ElementSoundPlayer::set_volume(0.65, cx);
        ElementSoundPlayer::set_spatial_audio_mode(ElementSpatialAudioMode::On, cx);
        assert_eq!(ElementSoundPlayer::volume(cx), 0.65);

        for kind in ElementSoundKind::ALL {
            assert!(ElementSoundPlayer::play(kind, cx));
        }
        assert_eq!(recorded.borrow().len(), ElementSoundKind::ALL.len());
        let first = recorded.borrow()[0];
        assert_eq!(first.kind, ElementSoundKind::Focus);
        assert_eq!(first.volume, 0.65);
        assert_eq!(first.spatial_audio_mode, ElementSpatialAudioMode::On);
        assert!(first.spatial_audio_enabled);

        // Zero volume suppresses playback even when State == On; out-of-range / NaN normalize cleanly.
        recorded.borrow_mut().clear();
        ElementSoundPlayer::set_volume(-0.5, cx);
        assert_eq!(ElementSoundPlayer::volume(cx), 0.0);
        assert!(!ElementSoundPlayer::play(ElementSoundKind::Show, cx));
        assert!(recorded.borrow().is_empty());

        ElementSoundPlayer::set_volume(f32::NAN, cx);
        assert_eq!(ElementSoundPlayer::volume(cx), 1.0);
        ElementSoundPlayer::set_volume(2.5, cx);
        assert_eq!(ElementSoundPlayer::volume(cx), 1.0);

        // Updating WinUiTheme::sound automatically syncs ElementSoundPlayer.
        set_winui_theme(
            WinUiTheme::dark().sound(
                SoundSettings::default()
                    .with_state(ElementSoundPlayerState::On)
                    .with_volume(0.4)
                    .with_spatial_audio_mode(ElementSpatialAudioMode::Off),
            ),
            cx,
        );
        assert_eq!(ElementSoundPlayer::state(cx), ElementSoundPlayerState::On);
        assert_eq!(ElementSoundPlayer::volume(cx), 0.4);
        assert_eq!(
            ElementSoundPlayer::spatial_audio_mode(cx),
            ElementSpatialAudioMode::Off
        );
        assert!(ElementSoundPlayer::play(ElementSoundKind::GoBack, cx));
        let last = *recorded.borrow().last().unwrap();
        assert_eq!(last.kind, ElementSoundKind::GoBack);
        assert_eq!(last.volume, 0.4);
        assert!(!last.spatial_audio_enabled);

        // Clearing sink restores silent no-op safely without panicking.
        ElementSoundPlayer::clear_sink(cx);
        assert!(!ElementSoundPlayer::play(ElementSoundKind::Hide, cx));
    });
}

struct ScopedSoundProbe {
    played: Rc<RefCell<bool>>,
}

impl Render for ScopedSoundProbe {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let played = self.played.clone();
        ThemeScope::new(gpui::canvas(
            move |_, window, cx| {
                *played.borrow_mut() =
                    ElementSoundPlayer::play_in_window(ElementSoundKind::Show, window, cx);
            },
            |_, _, _, _| {},
        ))
        .theme(
            WinUiTheme::light().sound(
                SoundSettings::default()
                    .with_state(ElementSoundPlayerState::On)
                    .with_volume(0.8),
            ),
        )
    }
}

#[gpui::test]
fn element_sound_player_in_window_honors_theme_scope_sound_override(cx: &mut TestAppContext) {
    let events: Rc<RefCell<Vec<SoundPlaybackEvent>>> = Rc::new(RefCell::new(Vec::new()));
    let events_sink = events.clone();

    cx.update(|cx| {
        // Global theme has sound Off.
        WinUiRoot::init(WinUiTheme::light(), cx);
        ElementSoundPlayer::set_sink(move |ev| events_sink.borrow_mut().push(ev), cx);
    });

    let played = Rc::new(RefCell::new(false));
    let played_clone = played.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                cx.new(|_| ScopedSoundProbe {
                    played: played_clone,
                })
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        events.borrow_mut().clear();
        window.render_frame(cx);
    })
    .unwrap();

    assert!(*played.borrow());
    let events = events.borrow();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].kind, ElementSoundKind::Show);
    assert_eq!(events[0].volume, 0.8);
}

#[gpui::test]
fn element_sound_player_works_safely_before_winui_root_init(cx: &mut TestAppContext) {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let seen_sink = seen.clone();
    cx.update(|cx| {
        assert_eq!(ElementSoundPlayer::state(cx), ElementSoundPlayerState::Off);
        assert!(!ElementSoundPlayer::play(ElementSoundKind::Invoke, cx));

        ElementSoundPlayer::set_sink(move |ev| seen_sink.borrow_mut().push(ev), cx);
        ElementSoundPlayer::set_state(ElementSoundPlayerState::On, cx);
        ElementSoundPlayer::set_volume(0.5, cx);
        assert!(ElementSoundPlayer::play(ElementSoundKind::MoveNext, cx));
    });
    assert_eq!(seen.borrow().len(), 1);
    assert_eq!(seen.borrow()[0].kind, ElementSoundKind::MoveNext);
    assert_eq!(seen.borrow()[0].volume, 0.5);
}

#[gpui::test]
fn page_transition_container_shifts_observed_bounds_and_cancels_window_connected_animation(
    cx: &mut TestAppContext,
) {
    use gpui::InteractiveElement as _;
    use gpui_winui_foundation::test::TestSupportExt as _;

    struct BoundsProbe;
    impl Render for BoundsProbe {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(with_page_transition(
                "bounds-page",
                "route-a",
                PageTransition::entrance(),
                div()
                    .id("inner-page")
                    .test_support()
                    .w(px(100.0))
                    .h(px(40.0)),
            ))
        }
    }

    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light(), cx);
        set_reduce_motion_preference(ReduceMotionPreference::Allow, cx);
    });
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, |_, cx| {
                cx.new(|_| BoundsProbe)
            })
        })
        .expect("open window");

    let initial_y = cx
        .update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            f32::from(window.find("inner-page").bounds().origin.y)
        })
        .unwrap();

    // Advance clock past Entrance duration (250ms) -> inner-page settles 40px higher.
    cx.executor().advance_clock(Duration::from_millis(300));
    let settled_y = cx
        .update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            let y = f32::from(window.find("inner-page").bounds().origin.y);

            // Also verify cancel_for_window cleans up a prepared window animation.
            let src = Bounds::new(point(px(0.0), px(0.0)), size(px(20.0), px(20.0)));
            ConnectedAnimationService::prepare_for_window(
                "cancel-me",
                src,
                ConnectedAnimationConfig::basic(),
                window,
                cx,
            );
            assert!(ConnectedAnimationService::cancel_for_window(
                "cancel-me",
                window,
                cx
            ));
            assert!(!ConnectedAnimationService::has_prepared_for_window(
                "cancel-me",
                window,
                cx
            ));
            y
        })
        .unwrap();

    assert!(
        (initial_y - settled_y - 40.0).abs() < 1.0,
        "expected Entrance page transition to offset child by ~+40px initially (initial={initial_y}, settled={settled_y})"
    );
}
