use std::sync::Arc;

use gpui_winui_theme::{
    AccentPalette, AcrylicKind, Argb, ColorRole, ColorScheme, ColorSpec, CornerRadiusRole,
    CornerShape, CubicBezier, Density, DensityMetrics, Direction, EasingCurve, ElementSoundKind,
    ElementSoundPlayerState, ElementSpatialAudioMode, ElevationBorderRole, ElevationLevel,
    FontFamilies, HighContrastPalette, HighContrastRole, LayoutPolicy, LogicalEdges,
    MaterialBackdrop, MaterialContext, MaterialFallback, MotionDuration, MotionPolicy, MotionSpec,
    OpticalRamp, PageTransitionKind, SoundSettings, Spacing, SpringSpec, TextStyleSpec, ThemeMode,
    ThemeTransitionKind, TokenValue, TypeRole, Typography, WinUiStrings, WinUiTheme,
    WindowWidthClass, non_negative_f32, token,
};

#[test]
fn light_dark_and_high_contrast_tokens_resolve_faithfully() {
    let light = ColorScheme::light();
    let dark = ColorScheme::dark();
    let hc = ColorScheme::high_contrast();

    assert_eq!(light.mode(), ThemeMode::Light);
    assert_eq!(dark.mode(), ThemeMode::Dark);
    assert_eq!(hc.mode(), ThemeMode::HighContrast);
    assert!(!light.is_high_contrast());
    assert!(hc.is_high_contrast());

    // Official WinUI 3 base surfaces & primary text
    assert_eq!(
        light.color(ColorRole::SolidBackgroundFillBase),
        Argb::from_rgb(0xF3, 0xF3, 0xF3)
    );
    assert_eq!(
        light.color(ColorRole::SolidBackgroundFillBaseAlt),
        Argb::from_rgb(0xDA, 0xDA, 0xDA)
    );
    assert_eq!(
        dark.color(ColorRole::SolidBackgroundFillBase),
        Argb::from_rgb(0x20, 0x20, 0x20)
    );
    assert_eq!(
        dark.color(ColorRole::SolidBackgroundFillBaseAlt),
        Argb::from_rgb(0x0A, 0x0A, 0x0A)
    );
    assert_eq!(
        light.color(ColorRole::TextFillPrimary),
        Argb::from_u32(0xE400_0000)
    );
    assert_eq!(dark.color(ColorRole::TextFillPrimary), Argb::WHITE);

    // Light/Dark accent fills from Windows 11 baseline #0078D4
    assert_eq!(
        light.color(ColorRole::AccentFillDefault),
        AccentPalette::DEFAULT.dark1
    );
    assert_eq!(
        dark.color(ColorRole::AccentFillDefault),
        AccentPalette::DEFAULT.light2
    );
    assert_eq!(
        light.color(ColorRole::SmokeFillDefault),
        Argb::from_u32(0x4D00_0000)
    );
    assert_eq!(
        dark.color(ColorRole::SmokeFillDefault),
        Argb::from_u32(0x4D00_0000)
    );

    // High Contrast non-transparent roles are opaque and legible
    assert!(hc.color(ColorRole::SolidBackgroundFillBase).is_opaque());
    assert!(hc.color(ColorRole::TextFillPrimary).is_opaque());
    assert!(hc.color(ColorRole::AccentFillDefault).is_opaque());
    assert!(
        hc.color(ColorRole::TextFillPrimary)
            .contrast_ratio(hc.color(ColorRole::SolidBackgroundFillBase))
            >= 7.0
    );
    assert!(
        hc.color(ColorRole::TextOnAccentFillPrimary)
            .contrast_ratio(hc.color(ColorRole::AccentFillDefault))
            >= 7.0
    );

    // Custom High Contrast presets (Desert, Dusk, Night Sky)
    for preset in [
        HighContrastPalette::AQUATIC,
        HighContrastPalette::DESERT,
        HighContrastPalette::DUSK,
        HighContrastPalette::NIGHT_SKY,
    ] {
        let scheme = ColorScheme::high_contrast_with_palette(preset);
        assert_eq!(
            scheme.color(ColorRole::SolidBackgroundFillBase),
            preset.color(HighContrastRole::Window)
        );
        assert_eq!(
            scheme.color(ColorRole::TextFillPrimary),
            preset.color(HighContrastRole::WindowText)
        );
        assert_eq!(
            scheme.color(ColorRole::AccentFillDefault),
            preset.color(HighContrastRole::Highlight)
        );
        assert_eq!(
            scheme.color(ColorRole::TextOnAccentFillPrimary),
            preset.color(HighContrastRole::HighlightText)
        );
        assert!(
            scheme
                .color(ColorRole::TextFillPrimary)
                .contrast_ratio(scheme.color(ColorRole::SolidBackgroundFillBase))
                >= 4.5
        );
    }

    // ColorSpec, overrides, and sRGB blending
    let custom = Argb::from_rgb(0x12, 0x34, 0x56);
    let mut overridden = light
        .clone()
        .with_color(ColorRole::AccentFillDefault, custom);
    assert_eq!(
        ColorSpec::from(ColorRole::AccentFillDefault).resolve(&overridden),
        custom
    );
    assert_eq!(
        ColorSpec::from(Argb::WHITE).resolve(&overridden),
        Argb::WHITE
    );
    overridden.set_color(ColorRole::TextFillPrimary, Argb::BLACK);
    assert_eq!(overridden.color(ColorRole::TextFillPrimary), Argb::BLACK);

    let blended_text = light.blend(
        ColorRole::TextFillPrimary,
        ColorRole::SolidBackgroundFillBase,
    );
    assert!(blended_text.is_opaque());
    assert!(blended_text.contrast_ratio(light.color(ColorRole::SolidBackgroundFillBase)) >= 12.0);

    // Paired foreground role lookups
    assert_eq!(
        ColorRole::AccentFillDefault.on_role(),
        Some(ColorRole::TextOnAccentFillPrimary)
    );
    assert_eq!(
        ColorRole::SystemFillCriticalBackground.on_role(),
        Some(ColorRole::SystemFillCritical)
    );
    assert_eq!(ColorRole::FocusStrokeOuter.on_role(), None);
}

