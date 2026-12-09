//! Values WinUI reads from the operating system rather than from XAML.

use crate::Color;

/// The system accent color and its six shades
/// (`SystemAccentColor`, `SystemAccentColorLight1`–`3`, `SystemAccentColorDark1`–`3`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AccentColors {
    /// `SystemAccentColor`.
    pub accent: Color,
    /// `SystemAccentColorLight1`.
    pub light1: Color,
    /// `SystemAccentColorLight2`.
    pub light2: Color,
    /// `SystemAccentColorLight3`.
    pub light3: Color,
    /// `SystemAccentColorDark1`.
    pub dark1: Color,
    /// `SystemAccentColorDark2`.
    pub dark2: Color,
    /// `SystemAccentColorDark3`.
    pub dark3: Color,
}

impl Default for AccentColors {
    /// The Windows 11 default accent palette (blue, `#0078D4`).
    fn default() -> Self {
        Self {
            accent: Color::from_argb(0xFF00_78D4),
            light1: Color::from_argb(0xFF00_91F8),
            light2: Color::from_argb(0xFF4C_C2FF),
            light3: Color::from_argb(0xFF99_EBFF),
            dark1: Color::from_argb(0xFF00_5FB8),
            dark2: Color::from_argb(0xFF00_3E92),
            dark3: Color::from_argb(0xFF00_1A68),
        }
    }
}

/// The colors of the active Windows contrast theme (the `SystemColor*Color` resources).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HighContrastColors {
    /// `SystemColorButtonFaceColor`.
    pub button_face: Color,
    /// `SystemColorButtonTextColor`.
    pub button_text: Color,
    /// `SystemColorGrayTextColor`.
    pub gray_text: Color,
    /// `SystemColorHighlightColor`.
    pub highlight: Color,
    /// `SystemColorHighlightTextColor`.
    pub highlight_text: Color,
    /// `SystemColorHotlightColor`.
    pub hotlight: Color,
    /// `SystemColorWindowColor`.
    pub window: Color,
    /// `SystemColorWindowTextColor`.
    pub window_text: Color,
}

impl Default for HighContrastColors {
    /// The Windows 11 "Aquatic" contrast theme (`hcblack.theme`).
    fn default() -> Self {
        Self {
            button_face: Color::from_argb(0xFF20_2020),
            button_text: Color::from_argb(0xFFFF_FFFF),
            gray_text: Color::from_argb(0xFFA6_A6A6),
            highlight: Color::from_argb(0xFF8E_E3F0),
            highlight_text: Color::from_argb(0xFF26_3B50),
            hotlight: Color::from_argb(0xFF75_E9FC),
            window: Color::from_argb(0xFF20_2020),
            window_text: Color::from_argb(0xFFFF_FFFF),
        }
    }
}

/// All system-provided inputs to resource resolution.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SystemInputs {
    /// Accent colors.
    pub accent: AccentColors,
    /// Contrast theme colors.
    pub high_contrast: HighContrastColors,
}

impl SystemInputs {
    /// Returns the system value for a key WinUI resolves from the system.
    pub(crate) fn color(&self, key: &str) -> Option<Color> {
        let accent = &self.accent;
        let hc = &self.high_contrast;
        Some(match key {
            "SystemAccentColor" => accent.accent,
            "SystemAccentColorLight1" => accent.light1,
            "SystemAccentColorLight2" => accent.light2,
            "SystemAccentColorLight3" => accent.light3,
            "SystemAccentColorDark1" => accent.dark1,
            "SystemAccentColorDark2" => accent.dark2,
            "SystemAccentColorDark3" => accent.dark3,
            "SystemColorButtonFaceColor" => hc.button_face,
            "SystemColorButtonTextColor" => hc.button_text,
            "SystemColorGrayTextColor" => hc.gray_text,
            "SystemColorHighlightColor" => hc.highlight,
            "SystemColorHighlightTextColor" => hc.highlight_text,
            "SystemColorHotlightColor" => hc.hotlight,
            "SystemColorWindowColor" => hc.window,
            "SystemColorWindowTextColor" => hc.window_text,
            _ => return None,
        })
    }
}
