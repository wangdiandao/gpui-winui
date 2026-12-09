use crate::{Argb, ColorRole, ColorScheme, ThemeMode, generated::*};

/// Logical horizontal reading and layout direction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Direction {
    /// Left-to-right layout direction (default).
    #[default]
    Ltr,
    /// Right-to-left layout direction.
    Rtl,
}

/// Sanitizes a logical scalar dimension to a finite non-negative value.
///
/// `NaN`, infinities, negative values, and `-0.0` normalize to `0.0`.
pub const fn non_negative_f32(value: f32) -> f32 {
    if !value.is_finite() || value <= 0.0 {
        0.0
    } else {
        value
    }
}

/// Logical rounded corners in `[top_start, top_end, bottom_end, bottom_start]` order.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CornerShape {
    /// Explicit logical corner radii `[top_start, top_end, bottom_end, bottom_start]` in `epx`.
    Radii([f32; 4]),
    /// Pill / stadium rounding using half of the shorter side.
    Full,
}

impl CornerShape {
    /// Creates a rounded rectangle with the same logical radius on all four corners.
    pub const fn uniform(radius: f32) -> Self {
        Self::Radii([radius; 4])
    }

    /// Rounds the top-start and top-end logical corners.
    pub const fn top(radius: f32) -> Self {
        Self::Radii([radius, radius, 0.0, 0.0])
    }

    /// Rounds the bottom-start and bottom-end logical corners.
    pub const fn bottom(radius: f32) -> Self {
        Self::Radii([0.0, 0.0, radius, radius])
    }

    /// Rounds the top-start and bottom-start logical corners.
    pub const fn start(radius: f32) -> Self {
        Self::Radii([radius, 0.0, 0.0, radius])
    }

    /// Rounds the top-end and bottom-end logical corners.
    pub const fn end(radius: f32) -> Self {
        Self::Radii([0.0, radius, radius, 0.0])
    }

    /// Computes a concentric nested corner shape by subtracting `inset` from each corner radius
    /// and clamping each result to `>= 0.0` (`max(0, outer - inset)`).
    ///
    /// Invalid or negative `inset` values normalize to `0.0`. [`Self::Full`] remains
    /// [`Self::Full`] because pill rounding automatically adapts to the inner box's shorter side.
    pub const fn nested(self, inset: f32) -> Self {
        let inset = non_negative_f32(inset);
        match self {
            Self::Full => Self::Full,
            Self::Radii([ts, te, be, bs]) => Self::Radii([
                non_negative_f32(non_negative_f32(ts) - inset),
                non_negative_f32(non_negative_f32(te) - inset),
                non_negative_f32(non_negative_f32(be) - inset),
                non_negative_f32(non_negative_f32(bs) - inset),
            ]),
        }
    }

    /// Resolves physical radii in `[top_left, top_right, bottom_right, bottom_left]` order.
    ///
    /// Mirrors horizontally in [`Direction::Rtl`] and scales adjacent radii proportionally
    /// whenever their sum would exceed an edge length.
    pub fn radii(self, width: f32, height: f32, direction: Direction) -> [f32; 4] {
        let width = non_negative_f32(width);
        let height = non_negative_f32(height);
        let [ts, te, be, bs] = match self {
            Self::Full => return [width.min(height) * 0.5; 4],
            Self::Radii(radii) => radii.map(non_negative_f32),
        };
        let mut factor = 1.0_f32;
        for (edge, a, b) in [
            (width, ts, te),
            (width, bs, be),
            (height, ts, bs),
            (height, te, be),
        ] {
            let sum = f64::from(a) + f64::from(b);
            if sum > f64::from(edge) {
                factor = factor.min((f64::from(edge) / sum) as f32);
            }
        }
        let physical = match direction {
            Direction::Ltr => [ts, te, be, bs],
            Direction::Rtl => [te, ts, bs, be],
        };
        physical.map(|r| r * factor)
    }
}

/// Official WinUI 3 corner radius tokens.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CornerRadiusRole {
    /// Sharp corners (`0 epx`).
    None,
    /// In-page controls (`ControlCornerRadius`, `4 epx`).
    Control,
    /// Floating/overlay containers and cards (`OverlayCornerRadius`, `8 epx`).
    Overlay,
    /// Stadium/pill rounding (half of shorter side).
    Pill,
}

impl CornerRadiusRole {
    /// All four WinUI 3 corner radius roles.
    pub const ALL: [Self; 4] = [Self::None, Self::Control, Self::Overlay, Self::Pill];

    /// Resolves this corner role to its [`CornerShape`] token value.
    pub const fn shape(self) -> CornerShape {
        match self {
            Self::None => WINUI_SYS_CORNER_NONE,
            Self::Control => WINUI_SYS_CORNER_CONTROL,
            Self::Overlay => WINUI_SYS_CORNER_OVERLAY,
            Self::Pill => WINUI_SYS_CORNER_PILL,
        }
    }

    /// Returns the uniform scalar radius in `epx`, or `None` for [`Self::Pill`].
    pub const fn radius(self) -> Option<f32> {
        match self.shape() {
            CornerShape::Radii([r, _, _, _]) => Some(r),
            CornerShape::Full => None,
        }
    }

