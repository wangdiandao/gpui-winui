use gpui::{
    AbsoluteLength, AppContext as _, Bounds, Context, Corners, Fill, Hsla, IntoElement,
    ParentElement as _, Render, Styled, TestAppContext, Window, WindowOptions, canvas, div,
    linear_gradient, point, px, size,
};
use gpui_winui_foundation::{
    Argb, Backdrop, ColorRole, CornerRadiusRole, ElevationBorder, ElevationBorderRole,
    ElevationLevel, FocusVisual, MaterialBackdrop, MaterialContext, MaterialSurface, ThemeMode,
    WinUiRoot, WinUiTheme, argb_to_hsla, elevation_shadows, hsla_to_argb, project_base_theme,
    system_transparency_enabled, test::TestWindowExt as _,
};
use gpui_winui_theme::AcrylicKind;

fn solid_fill(fill: Option<&Fill>) -> Option<Hsla> {
    match fill {
        Some(Fill::Color(bg)) => bg.as_solid(),
        _ => None,
    }
}

fn assert_approx(actual: f32, expected: f32, label: &str) {
    assert!(
        (actual - expected).abs() <= 1e-4,
        "{label}: expected {expected}, got {actual}"
    );
}

#[test]
fn directional_elevation_borders_match_winui_light_dark_and_high_contrast() {
    let light = WinUiTheme::light();
    let dark = WinUiTheme::dark();
    let hc = WinUiTheme::high_contrast();

    assert_eq!(ElevationBorder::GRADIENT_ANGLE, 180.0);

    // Light ControlElevationBorderBrush: bottom shadow (ControlStrokeSecondary) darker than top/sides.
    let ctrl_light = ElevationBorder::resolve(ElevationBorderRole::Control, &light, false);
    assert!(!ctrl_light.flattened);
    assert!(!ctrl_light.top_highlight);
    assert!(!ctrl_light.is_circle());
    assert_eq!(
        hsla_to_argb(ctrl_light.top),
        light.color(ColorRole::ControlStrokeDefault)
    );
    assert_eq!(
        hsla_to_argb(ctrl_light.bottom),
        light.color(ColorRole::ControlStrokeSecondary)
    );
    assert_eq!(ctrl_light.perimeter_color(), ctrl_light.top);
    assert!(ctrl_light.bottom.a > ctrl_light.top.a);
    let (s0, s1) = ctrl_light.gradient_stops(px(32.0));
    assert_eq!(s0.color, ctrl_light.top);
    assert_eq!(s1.color, ctrl_light.bottom);
    assert_approx(s0.percentage, 1.0 - 3.0 / 32.0, "light control stop0");
    assert_approx(s1.percentage, 1.0 - 1.0 / 32.0, "light control stop1");
    let (tall0, tall1) = ctrl_light.gradient_stops(px(100.0));
    assert_approx(tall0.percentage, 0.97, "tall light control stop0");
    assert_approx(tall1.percentage, 0.99, "tall light control stop1");
    let grad_light = ctrl_light.vertical_gradient(px(32.0));
    assert!(grad_light.as_solid().is_none());
    assert_eq!(grad_light, linear_gradient(180.0, s0, s1));

    // Dark ControlElevationBorderBrush: top highlight (ControlStrokeSecondary) brighter than bottom/sides.
    let ctrl_dark = ElevationBorder::resolve(ElevationBorderRole::Control, &dark, false);
    assert!(!ctrl_dark.flattened);
    assert!(ctrl_dark.top_highlight);
    assert!(!ctrl_dark.is_circle());
    assert_eq!(
        hsla_to_argb(ctrl_dark.top),
        dark.color(ColorRole::ControlStrokeSecondary)
    );
    assert_eq!(
        hsla_to_argb(ctrl_dark.bottom),
        dark.color(ColorRole::ControlStrokeDefault)
    );
    assert_eq!(ctrl_dark.perimeter_color(), ctrl_dark.bottom);
    assert!(
        ctrl_dark.top.a > ctrl_dark.bottom.a,
        "Dark mode ControlElevationBorder must be brighter on top than bottom"
    );
    let (d0, d1) = ctrl_dark.gradient_stops(px(32.0));
    assert_eq!(d0.color, ctrl_dark.top);
    assert_eq!(d1.color, ctrl_dark.bottom);
    assert_approx(d0.percentage, 1.0 / 32.0, "dark control stop0");
    assert_approx(d1.percentage, 3.0 / 32.0, "dark control stop1");
    assert_eq!(
        ctrl_dark.vertical_gradient(px(32.0)),
        linear_gradient(180.0, d0, d1)
    );

    // Pressed/flattened Dark control drops directional top-highlight and produces a solid ControlStrokeDefault brush.
    let pressed_dark = ElevationBorder::resolve(ElevationBorderRole::Control, &dark, true);
    assert!(pressed_dark.flattened);
    assert!(!pressed_dark.top_highlight);
    assert_eq!(pressed_dark.top, pressed_dark.bottom);
    assert_eq!(
        hsla_to_argb(pressed_dark.top),
        dark.color(ColorRole::ControlStrokeDefault)
    );
    assert_eq!(
        pressed_dark.vertical_gradient(px(32.0)).as_solid(),
        Some(pressed_dark.top)
    );

    // AccentControlElevationBorderBrush emphasizes bottom edge in both Light and Dark,
    // and pressed/disabled AccentButton resolves to ControlFillTransparent.
    for (mode_name, theme) in [("light", &light), ("dark", &dark)] {
        let accent = ElevationBorder::resolve(ElevationBorderRole::AccentControl, theme, false);
        assert!(
            !accent.top_highlight,
            "{mode_name} accent is bottom-emphasized"
        );
        assert_eq!(
            hsla_to_argb(accent.top),
            theme.color(ColorRole::ControlStrokeOnAccentDefault)
        );
        assert_eq!(
            hsla_to_argb(accent.bottom),
            theme.color(ColorRole::ControlStrokeOnAccentSecondary)
        );
        let (a0, a1) = accent.gradient_stops(px(32.0));
        assert_approx(a0.percentage, 1.0 - 3.0 / 32.0, "accent stop0");
        assert_approx(a1.percentage, 1.0 - 1.0 / 32.0, "accent stop1");

        let pressed_accent = gpui_winui_foundation::ControlColors::accent(theme, true, true, false);
        assert!(pressed_accent.border.flattened);
        assert_eq!(
            hsla_to_argb(pressed_accent.border.top),
            theme.color(ColorRole::ControlFillTransparent)
        );
        let disabled_accent =
            gpui_winui_foundation::ControlColors::accent(theme, false, false, true);
        assert!(disabled_accent.border.flattened);
        assert_eq!(
            hsla_to_argb(disabled_accent.border.top),
            theme.color(ColorRole::ControlFillTransparent)
        );
    }

    // TextControlElevationBorderBrush uses a 2 epx bottom band at rest and 2 epx accent bottom when focused.
    let text_rest = ElevationBorder::resolve(ElevationBorderRole::TextControl, &light, false);
    assert!(!text_rest.top_highlight);
    assert_eq!(text_rest.stroke_width, px(1.0));
    assert_eq!(text_rest.bottom_stroke_width, px(1.0));
    let (t0, t1) = text_rest.gradient_stops(px(32.0));
    assert_approx(t0.percentage, 1.0 - 2.0 / 32.0, "text rest stop0");
    assert_approx(t1.percentage, 1.0 - 1.0 / 32.0, "text rest stop1");

    let text_focused =
        ElevationBorder::resolve(ElevationBorderRole::TextControlFocused, &dark, false);
    assert!(!text_focused.top_highlight);
    assert_eq!(text_focused.stroke_width, px(1.0));
    assert_eq!(text_focused.bottom_stroke_width, px(2.0));
    assert_eq!(
        hsla_to_argb(text_focused.bottom),
        dark.color(ColorRole::AccentFillDefault)
    );

    // High Contrast flattens every role and bumps focused TextControl to 2 epx all around.
    for role in ElevationBorderRole::ALL {
        let b = ElevationBorder::resolve(role, &hc, false);
        assert!(b.flattened, "HC must flatten {role:?}");
        assert!(!b.top_highlight, "HC must not top-highlight {role:?}");
        assert_eq!(b.top, b.bottom);
        assert_eq!(b.vertical_gradient(px(32.0)).as_solid(), Some(b.top));
    }
    let hc_focused = ElevationBorder::resolve(ElevationBorderRole::TextControlFocused, &hc, false);
    assert_eq!(hc_focused.stroke_width, px(2.0));
    assert_eq!(hc_focused.bottom_stroke_width, px(2.0));
}

