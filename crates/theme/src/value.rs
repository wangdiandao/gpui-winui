//! Value types produced by resolving WinUI resources.

/// An sRGB color with straight (non-premultiplied) alpha.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Color {
    /// Alpha channel.
    pub a: u8,
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
}

impl Color {
    /// Fully transparent white, the value of XAML `Transparent`.
    pub const TRANSPARENT: Self = Self::from_argb(0x00FF_FFFF);

    /// Creates a color from a packed `0xAARRGGBB` value.
    pub const fn from_argb(argb: u32) -> Self {
        Self {
            a: (argb >> 24) as u8,
            r: (argb >> 16) as u8,
            g: (argb >> 8) as u8,
            b: argb as u8,
        }
    }

    /// Returns the color packed as `0xAARRGGBB`.
    pub const fn to_argb(self) -> u32 {
        (self.a as u32) << 24 | (self.r as u32) << 16 | (self.g as u32) << 8 | self.b as u32
    }

    /// Returns the color with its alpha multiplied by `opacity` (clamped to `0.0..=1.0`),
    /// as XAML does when a brush's `Opacity` is applied to its color.
    pub fn with_opacity(self, opacity: f32) -> Self {
        let alpha = (f32::from(self.a) * opacity.clamp(0.0, 1.0)).round() as u8;
        Self { a: alpha, ..self }
    }
}

/// A XAML `Thickness`, in effective pixels.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Thickness {
    /// Left edge.
    pub left: f32,
    /// Top edge.
    pub top: f32,
    /// Right edge.
    pub right: f32,
    /// Bottom edge.
    pub bottom: f32,
}

impl Thickness {
    /// Creates a thickness from its four edges.
    pub const fn new(left: f32, top: f32, right: f32, bottom: f32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    /// Creates a thickness with the same value on every edge.
    pub const fn uniform(value: f32) -> Self {
        Self::new(value, value, value, value)
    }

    /// Parses the XAML forms `"a"`, `"h,v"`, and `"l,t,r,b"` (commas or spaces).
    pub fn parse(text: &str) -> Option<Self> {
        match parse_numbers::<4>(text)?.as_slice() {
            [a] => Some(Self::uniform(*a)),
            [h, v] => Some(Self::new(*h, *v, *h, *v)),
            [l, t, r, b] => Some(Self::new(*l, *t, *r, *b)),
            _ => None,
        }
    }
}

/// A XAML `CornerRadius`, in effective pixels.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct CornerRadius {
    /// Top-left corner.
    pub top_left: f32,
    /// Top-right corner.
    pub top_right: f32,
    /// Bottom-right corner.
    pub bottom_right: f32,
    /// Bottom-left corner.
    pub bottom_left: f32,
}

impl CornerRadius {
    /// Creates a corner radius from its four corners, in XAML order.
    pub const fn new(top_left: f32, top_right: f32, bottom_right: f32, bottom_left: f32) -> Self {
        Self {
            top_left,
            top_right,
            bottom_right,
            bottom_left,
        }
    }

    /// Creates a corner radius with the same value on every corner.
    pub const fn uniform(value: f32) -> Self {
        Self::new(value, value, value, value)
    }

    /// Parses the XAML forms `"r"` and `"tl,tr,br,bl"` (commas or spaces).
    pub fn parse(text: &str) -> Option<Self> {
        match parse_numbers::<4>(text)?.as_slice() {
            [a] => Some(Self::uniform(*a)),
            [tl, tr, br, bl] => Some(Self::new(*tl, *tr, *br, *bl)),
            _ => None,
        }
    }
}

/// A font weight on the OpenType 1–1000 scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FontWeight(pub u16);

impl Default for FontWeight {
    /// [`FontWeight::NORMAL`].
    fn default() -> Self {
        Self::NORMAL
    }
}

impl FontWeight {
    /// `Normal` (400).
    pub const NORMAL: Self = Self(400);

    /// Parses a XAML font weight name (`SemiBold`) or number (`600`).
    pub fn parse(text: &str) -> Option<Self> {
        let weight = match text.trim() {
            "Thin" => 100,
            "ExtraLight" | "UltraLight" => 200,
            "Light" => 300,
            "SemiLight" => 350,
            "Normal" | "Regular" => 400,
            "Medium" => 500,
            "SemiBold" | "DemiBold" => 600,
            "Bold" => 700,
            "ExtraBold" | "UltraBold" => 800,
            "Black" | "Heavy" => 900,
            "ExtraBlack" | "UltraBlack" => 950,
            other => other.parse().ok()?,
        };
        Some(Self(weight))
    }
}

/// A point in brush coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Point {
    /// Horizontal coordinate.
    pub x: f32,
    /// Vertical coordinate.
    pub y: f32,
}

/// How a gradient's start and end points are interpreted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GradientMapping {
    /// Points are fractions of the painted element's bounding box.
    RelativeToBoundingBox,
    /// Points are effective pixels from the element's top-left corner.
    Absolute,
}

/// One stop of a linear gradient.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GradientStop {
    /// Position along the gradient axis.
    pub offset: f32,
    /// Color at this position.
    pub color: Color,
}

