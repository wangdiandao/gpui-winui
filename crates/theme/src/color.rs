use crate::{ColorRole, generated::*};

/// A packed 8-bit sRGB color in alpha, red, green, blue (`0xAARRGGBB`) order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct Argb(u32);

impl Argb {
    /// Fully transparent black (`0x00000000`).
    pub const TRANSPARENT: Self = Self(0x0000_0000);
    /// Opaque white (`0xFFFFFFFF`).
    pub const WHITE: Self = Self(0xFFFF_FFFF);
    /// Opaque black (`0xFF000000`).
    pub const BLACK: Self = Self(0xFF00_0000);

    /// Creates an [`Argb`] from a packed `0xAARRGGBB` integer.
    pub const fn from_u32(argb: u32) -> Self {
        Self(argb)
    }

    /// Creates an opaque (`alpha = 255`) sRGB color.
    pub const fn from_rgb(red: u8, green: u8, blue: u8) -> Self {
        Self(u32::from_be_bytes([255, red, green, blue]))
    }

    /// Creates an sRGB color from explicit red, green, blue, and alpha channels.
    pub const fn from_rgba(red: u8, green: u8, blue: u8, alpha: u8) -> Self {
        Self(u32::from_be_bytes([alpha, red, green, blue]))
    }

    /// Returns a copy of this color with its alpha channel replaced.
    pub const fn with_alpha(self, alpha: u8) -> Self {
        let [_, red, green, blue] = self.channels();
        Self::from_rgba(red, green, blue, alpha)
    }

    /// Returns a copy of this color with alpha set from a normalized opacity in `0.0..=1.0`.
    ///
    /// `NaN` resolves to `0.0`; values outside `0.0..=1.0` are clamped.
    pub fn with_opacity(self, opacity: f32) -> Self {
        let clamped = if opacity.is_nan() {
            0.0
        } else {
            opacity.clamp(0.0, 1.0)
        };
        self.with_alpha((clamped * 255.0).round() as u8)
    }

    /// Returns the packed `0xAARRGGBB` representation.
    pub const fn to_u32(self) -> u32 {
        self.0
    }

    /// Returns the color channels in `[alpha, red, green, blue]` order.
    pub const fn channels(self) -> [u8; 4] {
        self.0.to_be_bytes()
    }

    /// Returns the 8-bit alpha channel.
    pub const fn alpha(self) -> u8 {
        self.channels()[0]
    }

    /// Returns the 8-bit red channel.
    pub const fn red(self) -> u8 {
        self.channels()[1]
    }

    /// Returns the 8-bit green channel.
    pub const fn green(self) -> u8 {
        self.channels()[2]
    }

    /// Returns the 8-bit blue channel.
    pub const fn blue(self) -> u8 {
        self.channels()[3]
    }

    /// Returns `true` when `alpha == 255`.
    pub const fn is_opaque(self) -> bool {
        self.alpha() == 255
    }

    /// Returns the normalized alpha channel in `0.0..=1.0`.
    pub fn opacity(self) -> f32 {
        f32::from(self.alpha()) / 255.0
    }

