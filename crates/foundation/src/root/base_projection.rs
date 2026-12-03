use std::time::Duration;

use gpui::{App, px};
use gpui_base::{
    ResizableTheme, ScrollbarMode, ScrollbarMotion, ScrollbarStyles, ScrollbarTheme, Theme,
    ThemeAppearance,
};
use gpui_winui_theme::{ColorRole, CornerRadiusRole, ThemeMode, TypeRole, WinUiTheme};

use crate::{argb_to_hsla, font_for_style};

/// Projects a [`WinUiTheme`] into a matching `gpui_base::Theme` without mutating
/// `gpui_base::Theme::global`.
///
/// Use this (or [`crate::current_base_theme`]) when styling standalone `gpui-base`
/// controls inside a window override or [`crate::ThemeScope`].
pub fn project_base_theme(theme: &WinUiTheme, cx: &App) -> Theme {
    let mut projected = Theme::global(cx);
    project_base_colors(&mut projected, theme);
    project_base_metrics(&mut projected, theme, cx);
    projected
}

pub(super) fn project_base_colors(projected: &mut Theme, theme: &WinUiTheme) {
    use ColorRole::*;

    projected.appearance = match theme.mode() {
        ThemeMode::Light => ThemeAppearance::Light,
        ThemeMode::Dark => ThemeAppearance::Dark,
        ThemeMode::HighContrast => {
            if theme.color(SolidBackgroundFillBase).relative_luminance() < 0.5 {
                ThemeAppearance::Dark
            } else {
                ThemeAppearance::Light
            }
        }
    };

    let role = |r| argb_to_hsla(theme.color(r));
    let colors = &mut projected.tokens.colors;
    colors.background = role(SolidBackgroundFillBase);
    colors.foreground = role(TextFillPrimary);
    colors.surface = role(LayerFillDefault);
    colors.surface_foreground = role(TextFillPrimary);
    colors.primary = role(AccentFillDefault);
    colors.primary_foreground = role(TextOnAccentFillPrimary);
    colors.secondary = role(ControlFillDefault);
    colors.secondary_foreground = role(TextFillPrimary);
    colors.muted = role(SolidBackgroundFillSecondary);
    colors.muted_foreground = role(TextFillSecondary);
    colors.accent = role(SubtleFillSecondary);
    colors.accent_foreground = role(TextFillPrimary);
    colors.destructive = role(SystemFillCritical);
    colors.destructive_foreground = role(TextOnAccentFillPrimary);
    colors.border = role(ControlStrokeDefault);
    colors.input = role(ControlStrongStrokeDefault);
    colors.ring = role(FocusStrokeOuter);
    colors.selection = role(AccentFillSelectedTextBackground).opacity(0.35);

    let shadow_base = match theme.mode() {
        ThemeMode::Light => gpui::hsla(0.0, 0.0, 0.0, 0.14),
        ThemeMode::Dark => gpui::hsla(0.0, 0.0, 0.0, 0.28),
        ThemeMode::HighContrast => gpui::transparent_black(),
    };
    projected.tokens.shadow = gpui_base::ShadowTokens::elevations(shadow_base);

    // WinUI 3 auto-hiding panning indicator expanding on hover to a 12 epx track.
    let thumb = role(ControlStrongFillDefault);
    let track_bg = if theme.mode() == ThemeMode::HighContrast {
        role(SolidBackgroundFillBase)
    } else {
        role(AcrylicInAppFillDefaultFallback).opacity(0.6)
    };
    let styles = ScrollbarStyles::default()
        .track(|track| track.bg(gpui::transparent_black()).width(px(12.)))
        .track_hover(|track| track.bg(track_bg).width(px(12.)))
        .track_active(|track| track.bg(track_bg).width(px(12.)))
        .thumb(|t| {
            t.bg(thumb)
                .width(px(2.))
                .inset(px(3.))
                .radius(px(4.))
                .min_length(px(24.))
        })
        .thumb_hover(|t| t.bg(thumb).width(px(6.)).inset(px(3.)).radius(px(4.)))
        .thumb_active(|t| t.bg(thumb).width(px(6.)).inset(px(3.)).radius(px(4.)));

    let motion = if theme.motion.reduced_motion {
        ScrollbarMotion::default()
    } else {
        ScrollbarMotion::default()
            .with_enter(Duration::from_millis(83))
            .with_exit(Duration::from_millis(167))
            .with_expand(Duration::from_millis(167))
    };

    projected.scrollbar = ScrollbarTheme::new()
        .with_mode(ScrollbarMode::Hover)
        .with_motion(motion)
        .with_styles(styles);

    let mut resizable = ResizableTheme::default();
    resizable.handle = Some(role(DividerStrokeDefault));
    resizable.active_handle = Some(role(AccentFillDefault));
    projected.resizable = resizable;
}

pub(super) fn project_base_metrics(projected: &mut Theme, theme: &WinUiTheme, cx: &App) {
    let typography = &theme.typography;
    let radii = &mut projected.tokens.radius;
    let control_radius = px(CornerRadiusRole::Control.radius().unwrap_or(4.0));
    let overlay_radius = px(CornerRadiusRole::Overlay.radius().unwrap_or(8.0));
    radii.sm = control_radius;
    radii.md = control_radius;
    radii.lg = overlay_radius;
    radii.xl = overlay_radius;

    let text = &mut projected.tokens.typography;
    text.sans = font_for_style(typography, typography.style(TypeRole::Body), cx).family;
    for (slot, role) in [
        (&mut text.xs, TypeRole::Caption),
        (&mut text.sm, TypeRole::Body),
        (&mut text.md, TypeRole::BodyLarge),
        (&mut text.lg, TypeRole::Subtitle),
        (&mut text.xl, TypeRole::Title),
    ] {
        let style = typography.style(role);
        slot.size = px(style.size);
        slot.line_height = px(style.line_height);
        slot.weight = gpui::FontWeight(f32::from(style.weight));
    }
}