    /// Computes a concentric inner [`CornerShape`] inset by `inset` `epx` (`max(0, outer - inset)`).
    pub const fn nested(self, inset: f32) -> CornerShape {
        self.shape().nested(inset)
    }
}

/// Direction-aware logical edge insets in effective pixels (`epx`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LogicalEdges {
    /// Top edge inset in `epx`.
    pub top: f32,
    /// Bottom edge inset in `epx`.
    pub bottom: f32,
    /// Inline-start edge inset (left in LTR, right in RTL).
    pub start: f32,
    /// Inline-end edge inset (right in LTR, left in RTL).
    pub end: f32,
}

impl LogicalEdges {
    /// Zero insets on all four sides.
    pub const ZERO: Self = Self {
        top: 0.0,
        bottom: 0.0,
        start: 0.0,
        end: 0.0,
    };

    /// Creates uniform insets on all four sides, clamping invalid or negative values to `0.0`.
    pub const fn all(value: f32) -> Self {
        let value = non_negative_f32(value);
        Self {
            top: value,
            bottom: value,
            start: value,
            end: value,
        }
    }

    /// Creates symmetric insets from `horizontal` (start/end) and `vertical` (top/bottom).
    pub const fn symmetric(horizontal: f32, vertical: f32) -> Self {
        let horizontal = non_negative_f32(horizontal);
        let vertical = non_negative_f32(vertical);
        Self {
            top: vertical,
            bottom: vertical,
            start: horizontal,
            end: horizontal,
        }
    }

    /// Creates explicit logical insets in `(top, end, bottom, start)` order.
    pub const fn new(top: f32, end: f32, bottom: f32, start: f32) -> Self {
        Self {
            top: non_negative_f32(top),
            bottom: non_negative_f32(bottom),
            start: non_negative_f32(start),
            end: non_negative_f32(end),
        }
    }

    /// Sets the top inset.
    pub const fn top(mut self, value: f32) -> Self {
        self.top = non_negative_f32(value);
        self
    }

    /// Sets the bottom inset.
    pub const fn bottom(mut self, value: f32) -> Self {
        self.bottom = non_negative_f32(value);
        self
    }

    /// Sets the inline-start inset.
    pub const fn start(mut self, value: f32) -> Self {
        self.start = non_negative_f32(value);
        self
    }

    /// Sets the inline-end inset.
    pub const fn end(mut self, value: f32) -> Self {
        self.end = non_negative_f32(value);
        self
    }

    /// Sets both `start` and `end` insets.
    pub const fn horizontal(mut self, value: f32) -> Self {
        let value = non_negative_f32(value);
        self.start = value;
        self.end = value;
        self
    }

    /// Sets both `top` and `bottom` insets.
    pub const fn vertical(mut self, value: f32) -> Self {
        let value = non_negative_f32(value);
        self.top = value;
        self.bottom = value;
        self
    }

    /// Returns a copy with every side sanitized via [`non_negative_f32`].
    pub const fn sanitize(self) -> Self {
        Self {
            top: non_negative_f32(self.top),
            bottom: non_negative_f32(self.bottom),
            start: non_negative_f32(self.start),
            end: non_negative_f32(self.end),
        }
    }

    /// Resolves sanitized insets to physical `[top, right, bottom, left]` order for `direction`.
    pub const fn resolve(self, direction: Direction) -> [f32; 4] {
        let clean = self.sanitize();
        let (left, right) = match direction {
            Direction::Ltr => (clean.start, clean.end),
            Direction::Rtl => (clean.end, clean.start),
        };
        [clean.top, right, clean.bottom, left]
    }
}

/// One calibrated shadow layer (key or ambient) in a WinUI 3 elevation projection.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ShadowLayerSpec {
    /// Horizontal offset in `epx`.
    pub offset_x: f32,
    /// Vertical offset in `epx`.
    pub offset_y: f32,
    /// Gaussian blur radius in `epx`.
    pub blur_radius: f32,
    /// Shadow spread radius in `epx`.
    pub spread_radius: f32,
    /// Packed sRGB shadow color with calibrated alpha.
    pub color: Argb,
}

impl ShadowLayerSpec {
    /// Zeroed, invisible shadow layer.
    pub const NONE: Self = Self {
        offset_x: 0.0,
        offset_y: 0.0,
        blur_radius: 0.0,
        spread_radius: 0.0,
        color: Argb::TRANSPARENT,
    };

    /// Returns `true` when this shadow layer has non-zero alpha and blur or offset.
    pub const fn is_visible(self) -> bool {
        self.color.alpha() > 0
            && (self.blur_radius > 0.0 || self.offset_x != 0.0 || self.offset_y != 0.0)
    }
}

/// Complete generated elevation metrics for one [`ElevationLevel`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ElevationSpecData {
    /// WinUI 3 Z-depth value (`1`, `2`, `8`, `16`, `32`, `128`).
    pub depth: f32,
    /// Perimeter hairline stroke width in `epx` (`1.0`).
    pub stroke_width: f32,
    /// Two-layer `[key, ambient]` shadow projection for Light mode.
    pub light: [ShadowLayerSpec; 2],
    /// Two-layer `[key, ambient]` shadow projection for Dark mode.
    pub dark: [ShadowLayerSpec; 2],
}

