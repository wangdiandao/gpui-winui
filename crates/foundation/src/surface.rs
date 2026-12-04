use gpui::{
    Background, BorderStyle, Bounds, BoxShadow, Corners, Edges, Hsla, LinearColorStop, Path,
    PathBuilder, Pixels, Rgba, Styled, Window, linear_color_stop, linear_gradient, point, px, quad,
    size, transparent_black,
};
use gpui_winui_theme::{
    AcrylicKind, Argb, ColorRole, ColorSpec, CornerRadiusRole, CornerShape, Direction,
    ElevationBorderRole, ElevationBorderSpec, ElevationLevel, LogicalEdges, MaterialBackdrop,
    MaterialContext, MaterialFallback, ThemeMode, WinUiTheme,
};

use crate::root::window_material_context;

/// Cubic Bézier tangent factor `4/3 * (sqrt(2) - 1)` for quarter-circle arcs.
const CIRCLE_KAPPA: f32 = 0.552_284_8;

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
    /// Top edge stroke color (in Dark `Control`/`Circle`, this is the brighter top highlight).
    pub top: Hsla,
    /// Bottom edge stroke color (matches `top` when flattened or in High Contrast).
    pub bottom: Hsla,
    /// Perimeter stroke width (`1 epx`, or `2 epx` in High Contrast when focused).
    pub stroke_width: Pixels,
    /// Bottom edge stroke width (`1 epx`, or `2 epx` for focused text inputs).
    pub bottom_stroke_width: Pixels,
    /// Whether directional highlight shading is flattened.
    pub flattened: bool,
    /// Semantic WinUI elevation border role when resolved via [`Self::resolve`].
    pub role: Option<ElevationBorderRole>,
    /// Whether directional emphasis sits on the top edge (Dark `Control` / `Circle`,
    /// matching WinUI 3 `StartPoint="0,0" EndPoint="0,3"`) rather than the bottom edge.
    pub top_highlight: bool,
}

impl ElevationBorder {
    /// Vertical top-to-bottom GPUI/CSS linear gradient angle (`180°`) matching WinUI 3
    /// directional elevation brushes (`StartPoint="0,0"` to `EndPoint="0,1"`).
    pub const GRADIENT_ANGLE: f32 = 180.0;

