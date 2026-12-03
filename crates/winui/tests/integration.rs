//! End-to-end public facade integration tests for `gpui-winui`.
//!
//! Every WinUI type, token, motion helper, control, and test utility in this file is imported
//! strictly through `gpui_winui::*`, proving downstream applications can build complete WinUI 3
//! desktop experiences against the facade crate alone.

use std::time::Duration;

use gpui::{Bounds, linear_gradient, point, px, size};
use gpui_winui::{
    AccentPalette, AddDeleteThemeTransition, Argb, ColorRole, ConnectedAnimationService,
    ContentThemeTransition, CornerRadiusRole, Density, Direction, EasingCurve,
    ElementSoundPlayerState, ElementSpatialAudioMode, ElevationBorder, ElevationBorderRole,
    ElevationLevel, EntranceThemeTransition, KeyframeTrack, LogicalEdges, MaterialContext,
    MaterialSurface, MotionDuration, MotionKeyframe, MotionStatus, PageTransition,
    PageTransitionKind, PopupThemeTransition, RepositionThemeTransition, RepositionTransitionState,
    SoundSettings, SpringSpec, SpringTransition, ThemeMode, TooltipPlacement, TypeRole,
    WinUiStrings, WinUiTheme, foundation::Instant, foundation::optical_font_family, hsla_to_argb,
    sample_easing, theme::OpticalRamp, theme::TokenValue, theme::token,
};

fn assert_approx(actual: f32, expected: f32, tol: f32, label: &str) {
    assert!(
        (actual - expected).abs() <= tol,
        "{label}: expected {expected}±{tol}, got {actual}"
    );
}

// ===========================================================================
// 1. Theme, Tokens, Accent ramp, High Contrast, Compact Density, RTL,
//    WinUiStrings, SoundPolicy (SoundSettings), MaterialSurface,
//    ElevationBorder (Circle + directional), OpticalRamp / mono_text_style
// ===========================================================================

#[test]
fn facade_theme_tokens_accent_hc_density_rtl_strings_sound_and_elevation_borders() {
    // 1. Token lookups via `gpui_winui::theme::token`.
    assert!(matches!(
        token("winui.sys.color.accent-fill-default"),
        Some(TokenValue::ColorRole(ColorRole::AccentFillDefault))
    ));
    assert!(matches!(
        token("winui.sys.motion.duration.normal"),
        Some(TokenValue::Milliseconds(250))
    ));
    assert!(matches!(
        token("winui.ctrl.density.compact"),
        Some(TokenValue::DensityMetrics(_))
    ));
    assert!(matches!(
        token("winui.ctrl.density.standard"),
        Some(TokenValue::DensityMetrics(_))
    ));
    assert_eq!(token("winui.does.not.exist"), None);

    // 2. Light, Dark, High Contrast, Compact Density, and RTL theme builders.
    let light = WinUiTheme::light();
    let dark = WinUiTheme::dark();
    let hc = WinUiTheme::high_contrast();
    let compact_rtl = WinUiTheme::dark()
        .density(Density::Compact)
        .direction(Direction::Rtl)
        .text_scale(1.25);

    assert_eq!(light.mode(), ThemeMode::Light);
    assert_eq!(dark.mode(), ThemeMode::Dark);
    assert_eq!(hc.mode(), ThemeMode::HighContrast);
    assert_eq!(compact_rtl.layout.density, Density::Compact);
    assert_eq!(compact_rtl.layout.direction, Direction::Rtl);
    assert!(
        compact_rtl.layout.density.metrics().control_height
            < light.layout.density.metrics().control_height,
        "Compact density control height must be smaller than Standard density"
    );
    assert!(
        compact_rtl.type_style(TypeRole::Body).size > light.type_style(TypeRole::Body).size,
        "Text scale 1.25 must enlarge Body font size"
    );

    // LogicalEdges mirrors start/end in RTL.
    let edges = LogicalEdges::new(4.0, 8.0, 12.0, 20.0);
    assert_eq!(edges.resolve(Direction::Ltr), [4.0, 8.0, 12.0, 20.0]);
    assert_eq!(edges.resolve(Direction::Rtl), [4.0, 20.0, 12.0, 8.0]);

    // 3. Explicit 7-step AccentPalette ramp (and seed derivation when `system-accent` is enabled).
    let custom_accent = AccentPalette {
        base: Argb::from_rgb(0x88, 0x17, 0x98),
        light1: Argb::from_rgb(0x9E, 0x3A, 0xAE),
        light2: Argb::from_rgb(0xB4, 0x5E, 0xC4),
        light3: Argb::from_rgb(0xCB, 0x84, 0xDA),
        dark1: Argb::from_rgb(0x70, 0x12, 0x7E),
        dark2: Argb::from_rgb(0x58, 0x0D, 0x64),
        dark3: Argb::from_rgb(0x40, 0x08, 0x4A),
    };
    let accented = WinUiTheme::with_accent(ThemeMode::Light, custom_accent);
    assert_ne!(
        accented.color(ColorRole::AccentFillDefault),
        light.color(ColorRole::AccentFillDefault)
    );
    #[cfg(feature = "system-accent")]
    {
        let seeded =
            WinUiTheme::from_accent_seed(ThemeMode::Dark, Argb::from_rgb(0x00, 0x99, 0xBC));
        assert_ne!(
            seeded.color(ColorRole::AccentFillDefault),
            dark.color(ColorRole::AccentFillDefault)
        );
    }

    // 4. WinUiStrings localization overrides.
    let strings = WinUiStrings::default()
        .toggle_on("开启")
        .toggle_off("关闭")
        .play("播放")
        .stop("停止");
    assert_eq!(strings.toggle_on.as_ref(), "开启");
    assert_eq!(strings.toggle_off.as_ref(), "关闭");
    assert_eq!(strings.play.as_ref(), "播放");
    assert_eq!(strings.stop.as_ref(), "停止");

    // 5. Sound policy (`SoundSettings`): silent by default on desktop, audible only when On + vol > 0.
    let default_sound = SoundSettings::default();
    assert_eq!(default_sound.state, ElementSoundPlayerState::Off);
    assert!(!default_sound.is_audible_on_desktop());
    assert!(!default_sound.spatial_audio_enabled_on_desktop());

    let audible_sound = SoundSettings::default()
        .with_state(ElementSoundPlayerState::On)
        .with_volume(0.75)
        .with_spatial_audio_mode(ElementSpatialAudioMode::On);
    assert!(audible_sound.is_audible_on_desktop());
    assert!(audible_sound.spatial_audio_enabled_on_desktop());
    assert_approx(audible_sound.volume(), 0.75, 1e-5, "sound volume");
    assert!(!audible_sound.with_volume(0.0).is_audible_on_desktop());

    // 6. ElevationBorder: directional Control / AccentControl / TextControl / Circle + HC flattening.
    assert_eq!(ElevationBorder::GRADIENT_ANGLE, 180.0);

    let ctrl_light = ElevationBorder::resolve(ElevationBorderRole::Control, &light, false);
    assert!(!ctrl_light.flattened && !ctrl_light.top_highlight && !ctrl_light.is_circle());
    assert_eq!(
        hsla_to_argb(ctrl_light.top),
        light.color(ColorRole::ControlStrokeDefault)
    );
    assert_eq!(
        hsla_to_argb(ctrl_light.bottom),
        light.color(ColorRole::ControlStrokeSecondary)
    );
    let (ls0, ls1) = ctrl_light.gradient_stops(px(32.0));
    assert_eq!(
        ctrl_light.vertical_gradient(px(32.0)),
        linear_gradient(180.0, ls0, ls1)
    );

    let ctrl_dark = ElevationBorder::resolve(ElevationBorderRole::Control, &dark, false);
    assert!(!ctrl_dark.flattened && ctrl_dark.top_highlight && !ctrl_dark.is_circle());
    assert_eq!(
        hsla_to_argb(ctrl_dark.top),
        dark.color(ColorRole::ControlStrokeSecondary)
    );
    assert_eq!(
        hsla_to_argb(ctrl_dark.bottom),
        dark.color(ColorRole::ControlStrokeDefault)
    );

    let ctrl_hc = ElevationBorder::resolve(ElevationBorderRole::Control, &hc, false);
    assert!(ctrl_hc.flattened);
    assert_eq!(ctrl_hc.top, ctrl_hc.bottom);

    let accent_border = ElevationBorder::resolve(ElevationBorderRole::AccentControl, &dark, false);
    assert!(!accent_border.top_highlight && !accent_border.flattened);

    let text_focused =
        ElevationBorder::resolve(ElevationBorderRole::TextControlFocused, &light, false);
    assert_eq!(text_focused.bottom_stroke_width, px(2.0));
    let text_focused_hc =
        ElevationBorder::resolve(ElevationBorderRole::TextControlFocused, &hc, false);
    assert_eq!(text_focused_hc.stroke_width, px(2.0));
    assert_eq!(text_focused_hc.bottom_stroke_width, px(2.0));

    let circle_light = ElevationBorder::resolve(ElevationBorderRole::Circle, &light, false);
    let circle_dark = ElevationBorder::resolve(ElevationBorderRole::Circle, &dark, false);
    assert!(circle_light.is_circle() && !circle_light.top_highlight);
    assert!(circle_dark.is_circle() && circle_dark.top_highlight);
    let (cl0, cl1) = circle_light.gradient_stops(px(20.0));
    let (cd0, cd1) = circle_dark.gradient_stops(px(20.0));
    assert_approx(cl0.percentage, 0.50, 1e-4, "light circle stop0");
    assert_approx(cl1.percentage, 0.95, 1e-4, "light circle stop1");
    assert_approx(cd0.percentage, 0.00, 1e-4, "dark circle stop0");
    assert_approx(cd1.percentage, 0.50, 1e-4, "dark circle stop1");

    // 7. OpticalRamp mapping via `gpui_winui::foundation::optical_font_family`.
    assert_eq!(
        optical_font_family("Segoe UI Variable", OpticalRamp::Caption),
        Some("Segoe UI Variable Small")
    );
    assert_eq!(
        optical_font_family("Segoe UI Variable", OpticalRamp::Text),
        Some("Segoe UI Variable Text")
    );
    assert_eq!(
        optical_font_family("Segoe UI Variable", OpticalRamp::Display),
        Some("Segoe UI Variable Display")
    );
    assert_eq!(optical_font_family("Inter", OpticalRamp::Display), None);
    assert_eq!(
        light.type_style(TypeRole::Caption).optical,
        OpticalRamp::Caption
    );
    assert_eq!(light.type_style(TypeRole::Body).optical, OpticalRamp::Text);
    assert_eq!(
        light.type_style(TypeRole::Display).optical,
        OpticalRamp::Display
    );

    // 8. MaterialSurface corner radius tokens and Backdrop resolution context checks.
    assert_eq!(
        MaterialSurface::corner_radius_pixels(CornerRadiusRole::Control),
        px(4.0)
    );
    assert_eq!(
        MaterialSurface::corner_radius_pixels(CornerRadiusRole::Overlay),
        px(8.0)
    );
    let inactive_fallback = light.resolve_backdrop(MaterialContext {
        active_window: false,
        transparency_enabled: true,
        native_backdrop_supported: true,
    });
    assert!(matches!(
        inactive_fallback,
        gpui_winui::MaterialFallback::Solid { .. }
    ));
}

// ===========================================================================
// 2. Motion & Transitions: SpringTransition, KeyframeTrack, PageTransition,
//    all 5 Theme Transitions, ConnectedAnimationService, reduced_motion
// ===========================================================================

