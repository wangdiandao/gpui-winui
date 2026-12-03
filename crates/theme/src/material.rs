use crate::{ColorRole, ThemeMode};

/// Preferred WinUI 3 backdrop material for windows or transient surfaces.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MaterialBackdrop {
    /// Windows 11 Mica wallpaper-tinted opaque backdrop for primary windows (default).
    #[default]
    Mica,
    /// Windows 11 Mica Alt backdrop for tabbed windows (`TabView` in `TitleBar`).
    MicaAlt,
    /// Frosted translucent Acrylic material for transient overlays (`Flyout`, `MenuFlyout`, `ToolTip`).
    Acrylic,
    /// Solid tinted surface using `SolidBackgroundFillBase`.
    Solid,
}

/// Runtime platform/window conditions that determine whether a native material or solid fallback renders.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MaterialContext {
    /// Whether the host window currently has focus / is active.
    pub active_window: bool,
    /// Whether system transparency effects are enabled by the user.
    pub transparency_enabled: bool,
    /// Whether the host platform/compositor supports native DWM Mica/Acrylic backdrops.
    pub native_backdrop_supported: bool,
}

impl Default for MaterialContext {
    fn default() -> Self {
        Self::active_native()
    }
}

impl MaterialContext {
    /// Active window with transparency and native DWM backdrop support enabled.
    pub const fn active_native() -> Self {
        Self {
            active_window: true,
            transparency_enabled: true,
            native_backdrop_supported: true,
        }
    }

    /// Cross-platform or unsupported-compositor context where solid fallbacks are always used.
    pub const fn fallback_only() -> Self {
        Self {
            active_window: true,
            transparency_enabled: true,
            native_backdrop_supported: false,
        }
    }

    /// Inactive window state (Mica/MicaAlt/Acrylic fall back to official solid tokens).
    pub const fn inactive() -> Self {
        Self {
            active_window: false,
            transparency_enabled: true,
            native_backdrop_supported: true,
        }
    }
}

/// Resolved rendering directive produced from [`MaterialBackdrop`], [`ThemeMode`], and [`MaterialContext`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MaterialFallback {
    /// Request a native Windows DWM backdrop with a guaranteed solid fallback role underneath.
    NativeDwm {
        /// Requested native backdrop (`Mica` or `MicaAlt`).
        backdrop: MaterialBackdrop,
        /// Solid fallback role rendered when DWM backdrop is unavailable.
        fallback_fill: ColorRole,
    },
    /// Render a translucent frosted Acrylic surface with a border and solid fallback role.
    AcrylicSurface {
        /// Base tinted fill role.
        tint: ColorRole,
        /// Solid fallback role when transparency is unavailable.
        fallback_fill: ColorRole,
        /// Flyout/overlay stroke role (`SurfaceStrokeFlyout`).
        border: ColorRole,
        /// Luminosity tint opacity in `0.0..=1.0`.
        opacity: f32,
    },
    /// Render an opaque solid WinUI fallback surface.
    Solid {
        /// Opaque fill role (`SolidBackgroundFillBase`, `SolidBackgroundFillBaseAlt`, or Acrylic fallback).
        fill: ColorRole,
        /// Optional border role (always present in High Contrast or transient overlays).
        border: Option<ColorRole>,
    },
    /// Modal dialog backdrop scrim (`SmokeFillDefault`).
    SmokeScrim {
        /// Scrim fill role (`SmokeFillDefault`).
        fill: ColorRole,
        /// Explicit high-contrast frame border when [`ThemeMode::HighContrast`] is active.
        high_contrast_border: Option<ColorRole>,
    },
}

impl MaterialBackdrop {
    /// Returns the official WinUI 3 solid fallback [`ColorRole`] for this material.
    pub const fn fallback_role(self) -> ColorRole {
        match self {
            Self::Mica | Self::Solid => ColorRole::SolidBackgroundFillBase,
            Self::MicaAlt => ColorRole::SolidBackgroundFillBaseAlt,
            Self::Acrylic => ColorRole::AcrylicBackgroundFillDefaultFallback,
        }
    }

    /// Resolves this material preference against `mode` and runtime `context`.
    ///
    /// Follows WinUI 3 fallback precedence:
    /// 1. [`ThemeMode::HighContrast`] always resolves to opaque [`MaterialFallback::Solid`].
    /// 2. Inactive windows or disabled system transparency fall back to official solid tokens.
    /// 3. Non-Windows / unsupported compositors fall back to solid tokens for `Mica`/`MicaAlt`.
    /// 4. Active `Acrylic` with transparency enabled resolves to [`MaterialFallback::AcrylicSurface`].
    pub const fn resolve(self, mode: ThemeMode, context: MaterialContext) -> MaterialFallback {
        let fallback_fill = self.fallback_role();

        if matches!(mode, ThemeMode::HighContrast) {
            let border = match self {
                Self::Acrylic => Some(ColorRole::SurfaceStrokeFlyout),
                Self::Mica | Self::MicaAlt | Self::Solid => Some(ColorRole::SurfaceStrokeDefault),
            };
            return MaterialFallback::Solid {
                fill: fallback_fill,
                border,
            };
        }

        match self {
            Self::Solid => MaterialFallback::Solid {
                fill: fallback_fill,
                border: None,
            },
            Self::Mica | Self::MicaAlt => {
                if context.active_window
                    && context.transparency_enabled
                    && context.native_backdrop_supported
                {
                    MaterialFallback::NativeDwm {
                        backdrop: self,
                        fallback_fill,
                    }
                } else {
                    MaterialFallback::Solid {
                        fill: fallback_fill,
                        border: None,
                    }
                }
            }
            Self::Acrylic => {
                if context.active_window && context.transparency_enabled {
                    let opacity = match mode {
                        ThemeMode::Light => 0.85,
                        ThemeMode::Dark => 0.90,
                        ThemeMode::HighContrast => 1.0,
                    };
                    MaterialFallback::AcrylicSurface {
                        tint: ColorRole::AcrylicInAppFillDefaultFallback,
                        fallback_fill,
                        border: ColorRole::SurfaceStrokeFlyout,
                        opacity,
                    }
                } else {
                    MaterialFallback::Solid {
                        fill: fallback_fill,
                        border: Some(ColorRole::SurfaceStrokeFlyout),
                    }
                }
            }
        }
    }

    /// Resolves the modal `Smoke` scrim behind `ContentDialog` for `mode`.
    pub const fn resolve_smoke(mode: ThemeMode) -> MaterialFallback {
        match mode {
            ThemeMode::Light | ThemeMode::Dark => MaterialFallback::SmokeScrim {
                fill: ColorRole::SmokeFillDefault,
                high_contrast_border: None,
            },
            ThemeMode::HighContrast => MaterialFallback::SmokeScrim {
                fill: ColorRole::SmokeFillDefault,
                high_contrast_border: Some(ColorRole::SurfaceStrokeDefault),
            },
        }
    }
}