#[test]
fn argb_helpers_contrast_and_blending() {
    assert_eq!(Argb::WHITE.contrast_ratio(Argb::BLACK), 21.0);
    assert!((Argb::BLACK.contrast_ratio(Argb::WHITE) - 21.0).abs() < 1e-9);
    assert!((Argb::WHITE.contrast_ratio(Argb::WHITE) - 1.0).abs() < 1e-9);

    let half_black = Argb::BLACK.with_opacity(0.5);
    assert_eq!(half_black.alpha(), 128);
    assert_eq!(Argb::WHITE.with_opacity(f32::NAN).alpha(), 0);
    assert_eq!(Argb::WHITE.with_opacity(2.0).alpha(), 255);

    let over_white = Argb::from_rgba(0, 0, 0, 128).blend_over(Argb::WHITE);
    assert!(over_white.is_opaque());
    assert!((126..=128).contains(&over_white.red()));

    let mid = Argb::BLACK.lerp(Argb::WHITE, 0.5);
    assert_eq!(mid, Argb::from_rgb(128, 128, 128));
    assert_eq!(Argb::BLACK.lerp(Argb::WHITE, f32::NAN), Argb::BLACK);
}

#[cfg(feature = "system-accent")]
#[test]
fn accent_palette_derivation_and_wcag_aa_contrast() {
    // Baseline seed returns canonical Windows 11 ramp regardless of seed alpha
    assert_eq!(
        AccentPalette::from_seed(AccentPalette::DEFAULT_SEED),
        AccentPalette::DEFAULT
    );
    assert_eq!(
        AccentPalette::from_seed(AccentPalette::DEFAULT_SEED.with_alpha(0x40)),
        AccentPalette::DEFAULT
    );

    let seeds = [
        Argb::from_rgb(0x00, 0x78, 0xD4), // Windows 11 blue
        Argb::from_rgb(0xD1, 0x34, 0x38), // Red
        Argb::from_rgb(0x10, 0x7C, 0x10), // Green
        Argb::from_rgb(0x88, 0x17, 0x98), // Purple
        Argb::from_rgb(0xFF, 0xE6, 0x00), // Extreme bright yellow
        Argb::from_rgb(0x08, 0x12, 0x30), // Extreme dark navy
        Argb::from_rgb(0x76, 0x76, 0x76), // Neutral gray
    ];

    for seed in seeds {
        let ramp = AccentPalette::from_seed(seed);
        // Deterministic
        assert_eq!(ramp, AccentPalette::from_seed(seed));
        // All 7 steps are opaque
        assert!(ramp.steps().into_iter().all(Argb::is_opaque));
        assert_eq!(ramp.base, seed.with_alpha(255));

        // Light mode WCAG AA contrast checks
        let light = ColorScheme::from_accent_seed(ThemeMode::Light, seed);
        let light_accent = light.color(ColorRole::AccentFillDefault);
        let light_on_accent = light.color(ColorRole::TextOnAccentFillPrimary);
        assert!(
            light_accent.contrast_ratio(light_on_accent) >= 4.5,
            "Light AccentFillDefault failed WCAG AA for seed {seed:?}: {:.2}",
            light_accent.contrast_ratio(light_on_accent)
        );
        let light_text = light.color(ColorRole::AccentTextFillPrimary);
        let light_canvas = light.color(ColorRole::SolidBackgroundFillBase);
        assert!(
            light_text.contrast_ratio(light_canvas) >= 4.5,
            "Light AccentTextFillPrimary failed WCAG AA for seed {seed:?}: {:.2}",
            light_text.contrast_ratio(light_canvas)
        );

        // Dark mode WCAG AA contrast checks
        let dark = ColorScheme::from_accent_seed(ThemeMode::Dark, seed);
        let dark_accent = dark.color(ColorRole::AccentFillDefault);
        let dark_on_accent = dark.color(ColorRole::TextOnAccentFillPrimary);
        assert!(
            dark_accent.contrast_ratio(dark_on_accent) >= 4.5,
            "Dark AccentFillDefault failed WCAG AA for seed {seed:?}: {:.2}",
            dark_accent.contrast_ratio(dark_on_accent)
        );
        let dark_text = dark.color(ColorRole::AccentTextFillPrimary);
        let dark_canvas = dark.color(ColorRole::SolidBackgroundFillBase);
        assert!(
            dark_text.contrast_ratio(dark_canvas) >= 4.5,
            "Dark AccentTextFillPrimary failed WCAG AA for seed {seed:?}: {:.2}",
            dark_text.contrast_ratio(dark_canvas)
        );

        // High Contrast ignores custom accent seed for SystemColor compliance
        let hc = ColorScheme::from_accent_seed(ThemeMode::HighContrast, seed);
        assert_eq!(
            hc.color(ColorRole::AccentFillDefault),
            ColorScheme::high_contrast().color(ColorRole::AccentFillDefault)
        );
    }
}

#[test]
fn material_backdrop_and_fallback_matrix() {
    let active = MaterialContext::active_native();
    let inactive = MaterialContext::inactive();
    let non_windows = MaterialContext::fallback_only();
    let no_transparency = MaterialContext {
        active_window: true,
        transparency_enabled: false,
        native_backdrop_supported: true,
    };

    assert_eq!(
        MaterialBackdrop::Mica.resolve(ThemeMode::Light, active),
        MaterialFallback::NativeDwm {
            backdrop: MaterialBackdrop::Mica,
            fallback_fill: ColorRole::SolidBackgroundFillBase,
        }
    );
    assert_eq!(
        MaterialBackdrop::MicaAlt.resolve(ThemeMode::Dark, active),
        MaterialFallback::NativeDwm {
            backdrop: MaterialBackdrop::MicaAlt,
            fallback_fill: ColorRole::SolidBackgroundFillBaseAlt,
        }
    );

    // Inactive / non-Windows / reduced transparency fall back to solid tokens
    for ctx in [inactive, non_windows, no_transparency] {
        assert_eq!(
            MaterialBackdrop::Mica.resolve(ThemeMode::Light, ctx),
            MaterialFallback::Solid {
                fill: ColorRole::SolidBackgroundFillBase,
                border: None,
            }
        );
        assert_eq!(
            MaterialBackdrop::MicaAlt.resolve(ThemeMode::Dark, ctx),
            MaterialFallback::Solid {
                fill: ColorRole::SolidBackgroundFillBaseAlt,
                border: None,
            }
        );
    }

    // Acrylic resolves translucent when active+transparent, solid with flyout border otherwise
    assert!(matches!(
        MaterialBackdrop::Acrylic.resolve(ThemeMode::Light, active),
        MaterialFallback::AcrylicSurface {
            border: ColorRole::SurfaceStrokeFlyout,
            ..
        }
    ));
    assert_eq!(
        MaterialBackdrop::Acrylic.resolve(ThemeMode::Dark, inactive),
        MaterialFallback::Solid {
            fill: ColorRole::AcrylicBackgroundFillDefaultFallback,
            border: Some(ColorRole::SurfaceStrokeFlyout),
        }
    );

    // High Contrast always forces opaque solid surface with explicit border
    assert_eq!(
        MaterialBackdrop::Mica.resolve(ThemeMode::HighContrast, active),
        MaterialFallback::Solid {
            fill: ColorRole::SolidBackgroundFillBase,
            border: Some(ColorRole::SurfaceStrokeDefault),
        }
    );
    assert_eq!(
        MaterialBackdrop::resolve_smoke(ThemeMode::Light),
        MaterialFallback::SmokeScrim {
            fill: ColorRole::SmokeFillDefault,
            high_contrast_border: None,
        }
    );
    assert_eq!(
        MaterialBackdrop::resolve_smoke(ThemeMode::HighContrast),
        MaterialFallback::SmokeScrim {
            fill: ColorRole::SmokeFillDefault,
            high_contrast_border: Some(ColorRole::SurfaceStrokeDefault),
        }
    );
}