#[test]
fn circle_elevation_border_stops_match_winui_light_dark_and_hc() {
    let light = WinUiTheme::light();
    let dark = WinUiTheme::dark();
    let hc = WinUiTheme::high_contrast();

    let circle_light = ElevationBorder::resolve(ElevationBorderRole::Circle, &light, false);
    assert!(circle_light.is_circle());
    assert!(!circle_light.top_highlight);
    let (l0, l1) = circle_light.gradient_stops(px(20.0));
    assert_eq!(l0.color, circle_light.top);
    assert_eq!(l1.color, circle_light.bottom);
    assert_approx(l0.percentage, 0.5, "circle light stop0");
    assert_approx(l1.percentage, 0.95, "circle light stop1");
    assert_eq!(
        circle_light.circle_gradient(),
        linear_gradient(180.0, l0, l1)
    );

    let circle_dark = ElevationBorder::resolve(ElevationBorderRole::Circle, &dark, false);
    assert!(circle_dark.is_circle());
    assert!(circle_dark.top_highlight);
    assert!(circle_dark.top.a > circle_dark.bottom.a);
    let (d0, d1) = circle_dark.gradient_stops(px(20.0));
    assert_eq!(d0.color, circle_dark.top);
    assert_eq!(d1.color, circle_dark.bottom);
    assert_approx(d0.percentage, 0.0, "circle dark stop0");
    assert_approx(d1.percentage, 0.5, "circle dark stop1");
    assert_eq!(
        circle_dark.circle_gradient(),
        linear_gradient(180.0, d0, d1)
    );

    let circle_hc = ElevationBorder::resolve(ElevationBorderRole::Circle, &hc, false);
    assert!(circle_hc.is_circle());
    assert!(circle_hc.flattened);
    assert_eq!(circle_hc.circle_gradient().as_solid(), Some(circle_hc.top));
}

