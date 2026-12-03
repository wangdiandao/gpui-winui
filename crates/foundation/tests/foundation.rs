use std::{cell::RefCell, rc::Rc, time::Duration};

use gpui::{
    AppContext as _, Context, ElementId, Entity, IntoElement, ParentElement as _, Render, Styled,
    TestAppContext, Window, WindowOptions, canvas, div, px,
};
use gpui_base::ThemeAppearance;
use gpui_winui_foundation::{
    Argb, Backdrop, CheckboxState, ColorRole, CubicBezier, Density, Direction, ElevationBorder,
    ElevationBorderRole, ElevationLevel, Instant, InteractionSource, InteractionState, LoopClock,
    MaterialBackdrop, MaterialContext, MotionDuration, MotionSpec, MotionStatus,
    ReduceMotionPreference, RetargetTransition, ThemeMode, ThemeScope, TooltipPlacement, WinUiRoot,
    WinUiStrings, WinUiTheme, animate_with_status, argb_to_hsla, current_base_theme,
    current_winui_strings, current_winui_theme, elevation_shadows, hsla_to_argb,
    project_base_theme, set_reduce_motion_preference, set_window_winui_theme, set_winui_theme,
    test::TestWindowExt as _, window_winui_theme, winui_theme,
};

#[test]
fn color_roundtrip_and_elevation_shadows_cover_all_modes() {
    let original = Argb::from_rgba(0x00, 0x78, 0xD4, 0xE6);
    let roundtrip = hsla_to_argb(argb_to_hsla(original));
    assert_eq!(roundtrip, original);

    for level in ElevationLevel::ALL {
        let hc = elevation_shadows(level, ThemeMode::HighContrast);
        assert!(
            hc.is_empty(),
            "HighContrast suppresses shadows for {level:?}"
        );
    }
    assert!(!elevation_shadows(ElevationLevel::Flyout, ThemeMode::Light).is_empty());
    assert!(!elevation_shadows(ElevationLevel::Dialog, ThemeMode::Dark).is_empty());
}

#[test]
fn elevation_borders_and_backdrop_fallback_rules() {
    let light = WinUiTheme::light();
    let dark = WinUiTheme::dark();
    let hc = WinUiTheme::high_contrast();

    let rest_light = ElevationBorder::resolve(ElevationBorderRole::Control, &light, false);
    assert!(!rest_light.flattened);
    let pressed_light = ElevationBorder::resolve(ElevationBorderRole::Control, &light, true);
    assert!(pressed_light.flattened);
    assert_eq!(pressed_light.top, pressed_light.bottom);

    let hc_border = ElevationBorder::resolve(ElevationBorderRole::TextControlFocused, &hc, false);
    assert!(hc_border.flattened);
    assert_eq!(hc_border.stroke_width, px(2.0));

    let native_mica = Backdrop::resolve(
        MaterialBackdrop::Mica,
        &dark,
        MaterialContext::active_native(),
    );
    assert!(native_mica.uses_native_dwm);
    assert_eq!(native_mica.fill.a, 0.0);

    let inactive_mica =
        Backdrop::resolve(MaterialBackdrop::Mica, &dark, MaterialContext::inactive());
    assert!(!inactive_mica.uses_native_dwm);
    assert_eq!(
        hsla_to_argb(inactive_mica.fill),
        dark.color(ColorRole::SolidBackgroundFillBase)
    );

    let hc_mica = Backdrop::resolve(
        MaterialBackdrop::Mica,
        &hc,
        MaterialContext::active_native(),
    );
    assert!(!hc_mica.uses_native_dwm);
    assert!(hc_mica.border.is_some());

    // High Contrast hovered/pressed standard & subtle controls pair Highlight with HighlightText.
    let hc_subtle_hover = gpui_winui_foundation::ControlColors::subtle(&hc, true, false, false);
    assert_eq!(
        hsla_to_argb(hc_subtle_hover.background),
        hc.color(ColorRole::SubtleFillSecondary)
    );
    assert_eq!(
        hsla_to_argb(hc_subtle_hover.foreground),
        hc.color(ColorRole::TextOnAccentFillPrimary)
    );
    assert!(
        hsla_to_argb(hc_subtle_hover.foreground)
            .contrast_ratio(hsla_to_argb(hc_subtle_hover.background))
            >= 7.0
    );

    let hc_std_hover = gpui_winui_foundation::ControlColors::standard(&hc, true, false, false);
    assert_eq!(
        hsla_to_argb(hc_std_hover.foreground),
        hc.color(ColorRole::TextOnAccentFillPrimary)
    );
}