#[test]
fn facade_motion_spring_keyframe_page_theme_transitions_and_connected_animation() {
    let t0 = Instant::now();

    // 1. SpringTransition presets, velocity-preserving retargeting, and reduced_motion.
    for spec in [SpringSpec::SNAPPY, SpringSpec::DEFAULT, SpringSpec::GENTLE] {
        let mut s = SpringTransition::settled(0.0, spec);
        s.animate_to(100.0, t0, false);
        assert!(s.is_animating());
        let (final_val, running) = s.step_dt(Duration::from_secs(5), false);
        assert!(!running);
        assert_eq!(final_val, 100.0);
        assert_eq!(s.velocity(), 0.0);
    }

    let mut retarget = SpringTransition::settled(0.0, SpringSpec::DEFAULT);
    retarget.animate_to(100.0, t0, false);
    let (mid, running) = retarget.sample(t0 + Duration::from_millis(60), false);
    assert!(running && mid > 0.0 && mid < 100.0);
    let vel = retarget.velocity();
    assert!(vel > 10.0);
    retarget.animate_to(0.0, t0 + Duration::from_millis(60), false);
    assert_approx(retarget.velocity(), vel, 1e-3, "spring retarget velocity");

    // Reduced motion snaps immediately.
    let (snapped, running) = retarget.sample(t0 + Duration::from_millis(76), true);
    assert!(!running);
    assert_eq!(snapped, 0.0);

    // 2. KeyframeTrack multi-stop sampling, looping, and reduced_motion.
    let track = KeyframeTrack::new([
        MotionKeyframe::linear(0.0, 0.0),
        MotionKeyframe::with_curve(0.5, 1.0, EasingCurve::FastOutSlowIn),
        MotionKeyframe::linear(1.0, 0.0),
    ]);
    assert!(track.sample(0.25) > 0.5);
    assert_eq!(track.sample(0.5), 1.0);
    assert_approx(
        track.sample_loop(Duration::from_millis(2500), Duration::from_millis(1000)),
        1.0,
        1e-4,
        "keyframe loop",
    );
    assert_eq!(
        track.sample_at(
            Duration::from_millis(100),
            Duration::from_millis(1000),
            true
        ),
        0.0
    );
    assert!(sample_easing(EasingCurve::PointToPoint, 0.5) > 0.55);

    // 3. PageTransition: all 4 kinds (DrillIn, Entrance, Slide LTR/RTL, Suppress) + reduced_motion.
    let drill0 = PageTransition::drill_in().evaluate(Duration::ZERO, Direction::Ltr, false);
    assert!(drill0.is_running() && drill0.opacity == 0.0);
    assert_approx(drill0.scale, 0.95, 1e-5, "drill_in start scale");
    assert!(
        PageTransition::drill_in()
            .evaluate(Duration::from_millis(250), Direction::Ltr, false)
            .is_settled()
    );

    let ent0 = PageTransition::entrance().evaluate(Duration::ZERO, Direction::Ltr, false);
    assert_eq!(ent0.offset, point(px(0.0), px(40.0)));

    let slide_ltr = PageTransition::slide(true)
        .with_duration(MotionDuration::Fast)
        .evaluate(Duration::ZERO, Direction::Ltr, false);
    let slide_rtl = PageTransition::slide(true)
        .with_duration(MotionDuration::Fast)
        .evaluate(Duration::ZERO, Direction::Rtl, false);
    assert_eq!(slide_ltr.offset, point(px(48.0), px(0.0)));
    assert_eq!(slide_rtl.offset, point(px(-48.0), px(0.0)));

    assert!(
        PageTransition::suppress()
            .evaluate(Duration::ZERO, Direction::Ltr, false)
            .is_settled()
    );

    for kind in [
        PageTransitionKind::DrillIn,
        PageTransitionKind::Entrance,
        PageTransitionKind::Slide,
        PageTransitionKind::Suppress,
    ] {
        let reduced =
            PageTransition::from_kind(kind).evaluate(Duration::ZERO, Direction::Rtl, true);
        assert!(reduced.is_settled());
        assert_eq!(reduced.opacity, 1.0);
        assert_eq!(reduced.scale, 1.0);
        assert_eq!(reduced.offset, point(px(0.0), px(0.0)));
    }

    // 4. All 5 Theme Transitions with RTL & reduced_motion.
    let t_entrance = EntranceThemeTransition::new()
        .with_offsets(20.0, 28.0)
        .with_stagger(true, 1)
        .with_stagger_delay(Duration::from_millis(30));
    assert_eq!(
        t_entrance
            .evaluate(Duration::from_millis(10), Direction::Rtl, false)
            .offset,
        point(px(-20.0), px(28.0))
    );
    assert!(
        t_entrance
            .evaluate(Duration::ZERO, Direction::Rtl, true)
            .is_settled()
    );

    let t_content = ContentThemeTransition::new().with_offsets(16.0, 20.0);
    assert_eq!(
        t_content
            .evaluate(Duration::ZERO, Direction::Rtl, false)
            .offset,
        point(px(-16.0), px(20.0))
    );
    assert!(
        t_content
            .evaluate(Duration::ZERO, Direction::Ltr, true)
            .is_settled()
    );

    let t_popup_in = PopupThemeTransition::from_placement(TooltipPlacement::Start);
    assert_eq!(
        t_popup_in
            .evaluate(Duration::ZERO, Direction::Ltr, false)
            .offset,
        point(px(12.0), px(0.0))
    );
    assert_eq!(
        t_popup_in
            .evaluate(Duration::ZERO, Direction::Rtl, false)
            .offset,
        point(px(-12.0), px(0.0))
    );
    let t_popup_out =
        PopupThemeTransition::from_placement(TooltipPlacement::Top).with_entering(false);
    let popup_out_rm = t_popup_out.evaluate(Duration::ZERO, Direction::Ltr, true);
    assert!(popup_out_rm.is_settled() && popup_out_rm.opacity == 0.0);

    let t_repo =
        RepositionThemeTransition::between(point(px(0.0), px(0.0)), point(px(100.0), px(50.0)));
    assert_eq!(
        t_repo.evaluate(Duration::ZERO, false).offset,
        point(px(-100.0), px(-50.0))
    );
    assert!(t_repo.evaluate(Duration::ZERO, true).is_settled());

    let mut repo_state = RepositionTransitionState::settled(point(px(0.0), px(0.0)));
    assert!(
        repo_state
            .sample(
                point(px(80.0), px(0.0)),
                t0 + Duration::from_millis(16),
                false
            )
            .is_running()
    );
    assert!(
        repo_state
            .sample(
                point(px(80.0), px(0.0)),
                t0 + Duration::from_millis(300),
                false
            )
            .is_settled()
    );

    let t_add = AddDeleteThemeTransition::add().with_horizontal_offset(10.0);
    assert_eq!(
        t_add.evaluate(Duration::ZERO, Direction::Rtl, false).offset,
        point(px(-10.0), px(12.0))
    );
    let t_del_rm =
        AddDeleteThemeTransition::delete().evaluate(Duration::ZERO, Direction::Ltr, true);
    assert!(t_del_rm.is_settled() && t_del_rm.opacity == 0.0);

    // 5. ConnectedAnimationService lifecycle & reduced_motion.
    let src = Bounds::new(point(px(20.0), px(40.0)), size(px(80.0), px(80.0)));
    let dst = Bounds::new(point(px(300.0), px(120.0)), size(px(240.0), px(180.0)));
    let mut service = ConnectedAnimationService::new();
    service.prepare_to_animate("hero", src, t0);
    assert!(service.has_prepared("hero"));

    let f0 = service
        .try_start("hero", dst, t0 + Duration::from_millis(10), false)
        .expect("connected animation starts");
    assert!(f0.is_running() && f0.elevation == Some(ElevationLevel::Card));

    let done = service
        .sample("hero", t0 + Duration::from_millis(400), false)
        .expect("connected animation finishes");
    assert_eq!(done.status, MotionStatus::Finished);
    assert_eq!(done.bounds, dst);

    // Reduced motion completes on start.
    service.prepare_to_animate("hero-rm", src, t0);
    let rm_frame = service
        .try_start("hero-rm", dst, t0 + Duration::from_millis(10), true)
        .expect("reduced motion connected animation");
    assert_eq!(rm_frame.status, MotionStatus::Finished);
    assert_eq!(rm_frame.bounds, dst);
}

// ===========================================================================
// Headless #[gpui::test] integration suites (foundation + full + extras)
// ===========================================================================

#[cfg(feature = "test-support")]
mod foundation_headless {
    use std::{cell::RefCell, rc::Rc};

    use gpui::{
        AppContext as _, Context, ElementId, Entity, InteractiveElement as _, IntoElement,
        ParentElement as _, Render, Styled, TestAppContext, Window, WindowOptions, div, point, px,
    };
    use gpui_winui::{
        AddDeleteThemeTransition, ContentThemeTransition, Density, Direction, ElementSoundKind,
        ElementSoundPlayer, ElementSoundPlayerState, ElementSpatialAudioMode,
        EntranceThemeTransition, MaterialSurface, PageTransition, PopupThemeTransition,
        ReduceMotionPreference, SoundPlaybackEvent, SoundSettings, ThemeMode, ThemeScope,
        TooltipPlacement, TypeRole, WinUiRoot, WinUiStrings, WinUiTheme, current_base_theme,
        current_winui_strings, current_winui_theme,
        foundation::{font_for_role, mono_font_for_role, mono_text_style, shape_text, text_style},
        set_reduce_motion_preference, set_winui_strings,
        test::{TestSupportExt as _, TestWindowExt as _},
        winui_strings, with_add_delete_transition, with_content_transition,
        with_entrance_transition, with_page_transition, with_popup_transition,
        with_reposition_transition,
    };