    /// Creates a flat, uniform border with identical `top` and `bottom` stroke colors.
    pub fn uniform(color: Hsla, stroke_width: Pixels) -> Self {
        Self {
            top: color,
            bottom: color,
            stroke_width,
            bottom_stroke_width: stroke_width,
            flattened: true,
            role: None,
            top_highlight: false,
        }
    }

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
        let mut border = Self::from_spec(spec, theme);
        border.role = Some(role);
        border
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
        let top_highlight = !spec.flattened
            && spec.bottom_stroke_width <= spec.stroke_width
            && spec.top == ColorRole::ControlStrokeSecondary
            && spec.bottom == ColorRole::ControlStrokeDefault;
        Self {
            top: argb_to_hsla(top),
            bottom: argb_to_hsla(bottom),
            stroke_width: px(high_contrast_bump),
            bottom_stroke_width: px(spec.bottom_stroke_width),
            flattened: spec.flattened,
            role: None,
            top_highlight,
        }
    }

    /// Returns `true` when this border represents WinUI 3's circular `CircleElevationBorderBrush`.
    pub const fn is_circle(self) -> bool {
        matches!(self.role, Some(ElevationBorderRole::Circle))
    }

    /// Returns the dominant perimeter stroke color (`top` in Light/Accent/Text/flattened modes,
    /// or `bottom` (`ControlStrokeDefault`) for Dark top-highlighted controls).
    pub fn perimeter_color(self) -> Hsla {
        if self.top_highlight && !self.flattened {
            self.bottom
        } else {
            self.top
        }
    }

    /// Computes the vertical top-to-bottom (`180°`) gradient stops for a rectangular or circular
    /// control of `height`.
    ///
    /// Mirrors WinUI 3 `Common_themeresources_any.xaml`:
    /// - Dark `ControlElevationBorderBrush`: top highlight (`1..3 epx` from top) fading to `bottom`.
    /// - Light `ControlElevationBorderBrush` & `AccentControlElevationBorderBrush`: bottom shadow
    ///   (`3..1 epx` from bottom) fading from `top` to `bottom`.
    /// - Resting `TextControlElevationBorderBrush`: bottom emphasis (`2..1 epx` from bottom).
    /// - `CircleElevationBorderBrush`: Dark `0.00..0.50` top highlight; Light `0.50..0.95` bottom arc.
    pub fn gradient_stops(self, height: Pixels) -> (LinearColorStop, LinearColorStop) {
        if self.is_circle() {
            return self.circle_gradient_stops();
        }
        if self.flattened || self.top == self.bottom {
            return (
                linear_color_stop(self.top, 0.0),
                linear_color_stop(self.top, 1.0),
            );
        }
        let h = f32::from(height).max(1.0);
        if self.top_highlight {
            // WinUI 3 Dark ControlElevationBorderBrush: StartPoint="0,0" EndPoint="0,3",
            // Stop 0.33 (1 epx) -> ControlStrokeSecondary (top), Stop 1.0 (3 epx) -> ControlStrokeDefault (bottom).
            let p0 = (1.0 / h).clamp(0.0, 0.5);
            let p1 = (3.0 / h).clamp(p0, 1.0);
            (
                linear_color_stop(self.top, p0),
                linear_color_stop(self.bottom, p1),
            )
        } else {
            // WinUI 3 bottom-emphasized elevation brushes:
            // Control / AccentControl use a 3 epx bottom band (1..3 epx from bottom);
            // resting TextControl uses a 2 epx bottom band (1..2 epx from bottom).
            let band = if matches!(self.role, Some(ElevationBorderRole::TextControl)) {
                2.0
            } else {
                3.0
            };
            let p0 = (1.0 - band / h).clamp(0.0, 1.0);
            let p1 = (1.0 - 1.0 / h).clamp(p0, 1.0);
            (
                linear_color_stop(self.top, p0),
                linear_color_stop(self.bottom, p1),
            )
        }
    }

    /// Computes the vertical top-to-bottom (`180°`) gradient stops for circular controls
    /// (`CircleElevationBorderBrush`, used by `RadioButton` and `Slider` thumbs).
    pub fn circle_gradient_stops(self) -> (LinearColorStop, LinearColorStop) {
        if self.flattened || self.top == self.bottom {
            return (
                linear_color_stop(self.top, 0.0),
                linear_color_stop(self.top, 1.0),
            );
        }
        if self.top_highlight {
            // Dark CircleElevationBorderBrush: 0.0 -> ControlStrokeSecondary, 0.5 -> ControlStrokeDefault.
            (
                linear_color_stop(self.top, 0.0),
                linear_color_stop(self.bottom, 0.5),
            )
        } else {
            // Light CircleElevationBorderBrush: 0.5 -> ControlStrokeDefault, 0.95 -> ControlStrokeSecondary.
            (
                linear_color_stop(self.top, 0.5),
                linear_color_stop(self.bottom, 0.95),
            )
        }
    }

    /// Returns the vertical top-to-bottom GPUI [`Background`] brush (`180°` gradient or solid fill)
    /// for a control of `height`.
    pub fn vertical_gradient(self, height: Pixels) -> Background {
        if self.flattened || self.top == self.bottom {
            self.top.into()
        } else {
            let (start, end) = self.gradient_stops(height);
            linear_gradient(Self::GRADIENT_ANGLE, start, end)
        }
    }

    /// Returns the circular vertical GPUI [`Background`] brush (`180°` gradient or solid fill)
    /// for `CircleElevationBorderBrush`.
    pub fn circle_gradient(self) -> Background {
        if self.flattened || self.top == self.bottom {
            self.top.into()
        } else {
            let (start, end) = self.circle_gradient_stops();
            linear_gradient(Self::GRADIENT_ANGLE, start, end)
        }
    }

    /// Applies the perimeter border color and width onto any GPUI [`Styled`] element.
    pub fn apply_border<E: Styled>(self, element: E) -> E {
        element
            .border(self.stroke_width)
            .border_color(self.perimeter_color())
    }

    /// Paints a circular WinUI 3 directional elevation border (`CircleElevationBorderBrush`)
    /// inscribed in `bounds` (for `RadioButton` rings, `Slider` thumbs, and round controls).
    ///
    /// Strokes a single continuous anti-aliased circle path with a vertical top-to-bottom (`180°`)
    /// gradient so upper highlight and lower shadow arcs never double-blend.
    pub fn paint_circle(self, bounds: Bounds<Pixels>, window: &mut Window) {
        if bounds.size.width <= px(0.0)
            || bounds.size.height <= px(0.0)
            || self.stroke_width <= px(0.0)
        {
            return;
        }
        if let Some(path) = build_circle_stroke_path(bounds, self.stroke_width) {
            window.paint_path(path, self.circle_gradient());
        } else {
            let radius = bounds.size.width.min(bounds.size.height) * 0.5;
            window.paint_quad(quad(
                bounds,
                Corners::all(radius),
                transparent_black(),
                Edges::all(self.stroke_width),
                self.perimeter_color(),
                BorderStyle::Solid,
            ));
        }
    }

    /// Paints the directional elevation border over `bounds` with rounded `corners`.
    ///
    /// - Delegates to [`Self::paint_circle`] when resolved with [`ElevationBorderRole::Circle`].
    /// - For directional 1 epx strokes, paints a single continuous rounded-rectangle stroke path
    ///   with a true vertical (`180°`) linear gradient so semi-transparent top/bottom colors never
    ///   additively double-blend.
    /// - For focused/error text inputs (`bottom_stroke_width > stroke_width`), omits the bottom
    ///   perimeter edge under the thicker accent/critical bottom bar to avoid overlap.
    /// - When flattened (pressed, disabled, or High Contrast), draws a uniform hairline stroke.
    pub fn paint(self, bounds: Bounds<Pixels>, corners: Corners<Pixels>, window: &mut Window) {
        if bounds.size.width <= px(0.0) || bounds.size.height <= px(0.0) {
            return;
        }
        if self.stroke_width <= px(0.0) && self.bottom_stroke_width <= px(0.0) {
            return;
        }
        if self.is_circle() {
            self.paint_circle(bounds, window);
            return;
        }

        // Uniform / flattened stroke (pressed, disabled, High Contrast, or equal colors).
        if self.flattened
            || (self.top == self.bottom && self.bottom_stroke_width <= self.stroke_width)
        {
            if self.stroke_width > px(0.0) {
                window.paint_quad(quad(
                    bounds,
                    corners,
                    transparent_black(),
                    Edges::all(self.stroke_width),
                    self.top,
                    BorderStyle::Solid,
                ));
            }
            return;
        }

        // Thick bottom accent/validation bar (e.g. TextControlFocused 2 epx Accent bottom):
        // paint top/left/right perimeter only (bottom = 0) so the bottom bar never double-blends.
        if self.bottom_stroke_width > self.stroke_width {
            if self.stroke_width > px(0.0) {
                window.paint_quad(quad(
                    bounds,
                    corners,
                    transparent_black(),
                    Edges {
                        top: self.stroke_width,
                        right: self.stroke_width,
                        bottom: px(0.0),
                        left: self.stroke_width,
                    },
                    self.top,
                    BorderStyle::Solid,
                ));
            }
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
                let bar_corners = Corners {
                    top_left: px(0.0),
                    top_right: px(0.0),
                    bottom_right: corners.bottom_right.min(self.bottom_stroke_width),
                    bottom_left: corners.bottom_left.min(self.bottom_stroke_width),
                };
                window.paint_quad(quad(
                    bar_bounds,
                    bar_corners,
                    self.bottom,
                    Edges::all(px(0.0)),
                    transparent_black(),
                    BorderStyle::Solid,
                ));
            }
            return;
        }

        // Directional 1 epx elevation border: single stroked path with vertical 180° gradient
        // (zero additive double-blending on any edge, symmetric left-to-right).
        if let Some(path) = build_rounded_rect_stroke_path(bounds, corners, self.stroke_width) {
            window.paint_path(path, self.vertical_gradient(bounds.size.height));
        } else if self.stroke_width > px(0.0) {
            window.paint_quad(quad(
                bounds,
                corners,
                transparent_black(),
                Edges::all(self.stroke_width),
                self.perimeter_color(),
                BorderStyle::Solid,
            ));
        }
    }
}