    /// Computes WCAG 2.1 relative luminance in `0.0..=1.0` from the sRGB channels (ignoring alpha).
    pub fn relative_luminance(self) -> f64 {
        let r = srgb_channel_to_linear(self.red());
        let g = srgb_channel_to_linear(self.green());
        let b = srgb_channel_to_linear(self.blue());
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    /// Computes the WCAG 2.1 contrast ratio (`1.0..=21.0`) between two opaque sRGB colors.
    ///
    /// If `self` is translucent, composite it over `other` first with [`Self::blend_over`].
    pub fn contrast_ratio(self, other: Self) -> f64 {
        let l1 = self.relative_luminance();
        let l2 = other.relative_luminance();
        let (lighter, darker) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
        (lighter + 0.05) / (darker + 0.05)
    }

    /// Composites `self` (source) over `background` (destination) using standard Porter-Duff
    /// source-over blending in sRGB space.
    pub fn blend_over(self, background: Self) -> Self {
        let sa = f64::from(self.alpha()) / 255.0;
        let da = f64::from(background.alpha()) / 255.0;
        let out_a = sa + da * (1.0 - sa);
        if out_a <= 0.0 {
            return Self::TRANSPARENT;
        }
        let blend = |sc: u8, dc: u8| -> u8 {
            let num = f64::from(sc) * sa + f64::from(dc) * da * (1.0 - sa);
            (num / out_a).round().clamp(0.0, 255.0) as u8
        };
        Self::from_rgba(
            blend(self.red(), background.red()),
            blend(self.green(), background.green()),
            blend(self.blue(), background.blue()),
            (out_a * 255.0).round().clamp(0.0, 255.0) as u8,
        )
    }

    /// Linearly interpolates each RGBA channel from `self` toward `other` by `t` (`0.0..=1.0`).
    pub fn lerp(self, other: Self, t: f32) -> Self {
        let t = if t.is_nan() { 0.0 } else { t.clamp(0.0, 1.0) };
        let mix = |a: u8, b: u8| -> u8 {
            let af = f32::from(a);
            let bf = f32::from(b);
            (af + (bf - af) * t).round().clamp(0.0, 255.0) as u8
        };
        Self::from_rgba(
            mix(self.red(), other.red()),
            mix(self.green(), other.green()),
            mix(self.blue(), other.blue()),
            mix(self.alpha(), other.alpha()),
        )
    }
}

fn srgb_channel_to_linear(channel: u8) -> f64 {
    let s = f64::from(channel) / 255.0;
    if s <= 0.04045 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

/// The active WinUI 3 visual theme mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ThemeMode {
    /// Windows 11 Light theme (default).
    #[default]
    Light,
    /// Windows 11 Dark theme.
    Dark,
    /// Windows High Contrast theme using opaque `SystemColor` pairs.
    HighContrast,
}

impl ThemeMode {
    /// Returns the index (`0..3`) matching generated mode tables (`Light`, `Dark`, `HighContrast`).
    pub(crate) const fn index(self) -> usize {
        match self {
            Self::Light => 0,
            Self::Dark => 1,
            Self::HighContrast => 2,
        }
    }
}

/// Canonical Windows High Contrast `SystemColor` roles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum HighContrastRole {
    /// Window and surface canvas (`SystemColorWindowColor`).
    Window,
    /// Primary text and outlines (`SystemColorWindowTextColor`).
    WindowText,
    /// Selected, hovered, or accent fill (`SystemColorHighlightColor`).
    Highlight,
    /// Text and glyphs placed on [`Self::Highlight`] (`SystemColorHighlightTextColor`).
    HighlightText,
    /// Standard button and control surface (`SystemColorButtonFaceColor`).
    ButtonFace,
    /// Text and outlines on buttons (`SystemColorButtonTextColor`).
    ButtonText,
    /// Disabled text and controls (`SystemColorGrayTextColor`).
    GrayText,
    /// Hyperlinks and attention ink (`SystemColorHotlightColor`).
    Hotlight,
}

/// Opaque 8-color Windows High Contrast palette.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct HighContrastPalette {
    /// `SystemColorWindowColor`.
    pub window: Argb,
    /// `SystemColorWindowTextColor`.
    pub window_text: Argb,
    /// `SystemColorHighlightColor`.
    pub highlight: Argb,
    /// `SystemColorHighlightTextColor`.
    pub highlight_text: Argb,
    /// `SystemColorButtonFaceColor`.
    pub button_face: Argb,
    /// `SystemColorButtonTextColor`.
    pub button_text: Argb,
    /// `SystemColorGrayTextColor`.
    pub gray_text: Argb,
    /// `SystemColorHotlightColor`.
    pub hotlight: Argb,
}

impl HighContrastPalette {
    /// Windows 11 Aquatic High Contrast preset (default).
    pub const AQUATIC: Self = Self {
        window: WINUI_REF_HC_WINDOW,
        window_text: WINUI_REF_HC_WINDOW_TEXT,
        highlight: WINUI_REF_HC_HIGHLIGHT,
        highlight_text: WINUI_REF_HC_HIGHLIGHT_TEXT,
        button_face: WINUI_REF_HC_BUTTON_FACE,
        button_text: WINUI_REF_HC_BUTTON_TEXT,
        gray_text: WINUI_REF_HC_GRAY_TEXT,
        hotlight: WINUI_REF_HC_HOTLIGHT,
    };

    /// Windows 11 Desert High Contrast light preset.
    pub const DESERT: Self = Self {
        window: Argb::from_rgb(0xFF, 0xFA, 0xEF),
        window_text: Argb::from_rgb(0x3D, 0x3D, 0x3D),
        highlight: Argb::from_rgb(0x90, 0x39, 0x09),
        highlight_text: Argb::from_rgb(0xFF, 0xF5, 0xE3),
        button_face: Argb::from_rgb(0xFF, 0xFA, 0xEF),
        button_text: Argb::from_rgb(0x20, 0x20, 0x20),
        gray_text: Argb::from_rgb(0x67, 0x67, 0x67),
        hotlight: Argb::from_rgb(0x1C, 0x5E, 0x75),
    };

