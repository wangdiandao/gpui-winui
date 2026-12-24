//! XAML geometries: the path markup mini-language (`Data="M 10,100 C ..."`),
//! `LineGeometry`, `RectangleGeometry`, `EllipseGeometry`, and `GeometryGroup`,
//! converted to GPUI paths.

use gpui::{Bounds, FillOptions, FillRule, PathBuilder, PathStyle, Pixels, Point, point, px};

/// A segment of a figure, in geometry coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Segment {
    /// `LineSegment`.
    Line([f32; 2]),
    /// `BezierSegment`: two control points and the end point.
    Cubic([f32; 2], [f32; 2], [f32; 2]),
    /// `QuadraticBezierSegment`: a control point and the end point.
    Quadratic([f32; 2], [f32; 2]),
    /// `ArcSegment`.
    Arc {
        /// `Size` (radii).
        radii: [f32; 2],
        /// `RotationAngle` in degrees.
        rotation: f32,
        /// `IsLargeArc`.
        large: bool,
        /// `SweepDirection="Clockwise"`.
        clockwise: bool,
        /// End point.
        to: [f32; 2],
    },
}

impl Segment {
    fn end(&self) -> [f32; 2] {
        match *self {
            Self::Line(p) | Self::Cubic(_, _, p) | Self::Quadratic(_, p) => p,
            Self::Arc { to, .. } => to,
        }
    }
}

/// A `PathFigure`.
#[derive(Clone, Debug, PartialEq)]
pub struct Figure {
    /// `StartPoint`.
    pub start: [f32; 2],
    /// `Segments`.
    pub segments: Vec<Segment>,
    /// `IsClosed`.
    pub closed: bool,
    /// `IsFilled`.
    pub filled: bool,
}

/// A geometry: figures and a fill rule.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Geometry {
    /// The figures.
    pub figures: Vec<Figure>,
    /// `FillRule="Nonzero"` (otherwise `EvenOdd`, the XAML default).
    pub nonzero: bool,
}

impl Geometry {
    /// `LineGeometry`.
    pub fn line(start: [f32; 2], end: [f32; 2]) -> Self {
        Self {
            figures: vec![Figure {
                start,
                segments: vec![Segment::Line(end)],
                closed: false,
                filled: false,
            }],
            nonzero: false,
        }
    }

    /// A polyline (`Polyline`) or polygon (`Polygon`, closed).
    pub fn polyline(points: &[[f32; 2]], closed: bool) -> Self {
        let Some((first, rest)) = points.split_first() else {
            return Self::default();
        };
        Self {
            figures: vec![Figure {
                start: *first,
                segments: rest.iter().copied().map(Segment::Line).collect(),
                closed,
                filled: true,
            }],
            nonzero: false,
        }
    }

    /// `RectangleGeometry` with optional rounded corners (`RadiusX`, `RadiusY`).
    pub fn rectangle(origin: [f32; 2], size: [f32; 2], radius: [f32; 2]) -> Self {
        let [x, y] = origin;
        let [w, h] = size;
        let rx = radius[0].clamp(0.0, (w / 2.0).max(0.0));
        let ry = radius[1].clamp(0.0, (h / 2.0).max(0.0));
        if !(rx > 0.0 && ry > 0.0) {
            return Self::polyline(&[[x, y], [x + w, y], [x + w, y + h], [x, y + h]], true);
        }
        let arc = |to| Segment::Arc {
            radii: [rx, ry],
            rotation: 0.0,
            large: false,
            clockwise: true,
            to,
        };
        Self {
            figures: vec![Figure {
                start: [x + rx, y],
                segments: vec![
                    Segment::Line([x + w - rx, y]),
                    arc([x + w, y + ry]),
                    Segment::Line([x + w, y + h - ry]),
                    arc([x + w - rx, y + h]),
                    Segment::Line([x + rx, y + h]),
                    arc([x, y + h - ry]),
                    Segment::Line([x, y + ry]),
                    arc([x + rx, y]),
                ],
                closed: true,
                filled: true,
            }],
            nonzero: false,
        }
    }