#[test]
fn desktop_vs_in_app_acrylic_token_resolution_and_fallbacks() {
    let light = WinUiTheme::light();
    let dark = WinUiTheme::dark();
    let hc = WinUiTheme::high_contrast();
    let active = MaterialContext::active_native();
    let inactive = MaterialContext::inactive();
    let no_transparency = MaterialContext {
        active_window: true,
        transparency_enabled: false,
        native_backdrop_supported: true,
    };

    // MaterialBackdrop::Acrylic stays compatible with Desktop Acrylic across modes and states.
    for theme in [&light, &dark, &hc] {
        for ctx in [active, inactive, no_transparency] {
            assert_eq!(
                Backdrop::resolve(MaterialBackdrop::Acrylic, theme, ctx),
                Backdrop::resolve_desktop_acrylic(theme, ctx)
            );
        }
    }

    // Active Desktop Acrylic preserves exact translucent token alpha (no double-attenuation).
    let desktop_light = Backdrop::resolve_desktop_acrylic(&light, active);
    assert_eq!(
        hsla_to_argb(desktop_light.fill),
        light.color(ColorRole::AcrylicBackgroundFillDefault)
    );
    assert_eq!(
        desktop_light.border.map(hsla_to_argb),
        Some(light.color(ColorRole::SurfaceStrokeFlyout))
    );

    let desktop_dark = Backdrop::resolve_desktop_acrylic(&dark, active);
    assert_eq!(
        hsla_to_argb(desktop_dark.fill),
        dark.color(ColorRole::AcrylicBackgroundFillDefault)
    );

    // Distinct custom Desktop vs In-App Acrylic tokens (default + base + fallbacks).
    let custom_desktop_default = Argb::from_rgba(0xE0, 0xEC, 0xF8, 0xD9);
    let custom_in_app_default = Argb::from_rgba(0xF8, 0xEC, 0xE0, 0xCC);
    let custom_desktop_base = Argb::from_rgba(0xD0, 0xE0, 0xF0, 0xE6);
    let custom_in_app_base = Argb::from_rgba(0xF0, 0xE0, 0xD0, 0xE0);
    let custom_desktop_fallback = Argb::from_rgb(0xE4, 0xEA, 0xF0);
    let custom_in_app_fallback = Argb::from_rgb(0xF0, 0xEA, 0xE4);
    let custom_desktop_base_fallback = Argb::from_rgb(0xD8, 0xE0, 0xE8);
    let custom_in_app_base_fallback = Argb::from_rgb(0xE8, 0xE0, 0xD8);

    let custom = WinUiTheme::light()
        .with_color(
            ColorRole::AcrylicBackgroundFillDefault,
            custom_desktop_default,
        )
        .with_color(ColorRole::AcrylicInAppFillDefault, custom_in_app_default)
        .with_color(ColorRole::AcrylicBackgroundFillBase, custom_desktop_base)
        .with_color(ColorRole::AcrylicInAppFillBase, custom_in_app_base)
        .with_color(
            ColorRole::AcrylicBackgroundFillDefaultFallback,
            custom_desktop_fallback,
        )
        .with_color(
            ColorRole::AcrylicInAppFillDefaultFallback,
            custom_in_app_fallback,
        )
        .with_color(
            ColorRole::AcrylicBackgroundFillBaseFallback,
            custom_desktop_base_fallback,
        )
        .with_color(
            ColorRole::AcrylicInAppFillBaseFallback,
            custom_in_app_base_fallback,
        );

    assert_eq!(
        hsla_to_argb(Backdrop::resolve_desktop_acrylic(&custom, active).fill),
        custom_desktop_default
    );
    assert_eq!(
        hsla_to_argb(Backdrop::resolve_in_app_acrylic(&custom, active).fill),
        custom_in_app_default
    );
    assert_eq!(
        hsla_to_argb(Backdrop::resolve_acrylic_base(AcrylicKind::Desktop, &custom, active).fill),
        custom_desktop_base
    );
    assert_eq!(
        hsla_to_argb(Backdrop::resolve_acrylic_base(AcrylicKind::InApp, &custom, active).fill),
        custom_in_app_base
    );

    // Inactive and transparency-disabled contexts fall back to distinct opaque tokens.
    for fallback_ctx in [inactive, no_transparency] {
        assert_eq!(
            hsla_to_argb(Backdrop::resolve_desktop_acrylic(&custom, fallback_ctx).fill),
            custom_desktop_fallback
        );
        assert_eq!(
            hsla_to_argb(Backdrop::resolve_in_app_acrylic(&custom, fallback_ctx).fill),
            custom_in_app_fallback
        );
        assert_eq!(
            hsla_to_argb(
                Backdrop::resolve_acrylic_base(AcrylicKind::Desktop, &custom, fallback_ctx).fill
            ),
            custom_desktop_base_fallback
        );
        assert_eq!(
            hsla_to_argb(
                Backdrop::resolve_acrylic_base(AcrylicKind::InApp, &custom, fallback_ctx).fill
            ),
            custom_in_app_base_fallback
        );
    }

    // Opaque custom tint receives WinUI luminosity opacity (0.85 Light, 0.96 Dark).
    let opaque_custom = WinUiTheme::light().with_color(
        ColorRole::AcrylicInAppFillDefault,
        Argb::from_rgb(0xFC, 0xFC, 0xFC),
    );
    let opaque_resolved = Backdrop::resolve_in_app_acrylic(&opaque_custom, active);
    assert_approx(opaque_resolved.fill.a, 0.85, "opaque custom tint opacity");

    // High Contrast forces opaque fallback with SurfaceStrokeFlyout border.
    let hc_in_app = Backdrop::resolve_in_app_acrylic(&hc, active);
    assert_eq!(
        hsla_to_argb(hc_in_app.fill),
        hc.color(ColorRole::AcrylicInAppFillDefaultFallback)
    );
    assert!(hsla_to_argb(hc_in_app.fill).is_opaque());
    assert_eq!(
        hc_in_app.border.map(hsla_to_argb),
        Some(hc.color(ColorRole::SurfaceStrokeFlyout))
    );
}

