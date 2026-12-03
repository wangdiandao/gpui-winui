use std::sync::Arc;

use gpui_winui_theme::{
    AccentPalette, Argb, ColorRole, ColorScheme, ColorSpec, CornerRadiusRole, CornerShape,
    CubicBezier, Density, DensityMetrics, Direction, EasingCurve, ElevationBorderRole,
    ElevationLevel, FontFamilies, HighContrastPalette, HighContrastRole, LayoutPolicy,
    LogicalEdges, MaterialBackdrop, MaterialContext, MaterialFallback, MotionDuration,
    MotionPolicy, MotionSpec, OpticalRamp, PageTransitionKind, TextStyleSpec, ThemeMode,
    TokenValue, TypeRole, Typography, WinUiStrings, WinUiTheme, WindowWidthClass, non_negative_f32,
    token,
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
}