    /// `EllipseGeometry`.
    pub fn ellipse(center: [f32; 2], radius_x: f32, radius_y: f32) -> Self {
        let [cx, cy] = center;
        let arc = |to| Segment::Arc {
            radii: [radius_x, radius_y],
            rotation: 0.0,
            large: false,
            clockwise: true,
            to,
        };
        Self {
            figures: vec![Figure {
                start: [cx - radius_x, cy],
                segments: vec![arc([cx + radius_x, cy]), arc([cx - radius_x, cy])],
                closed: true,
                filled: true,
            }],
            nonzero: false,
        }
    }

    /// `GeometryGroup`.
    pub fn group(children: impl IntoIterator<Item = Geometry>, nonzero: bool) -> Self {
        Self {
            figures: children.into_iter().flat_map(|g| g.figures).collect(),
            nonzero,
        }
    }

    /// Parses XAML path markup (`Move`, `Line`, `H`, `V`, `C`, `S`, `Q`, `T`, `A`,
    /// `Z`, and the `F0`/`F1` fill rule). Returns `None` for malformed data.
    pub fn parse(data: &str) -> Option<Self> {
        Parser::new(data).parse()
    }

    /// The bounding box of the end and control points.
    pub fn bounds(&self) -> Option<([f32; 2], [f32; 2])> {
        let mut points = Vec::new();
        for figure in &self.figures {
            points.push(figure.start);
            for segment in &figure.segments {
                match *segment {
                    Segment::Line(p) => points.push(p),
                    Segment::Cubic(a, b, p) => points.extend([a, b, p]),
                    Segment::Quadratic(a, p) => points.extend([a, p]),
                    Segment::Arc { radii, to, .. } => {
                        points.push(to);
                        // Conservative: an arc can bulge by its radii.
                        points.push([to[0] + radii[0], to[1] + radii[1]]);
                    }
                }
            }
        }
        let first = points.first()?;
        let mut min = *first;
        let mut max = *first;
        for p in &points {
            min = [min[0].min(p[0]), min[1].min(p[1])];
            max = [max[0].max(p[0]), max[1].max(p[1])];
        }
        Some((min, max))
    }

    /// Builds a GPUI path. `transform` maps geometry coordinates to window pixels.
    pub fn build(
        &self,
        style: GeometryPaint,
        transform: impl Fn([f32; 2]) -> Point<Pixels>,
        scale: f32,
    ) -> Option<gpui::Path> {
        let mut builder = match style {
            GeometryPaint::Fill => PathBuilder::fill().with_style(PathStyle::Fill(FillOptions {
                fill_rule: if self.nonzero {
                    FillRule::NonZero
                } else {
                    FillRule::EvenOdd
                },
            })),
            GeometryPaint::Stroke(options) => {
                PathBuilder::stroke(px(options.line_width)).with_style(PathStyle::Stroke(options))
            }
        };
        let mut any = false;
        for figure in &self.figures {
            if matches!(style, GeometryPaint::Fill) && !figure.filled {
                continue;
            }
            any = true;
            builder.move_to(transform(figure.start));
            for segment in &figure.segments {
                match *segment {
                    Segment::Line(p) => builder.line_to(transform(p)),
                    Segment::Cubic(a, b, p) => {
                        builder.cubic_bezier_to(transform(p), transform(a), transform(b))
                    }
                    Segment::Quadratic(a, p) => builder.curve_to(transform(p), transform(a)),
                    Segment::Arc {
                        radii,
                        rotation,
                        large,
                        clockwise,
                        to,
                    } => builder.arc_to(
                        point(px(radii[0] * scale), px(radii[1] * scale)),
                        px(rotation),
                        large,
                        clockwise,
                        transform(to),
                    ),
                }
            }
            if figure.closed || matches!(style, GeometryPaint::Fill) {
                builder.close();
            }
        }
        if !any {
            return None;
        }
        builder.build().ok()
    }
}

/// Whether a geometry is filled or stroked.
#[derive(Clone, Copy, Debug)]
pub enum GeometryPaint {
    /// The interior.
    Fill,
    /// The outline.
    Stroke(gpui::StrokeOptions),
}