    #[gpui::test]
    fn facade_material_surface_mono_text_style_and_scoped_strings(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_winui::init(WinUiTheme::light().reduced_motion(true), cx);
            set_winui_strings(WinUiStrings::default().close("Global Close"), cx);
        });

        type ObservedScopes = Rc<RefCell<Vec<(ThemeMode, Density, Direction, String)>>>;

        let observed: ObservedScopes = Rc::new(RefCell::new(Vec::new()));
        let observed_ref = observed.clone();

        struct SurfaceTypographyHarness {
            observed: ObservedScopes,
        }

        impl Render for SurfaceTypographyHarness {
            fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let theme = current_winui_theme(window, cx);
                let _base = current_base_theme(window, cx);
                let global_close = current_winui_strings(window, cx).close.to_string();
                let ui_font = font_for_role(&theme.typography, TypeRole::Title, cx);
                let mono_font = mono_font_for_role(&theme.typography, TypeRole::Body, cx);
                assert!(!ui_font.family.is_empty());
                assert!(!mono_font.family.is_empty());
                assert!(
                    shape_text(
                        "Fluent Facade",
                        theme.type_style(TypeRole::Body),
                        &theme.typography,
                        gpui::black(),
                        window,
                        cx
                    )
                    .is_some()
                );

                self.observed.borrow_mut().push((
                    theme.mode(),
                    theme.layout.density,
                    theme.layout.direction,
                    global_close,
                ));

                let scoped_obs = self.observed.clone();

                MaterialSurface::window_root(
                    div().size_full().p(px(12.0)).flex().flex_col().gap(px(8.0)),
                    &theme,
                    window,
                )
                .child(
                    MaterialSurface::desktop_acrylic(
                        div().id("surf-desktop-acrylic").h(px(32.0)).test_support(),
                        &theme,
                        window,
                    )
                    .child(
                        text_style(div(), TypeRole::BodyStrong, window, cx)
                            .child("Desktop Acrylic"),
                    ),
                )
                .child(
                    MaterialSurface::in_app_acrylic(
                        div().id("surf-in-app-acrylic").h(px(32.0)).test_support(),
                        &theme,
                        window,
                    )
                    .child(mono_text_style(div(), TypeRole::Body, window, cx).child("let x = 42;")),
                )
                .child(MaterialSurface::layer_on_mica_alt(
                    div().id("surf-layer-mica-alt").h(px(28.0)).test_support(),
                    &theme,
                ))
                .child(MaterialSurface::layer_on_acrylic(
                    div().id("surf-layer-acrylic").h(px(28.0)).test_support(),
                    &theme,
                ))
                .child(MaterialSurface::card_solid(
                    div().id("surf-card-solid").h(px(28.0)).test_support(),
                    &theme,
                ))
                .child(
                    ThemeScope::new(
                        div().id("scoped-probe").h(px(20.0)).test_support().child(
                            gpui::canvas(
                                move |_, _, _| {},
                                move |_, _, window, cx| {
                                    let t = current_winui_theme(window, cx);
                                    let s = current_winui_strings(window, cx);
                                    scoped_obs.borrow_mut().push((
                                        t.mode(),
                                        t.layout.density,
                                        t.layout.direction,
                                        s.close.to_string(),
                                    ));
                                },
                            )
                            .size_full(),
                        ),
                    )
                    .theme(WinUiTheme::high_contrast())
                    .density(Density::Compact)
                    .direction(Direction::Rtl)
                    .strings(WinUiStrings::default().close("Scoped Close")),
                )
            }
        }

        let handle = cx
            .update(|cx| {
                WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                    cx.new(|_| SurfaceTypographyHarness {
                        observed: observed_ref,
                    })
                })
            })
            .expect("open surface window");

        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(winui_strings(cx).close.as_ref(), "Global Close");

            for id in [
                "surf-desktop-acrylic",
                "surf-in-app-acrylic",
                "surf-layer-mica-alt",
                "surf-layer-acrylic",
                "surf-card-solid",
                "scoped-probe",
            ] {
                assert!(
                    window.find(id).bounds().size.height > px(0.0),
                    "surface {id} must paint with non-zero height"
                );
            }

            let obs = observed.borrow();
            assert!(obs.iter().any(|(m, d, dir, s)| *m == ThemeMode::Light
                && *d == Density::Standard
                && *dir == Direction::Ltr
                && s == "Global Close"));
            assert!(
                obs.iter()
                    .any(|(m, d, dir, s)| *m == ThemeMode::HighContrast
                        && *d == Density::Compact
                        && *dir == Direction::Rtl
                        && s == "Scoped Close")
            );
        })
        .unwrap();
    }

    #[gpui::test]
    fn facade_element_sound_player_and_transition_elements_with_reduced_motion(
        cx: &mut TestAppContext,
    ) {
        let events: Rc<RefCell<Vec<SoundPlaybackEvent>>> = Rc::new(RefCell::new(Vec::new()));
        let sink_events = events.clone();

        cx.update(|cx| {
            gpui_winui::init(
                WinUiTheme::light().sound(
                    SoundSettings::default()
                        .with_state(ElementSoundPlayerState::On)
                        .with_volume(0.8)
                        .with_spatial_audio_mode(ElementSpatialAudioMode::On),
                ),
                cx,
            );
            set_reduce_motion_preference(ReduceMotionPreference::Reduce, cx);
            ElementSoundPlayer::set_sink(
                move |ev| {
                    sink_events.borrow_mut().push(ev);
                },
                cx,
            );
            assert_eq!(ElementSoundPlayer::state(cx), ElementSoundPlayerState::On);
            assert!(ElementSoundPlayer::play(ElementSoundKind::Invoke, cx));
        });

        assert_eq!(events.borrow().len(), 1);
        assert_eq!(events.borrow()[0].kind, ElementSoundKind::Invoke);
        assert!(events.borrow()[0].spatial_audio_enabled);

        struct TransitionsHarness {
            page_key: u32,
        }

        impl Render for TransitionsHarness {
            fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let _ = ElementSoundPlayer::play_in_window(ElementSoundKind::Show, window, cx);
                div()
                    .size_full()
                    .p(px(12.0))
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(with_page_transition(
                        ElementId::Name("tr-page".into()),
                        format!("page-{}", self.page_key),
                        PageTransition::drill_in(),
                        div()
                            .id("tr-page-body")
                            .h(px(24.0))
                            .test_support()
                            .child("Page"),
                    ))
                    .child(with_entrance_transition(
                        ElementId::Name("tr-entrance".into()),
                        EntranceThemeTransition::new(),
                        div()
                            .id("tr-ent-body")
                            .h(px(24.0))
                            .test_support()
                            .child("Entrance"),
                    ))
                    .child(with_content_transition(
                        ElementId::Name("tr-content".into()),
                        format!("content-{}", self.page_key),
                        ContentThemeTransition::new(),
                        div()
                            .id("tr-cnt-body")
                            .h(px(24.0))
                            .test_support()
                            .child("Content"),
                    ))
                    .child(with_popup_transition(
                        ElementId::Name("tr-popup".into()),
                        PopupThemeTransition::from_placement(TooltipPlacement::Bottom),
                        div()
                            .id("tr-pop-body")
                            .h(px(24.0))
                            .test_support()
                            .child("Popup"),
                    ))
                    .child(with_reposition_transition(
                        ElementId::Name("tr-reposition".into()),
                        point(px(16.0), px(0.0)),
                        div()
                            .id("tr-rep-body")
                            .h(px(24.0))
                            .test_support()
                            .child("Reposition"),
                    ))
                    .child(with_add_delete_transition(
                        ElementId::Name("tr-add-del".into()),
                        AddDeleteThemeTransition::add(),
                        div()
                            .id("tr-ad-body")
                            .h(px(24.0))
                            .test_support()
                            .child("AddDelete"),
                    ))
            }
        }

        let slot: Rc<RefCell<Option<Entity<TransitionsHarness>>>> = Rc::new(RefCell::new(None));
        let cap = slot.clone();
        let handle = cx
            .update(|cx| {
                WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                    let e = cx.new(|_| TransitionsHarness { page_key: 1 });
                    *cap.borrow_mut() = Some(e.clone());
                    e
                })
            })
            .expect("open transitions window");

        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            for id in [
                "tr-page-body",
                "tr-ent-body",
                "tr-cnt-body",
                "tr-pop-body",
                "tr-rep-body",
                "tr-ad-body",
            ] {
                assert!(
                    window.try_find(id).is_some(),
                    "transition body {id} rendered"
                );
            }

            // Clearing sink makes subsequent play calls silent no-ops.
            ElementSoundPlayer::clear_sink(cx);
            assert!(!ElementSoundPlayer::play(ElementSoundKind::Hide, cx));
        })
        .unwrap();
    }
}

// ===========================================================================
// 3. Layout panels: StackPanel, Grid, WrapPanel, UniformGrid, Canvas,
//    TwoPaneView, GridSplitter, RelativePanel, VariableSizedWrapGrid, Viewbox
// ===========================================================================

#[cfg(all(feature = "layout", feature = "test-support"))]
mod layout_headless {
    use std::{cell::RefCell, rc::Rc};

    use gpui::{
        AppContext as _, Context, Entity, FocusHandle, InteractiveElement as _, IntoElement,
        ParentElement as _, Pixels, Render, Role, Styled, TestAppContext, Window, WindowOptions,
        div, point, px, size,
    };
    use gpui_winui::{
        Canvas, CanvasItem, ColumnDefinition, Direction, Grid, GridItem, GridLength, GridSplitter,
        LogicalEdges, Orientation, RelativePanel, RelativePanelItem, RowDefinition, StackPanel,
        Stretch, StretchDirection, ThemeScope, TwoPaneView, TwoPaneViewMode, TwoPaneViewPriority,
        TwoPaneViewTallModeConfiguration, TwoPaneViewWideModeConfiguration, UniformGrid,
        VariableSizedWrapGrid, VariableSizedWrapGridItem, Viewbox, WinUiRoot, WinUiTheme,
        WrapPanel,
        test::{TestSupportExt as _, TestWindowExt as _},
    };

    use super::assert_approx;

    fn approx_px(actual: Pixels, expected: f32) {
        let a = f32::from(actual);
        assert!(
            (a - expected).abs() <= 1.5,
            "expected {expected}±1.5, got {a}"
        );
    }

    fn box_node(id: &'static str, w: f32, h: f32) -> impl IntoElement {
        div()
            .id(id)
            .w(px(w))
            .h(px(h))
            .flex_shrink_0()
            .test_support()
    }

    #[gpui::test]
    fn facade_layout_panels_geometry_interaction_and_rtl(cx: &mut TestAppContext) {
        cx.update(|cx| gpui_winui::init(WinUiTheme::light().reduced_motion(true), cx));

        // Pure layout math sanity checks through facade exports.
        assert_eq!(UniformGrid::resolve_dimensions(None, None, 5, 0), (2, 3));
        assert_eq!(
            Viewbox::compute_scale(
                size(px(100.0), px(50.0)),
                size(px(400.0), px(100.0)),
                Stretch::Uniform,
                StretchDirection::Both,
            ),
            (2.0, 2.0)
        );
        assert_eq!(
            TwoPaneView::resolve_mode(
                px(900.0),
                px(400.0),
                px(641.0),
                px(641.0),
                TwoPaneViewWideModeConfiguration::SinglePane,
                TwoPaneViewTallModeConfiguration::TopBottom,
            ),
            TwoPaneViewMode::SinglePane
        );

        struct LayoutSuiteHarness {
            split_width: f32,
            splitter_focus: FocusHandle,
            tp_modes: Rc<RefCell<Vec<TwoPaneViewMode>>>,
        }

        impl Render for LayoutSuiteHarness {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let modes = self.tp_modes.clone();
                let this = cx.entity().clone();
                div()
                    .w(px(800.0))
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    // 1. StackPanel (LTR + RTL)
                    .child(
                        ThemeScope::new(
                            StackPanel::horizontal()
                                .w(px(200.0))
                                .spacing(px(10.0))
                                .padding_edges(LogicalEdges::new(0.0, 4.0, 0.0, 16.0))
                                .child(box_node("fac-sp-0", 50.0, 20.0))
                                .child(box_node("fac-sp-1", 60.0, 20.0)),
                        )
                        .direction(Direction::Rtl),
                    )
                    // 2. Grid (px + star + span)
                    .child(
                        Grid::new()
                            .w(px(300.0))
                            .h(px(80.0))
                            .column_definitions([
                                ColumnDefinition::px(100.0),
                                ColumnDefinition::star(1.0),
                            ])
                            .row_definitions([RowDefinition::px(40.0), RowDefinition::star(1.0)])
                            .item(
                                GridItem::new(div().id("fac-grid-0").size_full().test_support())
                                    .row(0)
                                    .column(0),
                            )
                            .item(
                                GridItem::new(div().id("fac-grid-span").size_full().test_support())
                                    .row(0)
                                    .column(1)
                                    .row_span(2),
                            ),
                    )
                    // 3. WrapPanel
                    .child(
                        WrapPanel::new()
                            .w(px(220.0))
                            .horizontal_spacing(px(10.0))
                            .vertical_spacing(px(10.0))
                            .item_width(px(100.0))
                            .item_height(px(24.0))
                            .child(div().id("fac-wp-0").size_full().test_support())
                            .child(div().id("fac-wp-1").size_full().test_support())
                            .child(div().id("fac-wp-2").size_full().test_support()),
                    )
                    // 4. UniformGrid
                    .child(
                        UniformGrid::new()
                            .w(px(320.0))
                            .h(px(60.0))
                            .rows(1)
                            .columns(3)
                            .first_column(1)
                            .column_spacing(px(10.0))
                            .child(div().id("fac-ug-0").size_full().test_support()),
                    )
                    // 5. Canvas
                    .child(
                        Canvas::new().w(px(240.0)).h(px(60.0)).item(
                            CanvasItem::new(box_node("fac-cv-0", 40.0, 20.0))
                                .left(px(30.0))
                                .top(px(15.0))
                                .z_index(2),
                        ),
                    )
                    // 6. TwoPaneView
                    .child(
                        TwoPaneView::new("fac-tpv")
                            .w(px(700.0))
                            .h(px(60.0))
                            .pane1_length(GridLength::px(200.0))
                            .pane2_length(GridLength::star(1.0))
                            .wide_mode_configuration(TwoPaneViewWideModeConfiguration::LeftRight)
                            .pane_priority(TwoPaneViewPriority::Pane1)
                            .on_mode_changed(move |mode, _, _| modes.borrow_mut().push(mode))
                            .pane1(div().id("fac-tp-1").size_full().test_support())
                            .pane2(div().id("fac-tp-2").size_full().test_support()),
                    )
                    // 7. GridSplitter
                    .child(
                        div()
                            .h(px(40.0))
                            .flex()
                            .flex_row()
                            .child(div().w(px(self.split_width)).h_full())
                            .child(
                                GridSplitter::vertical("fac-splitter")
                                    .value(self.split_width)
                                    .min(100.0)
                                    .max(300.0)
                                    .track_focus(&self.splitter_focus)
                                    .accessibility_label("Facade Splitter")
                                    .on_value_change(move |next, _, cx| {
                                        this.update(cx, |s, cx| {
                                            s.split_width = next;
                                            cx.notify();
                                        });
                                    }),
                            ),
                    )
                    // 8. RelativePanel
                    .child(
                        RelativePanel::new()
                            .w(px(300.0))
                            .h(px(60.0))
                            .item(
                                RelativePanelItem::new(
                                    "body",
                                    div().id("fac-rp-body").size_full().test_support(),
                                )
                                .right_of("lead")
                                .align_right_with_panel(true)
                                .align_top_with_panel(true)
                                .align_bottom_with_panel(true),
                            )
                            .item(
                                RelativePanelItem::new("lead", box_node("fac-rp-lead", 80.0, 40.0))
                                    .align_left_with_panel(true)
                                    .align_top_with_panel(true),
                            ),
                    )
                    // 9. VariableSizedWrapGrid
                    .child(
                        VariableSizedWrapGrid::new()
                            .orientation(Orientation::Horizontal)
                            .maximum_rows_or_columns(3)
                            .item_width(px(40.0))
                            .item_height(px(40.0))
                            .spacing(px(8.0))
                            .item(
                                VariableSizedWrapGridItem::new(
                                    div().id("fac-vsg-big").size_full().test_support(),
                                )
                                .row_span(2)
                                .column_span(2),
                            )
                            .item(VariableSizedWrapGridItem::new(
                                div().id("fac-vsg-small").size_full().test_support(),
                            )),
                    )
                    // 10. Viewbox
                    .child(
                        Viewbox::new()
                            .w(px(200.0))
                            .h(px(50.0))
                            .content_size(size(px(100.0), px(50.0)))
                            .stretch(Stretch::Uniform)
                            .child(div().id("fac-vb-content").size_full().test_support()),
                    )
            }
        }