/// A `ScaleTransform` applied to a brush relative to the painted element.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScaleTransform {
    /// Horizontal scale.
    pub scale_x: f32,
    /// Vertical scale.
    pub scale_y: f32,
    /// Horizontal center, relative to the bounding box.
    pub center_x: f32,
    /// Vertical center, relative to the bounding box.
    pub center_y: f32,
}

/// A resolved XAML `LinearGradientBrush`.
#[derive(Clone, Debug, PartialEq)]
pub struct LinearGradient {
    /// Gradient start point.
    pub start: Point,
    /// Gradient end point.
    pub end: Point,
    /// Interpretation of `start` and `end`.
    pub mapping: GradientMapping,
    /// Stops in document order.
    pub stops: Vec<GradientStop>,
    /// Optional `RelativeTransform`.
    pub relative_transform: Option<ScaleTransform>,
    /// Brush opacity.
    pub opacity: f32,
}

/// A resolved XAML `AcrylicBrush`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Acrylic {
    /// Tint color.
    pub tint: Color,
    /// Tint opacity.
    pub tint_opacity: f32,
    /// Explicit luminosity opacity, if the resource sets one.
    pub tint_luminosity_opacity: Option<f32>,
    /// Solid color used when the blur effect is unavailable.
    pub fallback: Color,
}

/// A resolved brush.
#[derive(Clone, Debug, PartialEq)]
pub enum Brush {
    /// A solid color, with the brush opacity already applied.
    Solid(Color),
    /// A linear gradient.
    LinearGradient(LinearGradient),
    /// An acrylic material.
    Acrylic(Acrylic),
}

impl Brush {
    /// Returns a single color that represents the brush: the solid color, the
    /// acrylic fallback color, or the last gradient stop.
    pub fn representative_color(&self) -> Color {
        match self {
            Self::Solid(color) => *color,
            Self::Acrylic(acrylic) => acrylic.fallback,
            Self::LinearGradient(gradient) => {
                gradient.stops.last().map_or(Color::TRANSPARENT, |stop| {
                    stop.color.with_opacity(gradient.opacity)
                })
            }
        }
    }
}

/// A fully resolved resource value.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum ResourceValue {
    /// `Color`.
    Color(Color),
    /// `SolidColorBrush`, `LinearGradientBrush`, or `AcrylicBrush`.
    Brush(Brush),
    /// `Thickness`.
    Thickness(Thickness),
    /// `CornerRadius`.
    CornerRadius(CornerRadius),
    /// `x:Double`.
    Double(f64),
    /// `x:Int32`.
    Int(i64),
    /// `x:Boolean`.
    Bool(bool),
    /// `x:String`.
    String(&'static str),
    /// `FontWeight`.
    FontWeight(FontWeight),
    /// `FontFamily`.
    FontFamily(&'static str),
    /// A system backdrop object such as `DesktopAcrylicBackdrop`, by element name.
    SystemBackdrop(&'static str),
    /// The key has no value in this theme.
    Missing,
}

pub(crate) fn parse_color(text: &str) -> Option<Color> {
    let text = text.trim();
    if let Some(hex) = text.strip_prefix('#') {
        let value = u32::from_str_radix(hex, 16).ok()?;
        return match hex.len() {
            6 => Some(Color::from_argb(0xFF00_0000 | value)),
            8 => Some(Color::from_argb(value)),
            _ => None,
        };
    }
    match text {
        "Transparent" => Some(Color::TRANSPARENT),
        "White" => Some(Color::from_argb(0xFFFF_FFFF)),
        "Black" => Some(Color::from_argb(0xFF00_0000)),
        "LightGray" => Some(Color::from_argb(0xFFD3_D3D3)),
        _ => None,
    }
}

fn parse_numbers<const N: usize>(text: &str) -> Option<Vec<f32>> {
    let values = text
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|part| !part.is_empty())
        .map(|part| part.parse::<f32>().ok())
        .collect::<Option<Vec<_>>>()?;
    (!values.is_empty() && values.len() <= N).then_some(values)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_xaml_literals() {
        assert_eq!(
            parse_color("#0FFFFFFF"),
            Some(Color::from_argb(0x0FFF_FFFF))
        );
        assert_eq!(parse_color("#454545"), Some(Color::from_argb(0xFF45_4545)));
        assert_eq!(parse_color("Transparent"), Some(Color::TRANSPARENT));
        assert_eq!(parse_color("Purple"), None);
        assert_eq!(
            Thickness::parse("11,5,11,6"),
            Some(Thickness::new(11.0, 5.0, 11.0, 6.0))
        );
        assert_eq!(
            Thickness::parse("12,0"),
            Some(Thickness::new(12.0, 0.0, 12.0, 0.0))
        );
        assert_eq!(Thickness::parse("-3"), Some(Thickness::uniform(-3.0)));
        assert_eq!(
            CornerRadius::parse("4,4,0,0"),
            Some(CornerRadius::new(4.0, 4.0, 0.0, 0.0))
        );
        assert_eq!(CornerRadius::parse("1,2"), None);
        assert_eq!(FontWeight::parse("SemiBold"), Some(FontWeight(600)));
        assert_eq!(Color::from_argb(0xFF00_0000).with_opacity(0.5).a, 128);
    }
}