#[gpui::test]
fn dark_theme_on_light_os_window_uses_opaque_dark_backdrop_fallback(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::dark(), cx));
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, |_, cx| {
                cx.new(|_| ScopeProbe {
                    outer: Rc::new(RefCell::new(None)),
                    inner: Rc::new(RefCell::new(None)),
                })
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        let dark = WinUiTheme::dark().backdrop(MaterialBackdrop::Mica);
        let resolved = Backdrop::resolve_window(&dark, window);
        // Test window defaults to Light appearance; Dark theme must NOT stay transparent over Light DWM.
        assert!(!resolved.uses_native_dwm);
        assert_eq!(
            hsla_to_argb(resolved.fill),
            dark.color(ColorRole::SolidBackgroundFillBase)
        );
        let _ = cx;
    })
    .unwrap();
}

#[test]
fn motion_retarget_and_loop_clock_honor_reduced_motion() {
    let start = Instant::now();
    let mut transition = RetargetTransition::settled(0.0);
    transition.animate_to(
        1.0,
        Duration::from_millis(167),
        CubicBezier::FAST_OUT_SLOW_IN,
        start,
        false,
    );
    assert!(transition.is_animating());
    let (mid, running) = transition.sample(start + Duration::from_millis(50), false);
    assert!(running);
    assert!(mid > 0.0 && mid < 1.0);

    // Reduced motion settles immediately.
    let (snapped, still_running) = transition.sample(start + Duration::from_millis(60), true);
    assert!(!still_running);
    assert_eq!(snapped, 1.0);

    let mut clock = LoopClock::default();
    let t0 = clock.advance(start, true, false);
    assert_eq!(t0, Duration::ZERO);
    let t1 = clock.advance(start + Duration::from_millis(100), true, false);
    assert_eq!(t1, Duration::from_millis(100));
    let paused = clock.advance(start + Duration::from_millis(100), false, false);
    assert_eq!(paused, Duration::from_millis(100));
    let resumed = clock.advance(start + Duration::from_millis(500), true, false);
    assert_eq!(resumed, Duration::from_millis(100));
    let reduced = clock.advance(start + Duration::from_millis(600), true, true);
    assert_eq!(reduced, Duration::ZERO);

    assert_eq!(
        CheckboxState::from_base(CheckboxState::Indeterminate.to_base()),
        CheckboxState::Indeterminate
    );
    assert_eq!(
        TooltipPlacement::Start.resolve(Direction::Rtl),
        gpui_base::Placement::Right
    );
}

#[gpui::test]
fn winui_root_and_project_base_theme_cover_light_dark_high_contrast(cx: &mut TestAppContext) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light(), cx);
        assert_eq!(winui_theme(cx).mode(), ThemeMode::Light);
        let base_light = project_base_theme(&WinUiTheme::light(), cx);
        assert_eq!(base_light.appearance, ThemeAppearance::Light);

        set_winui_theme(WinUiTheme::dark(), cx);
        assert_eq!(winui_theme(cx).mode(), ThemeMode::Dark);
        assert_eq!(
            gpui_base::Theme::global(cx).appearance,
            ThemeAppearance::Dark
        );

        let base_hc = project_base_theme(&WinUiTheme::high_contrast(), cx);
        assert_eq!(
            hsla_to_argb(base_hc.tokens.colors.background),
            WinUiTheme::high_contrast().color(ColorRole::SolidBackgroundFillBase)
        );
    });
}

type OuterProbeSlot = Rc<RefCell<Option<(ThemeMode, Density, Direction, String)>>>;
type InnerProbeSlot = Rc<RefCell<Option<(ThemeMode, Density, Direction, String, ThemeAppearance)>>>;

struct ScopeProbe {
    outer: OuterProbeSlot,
    inner: InnerProbeSlot,
}

impl Render for ScopeProbe {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let outer = self.outer.clone();
        let inner = self.inner.clone();
        div()
            .size_full()
            .child(canvas(
                move |_, window, cx| {
                    let t = current_winui_theme(window, cx);
                    let s = current_winui_strings(window, cx);
                    *outer.borrow_mut() = Some((
                        t.mode(),
                        t.layout.density,
                        t.layout.direction,
                        s.close.to_string(),
                    ));
                },
                |_, _, _, _| {},
            ))
            .child(
                ThemeScope::new(canvas(
                    move |_, window, cx| {
                        let t = current_winui_theme(window, cx);
                        let s = current_winui_strings(window, cx);
                        let b = current_base_theme(window, cx);
                        *inner.borrow_mut() = Some((
                            t.mode(),
                            t.layout.density,
                            t.layout.direction,
                            s.close.to_string(),
                            b.appearance,
                        ));
                    },
                    |_, _, _, _| {},
                ))
                .theme(WinUiTheme::dark())
                .density(Density::Compact)
                .direction(Direction::Rtl)
                .strings(WinUiStrings::default().close("Schließen")),
            )
    }
}