        let tp_modes = Rc::new(RefCell::new(Vec::new()));
        let modes_cap = tp_modes.clone();
        let slot: Rc<RefCell<Option<Entity<LayoutSuiteHarness>>>> = Rc::new(RefCell::new(None));
        let slot_cap = slot.clone();

        let handle = cx
            .update(|cx| {
                WinUiRoot::open_window(
                    WindowOptions {
                        window_bounds: Some(gpui::WindowBounds::Windowed(gpui::Bounds::new(
                            point(px(0.0), px(0.0)),
                            size(px(900.0), px(900.0)),
                        ))),
                        ..WindowOptions::default()
                    },
                    cx,
                    move |_, cx| {
                        let e = cx.new(|cx| LayoutSuiteHarness {
                            split_width: 180.0,
                            splitter_focus: cx.focus_handle(),
                            tp_modes: modes_cap,
                        });
                        *slot_cap.borrow_mut() = Some(e.clone());
                        e
                    },
                )
            })
            .expect("open layout window");

        let entity = slot.borrow().clone().unwrap();

        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);

            // StackPanel RTL places child 0 to the right of child 1.
            let sp0 = window.find("fac-sp-0").bounds();
            let sp1 = window.find("fac-sp-1").bounds();
            assert!(sp0.origin.x > sp1.origin.x);

            // Grid column + row_span geometry.
            let g0 = window.find("fac-grid-0").bounds();
            let g_span = window.find("fac-grid-span").bounds();
            approx_px(g0.size.width, 100.0);
            approx_px(g_span.size.width, 200.0);
            approx_px(g_span.size.height, 80.0);

            // WrapPanel wraps item 2 onto second row.
            let wp0 = window.find("fac-wp-0").bounds();
            let wp2 = window.find("fac-wp-2").bounds();
            assert!(wp2.origin.y > wp0.origin.y);

            // UniformGrid first_column = 1 skips col 0.
            let ug0 = window.find("fac-ug-0").bounds();
            approx_px(ug0.origin.x, 110.0);

            // Canvas absolute positioning.
            let cv0 = window.find("fac-cv-0").bounds();
            approx_px(cv0.origin.x, 30.0);

            // TwoPaneView wide mode.
            let tp1 = window.find("fac-tp-1").bounds();
            let tp2 = window.find("fac-tp-2").bounds();
            approx_px(tp1.size.width, 200.0);
            approx_px(tp2.size.width, 500.0);
            assert_eq!(*tp_modes.borrow(), vec![TwoPaneViewMode::Wide]);

            // GridSplitter role & drag interaction.
            let splitter = window.find("fac-splitter");
            assert_eq!(splitter.role(), Some(Role::Splitter));
            let center = splitter.bounds().center();
            window.drag(center, point(center.x + px(40.0), center.y), cx);
            assert_approx(entity.read(cx).split_width, 220.0, 2.0, "splitter drag");

            // RelativePanel topological stretching.
            let rp_body = window.find("fac-rp-body").bounds();
            approx_px(rp_body.origin.x, 80.0);
            approx_px(rp_body.size.width, 220.0);

            // VariableSizedWrapGrid 2×2 span = 2*40 + 8 = 88.
            let vsg_big = window.find("fac-vsg-big").bounds();
            approx_px(vsg_big.size.width, 88.0);
            approx_px(vsg_big.size.height, 88.0);

            // Viewbox uniform scaling centers 100×50 inside 200×50.
            let vb = window.find("fac-vb-content").bounds();
            approx_px(vb.size.width, 100.0);
            approx_px(vb.size.height, 50.0);
            approx_px(vb.origin.x, 50.0);
        })
        .unwrap();
    }
}

// ===========================================================================
// 4. Icons (Icon, FontIcon, PathIcon, SymbolIcon, BitmapIcon, Symbol) &
//    Media/Scrolling (Image, AnimatedIcon, ParallaxView, AnimatedVisualPlayer,
//    AnnotatedScrollBar, ScrollView, MediaTransportControls)
// ===========================================================================

#[cfg(all(
    feature = "display",
    feature = "media",
    feature = "surfaces",
    feature = "media-controls",
    feature = "test-support"
))]
mod icons_media_scrolling_headless {
    use std::{cell::Cell, cell::RefCell, rc::Rc, sync::Arc, time::Duration};

    use gpui::{
        AppContext as _, Context, ElementId, Entity, FocusHandle, Image as GpuiImage, ImageFormat,
        IntoElement, ObjectFit, ParentElement as _, Render, Role, ScrollHandle, SharedString,
        Styled, TestAppContext, Window, WindowOptions, div, point, px, size,
    };
    use gpui_winui::{
        AnimatedIcon, AnimatedIconSource, AnimatedIconState, AnimatedVisualPlayer,
        AnimatedVisualPlayerState, AnnotatedScrollBar, AnnotatedScrollBarLabel, BitmapIcon,
        ClosureAnimatedVisualSource, ColorRole, CornerRadiusRole, Direction, FontIcon, Icon,
        IconName, Image, ImageStretch, MediaTransportControls, ParallaxView, PathIcon,
        ScrollSnapPoint, ScrollView, ScrollingContentOrientation, ScrollingScrollBarVisibility,
        SegoeGlyph, Symbol, SymbolIcon, ThemeScope, WinUiRoot, WinUiStrings, WinUiTheme, ZoomMode,
        active_annotated_label, clamp_zoom_factor, compute_parallax_offset, format_media_time,
        format_playback_rate, format_remaining_time, snap_scroll_offset,
        test::{TestQueryExt as _, TestWindowExt as _},
    };

    const ONE_BY_ONE_PNG: &[u8] = &[
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F,
        0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x60,
        0x60, 0xF8, 0xFF, 0x1F, 0x00, 0x03, 0x04, 0x01, 0xFE, 0x74, 0x89, 0x26, 0xA8, 0x00, 0x00,
        0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
    ];

    fn child_id(parent: &'static str, child: &'static str) -> ElementId {
        (ElementId::from(parent), child).into()
    }

