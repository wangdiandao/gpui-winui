//! WinUI 3 (Fluent Design System) pure-value tokens and themes.
//!
//! This crate has zero GPUI dependencies. Applications own [`WinUiTheme`] and pass
//! runtime window dimensions, accessibility settings, and platform backdrop capabilities
//! into the rendering layer (`gpui-winui-foundation`).
#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]

mod color;
mod geometry;
mod layout;
mod material;
mod motion;
mod sound;
mod strings;
mod typography;

mod generated {
    use crate::{
        Argb, CornerShape, CubicBezier, DensityMetrics, ElevationBorderSpec, ElevationSpecData,
        OpticalRamp, ShadowLayerSpec, TextStyleSpec, TokenValue,
    };

    include!("generated.rs");
}

pub use color::{
    AccentPalette, Argb, ColorScheme, ColorSpec, HighContrastPalette, HighContrastRole, ThemeMode,
};
pub use generated::ColorRole;
pub use geometry::{
    CornerRadiusRole, CornerShape, Direction, ElevationBorderRole, ElevationBorderSpec,
    ElevationLevel, ElevationSpecData, LogicalEdges, ShadowLayerSpec, non_negative_f32,
};
pub use layout::{Density, DensityMetrics, LayoutPolicy, Spacing, WindowWidthClass};
pub use material::{AcrylicKind, MaterialBackdrop, MaterialContext, MaterialFallback};
pub use motion::{
    CubicBezier, EasingCurve, MotionDuration, MotionPolicy, MotionSpec, PageTransitionKind,
    SpringSpec, ThemeTransitionKind,
};
pub use sound::{
    ElementSoundKind, ElementSoundPlayerState, ElementSpatialAudioMode, SoundSettings,
};
pub use strings::WinUiStrings;
pub use typography::{FontFamilies, OpticalRamp, TextStyleSpec, TypeRole, Typography};

/// Complete WinUI 3 theme configuration consumed by `gpui-winui-foundation`.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct WinUiTheme {
    /// Semantic Light, Dark, or High Contrast color scheme with accent projection.
    pub colors: ColorScheme,
    /// Preferred window backdrop material (`Mica`, `MicaAlt`, `Acrylic`, or `Solid`).
    pub backdrop: MaterialBackdrop,
    /// Windows Type Ramp font stacks and clamped text scale.
    pub typography: Typography,
    /// Fluent motion preferences (reduced motion and page transition kind).
    pub motion: MotionPolicy,
    /// Desktop sizing density (`Standard` or `Compact`) and layout direction (`Ltr` or `Rtl`).
    pub layout: LayoutPolicy,
    /// UI sound and spatial audio policy (defaults to silent on cross-platform desktop).
    #[cfg_attr(feature = "serde", serde(default))]
    pub sound: SoundSettings,
}

impl WinUiTheme {
    /// Creates a baseline WinUI 3 theme for `mode`.
    pub fn new(mode: ThemeMode) -> Self {
        Self {
            colors: ColorScheme::baseline(mode),
            ..Self::default()
        }
    }

    /// Creates the baseline Windows 11 Light theme.
    pub fn light() -> Self {
        Self::new(ThemeMode::Light)
    }

    /// Creates the baseline Windows 11 Dark theme.
    pub fn dark() -> Self {
        Self::new(ThemeMode::Dark)
    }

    /// Creates the baseline Windows 11 High Contrast (Aquatic) theme.
    pub fn high_contrast() -> Self {
        Self::new(ThemeMode::HighContrast)
    }

    /// Creates a theme for `mode` with an explicit 7-step [`AccentPalette`].
    pub fn with_accent(mode: ThemeMode, accent: AccentPalette) -> Self {
        Self {
            colors: ColorScheme::with_accent(mode, accent),
            ..Self::default()
        }
    }

    /// Creates a theme for `mode` deriving the 7-step accent ramp from `seed`.
    #[cfg(feature = "system-accent")]
    pub fn from_accent_seed(mode: ThemeMode, seed: Argb) -> Self {
        Self {
            colors: ColorScheme::from_accent_seed(mode, seed),
            ..Self::default()
        }
    }

    /// Replaces the theme's [`ColorScheme`].
    pub fn colors(mut self, colors: ColorScheme) -> Self {
        self.colors = colors;
        self
    }

    /// Overrides a single [`ColorRole`] in [`Self::colors`].
    pub fn with_color(mut self, role: ColorRole, color: Argb) -> Self {
        self.colors.set_color(role, color);
        self
    }