#[test]
fn typography_ramp_font_stacks_and_text_scale_clamping() {
    let expected = [
        (TypeRole::Caption, 12.0, 16.0, 400, OpticalRamp::Caption),
        (TypeRole::Body, 14.0, 20.0, 400, OpticalRamp::Text),
        (TypeRole::BodyStrong, 14.0, 20.0, 600, OpticalRamp::Text),
        (TypeRole::BodyLarge, 18.0, 24.0, 400, OpticalRamp::Text),
        (
            TypeRole::BodyLargeStrong,
            18.0,
            24.0,
            600,
            OpticalRamp::Text,
        ),
        (TypeRole::Subtitle, 20.0, 28.0, 600, OpticalRamp::Display),
        (TypeRole::Title, 28.0, 36.0, 600, OpticalRamp::Display),
        (TypeRole::TitleLarge, 40.0, 52.0, 600, OpticalRamp::Display),
        (TypeRole::Display, 68.0, 92.0, 600, OpticalRamp::Display),
    ];
    for (role, size, line_height, weight, optical) in expected {
        assert_eq!(
            role.style(),
            TextStyleSpec {
                size,
                line_height,
                weight,
                optical,
            }
        );
    }

    // Arc-backed font stacks do not allocate on default/clone
    let f1 = FontFamilies::default();
    let f2 = FontFamilies::default();
    assert!(Arc::ptr_eq(&f1.primary, &f2.primary));
    assert!(Arc::ptr_eq(&f1.fallback, &f2.fallback));
    assert_eq!(f1.primary.as_ref(), "Segoe UI Variable");
    assert_eq!(
        FontFamilies::monospace_default().primary.as_ref(),
        "Cascadia Mono"
    );

    // Clamped text scaling (1.0..=2.0, NaN -> 1.0)
    assert_eq!(Typography::default().text_scale(), 1.0);
    assert_eq!(Typography::default().with_text_scale(0.5).text_scale(), 1.0);
    assert_eq!(Typography::default().with_text_scale(3.5).text_scale(), 2.0);
    assert_eq!(
        Typography::default().with_text_scale(f32::NAN).text_scale(),
        1.0
    );

    let scaled = Typography::default()
        .with_text_scale(1.5)
        .style(TypeRole::Body);
    assert_eq!(scaled.size, 21.0);
    assert_eq!(scaled.line_height, 30.0);
    assert_eq!(scaled.weight, 400);
}

#[test]
fn rtl_corner_and_edge_mirroring_and_overlap_scaling() {
    assert_eq!(CornerRadiusRole::None.radius(), Some(0.0));
    assert_eq!(CornerRadiusRole::Control.radius(), Some(4.0));
    assert_eq!(CornerRadiusRole::Overlay.radius(), Some(8.0));
    assert_eq!(CornerRadiusRole::Pill.radius(), None);
    assert_eq!(
        CornerRadiusRole::Pill
            .shape()
            .radii(100.0, 32.0, Direction::Ltr),
        [16.0; 4]
    );

    let asymmetric = CornerShape::Radii([2.0, 4.0, 8.0, 12.0]);
    assert_eq!(
        asymmetric.radii(100.0, 100.0, Direction::Ltr),
        [2.0, 4.0, 8.0, 12.0]
    );
    assert_eq!(
        asymmetric.radii(100.0, 100.0, Direction::Rtl),
        [4.0, 2.0, 12.0, 8.0]
    );

    // Proportional scaling when adjacent corners exceed box edge
    let scaled = CornerShape::uniform(20.0).radii(20.0, 40.0, Direction::Ltr);
    assert_eq!(scaled, [10.0, 10.0, 10.0, 10.0]);

    // LogicalEdges RTL mirroring & non-negative sanitization
    let edges = LogicalEdges::new(4.0, 8.0, 12.0, 16.0);
    assert_eq!(edges.resolve(Direction::Ltr), [4.0, 8.0, 12.0, 16.0]);
    assert_eq!(edges.resolve(Direction::Rtl), [4.0, 16.0, 12.0, 8.0]);
    assert_eq!(non_negative_f32(-5.0), 0.0);
    assert_eq!(non_negative_f32(f32::NAN), 0.0);
    assert_eq!(non_negative_f32(f32::INFINITY), 0.0);
    assert_eq!(LogicalEdges::all(-3.0), LogicalEdges::ZERO);
}