    #[gpui::test]
    fn facade_icons_and_media_scrolling_controls(cx: &mut TestAppContext) {
        cx.update(|cx| gpui_winui::init(WinUiTheme::light().reduced_motion(true), cx));

        // Pure helper assertions through facade.
        assert_eq!(
            FontIcon::new(SegoeGlyph::BACK)
                .mirror_in_rtl(true)
                .resolved_glyph(Direction::Rtl)
                .as_ref(),
            SegoeGlyph::FORWARD.to_string()
        );
        assert_eq!(
            compute_parallax_offset(100.0, 0.0, 200.0, 60.0, true, false),
            -30.0
        );
        assert_eq!(
            compute_parallax_offset(100.0, 0.0, 200.0, 60.0, true, true),
            0.0
        );
        assert_eq!(clamp_zoom_factor(8.0, 0.25, 4.0), 4.0);
        assert_eq!(
            snap_scroll_offset(110.0, &[ScrollSnapPoint::repeated(0.0, 120.0, 0.0, 600.0)]),
            120.0
        );
        let labels = [
            AnnotatedScrollBarLabel::new("A", 0.0),
            AnnotatedScrollBarLabel::new("Z", 500.0),
        ];
        assert_eq!(active_annotated_label(&labels, 520.0).unwrap().content, "Z");
        assert_eq!(format_media_time(Duration::from_secs(65)), "1:05");
        assert_eq!(
            format_remaining_time(Duration::from_secs(30), Duration::from_secs(125)),
            "-1:35"
        );
        assert_eq!(format_playback_rate(1.25), "1.25x");

        let opened = Rc::new(Cell::new(0usize));
        let avp_progress = Rc::new(RefCell::new(Vec::<f32>::new()));
        let ai_captured = Rc::new(RefCell::new(Vec::<(f32, f32, bool)>::new()));

        struct MediaSuiteHarness {
            png: Arc<GpuiImage>,
            scroll: ScrollHandle,
            sv_focus: FocusHandle,
            avp_state: Entity<AnimatedVisualPlayerState>,
            opened: Rc<Cell<usize>>,
            avp_progress: Rc<RefCell<Vec<f32>>>,
            ai_captured: Rc<RefCell<Vec<(f32, f32, bool)>>>,
            asb_offset: f32,
            zoom: f32,
            is_playing: bool,
            is_muted: bool,
            reduced_motion: bool,
        }

        impl Render for MediaSuiteHarness {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let opened = self.opened.clone();
                let avp_p = self.avp_progress.clone();
                let ai_c = self.ai_captured.clone();
                let this_asb = cx.entity().clone();
                let this_zoom = cx.entity().clone();
                let this_play = cx.entity().clone();
                let this_mute = cx.entity().clone();

                let custom_ai =
                    AnimatedIconSource::from_fn(move |_, hover, press, _, _, mirrored, _| {
                        ai_c.borrow_mut().push((hover, press, mirrored));
                    });
                let avp_source = ClosureAnimatedVisualSource::new(
                    Duration::from_millis(500),
                    move |progress, _, _, _, _| {
                        avp_p.borrow_mut().push(progress);
                    },
                )
                .fallback_progress(0.25);

                ThemeScope::new(
                    div()
                        .size_full()
                        .p(px(12.0))
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        // Icons row: Icon, FontIcon, PathIcon, SymbolIcon, BitmapIcon
                        .child(
                            div()
                                .flex()
                                .gap(px(8.0))
                                .child(
                                    Icon::new(IconName::Settings)
                                        .filled(true)
                                        .size(px(20.0))
                                        .label("fac-icon", "Facade Icon"),
                                )
                                .child(
                                    FontIcon::new(SegoeGlyph::BACK)
                                        .mirror_in_rtl(true)
                                        .size(px(20.0))
                                        .label("fac-font-icon", "Facade FontIcon"),
                                )
                                .child(
                                    PathIcon::polygon([(0.2, 0.1), (0.9, 0.5), (0.2, 0.9)])
                                        .mirror_in_rtl(true)
                                        .size(px(20.0))
                                        .label("fac-path-icon", "Facade PathIcon"),
                                )
                                .child(
                                    SymbolIcon::new(Symbol::Play)
                                        .color_spec(ColorRole::AccentTextFillPrimary)
                                        .size(px(20.0))
                                        .label("fac-symbol-icon", "Facade SymbolIcon"),
                                )
                                .child(
                                    BitmapIcon::new(self.png.clone())
                                        .object_fit(ObjectFit::Contain)
                                        .size(px(24.0))
                                        .label("fac-bitmap-icon", "Facade BitmapIcon"),
                                ),
                        )
                        // Media row: Image, AnimatedIcon, ParallaxView, AnimatedVisualPlayer
                        .child(
                            div()
                                .flex()
                                .gap(px(8.0))
                                .child(
                                    Image::new("fac-image", self.png.clone())
                                        .w(px(64.0))
                                        .h(px(48.0))
                                        .stretch(ImageStretch::UniformToFill)
                                        .corner_radius(CornerRadiusRole::Overlay)
                                        .alt_text("Facade Image")
                                        .on_image_opened(move |_, _| {
                                            opened.set(opened.get() + 1);
                                        }),
                                )
                                .child(
                                    AnimatedIcon::new("fac-ai", custom_ai)
                                        .state(AnimatedIconState::Pressed)
                                        .mirror_in_rtl(true)
                                        .label("Facade AnimatedIcon"),
                                )
                                .child(
                                    ParallaxView::new()
                                        .id("fac-pv")
                                        .source(&self.scroll)
                                        .vertical_shift(80.0)
                                        .vertical_source_start_offset(0.0)
                                        .vertical_source_end_offset(200.0)
                                        .w(px(100.0))
                                        .h(px(48.0))
                                        .child(div().size_full()),
                                )
                                .child(
                                    AnimatedVisualPlayer::new("fac-avp", avp_source)
                                        .state(&self.avp_state)
                                        .w(px(48.0))
                                        .h(px(48.0))
                                        .accessibility_label("Facade Lottie"),
                                ),
                        )
                        // Scrolling row: AnnotatedScrollBar + ScrollView
                        .child(
                            div()
                                .flex()
                                .gap(px(12.0))
                                .child(
                                    div().w(px(140.0)).h(px(120.0)).flex().justify_end().child(
                                        AnnotatedScrollBar::new("fac-asb")
                                            .scroll_handle(&self.scroll)
                                            .current_offset(self.asb_offset)
                                            .scrollable_height(1000.0)
                                            .labels([
                                                AnnotatedScrollBarLabel::new("2025", 0.0),
                                                AnnotatedScrollBarLabel::new("2026", 500.0),
                                            ])
                                            .accessibility_label("Facade Timeline")
                                            .on_scroll_requested(move |offset, _, cx| {
                                                this_asb.update(cx, |s, cx| {
                                                    s.asb_offset = offset;
                                                    cx.notify();
                                                });
                                            }),
                                    ),
                                )
                                .child(
                                    ScrollView::new("fac-sv")
                                        .w(px(220.0))
                                        .h(px(120.0))
                                        .track_focus(&self.sv_focus)
                                        .content_orientation(ScrollingContentOrientation::Both)
                                        .horizontal_scroll_bar_visibility(
                                            ScrollingScrollBarVisibility::Auto,
                                        )
                                        .vertical_scroll_bar_visibility(
                                            ScrollingScrollBarVisibility::Auto,
                                        )
                                        .zoom_mode(ZoomMode::Enabled)
                                        .min_zoom_factor(0.5)
                                        .max_zoom_factor(2.0)
                                        .zoom_step(0.5)
                                        .zoom_factor(self.zoom)
                                        .accessibility_label("Facade ScrollView")
                                        .on_zoom_changed(move |next, _, cx| {
                                            this_zoom.update(cx, |s, cx| {
                                                s.zoom = next;
                                                cx.notify();
                                            });
                                        })
                                        .content_builder(|z, _, _| {
                                            div()
                                                .w(px(400.0))
                                                .h(px(200.0))
                                                .child(SharedString::from(format!("Zoom {z:.1}")))
                                                .into_any_element()
                                        }),
                                ),
                        )
                        // MediaTransportControls
                        .child(
                            MediaTransportControls::new("fac-mtc")
                                .is_playing(self.is_playing)
                                .position(Duration::from_secs(45))
                                .duration(Duration::from_secs(180))
                                .is_muted(self.is_muted)
                                .is_stop_button_visible(true)
                                .is_repeat_button_visible(true)
                                .accessibility_label("Facade Player Controls")
                                .on_play_pause(move |next, _, cx| {
                                    this_play.update(cx, |s, cx| {
                                        s.is_playing = next;
                                        cx.notify();
                                    });
                                })
                                .on_mute_change(move |muted, _, cx| {
                                    this_mute.update(cx, |s, cx| {
                                        s.is_muted = muted;
                                        cx.notify();
                                    });
                                }),
                        ),
                )
                .theme(WinUiTheme::light().reduced_motion(self.reduced_motion))
                .strings(WinUiStrings::default().play("播放"))
            }
        }

        let png = Arc::new(GpuiImage::from_bytes(
            ImageFormat::Png,
            ONE_BY_ONE_PNG.to_vec(),
        ));
        let scroll = ScrollHandle::new();
        scroll.set_offset(point(px(0.0), px(-100.0)));

        let avp_state = cx.update(|cx| {
            cx.new(|_| {
                let mut s = AnimatedVisualPlayerState::new().with_auto_play(false);
                s.set_progress(0.75);
                s
            })
        });

        let slot: Rc<RefCell<Option<Entity<MediaSuiteHarness>>>> = Rc::new(RefCell::new(None));
        let cap = slot.clone();
        let opened_cb = opened.clone();
        let avp_cb = avp_progress.clone();
        let ai_cb = ai_captured.clone();

        let handle = cx
            .update(|cx| {
                WinUiRoot::open_window(
                    WindowOptions {
                        window_bounds: Some(gpui::WindowBounds::Windowed(gpui::Bounds::new(
                            point(px(0.0), px(0.0)),
                            size(px(860.0), px(680.0)),
                        ))),
                        ..WindowOptions::default()
                    },
                    cx,
                    move |_, cx| {
                        let e = cx.new(|cx| MediaSuiteHarness {
                            png,
                            scroll,
                            sv_focus: cx.focus_handle(),
                            avp_state,
                            opened: opened_cb,
                            avp_progress: avp_cb,
                            ai_captured: ai_cb,
                            asb_offset: 0.0,
                            zoom: 1.0,
                            is_playing: false,
                            is_muted: false,
                            reduced_motion: true,
                        });
                        *cap.borrow_mut() = Some(e.clone());
                        e
                    },
                )
            })
            .expect("open media window");

        let entity = slot.borrow().clone().unwrap();

        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);

            // Icons & Image roles.
            for label in [
                "Facade Icon",
                "Facade FontIcon",
                "Facade PathIcon",
                "Facade SymbolIcon",
                "Facade BitmapIcon",
                "Facade Image",
                "Facade AnimatedIcon",
            ] {
                assert_eq!(window.find_by_label(label).role(), Some(Role::Image));
            }
            assert!(opened.get() >= 1);

            // Reduced motion: AnimatedIcon settled immediately to Pressed (1.0, 1.0),
            // ParallaxView offset is 0, and AnimatedVisualPlayer paints fallback 0.25.
            assert_eq!(
                ai_captured.borrow().last().copied(),
                Some((1.0, 1.0, false))
            );
            assert_eq!(
                window
                    .find(child_id("fac-pv", "parallax-content"))
                    .bounds()
                    .origin
                    .y,
                window.find("fac-pv").bounds().origin.y
            );
            assert_eq!(avp_progress.borrow().last().copied(), Some(0.25));

            // AnnotatedScrollBar click jumps to label offset 500.0.
            window.click(child_id("fac-asb", "label-1"), cx);
            assert_eq!(entity.read(cx).asb_offset, 500.0);

            // ScrollView renders and exposes ScrollView container.
            assert!(window.try_find_by_label("Facade ScrollView").is_some());

            // MediaTransportControls localized Play + toggle Play/Pause and Mute.
            assert_eq!(
                window.find(child_id("fac-mtc", "play-pause")).label(),
                Some("播放")
            );
            window.click(child_id("fac-mtc", "play-pause"), cx);
            assert!(entity.read(cx).is_playing);
            window.click(child_id("fac-mtc", "mute"), cx);
            assert!(entity.read(cx).is_muted);
        })
        .unwrap();
    }
}

// ===========================================================================
// 5. Collections, Commanding, Pickers, RichEditBox, Settings, TitleBar
// ===========================================================================

#[cfg(all(feature = "full", feature = "extras", feature = "test-support"))]
mod extras_headless {
    use std::{cell::Cell, cell::RefCell, rc::Rc, time::Duration};

    use gpui::{
        AppContext as _, Context, ElementId, Entity, InteractiveElement as _, IntoElement,
        ParentElement as _, Pixels, Render, Role, SharedString, StatefulInteractiveElement as _,
        Styled, TestAppContext, Window, WindowBackgroundAppearance, WindowDecorations,
        WindowOptions, div, point, px, size,
    };
    use gpui_winui::{
        AppBarButton, AppBarElementContainer, Argb, CalendarSelectionMode, CalendarView,
        CaptionButtonAction, ClockIdentifier, ColorPicker, ColorSpectrumShape, CommandBar,
        CommandBarButtonItem, CommandBarItem, DataGrid, DataGridColumn, DataGridRow, Date,
        DatePicker, DefaultLabelPosition, GridView, GridViewItem, IconName, ItemsRepeater,
        ItemsRepeaterLayout, ItemsView, ItemsViewItem, ItemsViewSelectionMode, LinedFlowLayout,
        ListBox, ListBoxItem, ListBoxSelectionMode, ListSelectionMode, PullDirection,
        RefreshContainer, RefreshVisualizer, RefreshVisualizerState, RichEditBox, RichEditBoxState,
        RichEditDocument, RichTextAlignment, SemanticZoom, SemanticZoomGroup, SettingsCard,
        SettingsExpander, SettingsExpanderItem, StackLayout, StandardUICommand,
        StandardUICommandKind, Time, TimePicker, TitleBar, TitleBarHeight, TreeItem,
        TreeSelectionMode, TreeState, TreeView, UniformGridLayout, Weekday, WinUiRoot,
        WinUiStrings, WinUiTheme, XamlUICommand,
        extras::color_picker::{argb_to_hsv, format_hex, parse_hex},
        set_winui_strings,
        test::{TestQueryExt as _, TestSupportExt as _, TestWindowExt as _},
        title_bar_window_options,
    };

    fn eid(a: &'static str, b: &'static str) -> ElementId {
        (ElementId::from(a), b).into()
    }

    fn eid3(a: &'static str, b: &'static str, c: &'static str) -> ElementId {
        (eid(a, b), c).into()
    }

