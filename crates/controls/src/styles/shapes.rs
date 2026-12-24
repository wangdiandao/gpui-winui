//! Shapes: `Rectangle`, `Ellipse`, `Line`, `Polyline`, `Polygon`, and `Path`.
//!
//! XAML shapes paint a geometry with a `Fill` and a `Stroke` of `StrokeThickness`.
//! `Rectangle` and `Ellipse` stretch their geometry to the element size, inset by
//! half the stroke so the stroke stays inside; the other shapes draw their geometry
//! in local coordinates and size to it (`Stretch="None"`).

use gpui::{
    App, Bounds, IntoElement, LineCap, LineJoin, ParentElement, Pixels, Refineable as _,
    RenderOnce, StrokeOptions, StyleRefinement, Styled, Window, canvas, div, px,
};
use gpui_winui_core::paint::{background, hsla};
use gpui_winui_theme::Brush;

use super::geometry::{Geometry, GeometryPaint, translate};

#[derive(Clone, Debug)]
enum Kind {
    Rectangle { radius: [f32; 2] },
    Ellipse,
    Geometry(Geometry),
}

/// A XAML shape: a rectangle, ellipse, line, or path with a fill and a stroke.
#[derive(IntoElement)]
pub struct Shape {
    style: StyleRefinement,
    kind: Kind,
    fill: Option<Brush>,
    stroke: Option<Brush>,
    stroke_thickness: f32,
}

impl Shape {
    fn new(kind: Kind) -> Self {
        Self {
            style: StyleRefinement::default(),
            kind,
            fill: None,
            stroke: None,
            stroke_thickness: 1.0,
        }
    }

    /// `Rectangle`. Set its size with `w`/`h`.
    pub fn rectangle() -> Self {
        Self::new(Kind::Rectangle { radius: [0.0, 0.0] })
    }

    /// `Ellipse`. Set its size with `w`/`h`.
    pub fn ellipse() -> Self {
        Self::new(Kind::Ellipse)
    }

    /// `Line` from `(x1, y1)` to `(x2, y2)`.
    pub fn line(x1: f32, y1: f32, x2: f32, y2: f32) -> Self {
        Self::new(Kind::Geometry(Geometry::line([x1, y1], [x2, y2])))
    }

    /// `Polyline` through `points`.
    pub fn polyline(points: &[[f32; 2]]) -> Self {
        let mut geometry = Geometry::polyline(points, false);
        // A polyline fills its implicit closing area but does not stroke it.
        for figure in &mut geometry.figures {
            figure.filled = true;
        }
        Self::new(Kind::Geometry(geometry))
    }

    /// `Polygon` through `points` (closed).
    pub fn polygon(points: &[[f32; 2]]) -> Self {
        Self::new(Kind::Geometry(Geometry::polyline(points, true)))
    }

    /// `Path` with `Data`.
    pub fn path(data: Geometry) -> Self {
        Self::new(Kind::Geometry(data))
    }

    /// `RadiusX` and `RadiusY` of a rectangle.
    pub fn radius(mut self, radius_x: f32, radius_y: f32) -> Self {
        if let Kind::Rectangle { radius } = &mut self.kind {
            *radius = [radius_x, radius_y];
        }
        self
    }

    /// `Fill`.
    pub fn fill(mut self, brush: Brush) -> Self {
        self.fill = Some(brush);
        self
    }

    /// `Stroke`.
    pub fn stroke(mut self, brush: Brush) -> Self {
        self.stroke = Some(brush);
        self
    }

    /// `StrokeThickness` (1 by default).
    pub fn stroke_thickness(mut self, thickness: f32) -> Self {
        self.stroke_thickness = thickness;
        self
    }
}

impl Styled for Shape {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn paint(
    geometry: &Geometry,
    bounds: Bounds<Pixels>,
    origin: [f32; 2],
    fill: Option<&Brush>,
    stroke: Option<&Brush>,
    thickness: f32,
    window: &mut Window,
) {
    if let Some(fill) = fill
        && let Some(path) = geometry.build(GeometryPaint::Fill, translate(bounds, origin, 1.0), 1.0)
    {
        window.paint_path(path, background(fill));
    }
    if let Some(stroke) = stroke
        && thickness > 0.0
        && let Some(path) = geometry.build(
            GeometryPaint::Stroke(StrokeOptions {
                line_width: thickness,
                line_cap: LineCap::Butt,
                line_join: LineJoin::Miter,
                miter_limit: 10.0,
            }),
            translate(bounds, origin, 1.0),
            1.0,
        )
    {
        window.paint_path(path, hsla(stroke.representative_color()));
    }
}

impl RenderOnce for Shape {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Shape {
            style,
            kind,
            fill,
            stroke,
            stroke_thickness,
        } = self;
        let thickness = if stroke.is_some() {
            stroke_thickness
        } else {
            0.0
        };
        let mut root = div().relative().flex_none();
        if let Kind::Geometry(geometry) = &kind
            && let Some((_, max)) = geometry.bounds()
        {
            // `Stretch="None"`: the desired size reaches the geometry's far edge.
            root = root
                .w(px(max[0].max(0.0) + thickness / 2.0))
                .h(px(max[1].max(0.0) + thickness / 2.0));
        }
        root.style().refine(&style);
        root.child(
            canvas(
                |_, _, _| (),
                move |bounds: Bounds<Pixels>, _, window, _| {
                    let width = f32::from(bounds.size.width);
                    let height = f32::from(bounds.size.height);
                    let half = thickness / 2.0;
                    let inner = [(width - thickness).max(0.0), (height - thickness).max(0.0)];
                    let geometry = match &kind {
                        Kind::Rectangle { radius } => {
                            Geometry::rectangle([half, half], inner, *radius)
                        }
                        Kind::Ellipse => Geometry::ellipse(
                            [width / 2.0, height / 2.0],
                            inner[0] / 2.0,
                            inner[1] / 2.0,
                        ),
                        Kind::Geometry(geometry) => geometry.clone(),
                    };
                    paint(
                        &geometry,
                        bounds,
                        [0.0, 0.0],
                        fill.as_ref(),
                        stroke.as_ref(),
                        thickness,
                        window,
                    );
                },
            )
            .absolute()
            .inset_0()
            .size_full(),
        )
    }
}