    /// Windows 11 Dusk High Contrast dark preset.
    pub const DUSK: Self = Self {
        window: Argb::from_rgb(0x2D, 0x32, 0x36),
        window_text: Argb::from_rgb(0xFF, 0xFF, 0xFF),
        highlight: Argb::from_rgb(0xA1, 0xBF, 0xDE),
        highlight_text: Argb::from_rgb(0x21, 0x2D, 0x3B),
        button_face: Argb::from_rgb(0x2D, 0x32, 0x36),
        button_text: Argb::from_rgb(0xB6, 0xF6, 0xF0),
        gray_text: Argb::from_rgb(0xA6, 0xA6, 0xA6),
        hotlight: Argb::from_rgb(0x70, 0xEB, 0xDE),
    };

    /// Windows 11 Night Sky High Contrast dark preset.
    pub const NIGHT_SKY: Self = Self {
        window: Argb::from_rgb(0x00, 0x00, 0x00),
        window_text: Argb::from_rgb(0xFF, 0xFF, 0xFF),
        highlight: Argb::from_rgb(0xD6, 0xB4, 0xFD),
        highlight_text: Argb::from_rgb(0x2B, 0x2B, 0x2B),
        button_face: Argb::from_rgb(0x00, 0x00, 0x00),
        button_text: Argb::from_rgb(0xFF, 0xEE, 0x32),
        gray_text: Argb::from_rgb(0xA6, 0xA6, 0xA6),
        hotlight: Argb::from_rgb(0x80, 0x80, 0xFF),
    };

    /// Returns the opaque color for a [`HighContrastRole`].
    pub const fn color(self, role: HighContrastRole) -> Argb {
        let color = match role {
            HighContrastRole::Window => self.window,
            HighContrastRole::WindowText => self.window_text,
            HighContrastRole::Highlight => self.highlight,
            HighContrastRole::HighlightText => self.highlight_text,
            HighContrastRole::ButtonFace => self.button_face,
            HighContrastRole::ButtonText => self.button_text,
            HighContrastRole::GrayText => self.gray_text,
            HighContrastRole::Hotlight => self.hotlight,
        };
        color.with_alpha(255)
    }
}

impl Default for HighContrastPalette {
    fn default() -> Self {
        Self::AQUATIC
    }
}

/// The 7-step Windows accent color ramp (`Light3` through `Dark3`).
///
/// Defaults to Windows 11's baseline blue (`#0078D4`) ramp.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AccentPalette {
    /// Lightest accent tint (`SystemAccentColorLight3`).
    pub light3: Argb,
    /// Medium-light accent tint (`SystemAccentColorLight2`), primary Dark mode accent fill.
    pub light2: Argb,
    /// Subtle light accent tint (`SystemAccentColorLight1`).
    pub light1: Argb,
    /// Base accent seed (`SystemAccentColor`, default `#0078D4`).
    pub base: Argb,
    /// Subtle dark accent shade (`SystemAccentColorDark1`), primary Light mode accent fill.
    pub dark1: Argb,
    /// Medium-dark accent shade (`SystemAccentColorDark2`), primary Light mode accent text.
    pub dark2: Argb,
    /// Deepest accent shade (`SystemAccentColorDark3`).
    pub dark3: Argb,
}

impl AccentPalette {
    /// Windows 11 baseline accent seed (`#0078D4`).
    pub const DEFAULT_SEED: Argb = WINUI_REF_ACCENT_BASE;

    /// Official Windows 11 baseline blue (`#0078D4`) 7-step ramp.
    pub const DEFAULT: Self = Self {
        light3: WINUI_REF_ACCENT_LIGHT3,
        light2: WINUI_REF_ACCENT_LIGHT2,
        light1: WINUI_REF_ACCENT_LIGHT1,
        base: WINUI_REF_ACCENT_BASE,
        dark1: WINUI_REF_ACCENT_DARK1,
        dark2: WINUI_REF_ACCENT_DARK2,
        dark3: WINUI_REF_ACCENT_DARK3,
    };