    #[gpui::test]
    fn facade_collections_and_commanding(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_winui::init(WinUiTheme::light().reduced_motion(true), cx);
            set_winui_strings(
                WinUiStrings {
                    save: "Guardar".into(),
                    ..WinUiStrings::default()
                },
                cx,
            );
        });

        // Verify all 19 StandardUICommandKinds resolve non-empty icons & labels via facade.
        assert_eq!(StandardUICommandKind::ALL.len(), 19);
        let strings = WinUiStrings::default();
        for &kind in StandardUICommandKind::ALL {
            assert!(!kind.default_label(&strings).is_empty());
            assert!(!kind.default_icon().svg_bytes(false).is_empty());
        }

        struct CollectionsCommandingHarness {
            iv_selected: Vec<SharedString>,
            lb_selected: Vec<SharedString>,
            sz_zoomed_in: bool,
            sz_jumped: Option<SharedString>,
            grid_selected: Vec<SharedString>,
            dg_selected: Vec<SharedString>,
            dg_resized: Option<(SharedString, Pixels)>,
            tree_state: Entity<TreeState>,
            tree_selected: Vec<SharedString>,
            cmd_save_runs: Rc<Cell<usize>>,
            cmd_custom_runs: Rc<Cell<usize>>,
            custom_container_clicks: usize,
            cb_open: bool,
        }

        impl Render for CollectionsCommandingHarness {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let save_runs = self.cmd_save_runs.clone();
                let save_cmd = StandardUICommand::new(StandardUICommandKind::Save)
                    .can_execute(true)
                    .on_execute(move |_, _, _| save_runs.set(save_runs.get() + 1));

                let custom_runs = self.cmd_custom_runs.clone();
                let export_cmd = XamlUICommand::new("Export")
                    .icon(IconName::Print)
                    .keyboard_accelerator("Ctrl+E")
                    .can_execute(true)
                    .on_execute(move |_, _, _| custom_runs.set(custom_runs.get() + 1));

                let custom_host = AppBarElementContainer::new(
                    "fac-cb-host",
                    div()
                        .id("fac-cb-chip")
                        .test_support()
                        .role(Role::Button)
                        .px(px(8.0))
                        .h(px(28.0))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.custom_container_clicks += 1;
                            cx.notify();
                        }))
                        .child("LIVE"),
                );

                div()
                    .size_full()
                    .p(px(12.0))
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    // ItemsRepeater (StackLayout + LinedFlowLayout)
                    .child(
                        ItemsRepeater::new("fac-rep")
                            .layout(StackLayout::horizontal().spacing(px(6.0)))
                            .item_keys(["r1", "r2"])
                            .keyed_item_builder(|_, key, _, _| {
                                div()
                                    .id(ElementId::Name(format!("fac-rep-{key}").into()))
                                    .test_support()
                                    .child(key.clone())
                                    .into_any_element()
                            }),
                    )
                    .child(
                        ItemsRepeater::new("fac-flow")
                            .layout(
                                LinedFlowLayout::new()
                                    .line_height(px(24.0))
                                    .items_per_line(2),
                            )
                            .item_count(2)
                            .item_builder(|ix, _, _| {
                                div().child(format!("Flow {ix}")).into_any_element()
                            }),
                    )
                    // ItemsView
                    .child(
                        ItemsView::new("fac-iv")
                            .layout(ItemsRepeaterLayout::UniformGrid(
                                UniformGridLayout::new()
                                    .min_item_width(px(80.0))
                                    .min_item_height(px(32.0))
                                    .maximum_rows_or_columns(2),
                            ))
                            .selection_mode(ItemsViewSelectionMode::Multiple)
                            .selected_ids(self.iv_selected.clone())
                            .items([
                                ItemsViewItem::new("a", "Alpha").icon(IconName::Home),
                                ItemsViewItem::new("b", "Beta").disabled(true),
                            ])
                            .on_selection_changed(cx.listener(
                                |this, ids: &[SharedString], _, cx| {
                                    this.iv_selected = ids.to_vec();
                                    cx.notify();
                                },
                            )),
                    )
                    // ListBox
                    .child(
                        ListBox::new("fac-lb")
                            .selection_mode(ListBoxSelectionMode::Single)
                            .selected_ids(self.lb_selected.clone())
                            .items([
                                ListBoxItem::new("red", "Red"),
                                ListBoxItem::new("blue", "Blue"),
                            ])
                            .on_selection_changed(cx.listener(
                                |this, ids: &[SharedString], _, cx| {
                                    this.lb_selected = ids.to_vec();
                                    cx.notify();
                                },
                            )),
                    )
                    // SemanticZoom + RefreshVisualizer
                    .child(
                        div()
                            .flex()
                            .gap(px(12.0))
                            .child(
                                SemanticZoom::new("fac-sz")
                                    .header_title("Index")
                                    .is_zoomed_in_view_active(self.sz_zoomed_in)
                                    .zoomed_in_view(
                                        div().id("fac-sz-in").test_support().child("Items"),
                                    )
                                    .groups([SemanticZoomGroup::new("A", "Group A")])
                                    .on_view_change_started(cx.listener(
                                        |this, next: &bool, _, cx| {
                                            this.sz_zoomed_in = *next;
                                            cx.notify();
                                        },
                                    ))
                                    .on_jump_to_group(cx.listener(
                                        |this, g: &SharedString, _, cx| {
                                            this.sz_jumped = Some(g.clone());
                                            cx.notify();
                                        },
                                    )),
                            )
                            .child(
                                RefreshContainer::new("fac-rc")
                                    .pull_direction(PullDirection::TopToBottom)
                                    .content(
                                        RefreshVisualizer::new("fac-rv")
                                            .state(RefreshVisualizerState::Refreshing),
                                    ),
                            ),
                    )
                    // GridView + DataGrid + TreeView
                    .child(
                        GridView::new("fac-gv")
                            .columns(2)
                            .tile_width(px(80.0))
                            .tile_min_height(px(36.0))
                            .selection_mode(ListSelectionMode::Single)
                            .selected_ids(self.grid_selected.clone())
                            .items([
                                GridViewItem::new("t1", "Tile 1"),
                                GridViewItem::new("t2", "Tile 2"),
                            ])
                            .on_selection_change(cx.listener(
                                |this, ids: &[SharedString], _, cx| {
                                    this.grid_selected = ids.to_vec();
                                    cx.notify();
                                },
                            )),
                    )
                    .child(
                        DataGrid::new("fac-dg")
                            .max_height(px(100.0))
                            .selection_mode(ListSelectionMode::Multiple)
                            .selected_row_ids(self.dg_selected.clone())
                            .columns([
                                DataGridColumn::new("name", "Name").width(px(120.0)),
                                DataGridColumn::new("role", "Role").width(px(100.0)),
                            ])
                            .rows([
                                DataGridRow::new("u1", ["Alice", "Admin"]),
                                DataGridRow::new("u2", ["Bob", "Member"]),
                            ])
                            .on_selection_change(cx.listener(
                                |this, ids: &[SharedString], _, cx| {
                                    this.dg_selected = ids.to_vec();
                                    cx.notify();
                                },
                            ))
                            .on_column_resize(cx.listener(
                                |this, (col, width): &(SharedString, Pixels), _, cx| {
                                    this.dg_resized = Some((col.clone(), *width));
                                    cx.notify();
                                },
                            )),
                    )
                    .child(
                        TreeView::new("fac-tree", &self.tree_state)
                            .selection_mode(TreeSelectionMode::Multiple)
                            .selected_ids(self.tree_selected.clone())
                            .height(px(110.0))
                            .on_selection_change(cx.listener(
                                |this, ids: &[SharedString], _, cx| {
                                    this.tree_selected = ids.to_vec();
                                    cx.notify();
                                },
                            )),
                    )
                    // Commanding: AppBarButton + CommandBar + AppBarElementContainer
                    .child(
                        div()
                            .flex()
                            .gap(px(8.0))
                            .child(AppBarButton::from_standard_command(
                                "fac-abb-save",
                                save_cmd.clone(),
                            ))
                            .child(
                                CommandBar::new("fac-cmdbar")
                                    .default_label_position(DefaultLabelPosition::Right)
                                    .is_open(self.cb_open)
                                    .primary_command(CommandBarItem::standard_command(
                                        "save", save_cmd,
                                    ))
                                    .primary_command(CommandBarItem::command("export", export_cmd))
                                    .primary_command(CommandBarItem::element(custom_host))
                                    .secondary_command(CommandBarItem::button(
                                        CommandBarButtonItem::new("about", "About"),
                                    ))
                                    .on_is_open_change(cx.listener(|this, &open: &bool, _, cx| {
                                        this.cb_open = open;
                                        cx.notify();
                                    })),
                            ),
                    )
            }
        }

        let save_runs = Rc::new(Cell::new(0usize));
        let custom_runs = Rc::new(Cell::new(0usize));
        let sr = save_runs.clone();
        let cr = custom_runs.clone();
        let slot: Rc<RefCell<Option<Entity<CollectionsCommandingHarness>>>> =
            Rc::new(RefCell::new(None));
        let cap = slot.clone();

        let handle = cx
            .update(|cx| {
                WinUiRoot::open_window(
                    WindowOptions {
                        window_bounds: Some(gpui::WindowBounds::Windowed(gpui::Bounds::new(
                            point(px(0.0), px(0.0)),
                            size(px(960.0), px(960.0)),
                        ))),
                        ..WindowOptions::default()
                    },
                    cx,
                    move |_, cx| {
                        let tree_state = cx.new(|cx| {
                            TreeState::new(cx).items([TreeItem::new("root", "Root")
                                .expanded(true)
                                .children([
                                    TreeItem::new("c1", "Child 1"),
                                    TreeItem::new("c2", "Child 2"),
                                ])])
                        });
                        let e = cx.new(|_| CollectionsCommandingHarness {
                            iv_selected: Vec::new(),
                            lb_selected: Vec::new(),
                            sz_zoomed_in: true,
                            sz_jumped: None,
                            grid_selected: Vec::new(),
                            dg_selected: Vec::new(),
                            dg_resized: None,
                            tree_state,
                            tree_selected: Vec::new(),
                            cmd_save_runs: sr,
                            cmd_custom_runs: cr,
                            custom_container_clicks: 0,
                            cb_open: false,
                        });
                        *cap.borrow_mut() = Some(e.clone());
                        e
                    },
                )
            })
            .expect("open collections window");

        let entity = slot.borrow().clone().unwrap();

        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);

            // ItemsRepeater rendered keyed items.
            assert!(
                window
                    .try_find(ElementId::Name("fac-rep-r1".into()))
                    .is_some()
            );

            // ItemsView selects enabled item and ignores disabled item.
            window.click(ElementId::Name("fac-iv-item-b".into()), cx);
            assert!(entity.read(cx).iv_selected.is_empty());
            window.click(ElementId::Name("fac-iv-item-a".into()), cx);
            assert_eq!(entity.read(cx).iv_selected, vec![SharedString::from("a")]);

            // ListBox role and selection.
            assert_eq!(
                window.find(ElementId::Name("fac-lb".into())).role(),
                Some(Role::ListBox)
            );
            window.click(ElementId::Name("fac-lb-item-blue".into()), cx);
            assert_eq!(
                entity.read(cx).lb_selected,
                vec![SharedString::from("blue")]
            );

            // SemanticZoom toggles to group view and jumps back in.
            window.click(ElementId::Name("fac-sz-toggle-btn".into()), cx);
            assert!(!entity.read(cx).sz_zoomed_in);
            window.click(ElementId::Name("fac-sz-group-A".into()), cx);
            assert_eq!(entity.read(cx).sz_jumped, Some(SharedString::from("A")));
            assert!(entity.read(cx).sz_zoomed_in);

            // GridView & DataGrid selection + column resize.
            window.click(ElementId::Name("fac-gv-tile-t2".into()), cx);
            assert_eq!(
                entity.read(cx).grid_selected,
                vec![SharedString::from("t2")]
            );

            window.click(ElementId::Name("fac-dg-row-u1".into()), cx);
            assert_eq!(entity.read(cx).dg_selected, vec![SharedString::from("u1")]);
            window.click(ElementId::Name("fac-dg-col-resize-name".into()), cx);
            window.press("right", cx);
            assert_eq!(
                entity.read(cx).dg_resized,
                Some((SharedString::from("name"), px(136.0)))
            );

            // TreeView hierarchical tri-state propagation.
            window.click(ElementId::Name("fac-tree-node-c1".into()), cx);
            assert_eq!(
                window
                    .find(ElementId::Name("fac-tree-check-root".into()))
                    .indeterminate(),
                Some(true)
            );

            // StandardUICommand localized label, XamlUICommand, and AppBarElementContainer.
            assert_eq!(window.find("fac-abb-save").label(), Some("Guardar"));
            window.click("fac-abb-save", cx);
            window.click(ElementId::Name("fac-cmdbar-btn-save".into()), cx);
            window.click(ElementId::Name("fac-cmdbar-btn-export".into()), cx);
            window.click("fac-cb-chip", cx);
            assert_eq!(save_runs.get(), 2);
            assert_eq!(custom_runs.get(), 1);
            assert_eq!(entity.read(cx).custom_container_clicks, 1);
        })
        .unwrap();
    }

    #[gpui::test]
    fn facade_pickers_rich_edit_settings_and_title_bar(cx: &mut TestAppContext) {
        cx.update(|cx| gpui_winui::init(WinUiTheme::light().reduced_motion(true), cx));

        // Pure model verification for RichEditDocument, ColorPicker math, and title_bar_window_options.
        let mut doc = RichEditDocument::from_plain_text("Hello WinUI");
        doc.select(6..11);
        doc.toggle_bold();
        doc.set_alignment(RichTextAlignment::Center);
        assert_eq!(doc.to_markdown(), "Hello **WinUI**");
        assert!(doc.undo());
        assert_eq!(doc.current_alignment(), RichTextAlignment::Start);

        let blue = Argb::from_rgb(0x00, 0x78, 0xD4);
        assert_eq!(format_hex(blue, false), "#0078D4");
        assert_eq!(parse_hex("#0078D4", 255, false), Some(blue));

        let opts = title_bar_window_options(
            Some("Facade App"),
            gpui_winui::MaterialBackdrop::Mica,
            WindowOptions::default(),
        );
        assert_eq!(
            opts.window_background,
            WindowBackgroundAppearance::MicaBackdrop
        );
        assert_eq!(opts.window_decorations, Some(WindowDecorations::Client));
        assert!(opts.titlebar.expect("titlebar").appears_transparent);

        struct PickersRichSettingsChromeHarness {
            box_color: Argb,
            ring_color: Argb,
            cal_selected: Vec<Date>,
            dp_date: Option<Date>,
            tp_time: Option<Time>,
            reb_state: Entity<RichEditBoxState>,
            card_clicks: usize,
            expander_open: bool,
            nested_clicks: usize,
            tb_back_clicks: usize,
            tb_pane_open: bool,
            tb_actions: Vec<CaptionButtonAction>,
        }

        impl Render for PickersRichSettingsChromeHarness {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    // TitleBar (Standard 48px + Compact 32px)
                    .child(
                        TitleBar::new("fac-tb-std")
                            .height(TitleBarHeight::Standard)
                            .title("Facade App")
                            .show_back_button(true)
                            .is_pane_toggle_button_visible(true)
                            .is_pane_open(self.tb_pane_open)
                            .drag_region(false)
                            .show_caption_buttons(true)
                            .preview_caption_buttons(true)
                            .on_back(cx.listener(|this, _, _, cx| {
                                this.tb_back_clicks += 1;
                                cx.notify();
                            }))
                            .on_pane_toggle_requested(cx.listener(|this, _, _, cx| {
                                this.tb_pane_open = !this.tb_pane_open;
                                cx.notify();
                            }))
                            .on_caption_action(cx.listener(
                                |this, action: &CaptionButtonAction, _, cx| {
                                    this.tb_actions.push(*action);
                                    cx.notify();
                                },
                            )),
                    )
                    .child(
                        TitleBar::new("fac-tb-compact")
                            .compact()
                            .title("Compact")
                            .drag_region(false),
                    )
                    // Pickers row: Box ColorPicker, Ring ColorPicker, CalendarView
                    .child(
                        div()
                            .flex()
                            .gap(px(12.0))
                            .px(px(12.0))
                            .child(
                                ColorPicker::new("fac-cp-box")
                                    .color(self.box_color)
                                    .color_spectrum_shape(ColorSpectrumShape::Box)
                                    .is_alpha_enabled(true)
                                    .on_change(cx.listener(|this, argb: &Argb, _, cx| {
                                        this.box_color = *argb;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                ColorPicker::new("fac-cp-ring")
                                    .color(self.ring_color)
                                    .color_spectrum_shape(ColorSpectrumShape::Ring)
                                    .is_more_button_visible(true)
                                    .on_change(cx.listener(|this, argb: &Argb, _, cx| {
                                        this.ring_color = *argb;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                CalendarView::new("fac-cal")
                                    .selection_mode(CalendarSelectionMode::Multiple)
                                    .selected_dates(self.cal_selected.clone())
                                    .display_date(Date::constant(2026, 4, 15))
                                    .is_date_blackout(|d| {
                                        matches!(d.weekday(), Weekday::Saturday | Weekday::Sunday)
                                    })
                                    .on_selected_dates_change(cx.listener(
                                        |this, dates: &[Date], _, cx| {
                                            this.cal_selected = dates.to_vec();
                                            cx.notify();
                                        },
                                    )),
                            ),
                    )
                    // DatePicker + TimePicker
                    .child(
                        div()
                            .flex()
                            .gap(px(12.0))
                            .px(px(12.0))
                            .child(
                                DatePicker::new("fac-dp")
                                    .header("Date")
                                    .date(self.dp_date)
                                    .on_change(cx.listener(|this, d: &Date, _, cx| {
                                        this.dp_date = Some(*d);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                TimePicker::new("fac-tp")
                                    .header("Time")
                                    .clock_identifier(ClockIdentifier::TwentyFourHour)
                                    .minute_increment(15)
                                    .time(self.tp_time)
                                    .on_change(cx.listener(|this, t: &Time, _, cx| {
                                        this.tp_time = Some(*t);
                                        cx.notify();
                                    })),
                            ),
                    )
                    // RichEditBox + SettingsCard + SettingsExpander
                    .child(
                        div()
                            .px(px(12.0))
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                RichEditBox::new("fac-reb", &self.reb_state)
                                    .header("Rich Notes")
                                    .show_toolbar(true)
                                    .accessibility_label("Facade RichEditBox"),
                            )
                            .child(
                                SettingsCard::new("fac-sc", "Personalization")
                                    .description("Colors and theme")
                                    .header_icon(IconName::Color)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.card_clicks += 1;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                SettingsExpander::new("fac-se", "Advanced")
                                    .expanded(self.expander_open)
                                    .on_expanded_change(cx.listener(|this, next: &bool, _, cx| {
                                        this.expander_open = *next;
                                        cx.notify();
                                    }))
                                    .item(
                                        SettingsExpanderItem::new("fac-se-item", "Diagnostics")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.nested_clicks += 1;
                                                cx.notify();
                                            })),
                                    ),
                            ),
                    )
            }
        }

        let slot: Rc<RefCell<Option<Entity<PickersRichSettingsChromeHarness>>>> =
            Rc::new(RefCell::new(None));
        let cap = slot.clone();

        let handle = cx
            .update(|cx| {
                WinUiRoot::open_window(
                    WindowOptions {
                        window_bounds: Some(gpui::WindowBounds::Windowed(gpui::Bounds::new(
                            point(px(0.0), px(0.0)),
                            size(px(1200.0), px(1200.0)),
                        ))),
                        ..WindowOptions::default()
                    },
                    cx,
                    move |_, cx| {
                        let reb_state = cx.new(RichEditBoxState::new);
                        let e = cx.new(|_| PickersRichSettingsChromeHarness {
                            box_color: Argb::from_rgba(0x00, 0x78, 0xD4, 0xFF),
                            ring_color: Argb::from_rgba(0x00, 0x78, 0xD4, 0xFF),
                            cal_selected: vec![Date::constant(2026, 4, 15)],
                            dp_date: Some(Date::constant(2026, 6, 10)),
                            tp_time: Some(Time::constant(9, 15, 0, 0)),
                            reb_state,
                            card_clicks: 0,
                            expander_open: false,
                            nested_clicks: 0,
                            tb_back_clicks: 0,
                            tb_pane_open: false,
                            tb_actions: Vec::new(),
                        });
                        *cap.borrow_mut() = Some(e.clone());
                        e
                    },
                )
            })
            .expect("open pickers window");

        let entity = slot.borrow().clone().unwrap();

        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);

            // TitleBar heights, Back, Pane toggle, and CaptionButtons.
            assert_eq!(window.find("fac-tb-std").bounds().size.height, px(48.0));
            assert_eq!(window.find("fac-tb-compact").bounds().size.height, px(32.0));
            window.click(eid("fac-tb-std", "back"), cx);
            window.click(eid("fac-tb-std", "pane-toggle"), cx);
            window.click(eid3("fac-tb-std", "caption-buttons", "minimize"), cx);
            assert_eq!(entity.read(cx).tb_back_clicks, 1);
            assert!(entity.read(cx).tb_pane_open);
            assert_eq!(
                entity.read(cx).tb_actions,
                vec![CaptionButtonAction::Minimize]
            );

            // ColorPicker Box spectrum & HSV tab.
            window.click_at(eid("fac-cp-box", "spectrum"), point(px(4.0), px(4.0)), cx);
            let near_white = entity.read(cx).box_color;
            assert!(near_white.red() > 220 && near_white.green() > 220);
            window.click(eid("fac-cp-box", "mode-hsv"), cx);
            assert_eq!(
                window.find(eid("fac-cp-box", "mode-hsv")).selected(),
                Some(true)
            );

            // ColorPicker Ring spectrum + more-button toggle + value slider.
            assert_eq!(
                window.find(eid("fac-cp-ring", "more-button")).expanded(),
                Some(false)
            );
            window.click(eid("fac-cp-ring", "more-button"), cx);
            assert_eq!(
                window.find(eid("fac-cp-ring", "more-button")).expanded(),
                Some(true)
            );
            let ring_bounds = window.find(eid("fac-cp-ring", "spectrum")).bounds();
            window.click_at(
                eid("fac-cp-ring", "spectrum"),
                point(ring_bounds.size.width / 2.0, ring_bounds.size.height / 2.0),
                cx,
            );
            assert!(argb_to_hsv(entity.read(cx).ring_color).s < 0.15);

            // CalendarView weekday selection & blackout Saturday disabled.
            window.click(eid("fac-cal", "day-2026-04-16"), cx);
            assert_eq!(
                entity.read(cx).cal_selected,
                vec![Date::constant(2026, 4, 15), Date::constant(2026, 4, 16)]
            );
            assert_eq!(
                window.find(eid("fac-cal", "day-2026-04-18")).disabled(),
                Some(true)
            );

            // DatePicker flyout step & Accept.
            window.click("fac-dp", cx);
            window.click(eid3("fac-dp", "col-month", "down"), cx);
            window.click(eid3("fac-dp", "actions", "accept"), cx);
            assert_eq!(entity.read(cx).dp_date, Some(Date::constant(2026, 7, 10)));

            // TimePicker 24h step (+15m -> 09:30) & Accept.
            window.click("fac-tp", cx);
            window.click(eid3("fac-tp", "col-minute", "down"), cx);
            window.click(eid3("fac-tp", "actions", "accept"), cx);
            assert_eq!(entity.read(cx).tp_time, Some(Time::constant(9, 30, 0, 0)));

            // RichEditBox mounted and interactive via state.
            assert!(window.try_find_by_label("Facade RichEditBox").is_some());
            let reb_state = entity.read(cx).reb_state.clone();
            reb_state.update(cx, |state, cx| {
                state.insert_text("Fluent", cx);
            });
            assert_eq!(reb_state.read(cx).plain_text(), "Fluent");

            // SettingsCard & SettingsExpander.
            window.click(ElementId::Name("fac-sc".into()), cx);
            assert_eq!(entity.read(cx).card_clicks, 1);
            window.click(ElementId::Name("fac-se-trigger".into()), cx);
            assert!(entity.read(cx).expander_open);
        })
        .unwrap();

        cx.background_executor
            .advance_clock(Duration::from_millis(300));

        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            window.click(ElementId::Name("fac-se-item".into()), cx);
            assert_eq!(entity.read(cx).nested_clicks, 1);
        })
        .unwrap();
    }
}

