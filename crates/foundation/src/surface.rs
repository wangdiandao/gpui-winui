use gpui::{
    BorderStyle, Bounds, BoxShadow, Corners, Edges, Hsla, Pixels, Rgba, Styled, Window,
    linear_color_stop, linear_gradient, point, px, quad, size, transparent_black,
};
use gpui_winui_theme::{
    Argb, ColorRole, ColorSpec, CornerShape, Direction, ElevationBorderRole, ElevationBorderSpec,
    ElevationLevel, LogicalEdges, MaterialBackdrop, MaterialContext, MaterialFallback, ThemeMode,
    WinUiTheme,
};

use crate::root::{default_material_context, window_material_context};

/// WinUI 3 outer keyboard focus stroke width (`2 epx`).
pub const FOCUS_STROKE_OUTER_WIDTH: Pixels = px(2.0);

/// WinUI 3 inner keyboard focus stroke width (`1 epx`).
pub const FOCUS_STROKE_INNER_WIDTH: Pixels = px(1.0);

/// Outward offset of the outer WinUI keyboard focus stroke (`2 epx` outside control bounds).
pub const FOCUS_STROKE_OUTER_OFFSET: Pixels = px(2.0);

/// Converts a pure-value [`Argb`] color to GPUI [`Hsla`], preserving alpha.
pub fn argb_to_hsla(argb: Argb) -> Hsla {
    let [a, r, g, b] = argb.channels().map(|c| f32::from(c) / 255.0);
    Rgba { r, g, b, a }.into()
}

/// Converts a GPUI [`Hsla`] color back to packed sRGB [`Argb`].
pub fn hsla_to_argb(hsla: Hsla) -> Argb {
    let rgba: Rgba = hsla.into();
    let to_u8 = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    Argb::from_rgba(to_u8(rgba.r), to_u8(rgba.g), to_u8(rgba.b), to_u8(rgba.a))
}

/// Resolves a [`ColorRole`] against `theme` as a GPUI [`Hsla`].
pub fn resolve_color_role(role: ColorRole, theme: &WinUiTheme) -> Hsla {
    argb_to_hsla(theme.color(role))
}

/// Resolves a [`ColorSpec`] against `theme` as a GPUI [`Hsla`].
pub fn resolve_color_spec(spec: ColorSpec, theme: &WinUiTheme) -> Hsla {
    argb_to_hsla(spec.resolve(&theme.colors))
}

/// Resolves [`LogicalEdges`] into physical GPUI [`Edges<Pixels>`] for `direction`.
pub fn resolve_edges(edges: LogicalEdges, direction: Direction) -> Edges<Pixels> {
    let [top, right, bottom, left] = edges.resolve(direction);
    Edges {
        top: px(top),
        right: px(right),
        bottom: px(bottom),
        left: px(left),
    }
}

/// Resolves a logical [`CornerShape`] into physical GPUI [`Corners<Pixels>`] for `width`, `height`, and `direction`.
pub fn resolve_corners(
    shape: CornerShape,
    width: f32,
    height: f32,
    direction: Direction,
) -> Corners<Pixels> {
    let [tl, tr, br, bl] = shape.radii(width, height, direction);
    Corners {
        top_left: px(tl),
        top_right: px(tr),
        bottom_right: px(br),
        bottom_left: px(bl),
    }
}

/// Resolves the WinUI modal Smoke scrim color with clamped opacity.
pub fn scrim_color(theme: &WinUiTheme, opacity_override: Option<f32>) -> Hsla {
    let base = resolve_color_role(ColorRole::SmokeFillDefault, theme);
    match opacity_override {
        Some(opacity) if opacity.is_finite() => base.opacity(opacity.clamp(0.0, 1.0)),
        Some(_) => base.opacity(0.0),
        None => base,
    }
}

