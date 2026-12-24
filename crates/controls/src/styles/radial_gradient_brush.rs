//! `RadialGradientBrush`.
//!
//! Port of `controls/dev/RadialGradientBrush/RadialGradientBrush.cpp`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`). WinUI hands the brush
//! to a `CompositionRadialGradientBrush`: `EllipseCenter` is `Center`,
//! `EllipseRadius` is (`RadiusX`, `RadiusY`), `GradientOriginOffset` is
//! `GradientOrigin - Center`, `MappingMode` maps `RelativeToBoundingBox` to
//! `Relative`, and `SpreadMethod` maps `Pad`, `Reflect`, and `Repeat` to the
//! `Clamp`, `Mirror`, and `Wrap` extend modes.
//!
//! GPUI draws linear gradients only, so [`RadialGradientFill`] evaluates the
//! gradient for every device pixel of its bounds and paints the result as an
//! image, recomputed when the brush or the size changes.

use std::sync::Arc;

use gpui::{
    App, Bounds, Corners, ElementId, IntoElement, ParentElement, Pixels, Refineable as _,
    RenderImage, RenderOnce, StyleRefinement, Styled, Window, canvas, div,
};
use gpui_winui_theme::Color;

/// `BrushMappingMode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BrushMappingMode {
    /// `RelativeToBoundingBox`: points and radii are fractions of the bounds.
    #[default]
    RelativeToBoundingBox,
    /// `Absolute`: points and radii are in pixels from the top-left corner.
    Absolute,
}

/// `GradientSpreadMethod`: how the gradient continues past its last stop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GradientSpreadMethod {
    /// `Pad`: the end colors extend.
    #[default]
    Pad,
    /// `Reflect`: the gradient repeats in alternating directions.
    Reflect,
    /// `Repeat`: the gradient repeats.
    Repeat,
}

/// `GradientStop`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GradientStop {
    /// `Color`.
    pub color: Color,
    /// `Offset`, from 0 (the gradient origin) to 1 (the ellipse).
    pub offset: f32,
}

/// A `RadialGradientBrush`: colors that spread from an origin to an ellipse.
#[derive(Clone, Debug, PartialEq)]
pub struct RadialGradientBrush {
    /// `Center` of the ellipse.
    pub center: (f32, f32),
    /// `GradientOrigin`: where offset 0 is.
    pub gradient_origin: (f32, f32),
    /// `RadiusX`.
    pub radius_x: f32,
    /// `RadiusY`.
    pub radius_y: f32,
    /// `MappingMode`.
    pub mapping_mode: BrushMappingMode,
    /// `SpreadMethod`.
    pub spread_method: GradientSpreadMethod,
    /// `GradientStops`.
    pub gradient_stops: Vec<GradientStop>,
}

impl Default for RadialGradientBrush {
    /// The property defaults: `Center` and `GradientOrigin` (0.5, 0.5), radii 0.5.
    fn default() -> Self {
        Self {
            center: (0.5, 0.5),
            gradient_origin: (0.5, 0.5),
            radius_x: 0.5,
            radius_y: 0.5,
            mapping_mode: BrushMappingMode::RelativeToBoundingBox,
            spread_method: GradientSpreadMethod::Pad,
            gradient_stops: Vec::new(),
        }
    }
}

impl RadialGradientBrush {
    /// The color at `(x, y)`, in pixels from the top-left corner of a `width` by
    /// `height` area.
    pub fn color_at(&self, x: f32, y: f32, width: f32, height: f32) -> Color {
        let (sx, sy) = match self.mapping_mode {
            BrushMappingMode::RelativeToBoundingBox => (width, height),
            BrushMappingMode::Absolute => (1.0, 1.0),
        };
        let (cx, cy) = (self.center.0 * sx, self.center.1 * sy);
        let (rx, ry) = (self.radius_x * sx, self.radius_y * sy);
        let mut stops = self.gradient_stops.clone();
        stops.sort_by(|a, b| a.offset.total_cmp(&b.offset));
        if stops.is_empty() {
            return Color::TRANSPARENT;
        }
        if rx <= 0.0 || ry <= 0.0 {
            return stops[stops.len() - 1].color;
        }
        // In the space where the ellipse is the unit circle, find `t` such that
        // the point lies on the circle scaled by `t` about the focal point.
        let focus = (
            (self.gradient_origin.0 * sx - cx) / rx,
            (self.gradient_origin.1 * sy - cy) / ry,
        );
        let point = ((x - cx) / rx, (y - cy) / ry);
        let t = focal_offset(focus, point);
        sample(&stops, spread(t, self.spread_method))
    }