/// The six discrete WinUI 3 elevation Z-depth tiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ElevationLevel {
    /// Base content layers and pressed controls (depth `1`).
    Layer,
    /// Resting/hovered buttons, inputs, checkboxes (depth `2`).
    Control,
    /// Elevated cards, `SettingsCard`, `Expander` (depth `8`).
    Card,
    /// `ToolTip` surfaces (depth `16`).
    Tooltip,
    /// `Flyout`, `MenuFlyout`, `ComboBox` dropdown, `TeachingTip` (depth `32`).
    Flyout,
    /// `ContentDialog` and modal windows (depth `128`).
    Dialog,
}

impl ElevationLevel {
    /// All six WinUI 3 elevation tiers in ascending Z-depth order.
    pub const ALL: [Self; 6] = [
        Self::Layer,
        Self::Control,
        Self::Card,
        Self::Tooltip,
        Self::Flyout,
        Self::Dialog,
    ];

    /// Returns the raw generated [`ElevationSpecData`] for this tier.
    pub const fn spec(self) -> ElevationSpecData {
        ELEVATION_SPECS[self as usize]
    }

    /// Returns the WinUI 3 Z-depth value (`1`, `2`, `8`, `16`, `32`, `128`).
    pub const fn depth(self) -> f32 {
        self.spec().depth
    }

    /// Returns the perimeter hairline stroke width in `epx` (`1.0`).
    pub const fn stroke_width(self) -> f32 {
        self.spec().stroke_width
    }

    /// Returns the calibrated `[key, ambient]` shadow layers for `mode`.
    ///
    /// In [`ThemeMode::HighContrast`], drop shadows are suppressed in favor of explicit borders.
    pub const fn shadows(self, mode: ThemeMode) -> [ShadowLayerSpec; 2] {
        let data = self.spec();
        match mode {
            ThemeMode::Light => data.light,
            ThemeMode::Dark => data.dark,
            ThemeMode::HighContrast => [ShadowLayerSpec::NONE, ShadowLayerSpec::NONE],
        }
    }
}

/// Semantic roles for WinUI 3 directional 1 epx elevation gradient borders.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ElevationBorderRole {
    /// Standard resting/hovered control border (`ControlElevationBorderBrush`).
    Control,
    /// Accent button border (`AccentControlElevationBorderBrush`).
    AccentControl,
    /// Resting editable text input border (`TextControlElevationBorderBrush`).
    TextControl,
    /// Focused editable text input border with 2 epx bottom accent bar (`TextControlElevationBorderFocusedBrush`).
    TextControlFocused,
    /// Circular control border (`CircleElevationBorderBrush`).
    Circle,
}

impl ElevationBorderRole {
    /// All five WinUI 3 elevation border roles.
    pub const ALL: [Self; 5] = [
        Self::Control,
        Self::AccentControl,
        Self::TextControl,
        Self::TextControlFocused,
        Self::Circle,
    ];

    /// Resolves this border role's directional stops for `mode`.
    pub const fn spec(self, mode: ThemeMode) -> ElevationBorderSpec {
        ELEVATION_BORDERS[self as usize][mode.index()]
    }
}

/// Directional top/bottom elevation border specification simulating top-down Fluent lighting.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ElevationBorderSpec {
    /// Top/side stroke [`ColorRole`].
    pub top: ColorRole,
    /// Bottom emphasized stroke [`ColorRole`].
    pub bottom: ColorRole,
    /// Standard perimeter stroke width in `epx` (`1.0`).
    pub stroke_width: f32,
    /// Bottom edge stroke width in `epx` (`1.0`, or `2.0` for focused text inputs).
    pub bottom_stroke_width: f32,
    /// Whether directional shading is flattened into a uniform stroke (pressed/disabled/High Contrast).
    pub flattened: bool,
}

impl ElevationBorderSpec {
    /// Flattens this directional border into a uniform hairline stroke (used for pressed/disabled states).
    ///
    /// Preserves the perimeter stroke color (`ControlStrokeDefault` in Dark `Control`/`Circle`
    /// where `top` is the brighter `ControlStrokeSecondary` highlight).
    pub const fn flattened(mut self) -> Self {
        if matches!(self.top, ColorRole::ControlStrokeSecondary)
            && matches!(self.bottom, ColorRole::ControlStrokeDefault)
        {
            self.top = self.bottom;
        } else {
            self.bottom = self.top;
        }
        self.bottom_stroke_width = self.stroke_width;
        self.flattened = true;
        self
    }

    /// Resolves `(top_color, bottom_color)` against `scheme`.
    pub const fn resolve(self, scheme: &ColorScheme) -> (Argb, Argb) {
        let top = scheme.color(self.top);
        let bottom = if self.flattened {
            top
        } else {
            scheme.color(self.bottom)
        };
        (top, bottom)
    }
}
