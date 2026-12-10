//! Painting of resolved WinUI brushes.
//!
//! XAML draws a `Border`/`ContentPresenter` as a background plus a border whose
//! brush may be a gradient (the elevation borders). GPUI borders take a single
//! color, so gradient borders are painted one device-pixel row band at a time,
//! with the color XAML computes for the center of that row.

use gpui::{
    Background, Bounds, ContentMask, Corners, Edges, Hsla, Pixels, Point, Rgba, Window,
    linear_color_stop, linear_gradient, point, px, quad, size, transparent_black,
};
use gpui_winui_theme::{Brush, Color, CornerRadius, GradientMapping, LinearGradient, Thickness};

/// Converts a theme color to a GPUI color.
pub fn hsla(color: Color) -> Hsla {
    Rgba {
        r: f32::from(color.r) / 255.0,
        g: f32::from(color.g) / 255.0,
        b: f32::from(color.b) / 255.0,
        a: f32::from(color.a) / 255.0,
    }
    .into()
}

/// Converts a XAML corner radius to GPUI corners.
pub fn corners(radius: CornerRadius) -> Corners<Pixels> {
    Corners {
        top_left: px(radius.top_left),
        top_right: px(radius.top_right),
        bottom_right: px(radius.bottom_right),
        bottom_left: px(radius.bottom_left),
    }
}

/// Converts a XAML thickness to GPUI edges.
pub fn edges(thickness: Thickness) -> Edges<Pixels> {
    Edges {
        top: px(thickness.top),
        right: px(thickness.right),
        bottom: px(thickness.bottom),
        left: px(thickness.left),
    }
}

/// A GPUI background for a brush. Acrylic uses its fallback color; gradients with
/// more than two stops use their first and last stop.
pub fn background(brush: &Brush) -> Background {
    match brush {
        Brush::Solid(color) => hsla(*color).into(),
        Brush::Acrylic(acrylic) => hsla(acrylic.fallback).into(),
        Brush::LinearGradient(gradient) => {
            let (Some(first), Some(last)) = (gradient.stops.first(), gradient.stops.last()) else {
                return transparent_black().into();
            };
            let dx = gradient.end.x - gradient.start.x;
            let dy = gradient.end.y - gradient.start.y;
            // GPUI measures angles clockwise from "to top"; XAML uses start → end points.
            let angle = dx.atan2(-dy).to_degrees();
            linear_gradient(
                angle,
                linear_color_stop(
                    hsla(first.color.with_opacity(gradient.opacity)),
                    first.offset,
                ),
                linear_color_stop(hsla(last.color.with_opacity(gradient.opacity)), last.offset),
            )
        }
    }
}

/// Whether a background extends under the border (`BackgroundSizing`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BackgroundSizing {
    /// The background stops at the inner edge of the border.
    #[default]
    InnerBorderEdge,
    /// The background extends to the outer edge, under the border.
    OuterBorderEdge,
}

/// The visual of a XAML `Border` or `ContentPresenter`: background, border brush,
/// border thickness, and corner radius.
#[derive(Clone, Debug, PartialEq)]
pub struct Chrome {
    /// Background brush.
    pub background: Brush,
    /// Where the background ends.
    pub background_sizing: BackgroundSizing,
    /// Border brush.
    pub border_brush: Brush,
    /// Border thickness.
    pub border_thickness: Thickness,
    /// Corner radius.
    pub corner_radius: CornerRadius,
}

impl Chrome {
    /// Paints the chrome into `bounds`.
    pub fn paint(&self, bounds: Bounds<Pixels>, window: &mut Window) {
        paint_background(
            bounds,
            &self.background,
            self.background_sizing,
            self.border_thickness,
            self.corner_radius,
            window,
        );
        paint_border(
            bounds,
            &self.border_brush,
            self.border_thickness,
            self.corner_radius,
            window,
        );
    }
}

/// Paints a background brush.
pub fn paint_background(
    bounds: Bounds<Pixels>,
    brush: &Brush,
    sizing: BackgroundSizing,
    border: Thickness,
    radius: CornerRadius,
    window: &mut Window,
) {
    if brush.representative_color().a == 0 && !matches!(brush, Brush::LinearGradient(_)) {
        return;
    }
    let (bounds, radius) = match sizing {
        BackgroundSizing::OuterBorderEdge => (bounds, radius),
        BackgroundSizing::InnerBorderEdge => inset(bounds, border, radius),
    };
    window.paint_quad(quad(
        bounds,
        corners(radius),
        background(brush),
        Edges::default(),
        transparent_black(),
        Default::default(),
    ));
}