    /// Constructs an [`AccentPalette`] from explicit 7-step colors, forcing each step opaque.
    pub const fn new(
        light3: Argb,
        light2: Argb,
        light1: Argb,
        base: Argb,
        dark1: Argb,
        dark2: Argb,
        dark3: Argb,
    ) -> Self {
        Self {
            light3: light3.with_alpha(255),
            light2: light2.with_alpha(255),
            light1: light1.with_alpha(255),
            base: base.with_alpha(255),
            dark1: dark1.with_alpha(255),
            dark2: dark2.with_alpha(255),
            dark3: dark3.with_alpha(255),
        }
    }

    /// Deterministically derives a WCAG-AA-verified 7-step Windows accent ramp from any seed.
    ///
    /// For [`Self::DEFAULT_SEED`] (`#0078D4`), returns the canonical Windows 11 baseline ramp.
    /// For any other seed (ignoring its alpha channel), derives monotonic lighter and darker
    /// steps in HSL space and guarantees:
    /// - `dark1` achieves at least `4.5:1` WCAG AA contrast against white (`TextOnAccentFillPrimary` in Light mode).
    /// - `dark2` achieves at least `4.5:1` WCAG AA contrast against the Light canvas (`#F3F3F3`).
    /// - `light2` achieves at least `4.5:1` WCAG AA contrast against black (`TextOnAccentFillPrimary` in Dark mode).
    /// - `light3` achieves at least `4.5:1` WCAG AA contrast against the Dark canvas (`#202020`).
    #[cfg(feature = "system-accent")]
    pub fn from_seed(seed: Argb) -> Self {
        let base = seed.with_alpha(255);
        if base == Self::DEFAULT_SEED {
            return Self::DEFAULT;
        }

        let (h, s, l) = rgb_to_hsl(base);
        let light_canvas = WINUI_REF_LIGHT_SOLID_BG_BASE;
        let dark_canvas = WINUI_REF_DARK_SOLID_BG_BASE;

        let mut l1 = (l + (1.0 - l) * 0.22).clamp(0.08, 0.90);
        let mut l2 = (l + (1.0 - l) * 0.46).clamp(0.18, 0.94);
        let mut l3 = (l + (1.0 - l) * 0.72).clamp(0.32, 0.97);

        let mut d1 = (l * 0.80).clamp(0.06, 0.78);
        let mut d2 = (l * 0.58).clamp(0.04, 0.65);
        let mut d3 = (l * 0.36).clamp(0.02, 0.50);

        // Enforce WCAG AA (>= 4.5) for Light mode interactive fill (`dark1` on white).
        let dark1 = enforce_contrast_darker(h, s, &mut d1, Argb::WHITE, 4.5);
        // Ensure `dark2` is at least as dark as `dark1` and >= 4.5 on Light canvas.
        if d2 > d1 - 0.05 {
            d2 = (d1 - 0.08).max(0.03);
        }
        let dark2 = enforce_contrast_darker(h, s, &mut d2, light_canvas, 4.5);
        if d3 > d2 - 0.04 {
            d3 = (d2 - 0.07).max(0.015);
        }
        let dark3 = hsl_to_rgb(h, s, d3);

        // Enforce WCAG AA (>= 4.5) for Dark mode interactive fill (`light2` on black).
        let light2 = enforce_contrast_lighter(h, s, &mut l2, Argb::BLACK, 4.5);
        if l1 >= l2 - 0.03 {
            l1 = (l2 - 0.08).max(0.08);
        }
        let light1 = hsl_to_rgb(h, s, l1);
        if l3 < l2 + 0.05 {
            l3 = (l2 + 0.10).min(0.97);
        }
        let light3 = enforce_contrast_lighter(h, s, &mut l3, dark_canvas, 4.5);

        Self {
            light3,
            light2,
            light1,
            base,
            dark1,
            dark2,
            dark3,
        }
    }

    /// Returns all 7 steps in lightest-to-darkest order (`[light3, light2, light1, base, dark1, dark2, dark3]`).
    pub const fn steps(self) -> [Argb; 7] {
        [
            self.light3,
            self.light2,
            self.light1,
            self.base,
            self.dark1,
            self.dark2,
            self.dark3,
        ]
    }
}

impl Default for AccentPalette {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(feature = "system-accent")]
fn enforce_contrast_darker(
    h: f64,
    s: f64,
    lightness: &mut f64,
    against: Argb,
    min_ratio: f64,
) -> Argb {
    let mut color = hsl_to_rgb(h, s, *lightness);
    let mut step = 0;
    while color.contrast_ratio(against) < min_ratio && *lightness > 0.005 && step < 120 {
        *lightness = (*lightness - 0.015).max(0.005);
        color = hsl_to_rgb(h, s, *lightness);
        step += 1;
    }
    color
}