// ===========================================================================
// 6. Core interactive shell integration: WinUiRoot + ThemeScope +
//    NavigationView + TabView + ContentDialog + PasswordBox + ToggleSwitch +
//    ProgressBar / ProgressRing
// ===========================================================================

#[cfg(all(feature = "full", feature = "test-support"))]
mod core_shell_headless {
    use std::{cell::RefCell, f32::consts::TAU, rc::Rc, time::Duration};

    use gpui::{
        AppContext as _, Context, ElementId, Entity, FocusHandle, InputEvent as _, IntoElement,
        Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _,
        Render, Role, SharedString, Styled, TestAppContext, Window, WindowOptions, div, point, px,
        size,
    };
    use gpui_winui::{
        Button, ContentDialog, ContentDialogButton, Density, Direction, IconName, NavigationView,
        NavigationViewItem, NavigationViewPaneDisplayMode, PasswordBox, PasswordRevealMode,
        ProgressBar, ProgressRing, ProgressState, ReduceMotionPreference, TabView, TabViewItem,
        TabWidthMode, TextBoxState, ThemeScope, ToggleSwitch, WinUiRoot, WinUiTheme,
        set_reduce_motion_preference,
        test::{TestQueryExt as _, TestWindowExt as _},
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

    #[gpui::test]
    fn facade_core_interactive_shell_end_to_end(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_winui::init(WinUiTheme::light(), cx);
            set_reduce_motion_preference(ReduceMotionPreference::Reduce, cx);
        });