fn build_rounded_rect_stroke_path(
    bounds: Bounds<Pixels>,
    corners: Corners<Pixels>,
    stroke_width: Pixels,
) -> Option<Path> {
    let stroke = f32::from(stroke_width);
    let w = f32::from(bounds.size.width);
    let h = f32::from(bounds.size.height);
    if stroke <= 0.0 || w <= stroke || h <= stroke {
        return None;
    }
    let half = stroke * 0.5;
    let x0 = f32::from(bounds.origin.x) + half;
    let y0 = f32::from(bounds.origin.y) + half;
    let x1 = f32::from(bounds.origin.x) + w - half;
    let y1 = f32::from(bounds.origin.y) + h - half;
    let iw = (x1 - x0).max(0.0);
    let ih = (y1 - y0).max(0.0);
    let max_r = (iw.min(ih) * 0.5).max(0.0);

    let clamp_r = |r: Pixels| (f32::from(r) - half).clamp(0.0, max_r);
    let mut r_tl = clamp_r(corners.top_left);
    let mut r_tr = clamp_r(corners.top_right);
    let mut r_br = clamp_r(corners.bottom_right);
    let mut r_bl = clamp_r(corners.bottom_left);

    let mut scale = 1.0_f32;
    for (edge, a, b) in [
        (iw, r_tl, r_tr),
        (iw, r_bl, r_br),
        (ih, r_tl, r_bl),
        (ih, r_tr, r_br),
    ] {
        let sum = a + b;
        if sum > edge && sum > 0.0 {
            scale = scale.min(edge / sum);
        }
    }
    r_tl *= scale;
    r_tr *= scale;
    r_br *= scale;
    r_bl *= scale;

    let mut builder = PathBuilder::stroke(stroke_width);
    builder.move_to(point(px(x0 + r_tl), px(y0)));
    builder.line_to(point(px(x1 - r_tr), px(y0)));
    if r_tr > 0.0 {
        let k = r_tr * CIRCLE_KAPPA;
        builder.cubic_bezier_to(
            point(px(x1), px(y0 + r_tr)),
            point(px(x1 - r_tr + k), px(y0)),
            point(px(x1), px(y0 + r_tr - k)),
        );
    }
    builder.line_to(point(px(x1), px(y1 - r_br)));
    if r_br > 0.0 {
        let k = r_br * CIRCLE_KAPPA;
        builder.cubic_bezier_to(
            point(px(x1 - r_br), px(y1)),
            point(px(x1), px(y1 - r_br + k)),
            point(px(x1 - r_br + k), px(y1)),
        );
    }
    builder.line_to(point(px(x0 + r_bl), px(y1)));
    if r_bl > 0.0 {
        let k = r_bl * CIRCLE_KAPPA;
        builder.cubic_bezier_to(
            point(px(x0), px(y1 - r_bl)),
            point(px(x0 + r_bl - k), px(y1)),
            point(px(x0), px(y1 - r_bl + k)),
        );
    }
    builder.line_to(point(px(x0), px(y0 + r_tl)));
    if r_tl > 0.0 {
        let k = r_tl * CIRCLE_KAPPA;
        builder.cubic_bezier_to(
            point(px(x0 + r_tl), px(y0)),
            point(px(x0), px(y0 + r_tl - k)),
            point(px(x0 + r_tl - k), px(y0)),
        );
    }
    builder.close();
    builder.build().ok()
}