#[cfg(feature = "system-accent")]
fn enforce_contrast_lighter(
    h: f64,
    s: f64,
    lightness: &mut f64,
    against: Argb,
    min_ratio: f64,
) -> Argb {
    let mut color = hsl_to_rgb(h, s, *lightness);
    let mut step = 0;
    while color.contrast_ratio(against) < min_ratio && *lightness < 0.995 && step < 120 {
        *lightness = (*lightness + 0.015).min(0.995);
        color = hsl_to_rgb(h, s, *lightness);
        step += 1;
    }
    color
}

#[cfg(feature = "system-accent")]
fn rgb_to_hsl(color: Argb) -> (f64, f64, f64) {
    let r = f64::from(color.red()) / 255.0;
    let g = f64::from(color.green()) / 255.0;
    let b = f64::from(color.blue()) / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) * 0.5;
    let d = max - min;
    if d.abs() < f64::EPSILON {
        return (0.0, 0.0, l);
    }
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let mut h = if (max - r).abs() < f64::EPSILON {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if (max - g).abs() < f64::EPSILON {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    h /= 6.0;
    (h, s, l)
}

#[cfg(feature = "system-accent")]
fn hsl_to_rgb(h: f64, s: f64, l: f64) -> Argb {
    let l = l.clamp(0.0, 1.0);
    let s = s.clamp(0.0, 1.0);
    if s.abs() < f64::EPSILON {
        let v = (l * 255.0).round().clamp(0.0, 255.0) as u8;
        return Argb::from_rgb(v, v, v);
    }
    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let hue_to_rgb = |mut t: f64| -> f64 {
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    let r = (hue_to_rgb(h + 1.0 / 3.0) * 255.0)
        .round()
        .clamp(0.0, 255.0) as u8;
    let g = (hue_to_rgb(h) * 255.0).round().clamp(0.0, 255.0) as u8;
    let b = (hue_to_rgb(h - 1.0 / 3.0) * 255.0)
        .round()
        .clamp(0.0, 255.0) as u8;
    Argb::from_rgb(r, g, b)
}

impl ColorRole {
    /// Returns the primary foreground role typically paired with this background role, if any.
    pub const fn on_role(self) -> Option<Self> {
        use ColorRole::*;
        Some(match self {
            AccentFillDefault | AccentFillSecondary | AccentFillTertiary => TextOnAccentFillPrimary,
            AccentFillDisabled => TextOnAccentFillDisabled,
            AccentFillSelectedTextBackground => TextOnAccentFillSelectedText,
            ControlFillDefault
            | ControlFillSecondary
            | ControlFillTertiary
            | ControlFillQuarternary
            | ControlSolidFillDefault
            | ControlFillInputActive
            | ControlOnImageFillDefault
            | ControlOnImageFillSecondary
            | ControlOnImageFillTertiary
            | SubtleFillTransparent
            | SubtleFillSecondary
            | SubtleFillTertiary
            | SolidBackgroundFillBase
            | SolidBackgroundFillBaseAlt
            | SolidBackgroundFillSecondary
            | SolidBackgroundFillTertiary
            | SolidBackgroundFillQuarternary
            | SolidBackgroundFillQuinary
            | SolidBackgroundFillSenary
            | LayerFillDefault
            | LayerFillAlt
            | LayerOnAcrylicFillDefault
            | LayerOnThinAcrylicFillDefault
            | LayerOnAccentAcrylicFillDefault
            | LayerOnMicaBaseAltFillDefault
            | LayerOnMicaBaseAltFillSecondary
            | LayerOnMicaBaseAltFillTertiary
            | LayerOnMicaBaseAltFillTransparent
            | CardBackgroundFillDefault
            | CardBackgroundFillDefaultSolid
            | CardBackgroundFillSecondary
            | CardBackgroundFillTertiary
            | CardBackgroundFillOnThinAcrylicDefault
            | CardBackgroundFillOnThinAcrylicSecondary
            | AcrylicBackgroundFillBase
            | AcrylicBackgroundFillDefault
            | AcrylicBackgroundFillBaseFallback
            | AcrylicBackgroundFillDefaultFallback
            | AcrylicInAppFillBase
            | AcrylicInAppFillDefault
            | AcrylicInAppFillBaseFallback
            | AcrylicInAppFillDefaultFallback
            | MicaBackgroundFillBase
            | MicaBackgroundFillBaseAlt => TextFillPrimary,
            ControlFillDisabled | ControlOnImageFillDisabled | SubtleFillDisabled => {
                TextFillDisabled
            }
            SystemFillSuccessBackground => SystemFillSuccess,
            SystemFillCautionBackground => SystemFillCaution,
            SystemFillCriticalBackground => SystemFillCritical,
            SystemFillAttentionBackground | SystemFillSolidAttentionBackground => {
                SystemFillAttention
            }
            SystemFillNeutralBackground | SystemFillSolidNeutralBackground => SystemFillNeutral,
            _ => return None,
        })
    }
}

/// A semantic WinUI [`ColorRole`] or an explicit literal [`Argb`] color.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ColorSpec {
    /// Resolve dynamically against the active [`ColorScheme`].
    Role(ColorRole),
    /// Use an explicit packed sRGB color.
    Custom(Argb),
}

impl ColorSpec {
    /// Resolves this color specification against `scheme`.
    pub const fn resolve(self, scheme: &ColorScheme) -> Argb {
        match self {
            Self::Role(role) => scheme.color(role),
            Self::Custom(argb) => argb,
        }
    }
}

impl From<ColorRole> for ColorSpec {
    fn from(role: ColorRole) -> Self {
        Self::Role(role)
    }
}

impl From<Argb> for ColorSpec {
    fn from(argb: Argb) -> Self {
        Self::Custom(argb)
    }
}

/// All WinUI 3 semantic color roles for one [`ThemeMode`] and [`AccentPalette`],
/// supporting per-role overrides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColorScheme {
    mode: ThemeMode,
    accent: AccentPalette,
    colors: [Argb; ColorRole::ALL.len()],
}

