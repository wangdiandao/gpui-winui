use std::sync::{Arc, LazyLock};

use crate::generated::TYPE_STYLES;

/// Optical sizing category for `Segoe UI Variable`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum OpticalRamp {
    /// Small caption and micro-label optical axis (`<= 12 epx`).
    Caption,
    /// Standard body copy optical axis (`14..=18 epx`).
    Text,
    /// Large heading and hero display optical axis (`>= 20 epx`).
    Display,
}

/// The nine official Windows Type Ramp text roles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TypeRole {
    /// `CaptionTextBlockStyle` (`12 / 16 epx`, Regular 400).
    Caption,
    /// `BodyTextBlockStyle` (`14 / 20 epx`, Regular 400).
    Body,
    /// `BodyStrongTextBlockStyle` (`14 / 20 epx`, SemiBold 600).
    BodyStrong,
    /// `BodyLargeTextBlockStyle` (`18 / 24 epx`, Regular 400).
    BodyLarge,
    /// `BodyLargeStrongTextBlockStyle` (`18 / 24 epx`, SemiBold 600).
    BodyLargeStrong,
    /// `SubtitleTextBlockStyle` (`20 / 28 epx`, SemiBold 600).
    Subtitle,
    /// `TitleTextBlockStyle` (`28 / 36 epx`, SemiBold 600).
    Title,
    /// `TitleLargeTextBlockStyle` (`40 / 52 epx`, SemiBold 600).
    TitleLarge,
    /// `DisplayTextBlockStyle` (`68 / 92 epx`, SemiBold 600).
    Display,
}

impl TypeRole {
    /// All nine Windows Type Ramp roles in ascending scale order.
    pub const ALL: [Self; 9] = [
        Self::Caption,
        Self::Body,
        Self::BodyStrong,
        Self::BodyLarge,
        Self::BodyLargeStrong,
        Self::Subtitle,
        Self::Title,
        Self::TitleLarge,
        Self::Display,
    ];

    /// Returns the unscaled [`TextStyleSpec`] for this role.
    pub const fn style(self) -> TextStyleSpec {
        TYPE_STYLES[self as usize]
    }
}

/// Typographic metrics in effective pixels (`epx`).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TextStyleSpec {
    /// Font size in effective pixels (`epx`).
    pub size: f32,
    /// Line height in effective pixels (`epx`).
    pub line_height: f32,
    /// Numeric font weight (`400` Regular, `600` SemiBold).
    pub weight: u16,
    /// Optical sizing ramp for `Segoe UI Variable`.
    pub optical: OpticalRamp,
}

/// Shared primary font family and ordered fallback chain.
///
/// Uses `Arc<str>` / `Arc<[Arc<str>]>` so cloning [`crate::WinUiTheme`] does not allocate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontFamilies {
    /// Preferred primary font family name.
    pub primary: Arc<str>,
    /// Ordered fallback font family names tried when [`Self::primary`] is unavailable.
    pub fallback: Arc<[Arc<str>]>,
}

impl FontFamilies {
    /// Creates a font family stack from a primary family and ordered fallbacks.
    pub fn new(
        primary: impl Into<Arc<str>>,
        fallback: impl IntoIterator<Item = impl Into<Arc<str>>>,
    ) -> Self {
        Self {
            primary: primary.into(),
            fallback: fallback.into_iter().map(Into::into).collect(),
        }
    }

    /// Returns the default Windows 11 UI font stack (`Segoe UI Variable` with CJK & cross-platform fallbacks).
    pub fn ui_default() -> Self {
        static UI_DEFAULT: LazyLock<FontFamilies> = LazyLock::new(|| {
            FontFamilies::new(
                "Segoe UI Variable",
                [
                    "Segoe UI",
                    "Segoe UI Emoji",
                    "Microsoft YaHei UI",
                    "SF Pro Text",
                    "PingFang SC",
                    "Noto Sans",
                    "Noto Sans CJK SC",
                ],
            )
        });
        UI_DEFAULT.clone()
    }