fn build_circle_stroke_path(bounds: Bounds<Pixels>, stroke_width: Pixels) -> Option<Path> {
    let stroke = f32::from(stroke_width);
    let diameter = f32::from(bounds.size.width).min(f32::from(bounds.size.height));
    let radius = (diameter - stroke) * 0.5;
    if stroke <= 0.0 || radius <= 0.0 {
        return None;
    }
    let cx = f32::from(bounds.origin.x) + f32::from(bounds.size.width) * 0.5;
    let cy = f32::from(bounds.origin.y) + f32::from(bounds.size.height) * 0.5;
    let k = radius * CIRCLE_KAPPA;

    let mut builder = PathBuilder::stroke(stroke_width);
    builder.move_to(point(px(cx), px(cy - radius)));
    builder.cubic_bezier_to(
        point(px(cx + radius), px(cy)),
        point(px(cx + k), px(cy - radius)),
        point(px(cx + radius), px(cy - k)),
    );
    builder.cubic_bezier_to(
        point(px(cx), px(cy + radius)),
        point(px(cx + radius), px(cy + k)),
        point(px(cx + k), px(cy + radius)),
    );
    builder.cubic_bezier_to(
        point(px(cx - radius), px(cy)),
        point(px(cx - k), px(cy + radius)),
        point(px(cx - radius), px(cy + k)),
    );
    builder.cubic_bezier_to(
        point(px(cx), px(cy - radius)),
        point(px(cx - radius), px(cy - k)),
        point(px(cx - k), px(cy - radius)),
    );
    builder.close();
    builder.build().ok()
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
            radius: MaterialSurface::corner_radius_pixels(CornerRadiusRole::Control),
        }
    }

    /// Creates a border from a resolved [`ElevationBorder`] and corner radius.
    pub fn from_elevation(border: ElevationBorder, radius: Pixels) -> Self {
        Self {
            color: border.perimeter_color(),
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
            border: ElevationBorder::uniform(
                border_color,
                px(if theme.mode() == ThemeMode::HighContrast {
                    1.0
                } else {
                    0.0
                }),
            ),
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
        Self::from_fallback(backdrop.resolve(theme.mode(), context), theme)
    }

    /// Resolves a default Acrylic surface (`AcrylicKind::Desktop` or `AcrylicKind::InApp`)
    /// using `AcrylicBackgroundFillDefault*` or `AcrylicInAppFillDefault*`.
    pub fn resolve_acrylic(
        kind: AcrylicKind,
        theme: &WinUiTheme,
        context: MaterialContext,
    ) -> ResolvedBackdrop {
        Self::from_fallback(
            MaterialBackdrop::resolve_acrylic(kind, theme.mode(), context),
            theme,
        )
    }

    /// Resolves a base-layer Acrylic surface (`AcrylicKind::Desktop` or `AcrylicKind::InApp`)
    /// using `AcrylicBackgroundFillBase*` or `AcrylicInAppFillBase*`.
    pub fn resolve_acrylic_base(
        kind: AcrylicKind,
        theme: &WinUiTheme,
        context: MaterialContext,
    ) -> ResolvedBackdrop {
        Self::from_fallback(
            MaterialBackdrop::resolve_acrylic_base(kind, theme.mode(), context),
            theme,
        )
    }

    /// Resolves a Desktop Acrylic (`DesktopAcrylicBackdrop` / `AcrylicBackgroundFill*`) surface.
    pub fn resolve_desktop_acrylic(
        theme: &WinUiTheme,
        context: MaterialContext,
    ) -> ResolvedBackdrop {
        Self::resolve_acrylic(AcrylicKind::Desktop, theme, context)
    }

    /// Resolves an In-App Acrylic (`AcrylicBrush` / `AcrylicInAppFill*`) surface.
    pub fn resolve_in_app_acrylic(
        theme: &WinUiTheme,
        context: MaterialContext,
    ) -> ResolvedBackdrop {
        Self::resolve_acrylic(AcrylicKind::InApp, theme, context)
    }

    fn from_fallback(fallback: MaterialFallback, theme: &WinUiTheme) -> ResolvedBackdrop {
        match fallback {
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
            } => {
                // WinUI Acrylic tint tokens (`AcrylicBackgroundFill*` / `AcrylicInAppFill*`)
                // already encode their calibrated luminosity alpha; only multiply by `opacity`
                // if a custom theme supplied an opaque tint color.
                let tint_argb = theme.color(tint);
                let fill = if tint_argb.is_opaque() {
                    argb_to_hsla(tint_argb).opacity(opacity)
                } else {
                    argb_to_hsla(tint_argb)
                };
                ResolvedBackdrop {
                    fill,
                    border: Some(resolve_color_role(border, theme)),
                    uses_native_dwm: false,
                }
            }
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
/// (`Mica`, `MicaAlt`, `DesktopAcrylic`, `InAppAcrylic`, `Card`, `CardSolid`, `Layer`,
/// `LayerOnMicaAlt`, `LayerOnAcrylic`, or `Solid` fallback).
pub struct MaterialSurface;

impl MaterialSurface {
    /// Official WinUI 3 corner radius role for grouping cards (`OverlayCornerRadius`, `8 epx`).
    pub const CARD_CORNER_RADIUS: CornerRadiusRole = CornerRadiusRole::Overlay;

    /// Official WinUI 3 corner radius role for content layers and flyout overlays
    /// (`OverlayCornerRadius`, `8 epx`).
    pub const LAYER_CORNER_RADIUS: CornerRadiusRole = CornerRadiusRole::Overlay;

    /// Resolves a [`CornerRadiusRole`] from theme geometry tokens into a GPUI [`Pixels`] radius.
    pub fn corner_radius_pixels(role: CornerRadiusRole) -> Pixels {
        match role.radius() {
            Some(radius) => px(radius),
            None => px(9999.0),
        }
    }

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

    /// Resolves a sub-element Acrylic context that uses WinUI 3's opaque fallback fill because
    /// GPUI sub-elements do not receive per-element GPU/DWM backdrop blur, preventing underlying
    /// controls from bleeding through transient popup surfaces.
    fn sub_element_acrylic_context(window: &Window) -> MaterialContext {
        MaterialContext {
            active_window: window.is_window_active(),
            transparency_enabled: false,
            native_backdrop_supported: false,
        }
    }

    /// Applies Acrylic chrome for `kind` (`AcrylicKind::Desktop` or `AcrylicKind::InApp`)
    /// with `SurfaceStrokeFlyout`, `OverlayCornerRadius`, and `ElevationLevel::Flyout` shadow.
    pub fn acrylic<E: Styled>(
        element: E,
        kind: AcrylicKind,
        theme: &WinUiTheme,
        window: &Window,
    ) -> E {
        let context = Self::sub_element_acrylic_context(window);
        let resolved = Backdrop::resolve_acrylic(kind, theme, context);
        let mut element = element
            .bg(resolved.fill)
            .rounded(Self::corner_radius_pixels(Self::LAYER_CORNER_RADIUS))
            .shadow(elevation_shadows(ElevationLevel::Flyout, theme.mode()));
        if let Some(border) = resolved.border {
            element = element.border_1().border_color(border);
        }
        element
    }

    /// Applies base-layer Acrylic chrome for `kind` (`AcrylicBackgroundFillBase*` or
    /// `AcrylicInAppFillBase*`) with `SurfaceStrokeFlyout` and `OverlayCornerRadius`.
    pub fn acrylic_base<E: Styled>(
        element: E,
        kind: AcrylicKind,
        theme: &WinUiTheme,
        window: &Window,
    ) -> E {
        let context = Self::sub_element_acrylic_context(window);
        let resolved = Backdrop::resolve_acrylic_base(kind, theme, context);
        let mut element = element
            .bg(resolved.fill)
            .rounded(Self::corner_radius_pixels(Self::LAYER_CORNER_RADIUS));
        if let Some(border) = resolved.border {
            element = element.border_1().border_color(border);
        }
        element
    }

    /// Applies Desktop Acrylic chrome (`AcrylicBackgroundFillDefault*` + `SurfaceStrokeFlyout`
    /// + `ElevationLevel::Flyout` shadow) for transient overlays and flyouts.
    pub fn desktop_acrylic<E: Styled>(element: E, theme: &WinUiTheme, window: &Window) -> E {
        Self::acrylic(element, AcrylicKind::Desktop, theme, window)
    }

    /// Applies In-App Acrylic chrome (`AcrylicInAppFillDefault*` + `SurfaceStrokeFlyout`
    /// + `ElevationLevel::Flyout` shadow) for in-window translucent panes and overlays.
    pub fn in_app_acrylic<E: Styled>(element: E, theme: &WinUiTheme, window: &Window) -> E {
        Self::acrylic(element, AcrylicKind::InApp, theme, window)
    }

    /// Applies Desktop Acrylic flyout surface chrome (`AcrylicBackgroundFillDefault*` +
    /// `SurfaceStrokeFlyout` + `ElevationLevel::Flyout` shadow).
    ///
    /// Preserves compatibility with [`MaterialBackdrop::Acrylic`] flyout callers.
    pub fn flyout<E: Styled>(element: E, theme: &WinUiTheme, window: &Window) -> E {
        Self::desktop_acrylic(element, theme, window)
    }

    /// Applies WinUI 3 Card chrome (`CardBackgroundFillDefault`, `CardStrokeDefault`,
    /// `OverlayCornerRadius`).
    pub fn card<E: Styled>(element: E, theme: &WinUiTheme) -> E {
        element
            .bg(resolve_color_role(
                ColorRole::CardBackgroundFillDefault,
                theme,
            ))
            .border_1()
            .border_color(resolve_color_role(ColorRole::CardStrokeDefault, theme))
            .rounded(Self::corner_radius_pixels(Self::CARD_CORNER_RADIUS))
    }

    /// Applies opaque WinUI 3 Solid Card chrome (`CardBackgroundFillDefaultSolid`,
    /// `CardStrokeDefaultSolid`, `OverlayCornerRadius`) for scroll/canvas surfaces where
    /// translucent blending is undesirable.
    pub fn card_solid<E: Styled>(element: E, theme: &WinUiTheme) -> E {
        element
            .bg(resolve_color_role(
                ColorRole::CardBackgroundFillDefaultSolid,
                theme,
            ))
            .border_1()
            .border_color(resolve_color_role(ColorRole::CardStrokeDefaultSolid, theme))
            .rounded(Self::corner_radius_pixels(Self::CARD_CORNER_RADIUS))
    }

    /// Applies WinUI 3 Layer chrome (`LayerFillDefault`, `CardStrokeDefault`, `OverlayCornerRadius`).
    pub fn layer<E: Styled>(element: E, theme: &WinUiTheme) -> E {
        element
            .bg(resolve_color_role(ColorRole::LayerFillDefault, theme))
            .border_1()
            .border_color(resolve_color_role(ColorRole::CardStrokeDefault, theme))
            .rounded(Self::corner_radius_pixels(Self::LAYER_CORNER_RADIUS))
    }

    /// Applies WinUI 3 Layer chrome stacked over `MicaAlt` (`LayerOnMicaBaseAltFillDefault`,
    /// `CardStrokeDefault`, `OverlayCornerRadius`), such as `TabView` content regions.
    pub fn layer_on_mica_alt<E: Styled>(element: E, theme: &WinUiTheme) -> E {
        element
            .bg(resolve_color_role(
                ColorRole::LayerOnMicaBaseAltFillDefault,
                theme,
            ))
            .border_1()
            .border_color(resolve_color_role(ColorRole::CardStrokeDefault, theme))
            .rounded(Self::corner_radius_pixels(Self::LAYER_CORNER_RADIUS))
    }

    /// Applies WinUI 3 Layer chrome stacked over an Acrylic surface (`LayerOnAcrylicFillDefault`,
    /// `CardStrokeDefault`, `OverlayCornerRadius`).
    pub fn layer_on_acrylic<E: Styled>(element: E, theme: &WinUiTheme) -> E {
        element
            .bg(resolve_color_role(
                ColorRole::LayerOnAcrylicFillDefault,
                theme,
            ))
            .border_1()
            .border_color(resolve_color_role(ColorRole::CardStrokeDefault, theme))
            .rounded(Self::corner_radius_pixels(Self::LAYER_CORNER_RADIUS))
    }
}