/// Calibrated two-layer (key + ambient) GPUI [`BoxShadow`] pair for a WinUI [`ElevationLevel`].
///
/// Returns `None` in [`ThemeMode::HighContrast`] or for zero-alpha shadow tiers.
pub fn elevation_shadow_pair(level: ElevationLevel, mode: ThemeMode) -> Option<[BoxShadow; 2]> {
    let [key, ambient] = level.shadows(mode);
    if !key.is_visible() && !ambient.is_visible() {
        return None;
    }
    Some([
        BoxShadow {
            color: argb_to_hsla(key.color),
            offset: point(px(key.offset_x), px(key.offset_y)),
            blur_radius: px(key.blur_radius),
            spread_radius: px(key.spread_radius),
            inset: false,
        },
        BoxShadow {
            color: argb_to_hsla(ambient.color),
            offset: point(px(ambient.offset_x), px(ambient.offset_y)),
            blur_radius: px(ambient.blur_radius),
            spread_radius: px(ambient.spread_radius),
            inset: false,
        },
    ])
}

/// Calibrated GPUI [`BoxShadow`] list for a WinUI [`ElevationLevel`] and [`ThemeMode`].
pub fn elevation_shadows(level: ElevationLevel, mode: ThemeMode) -> Vec<BoxShadow> {
    elevation_shadow_pair(level, mode)
        .map(|[a, b]| {
            let mut out = Vec::with_capacity(2);
            if a.color.a > 0.0 {
                out.push(a);
            }
            if b.color.a > 0.0 {
                out.push(b);
            }
            out
        })
        .unwrap_or_default()
}

/// Resolved directional 1 epx WinUI elevation border ready for GPUI styling or painting.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ElevationBorder {
    /// Perimeter stroke color (`top`, `left`, `right`).
    pub top: Hsla,
    /// Emphasized bottom edge color (matches `top` when flattened or in High Contrast).
    pub bottom: Hsla,
    /// Perimeter stroke width (`1 epx`, or `1–2 epx` in High Contrast).
    pub stroke_width: Pixels,
    /// Bottom edge stroke width (`1 epx`, or `2 epx` for focused text inputs).
    pub bottom_stroke_width: Pixels,
    /// Whether directional highlight shading is flattened.
    pub flattened: bool,
}

impl ElevationBorder {
    /// Resolves an [`ElevationBorderRole`] against `theme`, optionally flattening for pressed/disabled states.
    pub fn resolve(role: ElevationBorderRole, theme: &WinUiTheme, flattened: bool) -> Self {
        let mut spec = theme.elevation_border(role);
        let hc_focused = theme.mode() == ThemeMode::HighContrast && spec.bottom_stroke_width >= 2.0;
        if flattened || theme.mode() == ThemeMode::HighContrast {
            spec = spec.flattened();
        }
        if hc_focused {
            spec.stroke_width = 2.0;
            spec.bottom_stroke_width = 2.0;
        }
        Self::from_spec(spec, theme)
    }

    /// Resolves an explicit [`ElevationBorderSpec`] against `theme`.
    pub fn from_spec(spec: ElevationBorderSpec, theme: &WinUiTheme) -> Self {
        let (top, bottom) = spec.resolve(&theme.colors);
        let high_contrast_bump =
            if theme.mode() == ThemeMode::HighContrast && spec.bottom_stroke_width >= 2.0 {
                2.0
            } else {
                spec.stroke_width
            };
        Self {
            top: argb_to_hsla(top),
            bottom: argb_to_hsla(bottom),
            stroke_width: px(high_contrast_bump),
            bottom_stroke_width: px(spec.bottom_stroke_width),
            flattened: spec.flattened,
        }
    }

    /// Applies the perimeter border color and width onto any GPUI [`Styled`] element.
    pub fn apply_border<E: Styled>(self, element: E) -> E {
        element.border(self.stroke_width).border_color(self.top)
    }