    /// An element that fills its bounds with this brush.
    pub fn fill(self, id: impl Into<ElementId>) -> RadialGradientFill {
        RadialGradientFill {
            id: id.into(),
            brush: self,
            style: StyleRefinement::default(),
        }
    }

    /// The gradient for a `width` by `height` device-pixel area at `scale`, as
    /// BGRA pixels.
    fn rasterize(&self, width: u32, height: u32, scale: f32) -> Vec<u8> {
        let (w, h) = (width as f32 / scale, height as f32 / scale);
        let mut pixels = Vec::with_capacity((width * height * 4) as usize);
        for row in 0..height {
            for column in 0..width {
                let x = (column as f32 + 0.5) / scale;
                let y = (row as f32 + 0.5) / scale;
                let color = self.color_at(x, y, w, h);
                pixels.extend_from_slice(&[color.b, color.g, color.r, color.a]);
            }
        }
        pixels
    }
}

/// The gradient offset of `point` for a focal point `focus`, both relative to the
/// unit circle: `1 / s` where `focus + (point - focus) * s` is on the circle.
fn focal_offset(focus: (f32, f32), point: (f32, f32)) -> f32 {
    let d = (point.0 - focus.0, point.1 - focus.1);
    let dd = d.0 * d.0 + d.1 * d.1;
    if dd == 0.0 {
        return 0.0;
    }
    let fd = focus.0 * d.0 + focus.1 * d.1;
    let ff = focus.0 * focus.0 + focus.1 * focus.1;
    let discriminant = fd * fd - dd * (ff - 1.0);
    if discriminant < 0.0 {
        return f32::INFINITY;
    }
    let s = (-fd + discriminant.sqrt()) / dd;
    if s <= 0.0 { f32::INFINITY } else { 1.0 / s }
}

fn spread(t: f32, method: GradientSpreadMethod) -> f32 {
    if !t.is_finite() {
        return 1.0;
    }
    match method {
        GradientSpreadMethod::Pad => t.clamp(0.0, 1.0),
        GradientSpreadMethod::Repeat => t.rem_euclid(1.0),
        GradientSpreadMethod::Reflect => {
            let t = t.rem_euclid(2.0);
            if t > 1.0 { 2.0 - t } else { t }
        }
    }
}

/// The color at offset `t` between sorted stops.
fn sample(stops: &[GradientStop], t: f32) -> Color {
    let first = stops[0];
    if t <= first.offset {
        return first.color;
    }
    for pair in stops.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if t <= b.offset {
            let span = b.offset - a.offset;
            let f = if span > 0.0 {
                (t - a.offset) / span
            } else {
                1.0
            };
            let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * f).round() as u8;
            return Color {
                a: mix(a.color.a, b.color.a),
                r: mix(a.color.r, b.color.r),
                g: mix(a.color.g, b.color.g),
                b: mix(a.color.b, b.color.b),
            };
        }
    }
    stops[stops.len() - 1].color
}

/// An element filled with a [`RadialGradientBrush`] (for example a `Rectangle`
/// whose `Fill` is the brush).
#[derive(IntoElement)]
pub struct RadialGradientFill {
    id: ElementId,
    brush: RadialGradientBrush,
    style: StyleRefinement,
}