    /// Returns the default Windows 11 monospace font stack (`Cascadia Mono` with cross-platform fallbacks).
    pub fn monospace_default() -> Self {
        static MONO_DEFAULT: LazyLock<FontFamilies> = LazyLock::new(|| {
            FontFamilies::new("Cascadia Mono", ["Consolas", "SF Mono", "Noto Sans Mono"])
        });
        MONO_DEFAULT.clone()
    }

    /// Replaces the preferred primary font family name.
    pub fn with_primary(mut self, primary: impl Into<Arc<str>>) -> Self {
        self.primary = primary.into();
        self
    }

    /// Replaces the ordered fallback font family names.
    pub fn with_fallback(
        mut self,
        fallback: impl IntoIterator<Item = impl Into<Arc<str>>>,
    ) -> Self {
        self.fallback = fallback.into_iter().map(Into::into).collect();
        self
    }
}

impl Default for FontFamilies {
    fn default() -> Self {
        Self::ui_default()
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for FontFamilies {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(serde::Serialize)]
        #[serde(rename = "FontFamilies")]
        struct SerializedFontFamilies<'a> {
            primary: &'a str,
            fallback: Vec<&'a str>,
        }

        SerializedFontFamilies {
            primary: self.primary.as_ref(),
            fallback: self.fallback.iter().map(Arc::as_ref).collect(),
        }
        .serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for FontFamilies {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        #[serde(rename = "FontFamilies")]
        struct SerializedFontFamilies {
            primary: String,
            fallback: Vec<String>,
        }

        let raw = SerializedFontFamilies::deserialize(deserializer)?;
        Ok(Self::new(raw.primary, raw.fallback))
    }
}

/// WinUI 3 typography configuration: UI and monospace font stacks plus clamped text scaling.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Typography {
    /// UI font family stack (defaults to `Segoe UI Variable` fallback chain).
    pub ui: FontFamilies,
    /// Monospace font family stack (defaults to `Cascadia Mono` fallback chain).
    pub mono: FontFamilies,
    #[cfg_attr(
        feature = "serde",
        serde(
            default = "default_text_scale",
            deserialize_with = "deserialize_text_scale"
        )
    )]
    text_scale: f32,
}

impl Default for Typography {
    fn default() -> Self {
        Self {
            ui: FontFamilies::ui_default(),
            mono: FontFamilies::monospace_default(),
            text_scale: default_text_scale(),
        }
    }
}

impl Typography {
    /// Sets the active text scale multiplier, clamped to `1.0..=2.0` (`NaN` falls back to `1.0`).
    pub fn with_text_scale(mut self, scale: f32) -> Self {
        self.text_scale = normalize_text_scale(scale);
        self
    }

    /// Replaces the UI font family stack.
    pub fn with_ui_fonts(mut self, ui: FontFamilies) -> Self {
        self.ui = ui;
        self
    }

    /// Replaces the monospace font family stack.
    pub fn with_mono_fonts(mut self, mono: FontFamilies) -> Self {
        self.mono = mono;
        self
    }

    /// Returns the active text scale multiplier in `1.0..=2.0`.
    pub const fn text_scale(&self) -> f32 {
        self.text_scale
    }

    /// Resolves a [`TypeRole`] with [`Self::text_scale`] applied proportionally to size and line height.
    pub fn style(&self, role: TypeRole) -> TextStyleSpec {
        self.scale_style(role.style())
    }

    /// Scales an unscaled [`TextStyleSpec`] proportionally by [`Self::text_scale`].
    pub fn scale_style(&self, style: TextStyleSpec) -> TextStyleSpec {
        let size = style.size * self.text_scale;
        let line_height = style.line_height * self.text_scale;
        if size.is_finite() && line_height.is_finite() && size > 0.0 && line_height > 0.0 {
            TextStyleSpec {
                size,
                line_height,
                ..style
            }
        } else {
            style
        }
    }
}

fn default_text_scale() -> f32 {
    1.0
}

fn normalize_text_scale(scale: f32) -> f32 {
    if scale.is_nan() {
        default_text_scale()
    } else {
        scale.clamp(1.0, 2.0)
    }
}

#[cfg(feature = "serde")]
fn deserialize_text_scale<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<f32, D::Error> {
    <f32 as serde::Deserialize>::deserialize(deserializer).map(normalize_text_scale)
}
