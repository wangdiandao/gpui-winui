use std::{cell::RefCell, rc::Rc, time::Duration};

use gpui::{
    AppContext as _, Context, ElementId, Entity, FontWeight, IntoElement, ParentElement as _,
    Render, Styled, TestAppContext, TextAlign, Window, WindowOptions, canvas, div, px,
};
use gpui_base::ThemeAppearance;
use gpui_winui_foundation::{
    AccentPalette, Argb, Backdrop, CheckboxState, ColorRole, ColorScheme, CubicBezier, Density,
    Direction, ElevationBorder, ElevationBorderRole, ElevationLevel, FontFamilies,
    HighContrastPalette, Instant, InteractionSource, InteractionState, LoopClock, MaterialBackdrop,
    MaterialContext, MotionDuration, MotionSpec, MotionStatus, OpticalRamp, ReduceMotionPreference,
    RetargetTransition, SystemThemeSnapshot, SystemThemeTracker, ThemeMode, ThemeScope,
    TooltipPlacement, TypeRole, Typography, WinUiRoot, WinUiStrings, WinUiTheme,
    animate_with_status, argb_from_win32_colorref, argb_to_hsla, clamp_text_scale,
    current_base_theme, current_winui_strings, current_winui_theme, elevation_shadows,
    font_for_role, high_contrast_palette_from_win32_colorrefs, hsla_to_argb, mono_font_for_role,
    mono_font_for_style, mono_text_style, observe_system_theme, observe_window_system_theme,
    optical_font_family, project_base_theme, set_reduce_motion_preference, set_window_winui_theme,
    set_winui_theme, system_high_contrast_palette, system_text_scale, system_theme,
    system_transparency_enabled, test::TestWindowExt as _, theme_prefers_dark_chrome,
    window_winui_theme, winui_theme,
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
fn dark_theme_on_light_os_window_supports_dwm_mica_polarity_override(cx: &mut TestAppContext) {
    assert!(!theme_prefers_dark_chrome(&WinUiTheme::light()));
    assert!(theme_prefers_dark_chrome(&WinUiTheme::dark()));
    assert!(theme_prefers_dark_chrome(&WinUiTheme::high_contrast()));
    assert!(!theme_prefers_dark_chrome(
        &WinUiTheme::high_contrast().colors(ColorScheme::high_contrast_with_palette(
            HighContrastPalette::DESERT
        ))
    ));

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
        let dark_mica = WinUiTheme::dark().backdrop(MaterialBackdrop::Mica);
        let resolved = Backdrop::resolve_window(&dark_mica, window);
        let expect_native = cfg!(target_os = "windows")
            && window.is_window_active()
            && system_transparency_enabled();
        assert_eq!(resolved.uses_native_dwm, expect_native);
        if expect_native {
            assert_eq!(resolved.fill.a, 0.0);
        } else {
            assert_eq!(
                hsla_to_argb(resolved.fill),
                dark_mica.color(ColorRole::SolidBackgroundFillBase)
            );
        }

        let dark_mica_alt = WinUiTheme::dark().backdrop(MaterialBackdrop::MicaAlt);
        let resolved_alt = Backdrop::resolve_window(&dark_mica_alt, window);
        assert_eq!(resolved_alt.uses_native_dwm, expect_native);

        // High Contrast always falls back to opaque solid even on Windows.
        let hc_mica = WinUiTheme::high_contrast().backdrop(MaterialBackdrop::Mica);
        let resolved_hc = Backdrop::resolve_window(&hc_mica, window);
        assert!(!resolved_hc.uses_native_dwm);
        assert!(resolved_hc.border.is_some());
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

fn to_win32_colorref(color: Argb) -> u32 {
    u32::from(color.red()) | (u32::from(color.green()) << 8) | (u32::from(color.blue()) << 16)
}

#[test]
fn win32_colorref_converts_live_high_contrast_palettes_accurately() {
    // Win32 COLORREF layout is 0x00BBGGRR.
    assert_eq!(
        argb_from_win32_colorref(0x00D4_7800),
        Argb::from_rgb(0x00, 0x78, 0xD4)
    );
    // Upper byte (flags/alpha in Win32) is masked out; Argb is always opaque.
    assert_eq!(
        argb_from_win32_colorref(0xFF12_3456),
        Argb::from_rgb(0x56, 0x34, 0x12)
    );

    for preset in [
        HighContrastPalette::AQUATIC,
        HighContrastPalette::DESERT,
        HighContrastPalette::DUSK,
        HighContrastPalette::NIGHT_SKY,
    ] {
        let raw = [
            to_win32_colorref(preset.window),
            to_win32_colorref(preset.window_text),
            to_win32_colorref(preset.highlight),
            to_win32_colorref(preset.highlight_text),
            to_win32_colorref(preset.button_face),
            to_win32_colorref(preset.button_text),
            to_win32_colorref(preset.gray_text),
            to_win32_colorref(preset.hotlight),
        ];
        let parsed = high_contrast_palette_from_win32_colorrefs(raw);
        assert_eq!(parsed, preset);

        let scheme = ColorScheme::high_contrast_with_palette(parsed);
        assert_eq!(
            scheme.color(ColorRole::SolidBackgroundFillBase),
            preset.window
        );
        assert_eq!(scheme.color(ColorRole::TextFillPrimary), preset.window_text);
        assert_eq!(scheme.color(ColorRole::AccentFillDefault), preset.highlight);
        assert_eq!(
            scheme.color(ColorRole::TextOnAccentFillPrimary),
            preset.highlight_text
        );
        assert_eq!(
            scheme.color(ColorRole::ControlFillDefault),
            preset.button_face
        );
        assert_eq!(
            scheme.color(ColorRole::ControlStrokeDefault),
            preset.button_text
        );
        assert_eq!(scheme.color(ColorRole::TextFillDisabled), preset.gray_text);
        assert_eq!(
            scheme.color(ColorRole::AccentTextFillPrimary),
            preset.hotlight
        );
    }

    // Smoke check host query always produces opaque colors.
    let host_palette = system_high_contrast_palette();
    assert!(host_palette.window.is_opaque());
    assert!(host_palette.window_text.is_opaque());
}

#[test]
fn text_scale_clamping_handles_bounds_and_non_finite_values() {
    assert_eq!(clamp_text_scale(0.5), 1.0);
    assert_eq!(clamp_text_scale(-2.0), 1.0);
    assert_eq!(clamp_text_scale(1.0), 1.0);
    assert_eq!(clamp_text_scale(1.35), 1.35);
    assert_eq!(clamp_text_scale(2.0), 2.0);
    assert_eq!(clamp_text_scale(2.25), 2.0);
    assert_eq!(clamp_text_scale(f64::NAN), 1.0);
    assert_eq!(clamp_text_scale(f64::INFINITY), 1.0);
    assert_eq!(clamp_text_scale(f64::NEG_INFINITY), 1.0);

    let host_scale = system_text_scale();
    assert!((1.0..=2.0).contains(&host_scale));
}

#[test]
fn system_theme_tracker_reacts_to_accent_hc_palette_transparency_and_text_scale() {
    let custom_accent = AccentPalette::new(
        Argb::from_rgb(0xE0, 0xB3, 0xFF),
        Argb::from_rgb(0xC2, 0x7D, 0xFF),
        Argb::from_rgb(0xA3, 0x47, 0xFF),
        Argb::from_rgb(0x88, 0x17, 0x98),
        Argb::from_rgb(0x6E, 0x12, 0x7A),
        Argb::from_rgb(0x52, 0x0D, 0x5C),
        Argb::from_rgb(0x38, 0x08, 0x40),
    );

    let builds = Rc::new(RefCell::new(0usize));
    let builds_clone = builds.clone();
    let mut tracker = SystemThemeTracker::new(move |mode| {
        *builds_clone.borrow_mut() += 1;
        WinUiTheme::new(mode)
    });

    let base_snapshot = SystemThemeSnapshot {
        mode: ThemeMode::Light,
        accent: AccentPalette::DEFAULT,
        high_contrast_palette: None,
        transparency_enabled: true,
        text_scale: 1.0,
    };

    // Initial snapshot triggers a build.
    let u0 = tracker
        .next_update(base_snapshot)
        .expect("initial update must apply");
    assert_eq!(u0.theme.mode(), ThemeMode::Light);
    assert!(!u0.transparency_changed);
    assert_eq!(u0.theme.typography.text_scale(), 1.0);
    assert_eq!(*builds.borrow(), 1);

    // Identical snapshot is a no-op.
    assert!(tracker.next_update(base_snapshot).is_none());
    assert_eq!(*builds.borrow(), 1);

    // Accent change triggers rebuild even without Light/Dark flip.
    let accent_snapshot = SystemThemeSnapshot {
        accent: custom_accent,
        ..base_snapshot
    };
    let u1 = tracker
        .next_update(accent_snapshot)
        .expect("accent change must trigger rebuild");
    assert!(!u1.transparency_changed);
    assert_eq!(*builds.borrow(), 2);

    // Transparency toggle triggers rebuild and sets transparency_changed.
    let transparency_snapshot = SystemThemeSnapshot {
        transparency_enabled: false,
        ..accent_snapshot
    };
    let u2 = tracker
        .next_update(transparency_snapshot)
        .expect("transparency toggle must trigger rebuild");
    assert!(u2.transparency_changed);
    assert_eq!(*builds.borrow(), 3);

    // Text scale change feeds into WinUiTheme typography when builder left default 1.0.
    let scaled_snapshot = SystemThemeSnapshot {
        text_scale: 1.5,
        ..transparency_snapshot
    };
    let u3 = tracker
        .next_update(scaled_snapshot)
        .expect("text scale change must trigger rebuild");
    assert!(!u3.transparency_changed);
    assert_eq!(u3.theme.typography.text_scale(), 1.5);
    assert_eq!(*builds.borrow(), 4);

    // High Contrast activation injects live HC palette (Dusk instead of hardcoded Aquatic).
    let hc_dusk = SystemThemeSnapshot {
        mode: ThemeMode::HighContrast,
        high_contrast_palette: Some(HighContrastPalette::DUSK),
        ..scaled_snapshot
    };
    let u4 = tracker
        .next_update(hc_dusk)
        .expect("HC activation must trigger rebuild");
    assert_eq!(
        u4.theme.color(ColorRole::SolidBackgroundFillBase),
        HighContrastPalette::DUSK.window
    );
    assert_eq!(u4.theme.typography.text_scale(), 1.5);

    // Switching High Contrast preset (Dusk -> Desert) without ThemeMode flip triggers rebuild.
    let hc_desert = SystemThemeSnapshot {
        high_contrast_palette: Some(HighContrastPalette::DESERT),
        ..hc_dusk
    };
    let u5 = tracker
        .next_update(hc_desert)
        .expect("HC palette switch must trigger rebuild");
    assert_eq!(
        u5.theme.color(ColorRole::SolidBackgroundFillBase),
        HighContrastPalette::DESERT.window
    );
    assert_eq!(
        u5.theme.color(ColorRole::TextFillPrimary),
        HighContrastPalette::DESERT.window_text
    );

    // Explicit caller overrides (custom HC palette and custom text scale) are preserved.
    let mut custom_tracker = SystemThemeTracker::new(|_| {
        WinUiTheme::high_contrast()
            .colors(ColorScheme::high_contrast_with_palette(
                HighContrastPalette::NIGHT_SKY,
            ))
            .text_scale(1.25)
    });
    let u_custom = custom_tracker
        .next_update(hc_desert)
        .expect("custom tracker update");
    assert_eq!(
        u_custom.theme.color(ColorRole::SolidBackgroundFillBase),
        HighContrastPalette::NIGHT_SKY.window
    );
    assert_eq!(u_custom.theme.typography.text_scale(), 1.25);

    // SystemThemeSnapshot::to_theme applies accent, HC palette, and text scale cleanly.
    let built_dark = SystemThemeSnapshot {
        mode: ThemeMode::Dark,
        accent: custom_accent,
        high_contrast_palette: None,
        transparency_enabled: true,
        text_scale: 1.75,
    }
    .to_theme();
    assert_eq!(built_dark.mode(), ThemeMode::Dark);
    assert_eq!(
        built_dark.color(ColorRole::AccentFillDefault),
        custom_accent.light2
    );
    assert_eq!(built_dark.typography.text_scale(), 1.75);

    let built_hc = hc_desert.to_theme();
    assert_eq!(built_hc.mode(), ThemeMode::HighContrast);
    assert_eq!(
        built_hc.color(ColorRole::SolidBackgroundFillBase),
        HighContrastPalette::DESERT.window
    );
    assert_eq!(built_hc.typography.text_scale(), 1.5);
}

#[test]
fn optical_font_family_maps_segoe_ui_variable_ramps_and_preserves_custom_families() {
    assert_eq!(
        optical_font_family("Segoe UI Variable", OpticalRamp::Caption),
        Some("Segoe UI Variable Small")
    );
    assert_eq!(
        optical_font_family("segoe ui variable", OpticalRamp::Text),
        Some("Segoe UI Variable Text")
    );
    assert_eq!(
        optical_font_family("Segoe UI Variable", OpticalRamp::Display),
        Some("Segoe UI Variable Display")
    );
    assert_eq!(optical_font_family("Inter", OpticalRamp::Display), None);
    assert_eq!(
        optical_font_family("Cascadia Mono", OpticalRamp::Text),
        None
    );
}

#[gpui::test]
fn typography_optical_ramp_and_mono_text_style_apply_metrics_and_fallbacks(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        WinUiRoot::init(
            WinUiTheme::light()
                .text_scale(1.5)
                .direction(Direction::Rtl),
            cx,
        );
    });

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
        let theme = window_winui_theme(window, cx);
        let installed: std::collections::HashSet<String> = cx
            .text_system()
            .all_font_names()
            .into_iter()
            .map(|n| n.to_ascii_lowercase())
            .collect();

        let caption_font = font_for_role(&theme.typography, TypeRole::Caption, cx);
        let body_font = font_for_role(&theme.typography, TypeRole::Body, cx);
        let display_font = font_for_role(&theme.typography, TypeRole::Display, cx);

        if installed.contains("segoe ui variable small") {
            assert_eq!(caption_font.family, "Segoe UI Variable Small");
        }
        if installed.contains("segoe ui variable text") {
            assert_eq!(body_font.family, "Segoe UI Variable Text");
        }
        if installed.contains("segoe ui variable display") {
            assert_eq!(display_font.family, "Segoe UI Variable Display");
        }
        assert_eq!(caption_font.weight, FontWeight(400.0));
        assert_eq!(display_font.weight, FontWeight(600.0));

        // Monospace font helper resolves from typography.mono fallback chain.
        let mono_font = mono_font_for_role(&theme.typography, TypeRole::BodyStrong, cx);
        assert_eq!(mono_font.weight, FontWeight(600.0));
        let expected_mono = std::iter::once(theme.typography.mono.primary.as_ref())
            .chain(theme.typography.mono.fallback.iter().map(AsRef::as_ref))
            .find(|name| installed.contains(&name.to_ascii_lowercase()))
            .unwrap_or(".SystemUIFont");
        assert_eq!(mono_font.family.as_ref(), expected_mono);

        let custom_mono = Typography::default().with_mono_fonts(FontFamilies::new(
            "NonExistentMonoFontXYZ",
            [".SystemUIFont"],
        ));
        let fallback_mono =
            mono_font_for_style(&custom_mono, custom_mono.style(TypeRole::Body), cx);
        assert_eq!(fallback_mono.family, ".SystemUIFont");

        // mono_text_style applies font, scaled size, line height, and RTL alignment.
        let mut styled = mono_text_style(div(), TypeRole::Body, window, cx);
        let style = styled.style();
        let expected_metrics = theme.type_style(TypeRole::Body);
        assert_eq!(
            style.text.font_family.as_deref(),
            Some(
                mono_font_for_role(&theme.typography, TypeRole::Body, cx)
                    .family
                    .as_ref()
            )
        );
        assert_eq!(style.text.font_size, Some(px(expected_metrics.size).into()));
        assert_eq!(
            style.text.line_height,
            Some(px(expected_metrics.line_height).into())
        );
        assert_eq!(style.text.text_align, Some(TextAlign::Right));
    })
    .unwrap();
}

#[gpui::test]
fn observe_system_theme_and_window_sync_apply_live_snapshot(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(system_theme(cx), cx));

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

    let app_builds = Rc::new(RefCell::new(0usize));
    let app_builds_clone = app_builds.clone();
    let win_builds = Rc::new(RefCell::new(0usize));
    let win_builds_clone = win_builds.clone();

    cx.update_window(handle.into(), |_, window, cx| {
        let app_sub = observe_system_theme(window, cx, move |mode| {
            *app_builds_clone.borrow_mut() += 1;
            WinUiTheme::new(mode)
        });
        assert_eq!(*app_builds.borrow(), 1);
        assert_eq!(winui_theme(cx).typography.text_scale(), system_text_scale());

        let win_sub = observe_window_system_theme(window, cx, move |mode| {
            *win_builds_clone.borrow_mut() += 1;
            WinUiTheme::new(mode).density(Density::Compact)
        });
        assert_eq!(*win_builds.borrow(), 1);
        assert_eq!(
            window_winui_theme(window, cx).layout.density,
            Density::Compact
        );
        assert_eq!(winui_theme(cx).layout.density, Density::Standard);

        drop(win_sub);
        drop(app_sub);
    })
    .unwrap();
    cx.run_until_parked();
}