/// Paints a border brush. Vertical gradient brushes are painted exactly; other
/// gradients use their representative color.
pub fn paint_border(
    bounds: Bounds<Pixels>,
    brush: &Brush,
    thickness: Thickness,
    radius: CornerRadius,
    window: &mut Window,
) {
    if thickness == Thickness::default() {
        return;
    }
    let solid = |color: Color, window: &mut Window| {
        window.paint_quad(quad(
            bounds,
            corners(radius),
            transparent_black(),
            edges(thickness),
            hsla(color),
            Default::default(),
        ));
    };
    match brush {
        Brush::LinearGradient(gradient) if is_vertical(gradient) => {
            let scale = window.scale_factor();
            let height = f32::from(bounds.size.height);
            let rows = (height * scale).ceil().max(1.0) as usize;
            let mut start = 0;
            while start < rows {
                let color = gradient_color_at(gradient, (start as f32 + 0.5) / scale, height);
                let mut end = start + 1;
                while end < rows
                    && gradient_color_at(gradient, (end as f32 + 0.5) / scale, height) == color
                {
                    end += 1;
                }
                let band = Bounds {
                    origin: point(bounds.origin.x, bounds.origin.y + px(start as f32 / scale)),
                    size: size(bounds.size.width, px((end - start) as f32 / scale)),
                };
                window.with_content_mask(Some(ContentMask { bounds: band }), |window| {
                    solid(color, window)
                });
                start = end;
            }
        }
        brush => solid(brush.representative_color(), window),
    }
}

fn is_vertical(gradient: &LinearGradient) -> bool {
    gradient.start.x == gradient.end.x && gradient.start.y != gradient.end.y
}

/// The color a vertical XAML gradient produces `y` pixels below the top of an
/// element `height` pixels tall.
pub fn gradient_color_at(gradient: &LinearGradient, y: f32, height: f32) -> Color {
    // RelativeTransform works in bounding-box coordinates.
    let mut relative = if height > 0.0 { y / height } else { 0.0 };
    if let Some(transform) = gradient.relative_transform {
        relative = transform.center_y + (relative - transform.center_y) * transform.scale_y;
    }
    let position = match gradient.mapping {
        GradientMapping::RelativeToBoundingBox => relative,
        GradientMapping::Absolute => relative * height,
    };
    let t = (position - gradient.start.y) / (gradient.end.y - gradient.start.y);
    interpolate(gradient, t).with_opacity(gradient.opacity)
}

fn interpolate(gradient: &LinearGradient, t: f32) -> Color {
    let mut stops = gradient.stops.clone();
    stops.sort_by(|a, b| a.offset.total_cmp(&b.offset));
    let (Some(first), Some(last)) = (stops.first(), stops.last()) else {
        return Color::TRANSPARENT;
    };
    if t <= first.offset {
        return first.color;
    }
    if t >= last.offset {
        return last.color;
    }
    for pair in stops.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if t <= b.offset {
            let f = if b.offset > a.offset {
                (t - a.offset) / (b.offset - a.offset)
            } else {
                1.0
            };
            let mix =
                |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * f).round() as u8;
            return Color {
                a: mix(a.color.a, b.color.a),
                r: mix(a.color.r, b.color.r),
                g: mix(a.color.g, b.color.g),
                b: mix(a.color.b, b.color.b),
            };
        }
    }
    last.color
}

/// Shrinks `bounds` by `thickness`, reducing the corner radius by the adjacent edges
/// as XAML does for the inner border edge.
pub fn inset(
    bounds: Bounds<Pixels>,
    thickness: Thickness,
    radius: CornerRadius,
) -> (Bounds<Pixels>, CornerRadius) {
    let inner = Bounds {
        origin: Point {
            x: bounds.origin.x + px(thickness.left),
            y: bounds.origin.y + px(thickness.top),
        },
        size: size(
            (bounds.size.width - px(thickness.left + thickness.right)).max(px(0.0)),
            (bounds.size.height - px(thickness.top + thickness.bottom)).max(px(0.0)),
        ),
    };
    let shrink = |r: f32, a: f32, b: f32| (r - a.max(b) / 2.0).max(0.0);
    let radius = CornerRadius::new(
        shrink(radius.top_left, thickness.left, thickness.top),
        shrink(radius.top_right, thickness.right, thickness.top),
        shrink(radius.bottom_right, thickness.right, thickness.bottom),
        shrink(radius.bottom_left, thickness.left, thickness.bottom),
    );
    (inner, radius)
}