    /// Replaces the preferred [`MaterialBackdrop`].
    pub fn backdrop(mut self, backdrop: MaterialBackdrop) -> Self {
        self.backdrop = backdrop;
        self
    }

    /// Replaces the theme's [`Typography`] configuration.
    pub fn typography(mut self, typography: Typography) -> Self {
        self.typography = typography;
        self
    }

    /// Sets the clamped text scale (`1.0..=2.0`) in [`Self::typography`].
    pub fn text_scale(mut self, scale: f32) -> Self {
        self.typography = self.typography.with_text_scale(scale);
        self
    }

    /// Replaces the theme's [`MotionPolicy`].
    pub fn motion(mut self, motion: MotionPolicy) -> Self {
        self.motion = motion;
        self
    }

    /// Sets reduced-motion preference in [`Self::motion`].
    pub fn reduced_motion(mut self, reduced: bool) -> Self {
        self.motion.reduced_motion = reduced;
        self
    }

    /// Sets the default [`PageTransitionKind`] in [`Self::motion`].
    pub fn page_transition(mut self, transition: PageTransitionKind) -> Self {
        self.motion.page_transition = transition;
        self
    }

    /// Replaces the theme's [`LayoutPolicy`].
    pub fn layout(mut self, layout: LayoutPolicy) -> Self {
        self.layout = layout;
        self
    }

    /// Sets [`Density`] (`Standard` or `Compact`) in [`Self::layout`].
    pub fn density(mut self, density: Density) -> Self {
        self.layout.density = density;
        self
    }

    /// Sets [`Direction`] (`Ltr` or `Rtl`) in [`Self::layout`].
    pub fn direction(mut self, direction: Direction) -> Self {
        self.layout.direction = direction;
        self
    }

    /// Replaces the theme's [`SoundSettings`].
    pub fn sound(mut self, sound: SoundSettings) -> Self {
        self.sound = sound;
        self
    }

    /// Sets [`ElementSoundPlayerState`] in [`Self::sound`].
    pub fn sound_state(mut self, state: ElementSoundPlayerState) -> Self {
        self.sound.state = state;
        self
    }

    /// Returns the active [`ThemeMode`].
    pub const fn mode(&self) -> ThemeMode {
        self.colors.mode()
    }

    /// Resolves a semantic [`ColorRole`] against [`Self::colors`].
    pub const fn color(&self, role: ColorRole) -> Argb {
        self.colors.color(role)
    }

    /// Resolves [`Self::backdrop`] for the active [`ThemeMode`] and runtime `context`.
    pub const fn resolve_backdrop(&self, context: MaterialContext) -> MaterialFallback {
        self.backdrop.resolve(self.colors.mode(), context)
    }

    /// Resolves a [`TypeRole`] with [`Self::typography`]'s active text scale.
    pub fn type_style(&self, role: TypeRole) -> TextStyleSpec {
        self.typography.style(role)
    }

    /// Resolves an [`ElevationBorderRole`] for the active [`ThemeMode`].
    pub const fn elevation_border(&self, role: ElevationBorderRole) -> ElevationBorderSpec {
        role.spec(self.colors.mode())
    }
}

/// Typed value of a token from `tokens/winui.json`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TokenValue {
    /// A literal packed sRGB color (`winui.ref.*`).
    Color(Argb),
    /// A semantic color role (`winui.sys.color.*`) resolved via [`ColorScheme`].
    ColorRole(ColorRole),
    /// Directional elevation border specs for `[Light, Dark, HighContrast]`.
    ElevationBorder([ElevationBorderSpec; 3]),
    /// A Windows Type Ramp style specification.
    TypeStyle(TextStyleSpec),
    /// A logical corner rounding specification.
    Corners(CornerShape),
    /// A non-negative logical dimension in effective pixels (`epx`).
    Epx(f32),
    /// A WinUI 3 elevation tier specification.
    Elevation(ElevationSpecData),
    /// An animation duration in milliseconds.
    Milliseconds(u16),
    /// A cubic Bézier easing curve.
    Easing(CubicBezier),
    /// Sizing metrics for a [`Density`] mode.
    DensityMetrics(DensityMetrics),
}

/// Looks up an exact, case-sensitive token name from `tokens/winui.json`.
pub fn token(name: &str) -> Option<TokenValue> {
    let index = generated::TOKENS
        .binary_search_by_key(&name, |(name, _)| *name)
        .ok()?;
    Some(generated::TOKENS[index].1)
}