impl Default for ColorScheme {
    fn default() -> Self {
        Self::baseline(ThemeMode::Light)
    }
}

impl ColorScheme {
    /// Returns the baseline WinUI 3 color scheme for `mode` using [`AccentPalette::DEFAULT`].
    pub const fn baseline(mode: ThemeMode) -> Self {
        let colors = match mode {
            ThemeMode::Light => LIGHT_COLORS,
            ThemeMode::Dark => DARK_COLORS,
            ThemeMode::HighContrast => HIGH_CONTRAST_COLORS,
        };
        Self {
            mode,
            accent: AccentPalette::DEFAULT,
            colors,
        }
    }

    /// Returns the baseline Light color scheme.
    pub const fn light() -> Self {
        Self::baseline(ThemeMode::Light)
    }

    /// Returns the baseline Dark color scheme.
    pub const fn dark() -> Self {
        Self::baseline(ThemeMode::Dark)
    }

    /// Returns the baseline High Contrast (Windows 11 Aquatic) color scheme.
    pub const fn high_contrast() -> Self {
        Self::baseline(ThemeMode::HighContrast)
    }

    /// Builds a color scheme for `mode` projecting a custom 7-step [`AccentPalette`].
    ///
    /// In [`ThemeMode::HighContrast`], semantic roles retain opaque High Contrast system colors
    /// while recording `accent` for reference.
    pub fn with_accent(mode: ThemeMode, accent: AccentPalette) -> Self {
        let mut scheme = Self::baseline(mode);
        scheme.accent = accent;
        scheme.apply_accent(accent);
        scheme
    }

    /// Builds a color scheme for `mode` by deriving a 7-step [`AccentPalette`] from `seed`.
    #[cfg(feature = "system-accent")]
    pub fn from_accent_seed(mode: ThemeMode, seed: Argb) -> Self {
        Self::with_accent(mode, AccentPalette::from_seed(seed))
    }