/// Strokes an elliptical arc of a circle, as a XAML `Ellipse` with a dash or a
/// trimmed composition ellipse does: `start` and `sweep` are in degrees,
/// clockwise from 12 o'clock. Round caps when `round_caps`.
#[allow(clippy::too_many_arguments)]
pub fn paint_arc(
    center: Point<Pixels>,
    radius: Pixels,
    start: f32,
    sweep: f32,
    width: Pixels,
    color: Color,
    round_caps: bool,
    window: &mut Window,
) {
    if sweep.abs() <= f32::EPSILON || color.a == 0 {
        return;
    }
    let sweep = sweep.clamp(-360.0, 360.0);
    // Enough segments for the chord error to stay below a tenth of a pixel.
    let segments = ((sweep.abs() / 360.0) * (f32::from(radius) * 2.0).max(16.0))
        .ceil()
        .max(2.0) as usize;
    let at = |degrees: f32| {
        let radians = (degrees - 90.0).to_radians();
        point(
            center.x + radius * radians.cos(),
            center.y + radius * radians.sin(),
        )
    };
    let mut builder =
        gpui::PathBuilder::stroke(width).with_style(gpui::PathStyle::Stroke(gpui::StrokeOptions {
            line_width: f32::from(width),
            line_cap: if round_caps {
                gpui::LineCap::Round
            } else {
                gpui::LineCap::Butt
            },
            ..Default::default()
        }));
    builder.move_to(at(start));
    for step in 1..=segments {
        builder.line_to(at(start + sweep * step as f32 / segments as f32));
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, hsla(color));
    }
}

#[cfg(test)]
mod tests {
    use gpui_winui_theme::{Theme, ThemeVariant, keys};

    use super::*;

    fn elevation(variant: ThemeVariant) -> (LinearGradient, Theme) {
        let theme = Theme::new(variant);
        let Brush::LinearGradient(gradient) = theme.brush(keys::CONTROL_ELEVATION_BORDER_BRUSH)
        else {
            panic!("gradient");
        };
        (gradient, theme)
    }

    #[test]
    fn light_elevation_border_darkens_the_bottom_edge() {
        // Light flips the 0..3 px gradient: the bottom row gets ControlStrokeColorSecondary.
        let (gradient, theme) = elevation(ThemeVariant::Light);
        let secondary = theme.color(keys::CONTROL_STROKE_COLOR_SECONDARY);
        let default = theme.color(keys::CONTROL_STROKE_COLOR_DEFAULT);
        assert_eq!(gradient_color_at(&gradient, 31.5, 32.0), secondary);
        assert_eq!(gradient_color_at(&gradient, 0.5, 32.0), default);
        assert_eq!(gradient_color_at(&gradient, 16.0, 32.0), default);
    }

    #[test]
    fn dark_elevation_border_lightens_the_top_edge() {
        let (gradient, theme) = elevation(ThemeVariant::Dark);
        let secondary = theme.color(keys::CONTROL_STROKE_COLOR_SECONDARY);
        let default = theme.color(keys::CONTROL_STROKE_COLOR_DEFAULT);
        assert_eq!(gradient_color_at(&gradient, 0.5, 32.0), secondary);
        assert_eq!(gradient_color_at(&gradient, 31.5, 32.0), default);
    }

    #[test]
    fn inset_reduces_corner_radius() {
        let bounds = Bounds {
            origin: point(px(0.0), px(0.0)),
            size: size(px(100.0), px(32.0)),
        };
        let (inner, radius) = inset(bounds, Thickness::uniform(1.0), CornerRadius::uniform(4.0));
        assert_eq!(inner.size, size(px(98.0), px(30.0)));
        assert_eq!(radius, CornerRadius::uniform(3.5));
    }
}