    /// Paints the directional elevation border over `bounds` with rounded `corners`.
    ///
    /// Draws the perimeter hairline stroke plus the directional bottom accent/highlight edge
    /// (flattened to a uniform stroke when pressed, disabled, or in High Contrast).
    pub fn paint(self, bounds: Bounds<Pixels>, corners: Corners<Pixels>, window: &mut Window) {
        if bounds.size.width <= px(0.0) || bounds.size.height <= px(0.0) {
            return;
        }
        // Perimeter hairline stroke.
        window.paint_quad(quad(
            bounds,
            corners,
            transparent_black(),
            Edges::all(self.stroke_width),
            self.top,
            BorderStyle::Solid,
        ));

        // Directional bottom accent/elevation edge when distinct from perimeter stroke.
        if !self.flattened
            || self.bottom != self.top
            || self.bottom_stroke_width > self.stroke_width
        {
            let inset_x =
                (corners.bottom_left.min(corners.bottom_right) * 0.5).min(bounds.size.width * 0.25);
            let bar_width = (bounds.size.width - inset_x * 2.0).max(px(0.0));
            if bar_width > px(0.0) {
                let bar_bounds = Bounds {
                    origin: point(
                        bounds.origin.x + inset_x,
                        bounds.origin.y + bounds.size.height - self.bottom_stroke_width,
                    ),
                    size: size(bar_width, self.bottom_stroke_width),
                };
                let bar_bg = if self.bottom_stroke_width > self.stroke_width {
                    self.bottom.into()
                } else {
                    linear_gradient(
                        90.0,
                        linear_color_stop(self.top, 0.0),
                        linear_color_stop(self.bottom, 0.15),
                    )
                };
                window.paint_quad(quad(
                    bar_bounds,
                    Corners::all(px(0.0)),
                    bar_bg,
                    Edges::all(px(0.0)),
                    transparent_black(),
                    BorderStyle::Solid,
                ));
            }
        }
    }
}

/// WinUI 3 signature two-layer keyboard focus visual (`FocusStrokeOuter` 2 epx + `FocusStrokeInner` 1 epx).
///
/// Only painted on keyboard `focus_visible`; mouse clicks never display a focus ring.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FocusVisual {
    /// Outer stroke color (`FocusStrokeOuter`, 2 epx).
    pub outer: Hsla,
    /// Inner contrast stroke color (`FocusStrokeInner`, 1 epx).
    pub inner: Hsla,
    /// Outward gap outside control bounds (default `2 epx`).
    pub outer_offset: Pixels,
}

impl FocusVisual {
    /// Resolves WinUI focus stroke colors from `theme`.
    pub fn from_theme(theme: &WinUiTheme) -> Self {
        Self {
            outer: resolve_color_role(ColorRole::FocusStrokeOuter, theme),
            inner: resolve_color_role(ColorRole::FocusStrokeInner, theme),
            outer_offset: FOCUS_STROKE_OUTER_OFFSET,
        }
    }

    /// Paints the two-layer WinUI focus visual outside `bounds`.
    pub fn paint(self, bounds: Bounds<Pixels>, corners: Corners<Pixels>, window: &mut Window) {
        if bounds.size.width <= px(0.0) || bounds.size.height <= px(0.0) {
            return;
        }
        let inner_inset = self.outer_offset;
        let inner_bounds = Bounds {
            origin: point(bounds.origin.x - inner_inset, bounds.origin.y - inner_inset),
            size: size(
                bounds.size.width + inner_inset * 2.0,
                bounds.size.height + inner_inset * 2.0,
            ),
        };
        let expand_corners = |c: Corners<Pixels>, delta: Pixels| Corners {
            top_left: (c.top_left + delta).max(px(0.0)),
            top_right: (c.top_right + delta).max(px(0.0)),
            bottom_right: (c.bottom_right + delta).max(px(0.0)),
            bottom_left: (c.bottom_left + delta).max(px(0.0)),
        };

        // Inner 1 epx contrast ring.
        window.paint_quad(quad(
            inner_bounds,
            expand_corners(corners, inner_inset),
            transparent_black(),
            Edges::all(FOCUS_STROKE_INNER_WIDTH),
            self.inner,
            BorderStyle::Solid,
        ));

        // Outer 2 epx primary focus stroke.
        let outer_inset = inner_inset + FOCUS_STROKE_INNER_WIDTH;
        let outer_bounds = Bounds {
            origin: point(bounds.origin.x - outer_inset, bounds.origin.y - outer_inset),
            size: size(
                bounds.size.width + outer_inset * 2.0,
                bounds.size.height + outer_inset * 2.0,
            ),
        };
        window.paint_quad(quad(
            outer_bounds,
            expand_corners(corners, outer_inset),
            transparent_black(),
            Edges::all(FOCUS_STROKE_OUTER_WIDTH),
            self.outer,
            BorderStyle::Solid,
        ));
    }
}