    /// Builds a [`ThemeMode::HighContrast`] color scheme from a custom [`HighContrastPalette`].
    pub fn high_contrast_with_palette(palette: HighContrastPalette) -> Self {
        use ColorRole::*;
        use HighContrastRole as Hc;

        let mut scheme = Self::high_contrast();
        let w = palette.color(Hc::Window);
        let wt = palette.color(Hc::WindowText);
        let hi = palette.color(Hc::Highlight);
        let hit = palette.color(Hc::HighlightText);
        let bf = palette.color(Hc::ButtonFace);
        let bt = palette.color(Hc::ButtonText);
        let gt = palette.color(Hc::GrayText);
        let hl = palette.color(Hc::Hotlight);

        let mappings = [
            (TextFillPrimary, wt),
            (TextFillSecondary, wt),
            (TextFillTertiary, wt),
            (TextFillDisabled, gt),
            (TextFillInverse, hit),
            (AccentTextFillPrimary, hl),
            (AccentTextFillSecondary, hl),
            (AccentTextFillTertiary, hl),
            (AccentTextFillDisabled, gt),
            (TextOnAccentFillPrimary, hit),
            (TextOnAccentFillSecondary, hit),
            (TextOnAccentFillDisabled, gt),
            (TextOnAccentFillSelectedText, hit),
            (ControlFillDefault, bf),
            (ControlFillSecondary, hi),
            (ControlFillTertiary, hi),
            (ControlFillQuarternary, bf),
            (ControlSolidFillDefault, bf),
            (ControlFillInputActive, w),
            (ControlFillDisabled, bf),
            (ControlFillTransparent, Argb::TRANSPARENT),
            (ControlOnImageFillDefault, bf),
            (ControlOnImageFillSecondary, bf),
            (ControlOnImageFillTertiary, bf),
            (ControlOnImageFillDisabled, bf),
            (SubtleFillTransparent, Argb::TRANSPARENT),
            (SubtleFillSecondary, hi),
            (SubtleFillTertiary, hi),
            (SubtleFillDisabled, Argb::TRANSPARENT),
            (ControlAltFillTransparent, Argb::TRANSPARENT),
            (ControlAltFillSecondary, bf),
            (ControlAltFillTertiary, hi),
            (ControlAltFillQuarternary, hi),
            (ControlAltFillDisabled, bf),
            (ControlStrongFillDefault, bt),
            (ControlStrongFillDisabled, gt),
            (AccentFillDefault, hi),
            (AccentFillSecondary, hi),
            (AccentFillTertiary, hi),
            (AccentFillDisabled, gt),
            (AccentFillSelectedTextBackground, hi),
            (SolidBackgroundFillBase, w),
            (SolidBackgroundFillBaseAlt, w),
            (SolidBackgroundFillSecondary, w),
            (SolidBackgroundFillTertiary, w),
            (SolidBackgroundFillQuarternary, w),
            (SolidBackgroundFillQuinary, w),
            (SolidBackgroundFillSenary, w),
            (LayerFillDefault, w),
            (LayerFillAlt, w),
            (LayerOnAcrylicFillDefault, w),
            (LayerOnThinAcrylicFillDefault, w),
            (LayerOnAccentAcrylicFillDefault, w),
            (LayerOnMicaBaseAltFillDefault, w),
            (LayerOnMicaBaseAltFillSecondary, w),
            (LayerOnMicaBaseAltFillTertiary, w),
            (LayerOnMicaBaseAltFillTransparent, w),
            (CardBackgroundFillDefault, w),
            (CardBackgroundFillDefaultSolid, w),
            (CardBackgroundFillSecondary, w),
            (CardBackgroundFillTertiary, w),
            (CardBackgroundFillOnThinAcrylicDefault, w),
            (CardBackgroundFillOnThinAcrylicSecondary, w),
            (AcrylicBackgroundFillBase, w),
            (AcrylicBackgroundFillDefault, w),
            (AcrylicBackgroundFillBaseFallback, w),
            (AcrylicBackgroundFillDefaultFallback, w),
            (AcrylicInAppFillBase, w),
            (AcrylicInAppFillDefault, w),
            (AcrylicInAppFillBaseFallback, w),
            (AcrylicInAppFillDefaultFallback, w),
            (MicaBackgroundFillBase, w),
            (MicaBackgroundFillBaseAlt, w),
            (SmokeFillDefault, WINUI_REF_HC_SCRIM),
            (ControlStrokeDefault, bt),
            (ControlStrokeSecondary, hi),
            (ControlStrokeOnAccentDefault, hit),
            (ControlStrokeOnAccentSecondary, hit),
            (ControlStrokeOnAccentTertiary, hit),
            (ControlStrokeOnAccentDisabled, gt),
            (ControlStrokeForStrongFillWhenOnImage, bt),
            (ControlStrongStrokeDefault, bt),
            (ControlStrongStrokeDisabled, gt),
            (SurfaceStrokeDefault, wt),
            (SurfaceStrokeFlyout, wt),
            (SurfaceStrokeInverse, wt),
            (CardStrokeDefault, wt),
            (CardStrokeDefaultSolid, wt),
            (DividerStrokeDefault, wt),
            (FocusStrokeOuter, wt),
            (FocusStrokeInner, w),
            (SystemFillSuccess, wt),
            (SystemFillSuccessBackground, w),
            (SystemFillCaution, wt),
            (SystemFillCautionBackground, w),
            (SystemFillCritical, wt),
            (SystemFillCriticalBackground, w),
            (SystemFillAttention, hl),
            (SystemFillAttentionBackground, w),
            (SystemFillNeutral, wt),
            (SystemFillNeutralBackground, w),
            (SystemFillSolidNeutral, wt),
            (SystemFillSolidNeutralBackground, w),
            (SystemFillSolidAttentionBackground, w),
        ];
        for (role, color) in mappings {
            scheme.set_color(role, color);
        }
        scheme
    }