        // Verify ProgressBar / ProgressRing KeyframeTrack & reduced_motion math through facade.
        let [b1, b2] = ProgressBar::indeterminate_segments(Duration::from_millis(1040), false);
        assert!(b1.1 - b1.0 > 0.05 && b2.1 - b2.0 > 0.05 && b2.1 < b1.0);
        assert_eq!(
            ProgressBar::indeterminate_segments(Duration::from_millis(1040), true),
            [(0.32, 0.68), (0.0, 0.0)]
        );
        let (_, peak_sweep) = ProgressRing::indeterminate_arc(Duration::from_millis(1000), false);
        assert!(peak_sweep > TAU * 0.65);

        struct ShellHarness {
            nav_selected: SharedString,
            tabs: Vec<(SharedString, SharedString, bool)>,
            active_tab: SharedString,
            password_state: Entity<TextBoxState>,
            toggle_on: bool,
            dialog_open: bool,
            dialog_events: Rc<RefCell<Vec<&'static str>>>,
            dialog_trigger_focus: FocusHandle,
        }

        impl Render for ShellHarness {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let entity = cx.entity();
                let e_nav = entity.clone();
                let e_tab_sel = entity.clone();
                let e_tab_add = entity.clone();
                let e_tab_close = entity.clone();
                let e_toggle = entity.clone();
                let e_dlg_open = entity.clone();
                let e_dlg_primary = entity.clone();
                let e_dlg_close = entity.clone();
                let e_dlg_change = entity.clone();
                let dlg_events_p = self.dialog_events.clone();
                let dlg_events_c = self.dialog_events.clone();

                let body = div()
                    .p(px(12.0))
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(
                        ThemeScope::new(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(8.0))
                                .child(
                                    PasswordBox::new("shell-pw", &self.password_state)
                                        .header("Passphrase")
                                        .reveal_mode(PasswordRevealMode::Peek),
                                )
                                .child(
                                    ToggleSwitch::new("shell-toggle")
                                        .header("Telemetry")
                                        .checked(self.toggle_on)
                                        .accessibility_label("Shell Telemetry Switch")
                                        .on_change(move |next, _, _, cx| {
                                            e_toggle.update(cx, |s, cx| {
                                                s.toggle_on = next;
                                                cx.notify();
                                            });
                                        }),
                                )
                                .child(
                                    ProgressBar::new("shell-pbar")
                                        .state(ProgressState::Determinate(0.65))
                                        .width(px(220.0))
                                        .accessibility_label("Shell ProgressBar"),
                                )
                                .child(
                                    ProgressRing::new("shell-pring")
                                        .state(ProgressState::Indeterminate)
                                        .size(px(32.0))
                                        .accessibility_label("Shell ProgressRing"),
                                ),
                        )
                        .theme(WinUiTheme::dark())
                        .density(Density::Compact)
                        .direction(Direction::Ltr),
                    )
                    .child(
                        Button::new("shell-open-dlg")
                            .label("Open Confirm Dialog")
                            .track_focus(&self.dialog_trigger_focus)
                            .on_click(move |_, _, cx| {
                                e_dlg_open.update(cx, |s, cx| {
                                    s.dialog_open = true;
                                    cx.notify();
                                });
                            }),
                    );

                let mut tab_view = TabView::new("shell-tabs")
                    .selected_key(self.active_tab.clone())
                    .tab_width_mode(TabWidthMode::Equal)
                    .on_select(move |key, _, cx| {
                        let key = key.clone();
                        e_tab_sel.update(cx, |s, cx| {
                            s.active_tab = key;
                            cx.notify();
                        });
                    })
                    .on_add_tab(move |_, cx| {
                        e_tab_add.update(cx, |s, cx| {
                            let idx = s.tabs.len() + 1;
                            let k = SharedString::from(format!("tab-{idx}"));
                            s.tabs.push((
                                k.clone(),
                                SharedString::from(format!("Tab {idx}")),
                                true,
                            ));
                            s.active_tab = k;
                            cx.notify();
                        });
                    })
                    .on_close_tab(move |key, _, cx| {
                        let key = key.clone();
                        e_tab_close.update(cx, |s, cx| {
                            s.tabs.retain(|(k, _, _)| k != &key);
                            if s.active_tab == key
                                && let Some((first, _, _)) = s.tabs.first()
                            {
                                s.active_tab = first.clone();
                            }
                            cx.notify();
                        });
                    })
                    .content(body);

                for (key, title, closable) in &self.tabs {
                    tab_view = tab_view.tab(
                        TabViewItem::new(key.clone(), title.clone())
                            .icon(IconName::Document)
                            .closable(*closable)
                            .accessibility_label(SharedString::from(format!("Shell {title}"))),
                    );
                }

                div()
                    .size_full()
                    .child(
                        NavigationView::new("shell-nav")
                            .pane_display_mode(NavigationViewPaneDisplayMode::Left)
                            .selected_key(self.nav_selected.clone())
                            .accessibility_label("Shell Navigation")
                            .item(
                                NavigationViewItem::new("home", "Home")
                                    .icon(IconName::Home)
                                    .accessibility_label("Shell Nav Home"),
                            )
                            .item(
                                NavigationViewItem::new("security", "Security")
                                    .icon(IconName::Shield)
                                    .accessibility_label("Shell Nav Security"),
                            )
                            .footer_item(
                                NavigationViewItem::new("settings", "Settings")
                                    .icon(IconName::Settings)
                                    .accessibility_label("Shell Nav Settings"),
                            )
                            .on_select(move |key, _, cx| {
                                let key = key.clone();
                                e_nav.update(cx, |s, cx| {
                                    s.nav_selected = key;
                                    cx.notify();
                                });
                            })
                            .content(tab_view),
                    )
                    .child(
                        ContentDialog::new("shell-dialog")
                            .open(self.dialog_open)
                            .title("Apply Changes")
                            .accessibility_label("Shell Confirm Dialog")
                            .body(div().child("Save workspace security settings?"))
                            .primary_button_text("Save")
                            .close_button_text("Cancel")
                            .default_button(ContentDialogButton::Primary)
                            .on_primary(move |_, cx| {
                                dlg_events_p.borrow_mut().push("primary");
                                e_dlg_primary.update(cx, |s, cx| {
                                    s.dialog_open = false;
                                    cx.notify();
                                });
                            })
                            .on_close(move |_, cx| {
                                dlg_events_c.borrow_mut().push("close");
                                e_dlg_close.update(cx, |s, cx| {
                                    s.dialog_open = false;
                                    cx.notify();
                                });
                            })
                            .on_open_change(move |open, _, cx| {
                                e_dlg_change.update(cx, |s, cx| {
                                    s.dialog_open = open;
                                    cx.notify();
                                });
                            }),
                    )
            }
        }

        let dialog_events = Rc::new(RefCell::new(Vec::new()));
        let ev_cap = dialog_events.clone();
        let slot: Rc<RefCell<Option<Entity<ShellHarness>>>> = Rc::new(RefCell::new(None));
        let cap = slot.clone();

        let handle = cx
            .update(|cx| {
                WinUiRoot::open_window(
                    WindowOptions {
                        window_bounds: Some(gpui::WindowBounds::Windowed(gpui::Bounds::new(
                            point(px(0.0), px(0.0)),
                            size(px(1024.0), px(720.0)),
                        ))),
                        ..WindowOptions::default()
                    },
                    cx,
                    move |window, cx| {
                        let password_state = cx.new(|cx| {
                            TextBoxState::new(window, cx)
                                .masked(true)
                                .default_value("WinUI3Secret")
                        });
                        let e = cx.new(|cx| ShellHarness {
                            nav_selected: SharedString::from("home"),
                            tabs: vec![
                                (
                                    SharedString::from("tab-1"),
                                    SharedString::from("Tab 1"),
                                    false,
                                ),
                                (
                                    SharedString::from("tab-2"),
                                    SharedString::from("Tab 2"),
                                    true,
                                ),
                            ],
                            active_tab: SharedString::from("tab-1"),
                            password_state,
                            toggle_on: false,
                            dialog_open: false,
                            dialog_events: ev_cap,
                            dialog_trigger_focus: cx.focus_handle(),
                        });
                        *cap.borrow_mut() = Some(e.clone());
                        e
                    },
                )
            })
            .expect("open shell window");

        let entity = slot.borrow().clone().unwrap();

        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);

            // 1. NavigationView switches between primary and footer items.
            assert_eq!(
                window.find_by_label("Shell Nav Home").selected(),
                Some(true)
            );
            window.click(nested_id("shell-nav", "nav-item", "security"), cx);
            assert_eq!(entity.read(cx).nav_selected.as_ref(), "security");
            window.click(nested_id("shell-nav", "nav-item", "settings"), cx);
            assert_eq!(entity.read(cx).nav_selected.as_ref(), "settings");

            // 2. TabView switches tabs, adds a tab, and closes a tab.
            window.click(nested_id("shell-tabs", "tab", "tab-2"), cx);
            assert_eq!(entity.read(cx).active_tab.as_ref(), "tab-2");
            window.click(child_id("shell-tabs", "add-tab"), cx);
            assert_eq!(entity.read(cx).tabs.len(), 3);
            window.click(nested_id("shell-tabs", "close", "tab-2"), cx);
            assert_eq!(entity.read(cx).tabs.len(), 2);

            // 3. PasswordBox Peek reveals while pointer is held and re-masks on release.
            let pw = entity.read(cx).password_state.clone();
            assert!(pw.read(cx).presentation().is_masked());
            let reveal_center = window
                .find(child_id("shell-pw", "reveal"))
                .bounds()
                .center();
            window.dispatch_event(
                MouseMoveEvent {
                    position: reveal_center,
                    pressed_button: None,
                    modifiers: Modifiers::default(),
                }
                .to_platform_input(),
                cx,
            );
            window.dispatch_event(
                MouseDownEvent {
                    button: MouseButton::Left,
                    position: reveal_center,
                    modifiers: Modifiers::default(),
                    click_count: 1,
                    first_mouse: false,
                }
                .to_platform_input(),
                cx,
            );
            window.render_frame(cx);
            assert!(!pw.read(cx).presentation().is_masked());
            window.dispatch_event(
                MouseUpEvent {
                    button: MouseButton::Left,
                    position: reveal_center,
                    modifiers: Modifiers::default(),
                    click_count: 1,
                }
                .to_platform_input(),
                cx,
            );
            window.render_frame(cx);
            assert!(pw.read(cx).presentation().is_masked());

            // 4. ToggleSwitch toggles state and updates a11y checked state.
            assert_eq!(window.find("shell-toggle").checked(), Some(false));
            window.click("shell-toggle", cx);
            assert!(entity.read(cx).toggle_on);
            assert_eq!(window.find("shell-toggle").checked(), Some(true));

            // 5. ProgressBar & ProgressRing render with ProgressIndicator a11y role.
            assert_eq!(
                window.find_by_label("Shell ProgressBar").role(),
                Some(Role::ProgressIndicator)
            );
            assert_eq!(
                window.find_by_label("Shell ProgressRing").role(),
                Some(Role::ProgressIndicator)
            );

            // 6. ContentDialog opens, triggers primary action, and closes cleanly.
            window.click("shell-open-dlg", cx);
            assert!(entity.read(cx).dialog_open);
            assert_eq!(
                window.find_by_label("Shell Confirm Dialog").role(),
                Some(Role::Dialog)
            );
            window.click(child_id("shell-dialog", "primary"), cx);
            assert!(!entity.read(cx).dialog_open);
            assert_eq!(dialog_events.borrow().as_slice(), ["primary"]);

            // Re-open ContentDialog and dismiss with Escape.
            window.click("shell-open-dlg", cx);
            assert!(entity.read(cx).dialog_open);
            window.press("escape", cx);
            assert!(!entity.read(cx).dialog_open);
            assert_eq!(dialog_events.borrow().as_slice(), ["primary", "close"]);
        })
        .unwrap();
    }
}