/// Shared control border specification passed into WinUI surfaces and controls.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ControlBorder {
    /// Perimeter stroke color.
    pub color: Hsla,
    /// Stroke width in logical pixels.
    pub width: Pixels,
    /// Uniform corner radius in logical pixels.
    pub radius: Pixels,
}

impl ControlBorder {
    /// Creates a standard 1 epx control border with `ControlCornerRadius` (`4 epx`).
    pub fn standard(color: Hsla) -> Self {
        Self {
            color,
            width: px(1.0),
            radius: px(4.0),
        }
    }

    /// Creates a border from a resolved [`ElevationBorder`] and corner radius.
    pub fn from_elevation(border: ElevationBorder, radius: Pixels) -> Self {
        Self {
            color: border.top,
            width: border.stroke_width,
            radius,
        }
    }
}

/// Shared fill/foreground/border palette for one interactive control state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ControlColors {
    /// Background fill color.
    pub background: Hsla,
    /// Primary text and icon ink color.
    pub foreground: Hsla,
    /// Secondary/caption text color.
    pub secondary_foreground: Hsla,
    /// Perimeter elevation border.
    pub border: ElevationBorder,
}

impl ControlColors {
    /// Standard WinUI control colors (`ControlFill*`, `TextFill*`, `ControlElevationBorder`) for rest/hover/press/disabled.
    pub fn standard(theme: &WinUiTheme, hovered: bool, pressed: bool, disabled: bool) -> Self {
        let hc_active =
            theme.mode() == ThemeMode::HighContrast && (hovered || pressed) && !disabled;
        let (bg, fg, sec, flattened) = if disabled {
            (
                ColorRole::ControlFillDisabled,
                ColorRole::TextFillDisabled,
                ColorRole::TextFillDisabled,
                true,
            )
        } else if pressed {
            (
                ColorRole::ControlFillTertiary,
                if hc_active {
                    ColorRole::TextOnAccentFillPrimary
                } else {
                    ColorRole::TextFillSecondary
                },
                if hc_active {
                    ColorRole::TextOnAccentFillPrimary
                } else {
                    ColorRole::TextFillTertiary
                },
                true,
            )
        } else if hovered {
            (
                ColorRole::ControlFillSecondary,
                if hc_active {
                    ColorRole::TextOnAccentFillPrimary
                } else {
                    ColorRole::TextFillPrimary
                },
                if hc_active {
                    ColorRole::TextOnAccentFillPrimary
                } else {
                    ColorRole::TextFillSecondary
                },
                false,
            )
        } else {
            (
                ColorRole::ControlFillDefault,
                ColorRole::TextFillPrimary,
                ColorRole::TextFillSecondary,
                false,
            )
        };
        Self {
            background: resolve_color_role(bg, theme),
            foreground: resolve_color_role(fg, theme),
            secondary_foreground: resolve_color_role(sec, theme),
            border: ElevationBorder::resolve(ElevationBorderRole::Control, theme, flattened),
        }
    }

    /// Accent WinUI control colors (`AccentFill*`, `TextOnAccentFill*`, `AccentControlElevationBorder`).
    pub fn accent(theme: &WinUiTheme, hovered: bool, pressed: bool, disabled: bool) -> Self {
        let (bg, fg, sec, flattened) = if disabled {
            (
                ColorRole::AccentFillDisabled,
                ColorRole::TextOnAccentFillDisabled,
                ColorRole::TextOnAccentFillDisabled,
                true,
            )
        } else if pressed {
            (
                ColorRole::AccentFillTertiary,
                ColorRole::TextOnAccentFillSecondary,
                ColorRole::TextOnAccentFillSecondary,
                true,
            )
        } else if hovered {
            (
                ColorRole::AccentFillSecondary,
                ColorRole::TextOnAccentFillPrimary,
                ColorRole::TextOnAccentFillSecondary,
                false,
            )
        } else {
            (
                ColorRole::AccentFillDefault,
                ColorRole::TextOnAccentFillPrimary,
                ColorRole::TextOnAccentFillSecondary,
                false,
            )
        };
        Self {
            background: resolve_color_role(bg, theme),
            foreground: resolve_color_role(fg, theme),
            secondary_foreground: resolve_color_role(sec, theme),
            border: ElevationBorder::resolve(ElevationBorderRole::AccentControl, theme, flattened),
        }
    }

