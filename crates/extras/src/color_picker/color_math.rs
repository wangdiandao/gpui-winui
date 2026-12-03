//! HSV / RGB / Hex color conversion helpers for WinUI 3 [`super::ColorPicker`].

use gpui_winui_theme::Argb;

/// Hue-Saturation-Value representation used by the 2D color spectrum and HSV channel inputs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hsv {
    /// Hue angle in degrees (`0.0..=360.0`).
    pub h: f32,
    /// Saturation in `0.0..=1.0`.
    pub s: f32,
    /// Value (brightness) in `0.0..=1.0`.
    pub v: f32,
}

impl Hsv {
    /// Creates a clamped [`Hsv`] triple.
    pub fn new(h: f32, s: f32, v: f32) -> Self {
        Self {
            h: h.rem_euclid(360.0),
            s: s.clamp(0.0, 1.0),
            v: v.clamp(0.0, 1.0),
        }
    }
}

/// Converts packed sRGB [`Argb`] into [`Hsv`].
pub fn argb_to_hsv(color: Argb) -> Hsv {
    let r = f32::from(color.red()) / 255.0;
    let g = f32::from(color.green()) / 255.0;
    let b = f32::from(color.blue()) / 255.0;

    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;

    let h = if delta <= f32::EPSILON {
        0.0
    } else if (max - r).abs() <= f32::EPSILON {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if (max - g).abs() <= f32::EPSILON {
        60.0 * (((b - r) / delta) + 2.0)
    } else {
        60.0 * (((r - g) / delta) + 4.0)
    };

    let s = if max <= f32::EPSILON {
        0.0
    } else {
        delta / max
    };
    Hsv {
        h: h.clamp(0.0, 360.0),
        s: s.clamp(0.0, 1.0),
        v: max.clamp(0.0, 1.0),
    }
}

/// Converts [`Hsv`] and an 8-bit `alpha` channel into packed sRGB [`Argb`].
pub fn hsv_to_argb(hsv: Hsv, alpha: u8) -> Argb {
    let h = hsv.h.rem_euclid(360.0);
    let s = hsv.s.clamp(0.0, 1.0);
    let v = hsv.v.clamp(0.0, 1.0);

    let c = v * s;
    let x = c * (1.0 - (((h / 60.0) % 2.0) - 1.0).abs());
    let m = v - c;

    let (r1, g1, b1) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };

    let to_u8 = |val: f32| ((val + m).clamp(0.0, 1.0) * 255.0).round() as u8;
    Argb::from_rgba(to_u8(r1), to_u8(g1), to_u8(b1), alpha)
}

/// Formats `color` as `#RRGGBB` (when `!include_alpha`) or `#AARRGGBB` (WinUI 3 convention).
pub fn format_hex(color: Argb, include_alpha: bool) -> String {
    if include_alpha {
        format!(
            "#{:02X}{:02X}{:02X}{:02X}",
            color.alpha(),
            color.red(),
            color.green(),
            color.blue()
        )
    } else {
        format!(
            "#{:02X}{:02X}{:02X}",
            color.red(),
            color.green(),
            color.blue()
        )
    }
}

/// Parses `#RGB`, `#RRGGBB`, or `#AARRGGBB` (with or without leading `#`) into [`Argb`].
pub fn parse_hex(input: &str, default_alpha: u8, alpha_enabled: bool) -> Option<Argb> {
    let trimmed = input.trim().strip_prefix('#').unwrap_or(input.trim());
    if !trimmed.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    match trimmed.len() {
        3 => {
            let r = u8::from_str_radix(&trimmed[0..1], 16).ok()? * 17;
            let g = u8::from_str_radix(&trimmed[1..2], 16).ok()? * 17;
            let b = u8::from_str_radix(&trimmed[2..3], 16).ok()? * 17;
            Some(Argb::from_rgba(
                r,
                g,
                b,
                if alpha_enabled { default_alpha } else { 255 },
            ))
        }
        6 => {
            let r = u8::from_str_radix(&trimmed[0..2], 16).ok()?;
            let g = u8::from_str_radix(&trimmed[2..4], 16).ok()?;
            let b = u8::from_str_radix(&trimmed[4..6], 16).ok()?;
            Some(Argb::from_rgba(
                r,
                g,
                b,
                if alpha_enabled { default_alpha } else { 255 },
            ))
        }
        8 => {
            let a = u8::from_str_radix(&trimmed[0..2], 16).ok()?;
            let r = u8::from_str_radix(&trimmed[2..4], 16).ok()?;
            let g = u8::from_str_radix(&trimmed[4..6], 16).ok()?;
            let b = u8::from_str_radix(&trimmed[6..8], 16).ok()?;
            Some(Argb::from_rgba(
                r,
                g,
                b,
                if alpha_enabled { a } else { 255 },
            ))
        }
        _ => None,
    }
}
