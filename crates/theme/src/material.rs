use crate::{ColorRole, ThemeMode};

/// Distinguishes WinUI 3 Desktop (background) Acrylic from In-App Acrylic.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AcrylicKind {
    /// Background Acrylic sampling desktop wallpaper behind the window
    /// (`DesktopAcrylicBackdrop` / `AcrylicBackgroundFillColor*`).
    #[default]
    Desktop,
    /// In-App Acrylic sampling content behind a transient pane or overlay within the app
    /// (`AcrylicBrush` / `AcrylicInAppFillColor*`).
    InApp,
}

impl AcrylicKind {
    /// Returns the default translucent tint [`ColorRole`] for this Acrylic kind.
    pub const fn tint_role(self) -> ColorRole {
        match self {
            Self::Desktop => ColorRole::AcrylicBackgroundFillDefault,
            Self::InApp => ColorRole::AcrylicInAppFillDefault,
        }
    }

    /// Returns the base-layer translucent tint [`ColorRole`] for this Acrylic kind.
    pub const fn base_tint_role(self) -> ColorRole {
        match self {
            Self::Desktop => ColorRole::AcrylicBackgroundFillBase,
            Self::InApp => ColorRole::AcrylicInAppFillBase,
        }
    }

    /// Returns the opaque default fallback [`ColorRole`] for this Acrylic kind.
    pub const fn fallback_role(self) -> ColorRole {
        match self {
            Self::Desktop => ColorRole::AcrylicBackgroundFillDefaultFallback,
            Self::InApp => ColorRole::AcrylicInAppFillDefaultFallback,
        }
    }

    /// Returns the opaque base-layer fallback [`ColorRole`] for this Acrylic kind.
    pub const fn base_fallback_role(self) -> ColorRole {
        match self {
            Self::Desktop => ColorRole::AcrylicBackgroundFillBaseFallback,
            Self::InApp => ColorRole::AcrylicInAppFillBaseFallback,
        }
    }

    /// Returns the official WinUI 3 `TintLuminosityOpacity` for default surfaces in `mode`.
    pub const fn luminosity_opacity(self, mode: ThemeMode) -> f32 {
        match mode {
            ThemeMode::Light => 0.85,
            ThemeMode::Dark => 0.96,
            ThemeMode::HighContrast => 1.0,
        }
    }

    /// Returns the official WinUI 3 `TintLuminosityOpacity` for base surfaces in `mode`.
    pub const fn base_luminosity_opacity(self, mode: ThemeMode) -> f32 {
        match mode {
            ThemeMode::Light => 0.90,
            ThemeMode::Dark => 0.96,
            ThemeMode::HighContrast => 1.0,
        }
    }

    /// Resolves a default Acrylic surface of this kind against `mode` and runtime `context`.
    pub const fn resolve(self, mode: ThemeMode, context: MaterialContext) -> MaterialFallback {
        let fallback_fill = self.fallback_role();
        if matches!(mode, ThemeMode::HighContrast) {
            return MaterialFallback::Solid {
                fill: fallback_fill,
                border: Some(ColorRole::SurfaceStrokeFlyout),
            };
        }
        if context.active_window && context.transparency_enabled {
            MaterialFallback::AcrylicSurface {
                tint: self.tint_role(),
                fallback_fill,
                border: ColorRole::SurfaceStrokeFlyout,
                opacity: self.luminosity_opacity(mode),
            }
        } else {
            MaterialFallback::Solid {
                fill: fallback_fill,
                border: Some(ColorRole::SurfaceStrokeFlyout),
            }
        }
    }

    /// Resolves a base-layer Acrylic surface of this kind against `mode` and runtime `context`.
    pub const fn resolve_base(self, mode: ThemeMode, context: MaterialContext) -> MaterialFallback {
        let fallback_fill = self.base_fallback_role();
        if matches!(mode, ThemeMode::HighContrast) {
            return MaterialFallback::Solid {
                fill: fallback_fill,
                border: Some(ColorRole::SurfaceStrokeFlyout),
            };
        }
        if context.active_window && context.transparency_enabled {
            MaterialFallback::AcrylicSurface {
                tint: self.base_tint_role(),
                fallback_fill,
                border: ColorRole::SurfaceStrokeFlyout,
                opacity: self.base_luminosity_opacity(mode),
            }
        } else {
            MaterialFallback::Solid {
                fill: fallback_fill,
                border: Some(ColorRole::SurfaceStrokeFlyout),
            }
        }
    }
}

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
    ///
    /// Use [`AcrylicKind::Desktop`] / [`Self::resolve_desktop_acrylic`] or
    /// [`AcrylicKind::InApp`] / [`Self::resolve_in_app_acrylic`] when distinguishing Desktop
    /// background Acrylic from In-App Acrylic surfaces.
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

    /// Returns the WinUI 3 Mica tint [`ColorRole`] when `self` is [`Self::Mica`] or [`Self::MicaAlt`].
    pub const fn mica_tint_role(self) -> Option<ColorRole> {
        match self {
            Self::Mica => Some(ColorRole::MicaBackgroundFillBase),
            Self::MicaAlt => Some(ColorRole::MicaBackgroundFillBaseAlt),
            Self::Acrylic | Self::Solid => None,
        }
    }

    /// Resolves a default Acrylic surface for `kind` (`Desktop` or `InApp`).
    pub const fn resolve_acrylic(
        kind: AcrylicKind,
        mode: ThemeMode,
        context: MaterialContext,
    ) -> MaterialFallback {
        kind.resolve(mode, context)
    }

    /// Resolves a base-layer Acrylic surface for `kind` (`Desktop` or `InApp`).
    pub const fn resolve_acrylic_base(
        kind: AcrylicKind,
        mode: ThemeMode,
        context: MaterialContext,
    ) -> MaterialFallback {
        kind.resolve_base(mode, context)
    }

    /// Resolves a Desktop Acrylic (`DesktopAcrylicBackdrop` / `AcrylicBackgroundFill*`) surface.
    pub const fn resolve_desktop_acrylic(
        mode: ThemeMode,
        context: MaterialContext,
    ) -> MaterialFallback {
        AcrylicKind::Desktop.resolve(mode, context)
    }

    /// Resolves an In-App Acrylic (`AcrylicBrush` / `AcrylicInAppFill*`) surface.
    pub const fn resolve_in_app_acrylic(
        mode: ThemeMode,
        context: MaterialContext,
    ) -> MaterialFallback {
        AcrylicKind::InApp.resolve(mode, context)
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
            Self::Acrylic => AcrylicKind::Desktop.resolve(mode, context),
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