    /// Subtle/borderless WinUI control colors (`SubtleFill*`).
    pub fn subtle(theme: &WinUiTheme, hovered: bool, pressed: bool, disabled: bool) -> Self {
        let hc_active =
            theme.mode() == ThemeMode::HighContrast && (hovered || pressed) && !disabled;
        let (bg, fg, sec) = if disabled {
            (
                ColorRole::SubtleFillDisabled,
                ColorRole::TextFillDisabled,
                ColorRole::TextFillDisabled,
            )
        } else if pressed {
            (
                ColorRole::SubtleFillTertiary,
                if hc_active {
                    ColorRole::TextOnAccentFillPrimary
                } else {
                    ColorRole::TextFillSecondary
                },
                if hc_active {
                    ColorRole::TextOnAccentFillPrimary
                } else {
                    ColorRole::TextFillTertiary
                },
            )
        } else if hovered {
            (
                ColorRole::SubtleFillSecondary,
                if hc_active {
                    ColorRole::TextOnAccentFillPrimary
                } else {
                    ColorRole::TextFillPrimary
                },
                if hc_active {
                    ColorRole::TextOnAccentFillPrimary
                } else {
                    ColorRole::TextFillSecondary
                },
            )
        } else {
            (
                ColorRole::SubtleFillTransparent,
                ColorRole::TextFillPrimary,
                ColorRole::TextFillSecondary,
            )
        };
        let border_color = if theme.mode() == ThemeMode::HighContrast && (hovered || pressed) {
            resolve_color_role(ColorRole::ControlStrokeDefault, theme)
        } else {
            transparent_black()
        };
        Self {
            background: resolve_color_role(bg, theme),
            foreground: resolve_color_role(fg, theme),
            secondary_foreground: resolve_color_role(sec, theme),
            border: ElevationBorder {
                top: border_color,
                bottom: border_color,
                stroke_width: px(if theme.mode() == ThemeMode::HighContrast {
                    1.0
                } else {
                    0.0
                }),
                bottom_stroke_width: px(0.0),
                flattened: true,
            },
        }
    }
}

/// Shared elevation bundle (elevation tier + resolved GPUI shadows + elevation border).
#[derive(Clone, Debug, PartialEq)]
pub struct ControlElevations {
    /// WinUI elevation tier.
    pub level: ElevationLevel,
    /// Calibrated GPUI shadow layers for this tier and mode.
    pub shadows: Vec<BoxShadow>,
    /// Optional directional border.
    pub border: Option<ElevationBorder>,
}

impl ControlElevations {
    /// Resolves elevation shadows and optional directional border for `level` and `theme`.
    pub fn resolve(
        level: ElevationLevel,
        border_role: Option<ElevationBorderRole>,
        theme: &WinUiTheme,
    ) -> Self {
        Self {
            level,
            shadows: elevation_shadows(level, theme.mode()),
            border: border_role.map(|r| ElevationBorder::resolve(r, theme, false)),
        }
    }
}

/// Resolved backdrop fill and optional border for a window or Fluent surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolvedBackdrop {
    /// Background color to paint (`transparent_black()` when native DWM Mica/MicaAlt is active).
    pub fill: Hsla,
    /// Optional perimeter stroke color (used for Acrylic flyouts and High Contrast surfaces).
    pub border: Option<Hsla>,
    /// Whether native DWM backdrop is actively showing through this surface.
    pub uses_native_dwm: bool,
}

/// Resolves WinUI [`MaterialBackdrop`] (Mica, MicaAlt, Acrylic, Smoke, Solid) against runtime window state.
pub struct Backdrop;