#[test]
fn elevation_tiers_shadows_and_directional_borders() {
    let expected_depths = [
        (ElevationLevel::Layer, 1.0),
        (ElevationLevel::Control, 2.0),
        (ElevationLevel::Card, 8.0),
        (ElevationLevel::Tooltip, 16.0),
        (ElevationLevel::Flyout, 32.0),
        (ElevationLevel::Dialog, 128.0),
    ];
    for (level, depth) in expected_depths {
        assert_eq!(level.depth(), depth);
        assert_eq!(level.stroke_width(), 1.0);
        // High Contrast suppresses drop shadows
        assert!(
            level
                .shadows(ThemeMode::HighContrast)
                .into_iter()
                .all(|s| !s.is_visible())
        );
    }

    assert!(!ElevationLevel::Layer.shadows(ThemeMode::Light)[0].is_visible());
    let flyout_light = ElevationLevel::Flyout.shadows(ThemeMode::Light);
    let flyout_dark = ElevationLevel::Flyout.shadows(ThemeMode::Dark);
    assert!(flyout_light[0].is_visible());
    assert!(flyout_dark[0].color.alpha() > flyout_light[0].color.alpha());

    // Directional elevation borders invert top/bottom emphasis between Light and Dark
    let ctrl_light = ElevationBorderRole::Control.spec(ThemeMode::Light);
    let ctrl_dark = ElevationBorderRole::Control.spec(ThemeMode::Dark);
    assert_eq!(ctrl_light.top, ColorRole::ControlStrokeDefault);
    assert_eq!(ctrl_light.bottom, ColorRole::ControlStrokeSecondary);
    assert_eq!(ctrl_dark.top, ColorRole::ControlStrokeSecondary);
    assert_eq!(ctrl_dark.bottom, ColorRole::ControlStrokeDefault);
    assert!(!ctrl_light.flattened);

    let flat = ctrl_light.flattened();
    assert!(flat.flattened);
    let (t, b) = flat.resolve(&ColorScheme::light());
    assert_eq!(t, b);
    assert_eq!(
        t,
        ColorScheme::light().color(ColorRole::ControlStrokeDefault)
    );

    // Dark ControlElevationBorder flattens to ControlStrokeDefault (not ControlStrokeSecondary).
    let flat_dark = ctrl_dark.flattened();
    assert!(flat_dark.flattened);
    let (dt, db) = flat_dark.resolve(&ColorScheme::dark());
    assert_eq!(dt, db);
    assert_eq!(
        dt,
        ColorScheme::dark().color(ColorRole::ControlStrokeDefault)
    );

    let focused_text = ElevationBorderRole::TextControlFocused.spec(ThemeMode::Light);
    assert_eq!(focused_text.bottom, ColorRole::AccentFillDefault);
    assert_eq!(focused_text.bottom_stroke_width, 2.0);
}

#[test]
fn motion_durations_easing_and_reduced_motion() {
    assert_eq!(MotionDuration::Faster.ms(), 83);
    assert_eq!(MotionDuration::Fast.ms(), 167);
    assert_eq!(MotionDuration::Normal.ms(), 250);
    assert_eq!(MotionDuration::Normal.effective_ms(true), 0);

    assert_eq!(
        EasingCurve::FastOutSlowIn.bezier(),
        CubicBezier::FAST_OUT_SLOW_IN
    );
    assert_eq!(
        EasingCurve::SlowOutFastIn.bezier(),
        CubicBezier::SLOW_OUT_FAST_IN
    );
    assert_eq!(EasingCurve::Linear.bezier(), CubicBezier::LINEAR);

    // Decelerate curve leads linear; accelerate curve lags linear
    assert!(CubicBezier::FAST_OUT_SLOW_IN.sample(0.5) > 0.7);
    assert!(CubicBezier::SLOW_OUT_FAST_IN.sample(0.5) < 0.3);
    assert!((CubicBezier::LINEAR.sample(0.5) - 0.5).abs() < 1e-6);
    assert_eq!(CubicBezier::FAST_OUT_SLOW_IN.sample(0.0), 0.0);
    assert_eq!(CubicBezier::FAST_OUT_SLOW_IN.sample(1.0), 1.0);

    let policy = MotionPolicy::default();
    assert_eq!(
        policy.resolve(MotionDuration::Fast, EasingCurve::FastOutSlowIn),
        MotionSpec::Tween {
            duration_ms: 167,
            easing: CubicBezier::FAST_OUT_SLOW_IN,
        }
    );
    assert_eq!(
        PageTransitionKind::Suppress.spec(false),
        MotionSpec::Instant
    );
    assert_eq!(PageTransitionKind::DrillIn.spec(true), MotionSpec::Instant);
}

#[test]
fn breakpoints_and_density_metrics() {
    assert_eq!(WindowWidthClass::from_width(-10.0), WindowWidthClass::Small);
    assert_eq!(
        WindowWidthClass::from_width(f32::NAN),
        WindowWidthClass::Small
    );
    assert_eq!(WindowWidthClass::from_width(640.0), WindowWidthClass::Small);
    assert_eq!(
        WindowWidthClass::from_width(641.0),
        WindowWidthClass::Medium
    );
    assert_eq!(
        WindowWidthClass::from_width(1007.0),
        WindowWidthClass::Medium
    );
    assert_eq!(
        WindowWidthClass::from_width(1008.0),
        WindowWidthClass::Large
    );
    assert_eq!(
        WindowWidthClass::from_width(1920.0),
        WindowWidthClass::Large
    );

    assert_eq!(Density::Standard.metrics(), DensityMetrics::STANDARD);
    assert_eq!(Density::Compact.metrics(), DensityMetrics::COMPACT);
    assert_eq!(DensityMetrics::STANDARD.control_height, 32.0);
    assert_eq!(DensityMetrics::COMPACT.control_height, 24.0);
    assert_eq!(DensityMetrics::STANDARD.nav_item_height, 40.0);
    assert_eq!(DensityMetrics::COMPACT.nav_item_height, 32.0);

    let ltr = LayoutPolicy {
        density: Density::Standard,
        direction: Direction::Ltr,
    };
    let rtl = LayoutPolicy {
        density: Density::Compact,
        direction: Direction::Rtl,
    };
    assert_eq!(ltr.horizontal("start", "end"), ("start", "end"));
    assert_eq!(rtl.horizontal("start", "end"), ("end", "start"));
}

#[test]
fn theme_builder_strings_and_token_lookup() {
    let theme = WinUiTheme::dark()
        .backdrop(MaterialBackdrop::MicaAlt)
        .density(Density::Compact)
        .direction(Direction::Rtl)
        .text_scale(1.25)
        .reduced_motion(true)
        .page_transition(PageTransitionKind::Slide)
        .with_color(
            ColorRole::AccentFillDefault,
            Argb::from_rgb(0xFF, 0x00, 0x80),
        );

    assert_eq!(theme.mode(), ThemeMode::Dark);
    assert_eq!(theme.backdrop, MaterialBackdrop::MicaAlt);
    assert_eq!(theme.layout.density, Density::Compact);
    assert_eq!(theme.layout.direction, Direction::Rtl);
    assert_eq!(theme.typography.text_scale(), 1.25);
    assert!(theme.motion.reduced_motion);
    assert_eq!(theme.motion.page_spec(), MotionSpec::Instant);
    assert_eq!(
        theme.color(ColorRole::AccentFillDefault),
        Argb::from_rgb(0xFF, 0x00, 0x80)
    );

    let s1 = WinUiStrings::default();
    let s2 = WinUiStrings::default();
    assert!(Arc::ptr_eq(&s1.close, &s2.close));
    let localized = s1.close("关闭").back("返回");
    assert_eq!(localized.close.as_ref(), "关闭");
    assert_eq!(localized.back.as_ref(), "返回");

    // Token lookup across Reference, ThemeResource, and Control layers
    assert_eq!(
        token("winui.ref.accent.base"),
        Some(TokenValue::Color(AccentPalette::DEFAULT_SEED))
    );
    assert_eq!(
        token("winui.sys.color.text-fill-primary"),
        Some(TokenValue::ColorRole(ColorRole::TextFillPrimary))
    );
    assert_eq!(
        token("winui.ctrl.button.corner-radius"),
        Some(TokenValue::Corners(CornerShape::uniform(4.0)))
    );
    assert_eq!(token("winui.nonexistent"), None);
}