#[test]
fn material_surface_layering_and_card_corner_radius_consistency() {
    assert_eq!(
        MaterialSurface::CARD_CORNER_RADIUS,
        CornerRadiusRole::Overlay
    );
    assert_eq!(
        MaterialSurface::LAYER_CORNER_RADIUS,
        CornerRadiusRole::Overlay
    );
    assert_eq!(
        MaterialSurface::corner_radius_pixels(CornerRadiusRole::None),
        px(0.0)
    );
    assert_eq!(
        MaterialSurface::corner_radius_pixels(CornerRadiusRole::Control),
        px(4.0)
    );
    assert_eq!(
        MaterialSurface::corner_radius_pixels(CornerRadiusRole::Overlay),
        px(8.0)
    );
    assert_eq!(
        MaterialSurface::corner_radius_pixels(CornerRadiusRole::Pill),
        px(9999.0)
    );

    let expected_radius = Some(AbsoluteLength::Pixels(px(8.0)));

    for theme in [
        WinUiTheme::light(),
        WinUiTheme::dark(),
        WinUiTheme::high_contrast(),
    ] {
        let mut card = MaterialSurface::card(div(), &theme);
        let card_style = card.style();
        assert_eq!(
            solid_fill(card_style.background.as_ref()),
            Some(argb_to_hsla(
                theme.color(ColorRole::CardBackgroundFillDefault)
            ))
        );
        assert_eq!(
            card_style.border_color,
            Some(argb_to_hsla(theme.color(ColorRole::CardStrokeDefault)))
        );
        assert_eq!(card_style.corner_radii.top_left, expected_radius);
        assert_eq!(card_style.corner_radii.bottom_right, expected_radius);

        let mut card_solid = MaterialSurface::card_solid(div(), &theme);
        let card_solid_style = card_solid.style();
        assert_eq!(
            solid_fill(card_solid_style.background.as_ref()),
            Some(argb_to_hsla(
                theme.color(ColorRole::CardBackgroundFillDefaultSolid)
            ))
        );
        assert!(
            theme
                .color(ColorRole::CardBackgroundFillDefaultSolid)
                .is_opaque()
        );
        assert_eq!(
            card_solid_style.border_color,
            Some(argb_to_hsla(theme.color(ColorRole::CardStrokeDefaultSolid)))
        );
        assert_eq!(card_solid_style.corner_radii.top_left, expected_radius);

        let mut layer = MaterialSurface::layer(div(), &theme);
        assert_eq!(
            solid_fill(layer.style().background.as_ref()),
            Some(argb_to_hsla(theme.color(ColorRole::LayerFillDefault)))
        );
        assert_eq!(layer.style().corner_radii.top_left, expected_radius);

        let mut layer_mica_alt = MaterialSurface::layer_on_mica_alt(div(), &theme);
        assert_eq!(
            solid_fill(layer_mica_alt.style().background.as_ref()),
            Some(argb_to_hsla(
                theme.color(ColorRole::LayerOnMicaBaseAltFillDefault)
            ))
        );
        assert_eq!(
            layer_mica_alt.style().border_color,
            Some(argb_to_hsla(theme.color(ColorRole::CardStrokeDefault)))
        );
        assert_eq!(
            layer_mica_alt.style().corner_radii.top_left,
            expected_radius
        );

        let mut layer_acrylic = MaterialSurface::layer_on_acrylic(div(), &theme);
        assert_eq!(
            solid_fill(layer_acrylic.style().background.as_ref()),
            Some(argb_to_hsla(
                theme.color(ColorRole::LayerOnAcrylicFillDefault)
            ))
        );
        assert_eq!(
            layer_acrylic.style().border_color,
            Some(argb_to_hsla(theme.color(ColorRole::CardStrokeDefault)))
        );
        assert_eq!(layer_acrylic.style().corner_radii.top_left, expected_radius);
    }
}