impl Backdrop {
    /// Resolves the root window backdrop fill and border for `theme` in `window`.
    ///
    /// Returns a transparent fill when native Windows DWM Mica / MicaAlt is active so the
    /// wallpaper-tinted DWM layer shows through; automatically falls back to official solid
    /// tokens (`SolidBackgroundFillBase` / `BaseAlt` / `SystemColorWindow`) when inactive,
    /// in High Contrast, when transparency is disabled, or on non-Windows platforms.
    pub fn resolve_window(theme: &WinUiTheme, window: &Window) -> ResolvedBackdrop {
        let context = window_material_context(theme, window);
        Self::resolve(theme.backdrop, theme, context)
    }

    /// Resolves any [`MaterialBackdrop`] for `theme` and an explicit [`MaterialContext`].
    pub fn resolve(
        backdrop: MaterialBackdrop,
        theme: &WinUiTheme,
        context: MaterialContext,
    ) -> ResolvedBackdrop {
        match backdrop.resolve(theme.mode(), context) {
            MaterialFallback::NativeDwm { .. } => ResolvedBackdrop {
                fill: transparent_black(),
                border: None,
                uses_native_dwm: true,
            },
            MaterialFallback::AcrylicSurface {
                tint,
                border,
                opacity,
                ..
            } => ResolvedBackdrop {
                fill: resolve_color_role(tint, theme).opacity(opacity),
                border: Some(resolve_color_role(border, theme)),
                uses_native_dwm: false,
            },
            MaterialFallback::Solid { fill, border } => ResolvedBackdrop {
                fill: resolve_color_role(fill, theme),
                border: border.map(|r| resolve_color_role(r, theme)),
                uses_native_dwm: false,
            },
            MaterialFallback::SmokeScrim {
                fill,
                high_contrast_border,
            } => ResolvedBackdrop {
                fill: resolve_color_role(fill, theme),
                border: high_contrast_border.map(|r| resolve_color_role(r, theme)),
                uses_native_dwm: false,
            },
        }
    }
}

/// Helper styling any GPUI [`Styled`] container as a Fluent material surface
/// (`Mica`, `MicaAlt`, `Acrylic`, `Card`, `Layer`, or `Solid` fallback).
pub struct MaterialSurface;

impl MaterialSurface {
    /// Applies the active window backdrop (native DWM transparent or solid fallback) to `element`.
    pub fn window_root<E: Styled>(element: E, theme: &WinUiTheme, window: &Window) -> E {
        let resolved = Backdrop::resolve_window(theme, window);
        let element = element.bg(resolved.fill);
        if let Some(border) = resolved.border {
            element.border_1().border_color(border)
        } else {
            element
        }
    }

    /// Applies Acrylic/flyout surface chrome (`Acrylic` with `SurfaceStrokeFlyout` + `ElevationLevel::Flyout` shadow).
    pub fn flyout<E: Styled>(element: E, theme: &WinUiTheme, window: &Window) -> E {
        let context = default_material_context(window.is_window_active());
        let resolved = Backdrop::resolve(MaterialBackdrop::Acrylic, theme, context);
        let mut element = element
            .bg(resolved.fill)
            .rounded(px(8.0))
            .shadow(elevation_shadows(ElevationLevel::Flyout, theme.mode()));
        if let Some(border) = resolved.border {
            element = element.border_1().border_color(border);
        }
        element
    }

    /// Applies WinUI 3 Card chrome (`CardBackgroundFillDefault`, `CardStrokeDefault`, `ControlCornerRadius`).
    pub fn card<E: Styled>(element: E, theme: &WinUiTheme) -> E {
        element
            .bg(resolve_color_role(
                ColorRole::CardBackgroundFillDefault,
                theme,
            ))
            .border_1()
            .border_color(resolve_color_role(ColorRole::CardStrokeDefault, theme))
            .rounded(px(4.0))
    }

    /// Applies WinUI 3 Layer chrome (`LayerFillDefault`, `CardStrokeDefault`, `OverlayCornerRadius`).
    pub fn layer<E: Styled>(element: E, theme: &WinUiTheme) -> E {
        element
            .bg(resolve_color_role(ColorRole::LayerFillDefault, theme))
            .border_1()
            .border_color(resolve_color_role(ColorRole::CardStrokeDefault, theme))
            .rounded(px(8.0))
    }
}