impl Styled for RadialGradientFill {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The last rasterized gradient and what it was computed for.
#[derive(Default)]
struct Raster {
    key: Option<(RadialGradientBrush, u32, u32)>,
    image: Option<Arc<RenderImage>>,
}

impl RenderOnce for RadialGradientFill {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let raster = window.use_keyed_state(self.id.clone(), cx, |_, _| Raster::default());
        let brush = self.brush;
        let mut root = div().relative();
        root.style().refine(&self.style);
        root.child(
            canvas(
                |_, _, _| {},
                move |bounds: Bounds<Pixels>, _, window, cx| {
                    let scale = window.scale_factor();
                    let width = (f32::from(bounds.size.width) * scale).round() as u32;
                    let height = (f32::from(bounds.size.height) * scale).round() as u32;
                    if width == 0 || height == 0 {
                        return;
                    }
                    let key = (brush.clone(), width, height);
                    let (image, stale) = raster.update(cx, |raster, _| {
                        if raster.key.as_ref() == Some(&key)
                            && let Some(image) = &raster.image
                        {
                            return (image.clone(), None);
                        }
                        let pixels = brush.rasterize(width, height, scale);
                        let buffer = image::RgbaImage::from_raw(width, height, pixels)
                            .expect("the buffer matches the size");
                        let image = Arc::new(RenderImage::new(vec![image::Frame::new(buffer)]));
                        raster.key = Some(key);
                        (image.clone(), raster.image.replace(image))
                    });
                    if let Some(stale) = stale {
                        window.drop_image(stale).ok();
                    }
                    window
                        .paint_image(bounds, bounds, Corners::default(), image, 0, false)
                        .ok();
                },
            )
            .absolute()
            .inset_0()
            .size_full(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn brush() -> RadialGradientBrush {
        RadialGradientBrush {
            gradient_stops: vec![
                GradientStop {
                    color: Color::from_argb(0xFFFF_FF00),
                    offset: 0.0,
                },
                GradientStop {
                    color: Color::from_argb(0xFF00_00FF),
                    offset: 1.0,
                },
            ],
            ..Default::default()
        }
    }

    #[test]
    fn centered_gradient_runs_from_origin_to_ellipse() {
        let brush = brush();
        assert_eq!(
            brush.color_at(100.0, 100.0, 200.0, 200.0),
            Color::from_argb(0xFFFF_FF00)
        );
        assert_eq!(
            brush.color_at(200.0, 100.0, 200.0, 200.0),
            Color::from_argb(0xFF00_00FF)
        );
        let half = brush.color_at(150.0, 100.0, 200.0, 200.0);
        assert_eq!((half.r, half.b), (128, 128));
    }

    #[test]
    fn spread_methods_continue_past_the_ellipse() {
        let mut brush = brush();
        // 1.5 radii from the center.
        let at = |brush: &RadialGradientBrush| brush.color_at(100.0, 250.0, 200.0, 200.0);
        assert_eq!(at(&brush).b, 255);
        brush.spread_method = GradientSpreadMethod::Repeat;
        assert_eq!(at(&brush).b, 128);
        brush.spread_method = GradientSpreadMethod::Reflect;
        assert_eq!(at(&brush).b, 128);
        let reflect = brush.color_at(100.0, 290.0, 200.0, 200.0).b;
        brush.spread_method = GradientSpreadMethod::Repeat;
        assert!(reflect < brush.color_at(100.0, 290.0, 200.0, 200.0).b);
    }

    #[test]
    fn focal_point_moves_offset_zero() {
        let mut brush = brush();
        brush.gradient_origin = (0.25, 0.5);
        assert_eq!(
            brush.color_at(50.0, 100.0, 200.0, 200.0),
            Color::from_argb(0xFFFF_FF00)
        );
        // The ellipse is unchanged: its edge is still offset 1.
        assert_eq!(brush.color_at(0.0, 100.0, 200.0, 200.0).b, 255);
    }

    #[test]
    fn absolute_mapping_uses_pixels() {
        let mut brush = brush();
        brush.mapping_mode = BrushMappingMode::Absolute;
        brush.center = (100.0, 100.0);
        brush.gradient_origin = (100.0, 100.0);
        brush.radius_x = 100.0;
        brush.radius_y = 100.0;
        assert_eq!(brush.color_at(150.0, 100.0, 200.0, 200.0).b, 128);
    }
}