struct MaterialsPaintProbe {
    mode: ThemeMode,
}

impl Render for MaterialsPaintProbe {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let theme = WinUiTheme::new(self.mode);
        let roles = ElevationBorderRole::ALL;

        let mut root = MaterialSurface::window_root(
            div().size_full().flex().flex_col().gap(px(8.0)).p(px(8.0)),
            &theme,
            window,
        );

        root = root
            .child(MaterialSurface::layer(div().h(px(24.0)), &theme))
            .child(MaterialSurface::layer_on_mica_alt(
                div().h(px(24.0)),
                &theme,
            ))
            .child(MaterialSurface::layer_on_acrylic(div().h(px(24.0)), &theme))
            .child(MaterialSurface::card(div().h(px(24.0)), &theme))
            .child(MaterialSurface::card_solid(div().h(px(24.0)), &theme))
            .child(MaterialSurface::desktop_acrylic(
                div().h(px(24.0)),
                &theme,
                window,
            ))
            .child(MaterialSurface::in_app_acrylic(
                div().h(px(24.0)),
                &theme,
                window,
            ))
            .child(MaterialSurface::acrylic_base(
                div().h(px(24.0)),
                AcrylicKind::InApp,
                &theme,
                window,
            ))
            .child(MaterialSurface::flyout(div().h(px(24.0)), &theme, window));