#[cfg(feature = "serde")]
#[test]
fn serde_roundtrip_theme_and_strings() {
    let theme = WinUiTheme::dark()
        .backdrop(MaterialBackdrop::Acrylic)
        .density(Density::Compact)
        .direction(Direction::Rtl)
        .text_scale(1.5)
        .reduced_motion(true)
        .page_transition(PageTransitionKind::DrillIn)
        .with_color(
            ColorRole::CardBackgroundFillDefault,
            Argb::from_rgb(0x30, 0x30, 0x30),
        );

    let json = serde_json::to_string(&theme).expect("serialize WinUiTheme");
    let decoded: WinUiTheme = serde_json::from_str(&json).expect("deserialize WinUiTheme");
    assert_eq!(decoded, theme);

    // Out-of-range text_scale is clamped on deserialization
    let clamped_typo: Typography =
        serde_json::from_str(r#"{"ui":{"primary":"Segoe UI Variable","fallback":[]},"mono":{"primary":"Cascadia Mono","fallback":[]},"text_scale":5.0}"#)
            .expect("deserialize clamped typography");
    assert_eq!(clamped_typo.text_scale(), 2.0);

    // WinUiStrings supports partial JSON deserialization with defaults
    let strings = WinUiStrings::default().close("关闭").search("搜索");
    let strings_json = serde_json::to_string(&strings).expect("serialize WinUiStrings");
    let decoded_strings: WinUiStrings =
        serde_json::from_str(&strings_json).expect("deserialize WinUiStrings");
    assert_eq!(decoded_strings, strings);

    let partial: WinUiStrings =
        serde_json::from_str(r#"{"close":"Fermer"}"#).expect("partial WinUiStrings");
    assert_eq!(partial.close.as_ref(), "Fermer");
    assert_eq!(partial.cancel.as_ref(), "Cancel");
    assert_eq!(partial.toggle_on.as_ref(), "On");
    assert_eq!(partial.cut.as_ref(), "Cut");
    assert_eq!(partial.month_names[0].as_ref(), "January");
    assert_eq!(partial.weekday_short_names[0].as_ref(), "Su");

    // SoundSettings clamping and WinUiTheme backwards-compatible deserialization
    let clamped_sound: SoundSettings =
        serde_json::from_str(r#"{"state":"On","spatial_audio_mode":"Auto","volume":2.5}"#)
            .expect("deserialize clamped SoundSettings");
    assert_eq!(clamped_sound.state, ElementSoundPlayerState::On);
    assert_eq!(
        clamped_sound.spatial_audio_mode,
        ElementSpatialAudioMode::Auto
    );
    assert_eq!(clamped_sound.volume(), 1.0);
    assert!(clamped_sound.is_audible_on_desktop());
    assert!(clamped_sound.spatial_audio_enabled_on_desktop());

    let theme_with_sound = WinUiTheme::light().sound(
        SoundSettings::silent()
            .with_state(ElementSoundPlayerState::On)
            .with_spatial_audio_mode(ElementSpatialAudioMode::On)
            .with_volume(0.6),
    );
    let sound_json = serde_json::to_string(&theme_with_sound).expect("serialize theme with sound");
    let decoded_sound_theme: WinUiTheme =
        serde_json::from_str(&sound_json).expect("deserialize theme with sound");
    assert_eq!(decoded_sound_theme, theme_with_sound);
}

#[test]
fn extended_winui3_color_roles_match_upstream_xaml() {
    assert_eq!(ColorRole::ALL.len(), 104);

    let light = ColorScheme::light();
    let dark = ColorScheme::dark();
    let hc = ColorScheme::high_contrast();

    let expected = [
        (
            ColorRole::ControlStrokeOnAccentSecondary,
            0x6600_0000,
            0x2300_0000,
        ),
        (
            ColorRole::ControlStrongStrokeDefault,
            0x7200_0000,
            0x8BFF_FFFF,
        ),
        (ColorRole::SystemFillAttention, 0xFF00_78D4, 0xFF4C_C2FF),
        (ColorRole::ControlSolidFillDefault, 0xFFFF_FFFF, 0xFF45_4545),
        (ColorRole::ControlFillQuarternary, 0xC2F3_F3F3, 0x0FFF_FFFF),
        (
            ColorRole::CardBackgroundFillTertiary,
            0xFFFF_FFFF,
            0x12FF_FFFF,
        ),
        (ColorRole::SurfaceStrokeInverse, 0x15FF_FFFF, 0x0F00_0000),
        (
            ColorRole::LayerOnThinAcrylicFillDefault,
            0x40FF_FFFF,
            0x09FF_FFFF,
        ),
        (
            ColorRole::LayerOnAccentAcrylicFillDefault,
            0x40FF_FFFF,
            0x09FF_FFFF,
        ),
        (
            ColorRole::CardBackgroundFillOnThinAcrylicDefault,
            0xE6F6_F6F6,
            0xA600_0000,
        ),
        (
            ColorRole::CardBackgroundFillOnThinAcrylicSecondary,
            0xFFF9_F9F9,
            0x8600_0000,
        ),
        (
            ColorRole::ControlOnImageFillDefault,
            0xC9FF_FFFF,
            0xB31C_1C1C,
        ),
        (
            ColorRole::ControlOnImageFillSecondary,
            0xFFF3_F3F3,
            0xFF1A_1A1A,
        ),
        (
            ColorRole::ControlOnImageFillTertiary,
            0xFFEB_EBEB,
            0xFF13_1313,
        ),
        (
            ColorRole::ControlOnImageFillDisabled,
            0x00FF_FFFF,
            0xFF1E_1E1E,
        ),
        (
            ColorRole::ControlStrokeForStrongFillWhenOnImage,
            0x59FF_FFFF,
            0x6B00_0000,
        ),
        (
            ColorRole::LayerOnAcrylicFillDefault,
            0x40FF_FFFF,
            0x09FF_FFFF,
        ),
        (
            ColorRole::LayerOnMicaBaseAltFillSecondary,
            0x0A00_0000,
            0x0FFF_FFFF,
        ),
        (
            ColorRole::LayerOnMicaBaseAltFillTertiary,
            0xFFF9_F9F9,
            0xFF2C_2C2C,
        ),
        (
            ColorRole::LayerOnMicaBaseAltFillTransparent,
            0x0000_0000,
            0x00FF_FFFF,
        ),
        (
            ColorRole::CardBackgroundFillDefaultSolid,
            0xFFFB_FBFB,
            0xFF2B_2B2B,
        ),
        (ColorRole::CardStrokeDefaultSolid, 0xFFEB_EBEB, 0xFF1C_1C1C),
        (
            ColorRole::SolidBackgroundFillQuinary,
            0xFFFD_FDFD,
            0xFF33_3333,
        ),
        (
            ColorRole::SolidBackgroundFillSenary,
            0xFFFF_FFFF,
            0xFF37_3737,
        ),
        (
            ColorRole::AcrylicBackgroundFillBase,
            0xE6F3_F3F3,
            0xF520_2020,
        ),
        (
            ColorRole::AcrylicBackgroundFillDefault,
            0xD9FC_FCFC,
            0xF52C_2C2C,
        ),
        (
            ColorRole::AcrylicBackgroundFillBaseFallback,
            0xFFEE_EEEE,
            0xFF1C_1C1C,
        ),
        (ColorRole::AcrylicInAppFillBase, 0xE6F3_F3F3, 0xF520_2020),
        (ColorRole::AcrylicInAppFillDefault, 0xD9FC_FCFC, 0xF52C_2C2C),
        (
            ColorRole::AcrylicInAppFillBaseFallback,
            0xFFEE_EEEE,
            0xFF1C_1C1C,
        ),
        (ColorRole::MicaBackgroundFillBase, 0xFFF3_F3F3, 0xFF20_2020),
        (
            ColorRole::MicaBackgroundFillBaseAlt,
            0xFFDA_DADA,
            0xFF0A_0A0A,
        ),
    ];

    for (role, expected_light, expected_dark) in expected {
        assert_eq!(
            light.color(role),
            Argb::from_u32(expected_light),
            "Light mismatch for {role:?}"
        );
        assert_eq!(
            dark.color(role),
            Argb::from_u32(expected_dark),
            "Dark mismatch for {role:?}"
        );
        assert!(
            hc.color(role).is_opaque(),
            "High Contrast must be opaque for {role:?}"
        );
        assert_eq!(token(role.name()), Some(TokenValue::ColorRole(role)));
    }

    // Custom High Contrast palette updates all new roles too
    let desert = ColorScheme::high_contrast_with_palette(HighContrastPalette::DESERT);
    assert_eq!(
        desert.color(ColorRole::ControlOnImageFillDefault),
        HighContrastPalette::DESERT.color(HighContrastRole::ButtonFace)
    );
    assert_eq!(
        desert.color(ColorRole::ControlStrokeForStrongFillWhenOnImage),
        HighContrastPalette::DESERT.color(HighContrastRole::ButtonText)
    );
    assert_eq!(
        desert.color(ColorRole::CardStrokeDefaultSolid),
        HighContrastPalette::DESERT.color(HighContrastRole::WindowText)
    );
    assert_eq!(
        desert.color(ColorRole::MicaBackgroundFillBase),
        HighContrastPalette::DESERT.color(HighContrastRole::Window)
    );

    // Paired foreground roles
    assert_eq!(
        ColorRole::ControlOnImageFillDefault.on_role(),
        Some(ColorRole::TextFillPrimary)
    );
    assert_eq!(
        ColorRole::ControlOnImageFillDisabled.on_role(),
        Some(ColorRole::TextFillDisabled)
    );
    assert_eq!(
        ColorRole::CardBackgroundFillDefaultSolid.on_role(),
        Some(ColorRole::TextFillPrimary)
    );
    assert_eq!(ColorRole::CardStrokeDefaultSolid.on_role(), None);
}

#[test]
fn desktop_and_in_app_acrylic_and_mica_tint_roles() {
    let active = MaterialContext::active_native();
    let inactive = MaterialContext::inactive();

    assert_eq!(
        MaterialBackdrop::Mica.mica_tint_role(),
        Some(ColorRole::MicaBackgroundFillBase)
    );
    assert_eq!(
        MaterialBackdrop::MicaAlt.mica_tint_role(),
        Some(ColorRole::MicaBackgroundFillBaseAlt)
    );
    assert_eq!(MaterialBackdrop::Acrylic.mica_tint_role(), None);
    assert_eq!(MaterialBackdrop::Solid.mica_tint_role(), None);

    assert_eq!(
        MaterialBackdrop::resolve_desktop_acrylic(ThemeMode::Light, active),
        MaterialFallback::AcrylicSurface {
            tint: ColorRole::AcrylicBackgroundFillDefault,
            fallback_fill: ColorRole::AcrylicBackgroundFillDefaultFallback,
            border: ColorRole::SurfaceStrokeFlyout,
            opacity: 0.85,
        }
    );
    assert_eq!(
        MaterialBackdrop::resolve_in_app_acrylic(ThemeMode::Dark, active),
        MaterialFallback::AcrylicSurface {
            tint: ColorRole::AcrylicInAppFillDefault,
            fallback_fill: ColorRole::AcrylicInAppFillDefaultFallback,
            border: ColorRole::SurfaceStrokeFlyout,
            opacity: 0.96,
        }
    );
    assert_eq!(
        MaterialBackdrop::resolve_acrylic_base(AcrylicKind::Desktop, ThemeMode::Light, active),
        MaterialFallback::AcrylicSurface {
            tint: ColorRole::AcrylicBackgroundFillBase,
            fallback_fill: ColorRole::AcrylicBackgroundFillBaseFallback,
            border: ColorRole::SurfaceStrokeFlyout,
            opacity: 0.90,
        }
    );
    assert_eq!(
        MaterialBackdrop::resolve_acrylic_base(AcrylicKind::InApp, ThemeMode::Dark, inactive),
        MaterialFallback::Solid {
            fill: ColorRole::AcrylicInAppFillBaseFallback,
            border: Some(ColorRole::SurfaceStrokeFlyout),
        }
    );
    assert_eq!(
        MaterialBackdrop::resolve_acrylic(AcrylicKind::InApp, ThemeMode::HighContrast, active),
        MaterialFallback::Solid {
            fill: ColorRole::AcrylicInAppFillDefaultFallback,
            border: Some(ColorRole::SurfaceStrokeFlyout),
        }
    );
}

#[test]
fn motion_extended_curves_durations_springs_and_theme_transitions() {
    assert_eq!(MotionDuration::Slow.ms(), 367);
    assert_eq!(MotionDuration::Slower.ms(), 500);
    assert_eq!(MotionDuration::Slow.effective_ms(true), 0);
    assert_eq!(MotionDuration::Slower.effective_ms(false), 500);

    assert_eq!(EasingCurve::DECELERATE, EasingCurve::FastOutSlowIn);
    assert_eq!(EasingCurve::ACCELERATE, EasingCurve::SlowOutFastIn);
    assert_eq!(EasingCurve::decelerate(), EasingCurve::FastOutSlowIn);
    assert_eq!(EasingCurve::accelerate(), EasingCurve::SlowOutFastIn);
    assert_eq!(CubicBezier::DECELERATE, CubicBezier::FAST_OUT_SLOW_IN);
    assert_eq!(CubicBezier::ACCELERATE, CubicBezier::SLOW_OUT_FAST_IN);
    assert_eq!(
        EasingCurve::PointToPoint.bezier(),
        CubicBezier {
            x1: 0.55,
            y1: 0.55,
            x2: 0.0,
            y2: 1.0,
        }
    );
    assert_eq!(
        EasingCurve::Gravity.bezier(),
        CubicBezier {
            x1: 0.5,
            y1: 0.0,
            x2: 1.0,
            y2: 1.0,
        }
    );
    assert_eq!(CubicBezier::POINT_TO_POINT.sample(0.0), 0.0);
    assert_eq!(CubicBezier::POINT_TO_POINT.sample(1.0), 1.0);
    assert!(CubicBezier::POINT_TO_POINT.sample(0.5) > 0.5);
    assert!(CubicBezier::GRAVITY.sample(0.5) < 0.5);

    // Pure-value spring physics (underdamped, critically damped, overdamped)
    assert_eq!(SpringSpec::DEFAULT.sample(0.0), 0.0);
    assert_eq!(SpringSpec::DEFAULT.sample(-1.0), 0.0);
    assert_eq!(SpringSpec::DEFAULT.sample(f32::NAN), 0.0);
    assert!((SpringSpec::SNAPPY.sample(2.0) - 1.0).abs() < 1e-3);
    assert!((SpringSpec::GENTLE.sample(2.0) - 1.0).abs() < 1e-3);

    let critical = SpringSpec::new(100.0, 20.0, 1.0);
    assert!((critical.damping_ratio() - 1.0).abs() < 1e-5);
    assert!(critical.sample(0.2) > 0.5 && critical.sample(0.2) < 1.0);
    assert!((critical.sample(2.0) - 1.0).abs() < 1e-3);

    let overdamped = SpringSpec::new(100.0, 30.0, 1.0);
    assert!(overdamped.damping_ratio() > 1.0);
    assert!(overdamped.sample(0.5) > 0.7 && overdamped.sample(0.5) < 1.0);

    let sanitized = SpringSpec::new(-5.0, f32::NAN, 0.0);
    assert_eq!(sanitized, SpringSpec::DEFAULT);

    // Five WinUI 3 ThemeTransitionKinds
    assert_eq!(ThemeTransitionKind::ALL.len(), 5);
    let policy = MotionPolicy::default();
    assert_eq!(
        policy.theme_transition_spec(ThemeTransitionKind::Popup),
        MotionSpec::Tween {
            duration_ms: 167,
            easing: CubicBezier::FAST_OUT_SLOW_IN,
        }
    );
    assert_eq!(
        policy.theme_transition_spec(ThemeTransitionKind::Reposition),
        MotionSpec::Tween {
            duration_ms: 250,
            easing: CubicBezier::POINT_TO_POINT,
        }
    );
    let reduced = MotionPolicy {
        reduced_motion: true,
        ..MotionPolicy::default()
    };
    for kind in ThemeTransitionKind::ALL {
        assert_eq!(reduced.theme_transition_spec(kind), MotionSpec::Instant);
    }
}

#[test]
fn compact_density_grid_spacing_and_nested_corners() {
    let std = DensityMetrics::STANDARD;
    let cmp = DensityMetrics::COMPACT;

    assert_eq!(std.control_height, 32.0);
    assert_eq!(cmp.control_height, 24.0);
    assert_eq!(std.control_min_width, 64.0);
    assert_eq!(cmp.control_min_width, 48.0);
    assert_eq!(std.list_item_height, 40.0);
    assert_eq!(cmp.list_item_height, 32.0);
    assert_eq!(std.nav_item_height, 40.0);
    assert_eq!(cmp.nav_item_height, 32.0);
    assert_eq!(std.tree_item_height, 32.0);
    assert_eq!(cmp.tree_item_height, 24.0);
    assert_eq!(std.menu_item_height, 36.0);
    assert_eq!(cmp.menu_item_height, 28.0);
    assert_eq!(std.expander_header_height, 48.0);
    assert_eq!(cmp.expander_header_height, 36.0);
    assert_eq!(std.input_padding_horizontal, 10.0);
    assert_eq!(cmp.input_padding_horizontal, 6.0);
    assert_eq!(std.input_padding_vertical, 5.0);
    assert_eq!(cmp.input_padding_vertical, 2.0);
    assert_eq!(std.checkbox_size, 20.0);
    assert_eq!(cmp.checkbox_size, 16.0);
    assert_eq!(std.radio_size, 20.0);
    assert_eq!(cmp.radio_size, 16.0);
    assert_eq!(std.toggle_width, 40.0);
    assert_eq!(cmp.toggle_width, 36.0);
    assert_eq!(std.toggle_height, 20.0);
    assert_eq!(cmp.toggle_height, 18.0);
    assert_eq!(std.slider_thumb_size, 20.0);
    assert_eq!(cmp.slider_thumb_size, 16.0);
    assert_eq!(std.slider_track_thickness, 4.0);
    assert_eq!(cmp.slider_track_thickness, 4.0);

    // 4 epx grid spacing constants & helpers
    assert_eq!(Spacing::UNIT, 4.0);
    assert_eq!(Spacing::NONE, 0.0);
    assert_eq!(Spacing::XS, 4.0);
    assert_eq!(Spacing::SM, 8.0);
    assert_eq!(Spacing::MD, 12.0);
    assert_eq!(Spacing::LG, 16.0);
    assert_eq!(Spacing::XL, 20.0);
    assert_eq!(Spacing::XXL, 24.0);
    assert_eq!(Spacing::XXXL, 32.0);
    assert_eq!(Spacing::grid(5), 20.0);
    assert_eq!(Spacing::snap(10.0), 12.0);
    assert_eq!(Spacing::snap(9.0), 8.0);
    assert_eq!(Spacing::snap(-4.0), 0.0);
    assert_eq!(Spacing::snap(f32::NAN), 0.0);
    assert_eq!(token("winui.sys.spacing.lg"), Some(TokenValue::Epx(16.0)));

    // Concentric nested corner radius calculations
    assert_eq!(
        CornerRadiusRole::Overlay.nested(4.0),
        CornerShape::uniform(4.0)
    );
    assert_eq!(
        CornerRadiusRole::Control.nested(6.0),
        CornerShape::uniform(0.0)
    );
    assert_eq!(
        CornerShape::Radii([8.0, 4.0, 2.0, 0.0]).nested(3.0),
        CornerShape::Radii([5.0, 1.0, 0.0, 0.0])
    );
    assert_eq!(
        CornerShape::uniform(8.0).nested(-2.0),
        CornerShape::uniform(8.0)
    );
    assert_eq!(
        CornerShape::uniform(8.0).nested(f32::NAN),
        CornerShape::uniform(8.0)
    );
    assert_eq!(CornerShape::Full.nested(4.0), CornerShape::Full);
}

#[test]
fn extended_winui_strings_and_sound_policy() {
    let s = WinUiStrings::default();
    assert_eq!(s.toggle_on.as_ref(), "On");
    assert_eq!(s.toggle_off.as_ref(), "Off");
    assert_eq!(s.add_tab.as_ref(), "Add new tab");
    assert_eq!(s.close_tab.as_ref(), "Close tab");
    assert_eq!(s.rating.as_ref(), "Rating");
    assert_eq!(s.password.as_ref(), "Password");
    assert_eq!(s.reveal_password.as_ref(), "Reveal password");
    assert_eq!(s.notification.as_ref(), "Notification");
    assert_eq!(s.person_picture.as_ref(), "Person picture");
    assert_eq!(s.refreshing.as_ref(), "Refreshing...");
    assert_eq!(s.pull_to_refresh.as_ref(), "Pull to refresh");
    assert_eq!(s.release_to_refresh.as_ref(), "Release to refresh");
    assert_eq!(s.month.as_ref(), "Month");
    assert_eq!(s.day.as_ref(), "Day");
    assert_eq!(s.year.as_ref(), "Year");
    assert_eq!(s.hour.as_ref(), "Hour");
    assert_eq!(s.minute.as_ref(), "Minute");
    assert_eq!(s.am.as_ref(), "AM");
    assert_eq!(s.pm.as_ref(), "PM");
    assert_eq!(s.previous_month.as_ref(), "Previous month");
    assert_eq!(s.next_month.as_ref(), "Next month");
    assert_eq!(s.today.as_ref(), "Today");
    assert_eq!(s.month_names.len(), 12);
    assert_eq!(s.month_names[11].as_ref(), "December");
    assert_eq!(s.month_short_names[0].as_ref(), "Jan");
    assert_eq!(s.weekday_short_names[6].as_ref(), "Sa");

    // StandardUICommand labels
    assert_eq!(s.cut.as_ref(), "Cut");
    assert_eq!(s.copy.as_ref(), "Copy");
    assert_eq!(s.paste.as_ref(), "Paste");
    assert_eq!(s.delete.as_ref(), "Delete");
    assert_eq!(s.save.as_ref(), "Save");
    assert_eq!(s.undo.as_ref(), "Undo");
    assert_eq!(s.redo.as_ref(), "Redo");
    assert_eq!(s.select_all.as_ref(), "Select all");
    assert_eq!(s.share.as_ref(), "Share");
    assert_eq!(s.play.as_ref(), "Play");
    assert_eq!(s.pause.as_ref(), "Pause");
    assert_eq!(s.stop.as_ref(), "Stop");
    assert_eq!(s.forward.as_ref(), "Forward");
    assert_eq!(s.backward.as_ref(), "Backward");
    assert_eq!(s.find.as_ref(), "Find");
    assert_eq!(s.open.as_ref(), "Open");
    assert_eq!(s.print.as_ref(), "Print");

    let s2 = WinUiStrings::default();
    assert!(Arc::ptr_eq(&s.toggle_on, &s2.toggle_on));
    assert!(Arc::ptr_eq(&s.month_names, &s2.month_names));

    let custom = s
        .toggle_on("开")
        .toggle_off("关")
        .cut("剪切")
        .weekday_short_names(["日", "一", "二", "三", "四", "五", "六"]);
    assert_eq!(custom.toggle_on.as_ref(), "开");
    assert_eq!(custom.toggle_off.as_ref(), "关");
    assert_eq!(custom.cut.as_ref(), "剪切");
    assert_eq!(custom.weekday_short_names[0].as_ref(), "日");

    // Sound policy defaults silent on cross-platform desktop
    assert_eq!(ElementSoundKind::ALL.len(), 7);
    let default_sound = SoundSettings::default();
    assert_eq!(default_sound.state, ElementSoundPlayerState::Off);
    assert_eq!(
        default_sound.spatial_audio_mode,
        ElementSpatialAudioMode::Off
    );
    assert_eq!(default_sound.volume(), 1.0);
    assert!(!default_sound.is_audible_on_desktop());
    assert!(!default_sound.spatial_audio_enabled_on_desktop());
    assert!(!ElementSoundPlayerState::Auto.is_audible_on_desktop());

    let enabled = SoundSettings::default()
        .with_state(ElementSoundPlayerState::On)
        .with_spatial_audio_mode(ElementSpatialAudioMode::Auto)
        .with_volume(0.75);
    assert!(enabled.is_audible_on_desktop());
    assert!(enabled.spatial_audio_enabled_on_desktop());
    assert_eq!(enabled.volume(), 0.75);

    let muted = enabled.with_volume(0.0);
    assert!(!muted.is_audible_on_desktop());
    assert_eq!(enabled.with_volume(-0.5).volume(), 0.0);
    assert_eq!(enabled.with_volume(5.0).volume(), 1.0);
    assert_eq!(enabled.with_volume(f32::NAN).volume(), 1.0);

    let theme = WinUiTheme::light().sound_state(ElementSoundPlayerState::On);
    assert!(theme.sound.is_audible_on_desktop());
}