    fn apply_accent(&mut self, accent: AccentPalette) {
        use ColorRole::*;
        match self.mode {
            ThemeMode::Light => {
                self.set_color(AccentFillDefault, accent.dark1);
                self.set_color(AccentFillSecondary, accent.dark1.with_alpha(0xE6));
                self.set_color(AccentFillTertiary, accent.dark1.with_alpha(0xCC));
                self.set_color(AccentFillSelectedTextBackground, accent.base);
                self.set_color(AccentTextFillPrimary, accent.dark2);
                self.set_color(AccentTextFillSecondary, accent.dark3);
                self.set_color(AccentTextFillTertiary, accent.dark1);
                self.set_color(SystemFillAttention, accent.base);
            }
            ThemeMode::Dark => {
                self.set_color(AccentFillDefault, accent.light2);
                self.set_color(AccentFillSecondary, accent.light2.with_alpha(0xE6));
                self.set_color(AccentFillTertiary, accent.light2.with_alpha(0xCC));
                self.set_color(AccentFillSelectedTextBackground, accent.base);
                self.set_color(AccentTextFillPrimary, accent.light3);
                self.set_color(AccentTextFillSecondary, accent.light3);
                self.set_color(AccentTextFillTertiary, accent.light2);
                self.set_color(SystemFillAttention, accent.light2);
            }
            ThemeMode::HighContrast => {
                // High Contrast keeps deterministic SystemColor mappings.
            }
        }
    }

    /// Returns the active [`ThemeMode`].
    pub const fn mode(&self) -> ThemeMode {
        self.mode
    }

    /// Returns `true` when [`Self::mode`] is [`ThemeMode::HighContrast`].
    pub const fn is_high_contrast(&self) -> bool {
        matches!(self.mode, ThemeMode::HighContrast)
    }

    /// Returns the active 7-step [`AccentPalette`].
    pub const fn accent(&self) -> AccentPalette {
        self.accent
    }

    /// Resolves a semantic [`ColorRole`] to its packed [`Argb`] value.
    pub const fn color(&self, role: ColorRole) -> Argb {
        self.colors[role as usize]
    }

    /// Returns a copy of this scheme with `role` overridden to `color`.
    pub const fn with_color(mut self, role: ColorRole, color: Argb) -> Self {
        self.colors[role as usize] = color;
        self
    }

    /// Mutates `role` in place to `color`.
    pub fn set_color(&mut self, role: ColorRole, color: Argb) {
        self.colors[role as usize] = color;
    }

    /// Composites `foreground` over `background` using [`Argb::blend_over`].
    pub fn blend(&self, foreground: ColorRole, background: ColorRole) -> Argb {
        self.color(foreground).blend_over(self.color(background))
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for ColorScheme {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(serde::Serialize)]
        #[serde(rename = "ColorScheme")]
        struct SerializedColorScheme {
            mode: ThemeMode,
            accent: AccentPalette,
            overrides: std::collections::BTreeMap<ColorRole, Argb>,
        }

        let base = Self::with_accent(self.mode, self.accent);
        let mut overrides = std::collections::BTreeMap::new();
        for role in ColorRole::ALL {
            let color = self.colors[role as usize];
            if color != base.color(role) {
                overrides.insert(role, color);
            }
        }
        SerializedColorScheme {
            mode: self.mode,
            accent: self.accent,
            overrides,
        }
        .serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for ColorScheme {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        #[serde(rename = "ColorScheme")]
        struct SerializedColorScheme {
            mode: ThemeMode,
            #[serde(default)]
            accent: AccentPalette,
            #[serde(default)]
            overrides: std::collections::BTreeMap<ColorRole, Argb>,
        }

        let raw = SerializedColorScheme::deserialize(deserializer)?;
        let mut scheme = Self::with_accent(raw.mode, raw.accent);
        for (role, color) in raw.overrides {
            scheme.set_color(role, color);
        }
        Ok(scheme)
    }
}