        for role in roles {
            let resting = ElevationBorder::resolve(role, &theme, false);
            let flattened = ElevationBorder::resolve(role, &theme, true);
            root = root.child(
                canvas(
                    |bounds, _, _| bounds,
                    move |bounds, _, window, _| {
                        let corners = Corners::all(px(4.0));
                        resting.paint(bounds, corners, window);
                        flattened.paint(bounds, corners, window);
                        if role == ElevationBorderRole::Circle {
                            resting.paint_circle(bounds, window);
                        }
                    },
                )
                .w(px(64.0))
                .h(px(28.0)),
            );
        }

        // Degenerate zero-sized bounds must not panic.
        let tiny_border = ElevationBorder::resolve(ElevationBorderRole::Circle, &theme, false);
        root.child(
            canvas(
                |bounds, _, _| bounds,
                move |bounds, _, window, _| {
                    tiny_border.paint(bounds, Corners::all(px(4.0)), window);
                    tiny_border.paint_circle(bounds, window);
                },
            )
            .w(px(0.0))
            .h(px(0.0)),
        )
    }
}

#[gpui::test]
fn headless_materials_and_elevation_borders_render_cleanly_in_all_modes(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));

    for mode in [ThemeMode::Light, ThemeMode::Dark, ThemeMode::HighContrast] {
        let handle = cx
            .update(|cx| {
                WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                    cx.new(|_| MaterialsPaintProbe { mode })
                })
            })
            .expect("open materials probe window");

        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
        })
        .expect("render materials probe frame");
    }
}

#[test]
fn focus_visual_two_layer_rings_do_not_occlude_inner_contrast_ring() {
    let visual = FocusVisual::from_theme(&WinUiTheme::light());
    let bounds = Bounds {
        origin: point(px(10.0), px(20.0)),
        size: size(px(100.0), px(32.0)),
    };
    let corners = Corners::all(px(4.0));
    let layers = visual.layer_geometry(bounds, corners);

    // Inner 1 epx ring expands by 1 epx ([-1..0] adjacent to control, corners + 1 epx).
    assert_eq!(layers.inner_bounds.origin, point(px(9.0), px(19.0)));
    assert_eq!(layers.inner_bounds.size, size(px(102.0), px(34.0)));
    assert_eq!(layers.inner_corners, Corners::all(px(5.0)));

    // Outer 2 epx ring expands by 3 epx ([-3..-1] outside inner ring, corners + 3 epx).
    assert_eq!(layers.outer_bounds.origin, point(px(7.0), px(17.0)));
    assert_eq!(layers.outer_bounds.size, size(px(106.0), px(38.0)));
    assert_eq!(layers.outer_corners, Corners::all(px(7.0)));
}