#[gpui::test]
fn theme_scope_isolates_subtree_without_mutating_global_base_theme(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));

    let outer = Rc::new(RefCell::new(None));
    let inner = Rc::new(RefCell::new(None));
    let outer_clone = outer.clone();
    let inner_clone = inner.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                cx.new(|_| ScopeProbe {
                    outer: outer_clone,
                    inner: inner_clone,
                })
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(
            gpui_base::Theme::global(cx).appearance,
            ThemeAppearance::Light
        );
        assert_eq!(window_winui_theme(window, cx).mode(), ThemeMode::Light);
        assert_eq!(
            *outer.borrow(),
            Some((
                ThemeMode::Light,
                Density::Standard,
                Direction::Ltr,
                "Close".to_owned()
            ))
        );
        assert_eq!(
            *inner.borrow(),
            Some((
                ThemeMode::Dark,
                Density::Compact,
                Direction::Rtl,
                "Schließen".to_owned(),
                ThemeAppearance::Dark
            ))
        );

        set_window_winui_theme(Some(WinUiTheme::high_contrast()), window, cx);
        window.render_frame(cx);
        assert_eq!(
            window_winui_theme(window, cx).mode(),
            ThemeMode::HighContrast
        );
        assert_eq!(winui_theme(cx).mode(), ThemeMode::Light);
    })
    .unwrap();

    assert_eq!(
        *outer.borrow(),
        Some((
            ThemeMode::HighContrast,
            Density::Standard,
            Direction::Ltr,
            "Close".to_owned()
        ))
    );
    assert_eq!(
        *inner.borrow(),
        Some((
            ThemeMode::Dark,
            Density::Compact,
            Direction::Rtl,
            "Schließen".to_owned(),
            ThemeAppearance::Dark
        ))
    );
}

struct MotionAndSourceProbe {
    source: Entity<InteractionSource>,
    target: f32,
    last_status: Rc<RefCell<Option<(f32, MotionStatus)>>>,
}

impl Render for MotionAndSourceProbe {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let spec = MotionSpec::resolve(
            MotionDuration::Fast,
            gpui_winui_foundation::EasingCurve::FastOutSlowIn,
            false,
        );
        let sample = animate_with_status("probe-channel", self.target, spec, window, cx);
        *self.last_status.borrow_mut() = Some((sample.value, sample.status));

        let tracker = InteractionSource::track(&self.source, &ElementId::from("btn"), window, cx);
        let mut state = InteractionState::default();
        state.hovered = true;
        tracker.record(state, cx);
        div().size_full()
    }
}

#[gpui::test]
fn reduced_motion_settles_and_interaction_source_records_state(cx: &mut TestAppContext) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light(), cx);
        set_reduce_motion_preference(ReduceMotionPreference::Reduce, cx);
    });

    let source = cx.update(|cx| cx.new(|_| InteractionSource::new()));
    let last_status = Rc::new(RefCell::new(None));
    let last_clone = last_status.clone();
    let source_clone = source.clone();

    let view_slot: Rc<RefCell<Option<Entity<MotionAndSourceProbe>>>> = Rc::new(RefCell::new(None));
    let view_slot_clone = view_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let entity = cx.new(|_| MotionAndSourceProbe {
                    source: source_clone,
                    target: 0.0,
                    last_status: last_clone,
                });
                *view_slot_clone.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let view = view_slot.borrow().clone().unwrap();
        view.update(cx, |v, cx| {
            v.target = 1.0;
            cx.notify();
        });
        window.render_frame(cx);
    })
    .unwrap();
    cx.run_until_parked();

    let (value, status) = last_status.borrow().unwrap();
    assert_eq!(value, 1.0);
    assert!(status.is_settled());

    let window_id = handle.window_id();
    cx.update(|cx| {
        let recorded = source
            .read(cx)
            .state(window_id, &ElementId::from("btn"))
            .expect("interaction state recorded");
        assert!(recorded.is_hovered());
    });
}