/// Maps geometry coordinates into `bounds`, scaled by `scale` from `origin`.
pub fn translate(
    bounds: Bounds<Pixels>,
    origin: [f32; 2],
    scale: f32,
) -> impl Fn([f32; 2]) -> Point<Pixels> {
    let x = f32::from(bounds.origin.x);
    let y = f32::from(bounds.origin.y);
    move |p| {
        point(
            px(x + (p[0] - origin[0]) * scale),
            px(y + (p[1] - origin[1]) * scale),
        )
    }
}

struct Parser<'a> {
    chars: std::iter::Peekable<std::str::CharIndices<'a>>,
    text: &'a str,
}

impl<'a> Parser<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            chars: text.char_indices().peekable(),
            text,
        }
    }

    fn skip_separators(&mut self) {
        while let Some((_, c)) = self.chars.peek() {
            if c.is_whitespace() || *c == ',' {
                self.chars.next();
            } else {
                break;
            }
        }
    }

    fn number(&mut self) -> Option<f32> {
        self.skip_separators();
        let (start, _) = *self.chars.peek()?;
        let mut end = start;
        let mut seen_dot = false;
        let mut seen_exp = false;
        let mut first = true;
        while let Some(&(index, c)) = self.chars.peek() {
            let ok = c.is_ascii_digit()
                || ((c == '-' || c == '+') && (first || self.text[..index].ends_with(['e', 'E'])))
                || (c == '.' && !seen_dot && !seen_exp)
                || ((c == 'e' || c == 'E') && !seen_exp && !first);
            if !ok {
                break;
            }
            seen_dot |= c == '.';
            seen_exp |= c == 'e' || c == 'E';
            first = false;
            end = index + c.len_utf8();
            self.chars.next();
        }
        self.text[start..end].parse().ok()
    }

    fn point(&mut self) -> Option<[f32; 2]> {
        Some([self.number()?, self.number()?])
    }

    fn flag(&mut self) -> Option<bool> {
        Some(self.number()? != 0.0)
    }

    fn next_is_number(&mut self) -> bool {
        self.skip_separators();
        matches!(self.chars.peek(), Some((_, c)) if c.is_ascii_digit() || matches!(c, '-' | '+' | '.'))
    }

    fn parse(mut self) -> Option<Geometry> {
        let mut geometry = Geometry::default();
        let mut current = [0.0f32; 2];
        let mut figure: Option<Figure> = None;
        let mut last_control: Option<[f32; 2]> = None;
        let mut last_quad: Option<[f32; 2]> = None;
        let mut command = None;
        loop {
            self.skip_separators();
            let Some(&(_, c)) = self.chars.peek() else {
                break;
            };
            if c.is_ascii_alphabetic() {
                self.chars.next();
                command = Some(c);
            } else if command.is_none() {
                return None;
            }
            let cmd = command?;
            let relative = cmd.is_ascii_lowercase();
            let rel = |p: [f32; 2], current: [f32; 2]| {
                if relative {
                    [p[0] + current[0], p[1] + current[1]]
                } else {
                    p
                }
            };
            let push = |segment: Segment, figure: &mut Option<Figure>, current: &mut [f32; 2]| {
                let fig = figure.get_or_insert_with(|| Figure {
                    start: *current,
                    segments: Vec::new(),
                    closed: false,
                    filled: true,
                });
                *current = segment.end();
                fig.segments.push(segment);
            };
            match cmd.to_ascii_uppercase() {
                'F' => {
                    geometry.nonzero = self.number()? != 0.0;
                    command = None;
                }
                'M' => {
                    let p = rel(self.point()?, current);
                    if let Some(f) = figure.take() {
                        geometry.figures.push(f);
                    }
                    current = p;
                    figure = Some(Figure {
                        start: p,
                        segments: Vec::new(),
                        closed: false,
                        filled: true,
                    });
                    // Further pairs are implicit line-tos.
                    command = Some(if relative { 'l' } else { 'L' });
                    last_control = None;
                    last_quad = None;
                }
                'L' => {
                    let p = rel(self.point()?, current);
                    push(Segment::Line(p), &mut figure, &mut current);
                    last_control = None;
                    last_quad = None;
                }
                'H' => {
                    let x = self.number()?;
                    let p = [if relative { current[0] + x } else { x }, current[1]];
                    push(Segment::Line(p), &mut figure, &mut current);
                    last_control = None;
                    last_quad = None;
                }
                'V' => {
                    let y = self.number()?;
                    let p = [current[0], if relative { current[1] + y } else { y }];
                    push(Segment::Line(p), &mut figure, &mut current);
                    last_control = None;
                    last_quad = None;
                }
                'C' => {
                    let a = rel(self.point()?, current);
                    let b = rel(self.point()?, current);
                    let p = rel(self.point()?, current);
                    push(Segment::Cubic(a, b, p), &mut figure, &mut current);
                    last_control = Some(b);
                    last_quad = None;
                }
                'S' => {
                    let a = last_control
                        .map(|c| [2.0 * current[0] - c[0], 2.0 * current[1] - c[1]])
                        .unwrap_or(current);
                    let b = rel(self.point()?, current);
                    let p = rel(self.point()?, current);
                    push(Segment::Cubic(a, b, p), &mut figure, &mut current);
                    last_control = Some(b);
                    last_quad = None;
                }
                'Q' => {
                    let a = rel(self.point()?, current);
                    let p = rel(self.point()?, current);
                    push(Segment::Quadratic(a, p), &mut figure, &mut current);
                    last_quad = Some(a);
                    last_control = None;
                }
                'T' => {
                    let a = last_quad
                        .map(|c| [2.0 * current[0] - c[0], 2.0 * current[1] - c[1]])
                        .unwrap_or(current);
                    let p = rel(self.point()?, current);
                    push(Segment::Quadratic(a, p), &mut figure, &mut current);
                    last_quad = Some(a);
                    last_control = None;
                }
                'A' => {
                    let radii = [self.number()?, self.number()?];
                    let rotation = self.number()?;
                    let large = self.flag()?;
                    let clockwise = self.flag()?;
                    let to = rel(self.point()?, current);
                    push(
                        Segment::Arc {
                            radii,
                            rotation,
                            large,
                            clockwise,
                            to,
                        },
                        &mut figure,
                        &mut current,
                    );
                    last_control = None;
                    last_quad = None;
                }
                'Z' => {
                    if let Some(mut f) = figure.take() {
                        f.closed = true;
                        current = f.start;
                        geometry.figures.push(f);
                    }
                    command = None;
                    last_control = None;
                    last_quad = None;
                }
                _ => return None,
            }
            if command.is_some() && !self.next_is_number() {
                command = None;
            }
        }
        if let Some(f) = figure {
            geometry.figures.push(f);
        }
        Some(geometry)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_gallery_path() {
        let geometry = Geometry::parse("M 10,100 C 100,25 300,250 400,75 H 200").unwrap();
        assert_eq!(geometry.figures.len(), 1);
        let figure = &geometry.figures[0];
        assert_eq!(figure.start, [10.0, 100.0]);
        assert_eq!(
            figure.segments,
            vec![
                Segment::Cubic([100.0, 25.0], [300.0, 250.0], [400.0, 75.0]),
                Segment::Line([200.0, 75.0]),
            ]
        );
    }

    #[test]
    fn parses_relative_commands_and_fill_rule() {
        let geometry = Geometry::parse("F1 M0,0 l10,0 0,10z m5,5 h2 v-1").unwrap();
        assert!(geometry.nonzero);
        assert_eq!(geometry.figures.len(), 2);
        assert!(geometry.figures[0].closed);
        assert_eq!(geometry.figures[0].segments[1], Segment::Line([10.0, 10.0]));
        assert_eq!(geometry.figures[1].start, [5.0, 5.0]);
        assert_eq!(geometry.figures[1].segments[1], Segment::Line([7.0, 4.0]));
        assert!(Geometry::parse("M 1").is_none());
    }

    #[test]
    fn parses_compact_numbers() {
        let geometry = Geometry::parse("M1.5-2L.5.5").unwrap();
        assert_eq!(geometry.figures[0].start, [1.5, -2.0]);
        assert_eq!(geometry.figures[0].segments[0], Segment::Line([0.5, 0.5]));
    }
}