#[test]
fn window_level_acrylic_uses_native_dwm_when_active_and_falls_back_otherwise() {
    let dark = WinUiTheme::dark().backdrop(MaterialBackdrop::Acrylic);
    let hc = WinUiTheme::high_contrast().backdrop(MaterialBackdrop::Acrylic);

    let active_native = Backdrop::resolve_window_with_context(
        MaterialBackdrop::Acrylic,
        &dark,
        MaterialContext::active_native(),
    );
    assert!(active_native.uses_native_dwm);
    assert_eq!(active_native.fill.a, 0.0);
    assert_eq!(active_native.border, None);

    for fallback_ctx in [
        MaterialContext::inactive(),
        MaterialContext::fallback_only(),
        MaterialContext {
            active_window: true,
            transparency_enabled: false,
            native_backdrop_supported: true,
        },
    ] {
        let fallback =
            Backdrop::resolve_window_with_context(MaterialBackdrop::Acrylic, &dark, fallback_ctx);
        assert!(!fallback.uses_native_dwm);
        assert_eq!(
            hsla_to_argb(fallback.fill),
            dark.color(ColorRole::AcrylicBackgroundFillDefaultFallback)
        );
        assert_eq!(fallback.border, None);
    }

    let hc_window = Backdrop::resolve_window_with_context(
        MaterialBackdrop::Acrylic,
        &hc,
        MaterialContext::active_native(),
    );
    assert!(!hc_window.uses_native_dwm);
    assert_eq!(
        hsla_to_argb(hc_window.fill),
        hc.color(ColorRole::AcrylicBackgroundFillDefaultFallback)
    );
    assert!(hc_window.border.is_some());
}

#[gpui::test]
fn base_projection_uses_calibrated_elevation_level_shadows(cx: &mut TestAppContext) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light(), cx);
        for theme in [
            WinUiTheme::light(),
            WinUiTheme::dark(),
            WinUiTheme::high_contrast(),
        ] {
            let projected = project_base_theme(&theme, cx);
            assert_eq!(
                projected.tokens.shadow.sm,
                elevation_shadows(ElevationLevel::Tooltip, theme.mode())
            );
            assert_eq!(
                projected.tokens.shadow.md,
                elevation_shadows(ElevationLevel::Flyout, theme.mode())
            );
            assert_eq!(
                projected.tokens.shadow.lg,
                elevation_shadows(ElevationLevel::Dialog, theme.mode())
            );
        }
    });
}

#[gpui::test]
fn sub_element_acrylic_surfaces_honor_transparency_and_high_contrast_fallback(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));

    struct EmptyView;
    impl Render for EmptyView {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
        }
    }

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| EmptyView))
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, _| {
        let expect_translucent = window.is_window_active() && system_transparency_enabled();

        for theme in [WinUiTheme::light(), WinUiTheme::dark()] {
            let mut desktop = MaterialSurface::desktop_acrylic(div(), &theme, window);
            let desktop_bg = solid_fill(desktop.style().background.as_ref())
                .expect("desktop acrylic fill must resolve");
            let expected_desktop = if expect_translucent {
                theme.color(ColorRole::AcrylicBackgroundFillDefault)
            } else {
                theme.color(ColorRole::AcrylicBackgroundFillDefaultFallback)
            };
            assert_eq!(hsla_to_argb(desktop_bg), expected_desktop);

            let mut in_app = MaterialSurface::in_app_acrylic(div(), &theme, window);
            let in_app_bg = solid_fill(in_app.style().background.as_ref())
                .expect("in-app acrylic fill must resolve");
            let expected_in_app = if expect_translucent {
                theme.color(ColorRole::AcrylicInAppFillDefault)
            } else {
                theme.color(ColorRole::AcrylicInAppFillDefaultFallback)
            };
            assert_eq!(hsla_to_argb(in_app_bg), expected_in_app);

            let mut base =
                MaterialSurface::acrylic_base(div(), AcrylicKind::Desktop, &theme, window);
            let base_bg = solid_fill(base.style().background.as_ref())
                .expect("base acrylic fill must resolve");
            let expected_base = if expect_translucent {
                theme.color(ColorRole::AcrylicBackgroundFillBase)
            } else {
                theme.color(ColorRole::AcrylicBackgroundFillBaseFallback)
            };
            assert_eq!(hsla_to_argb(base_bg), expected_base);
        }

        // High Contrast always falls back to opaque solid tokens.
        let hc = WinUiTheme::high_contrast();
        let mut hc_flyout = MaterialSurface::desktop_acrylic(div(), &hc, window);
        let hc_bg = solid_fill(hc_flyout.style().background.as_ref())
            .expect("HC acrylic fill must resolve");
        assert!(hsla_to_argb(hc_bg).is_opaque());
        assert_eq!(
            hsla_to_argb(hc_bg),
            hc.color(ColorRole::AcrylicBackgroundFillDefaultFallback)
        );
    })
    .expect("verify sub-element acrylic behavior");
}
