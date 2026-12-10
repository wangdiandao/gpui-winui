//! `ThemeShadow` in drop-shadow mode.
//!
//! WinUI 3 draws a `ThemeShadow` as two composition drop shadows, an ambient one
//! and a directional one, whose blur, offset, and opacity follow the caster's
//! `Translation.Z`. The recipe is `GetDropShadowRecipe` in
//! `dxaml/xcp/components/graphics/inc/DropShadowRecipe.h`, and the depths are
//! `ElevationHelper.cpp` (`s_elevationBaseDepth`, `s_elevationIterativeDepth`)
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`).

use gpui::{Bounds, BoxShadow, Pixels, Window, point, px};
use gpui_winui_theme::{CornerRadius, ThemeVariant};

use crate::paint::{corners, hsla};

/// `s_elevationBaseDepth`: the `Translation.Z` of an elevated control such as a
/// flyout, a menu, or a combo box drop-down.
pub const ELEVATION_BASE_DEPTH: f32 = 32.0;
/// `s_elevationIterativeDepth`: the extra `Translation.Z` per level of nesting,
/// such as a cascading submenu.
pub const ELEVATION_ITERATIVE_DEPTH: f32 = 8.0;
/// The `baseElevation` `ContentDialog` passes to `ApplyElevationEffect` under drop shadows.
pub const CONTENT_DIALOG_DEPTH: f32 = 128.0;

/// The `Translation.Z` that `ApplyElevationEffect` gives a control `depth` levels deep.
pub fn elevation_depth(depth: u32) -> f32 {
    ELEVATION_BASE_DEPTH + depth as f32 * ELEVATION_ITERATIVE_DEPTH
}

/// The two drop shadows of a `ThemeShadow`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DropShadowRecipe {
    /// Effective elevation: half of `Translation.Z`, at most 64.
    pub elevation: f32,
    /// Ambient shadow blur radius.
    pub ambient_blur_radius: f32,
    /// Ambient shadow downward offset.
    pub ambient_y_offset: f32,
    /// Ambient shadow opacity.
    pub ambient_opacity: f32,
    /// Directional shadow blur radius.
    pub directional_blur_radius: f32,
    /// Directional shadow downward offset.
    pub directional_y_offset: f32,
    /// Directional shadow opacity.
    pub directional_opacity: f32,
}

impl DropShadowRecipe {
    /// `GetDropShadowRecipe(translationZ, theme)`. High contrast draws no shadow.
    pub fn new(translation_z: f32, variant: ThemeVariant) -> Self {
        let elevation = (translation_z / 2.0).min(64.0);
        let (ambient_blur_radius, ambient_y_offset, ambient_opacity, directional_opacity) =
            if elevation < 2.0 {
                (2.0, 0.0, 0.0, 0.0)
            } else if elevation <= 16.0 {
                // Low elevations have no ambient shadow.
                let directional = match variant {
                    ThemeVariant::Light => (elevation / 100.0 + 0.06).min(0.14),
                    ThemeVariant::Dark => 0.26,
                    ThemeVariant::HighContrast => 0.0,
                };
                (2.0, 0.0, 0.0, directional)
            } else {
                let (ambient, directional) = match variant {
                    ThemeVariant::Light => (0.15, 0.19),
                    ThemeVariant::Dark => (0.37, 0.37),
                    ThemeVariant::HighContrast => (0.0, 0.0),
                };
                (elevation / 3.0, 2.0, ambient, directional)
            };
        Self {
            elevation,
            ambient_blur_radius,
            ambient_y_offset,
            ambient_opacity,
            directional_blur_radius: elevation,
            directional_y_offset: elevation * 0.5,
            directional_opacity,
        }
    }

    /// The shadows as GPUI box shadows. Composition's `BlurRadius` is used as the
    /// box shadow blur radius.
    pub fn box_shadows(&self) -> Vec<BoxShadow> {
        let shadow = |blur: f32, y: f32, opacity: f32| BoxShadow {
            color: hsla(gpui_winui_theme::Color {
                a: (opacity * 255.0) as u8,
                r: 0,
                g: 0,
                b: 0,
            }),
            offset: point(px(0.0), px(y)),
            blur_radius: px(blur),
            spread_radius: px(0.0),
            inset: false,
        };
        [
            (
                self.ambient_blur_radius,
                self.ambient_y_offset,
                self.ambient_opacity,
            ),
            (
                self.directional_blur_radius,
                self.directional_y_offset,
                self.directional_opacity,
            ),
        ]
        .into_iter()
        .filter(|(_, _, opacity)| *opacity > 0.0)
        .map(|(blur, y, opacity)| shadow(blur, y, opacity))
        .collect()
    }
}

/// Paints the `ThemeShadow` of an element with `bounds` and `radius` raised to
/// `translation_z`.
pub fn paint_theme_shadow(
    bounds: Bounds<Pixels>,
    radius: CornerRadius,
    translation_z: f32,
    variant: ThemeVariant,
    window: &mut Window,
) {
    let shadows = DropShadowRecipe::new(translation_z, variant).box_shadows();
    if !shadows.is_empty() {
        window.paint_drop_shadows(bounds, corners(radius), &shadows);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flyouts_cast_only_a_directional_shadow() {
        let light = DropShadowRecipe::new(elevation_depth(0), ThemeVariant::Light);
        assert_eq!(light.elevation, 16.0);
        assert_eq!(light.ambient_opacity, 0.0);
        assert_eq!(light.directional_opacity, 0.14);
        assert_eq!(light.directional_y_offset, 8.0);
        assert_eq!(light.box_shadows().len(), 1);
        let dark = DropShadowRecipe::new(elevation_depth(0), ThemeVariant::Dark);
        assert_eq!(dark.directional_opacity, 0.26);
    }

    #[test]
    fn dialogs_cast_ambient_and_directional_shadows() {
        let recipe = DropShadowRecipe::new(CONTENT_DIALOG_DEPTH, ThemeVariant::Dark);
        assert_eq!(recipe.elevation, 64.0);
        assert_eq!(recipe.ambient_y_offset, 2.0);
        assert_eq!(recipe.directional_blur_radius, 64.0);
        assert_eq!(recipe.box_shadows().len(), 2);
        assert!(
            DropShadowRecipe::new(CONTENT_DIALOG_DEPTH, ThemeVariant::HighContrast)
                .box_shadows()
                .is_empty()
        );
    }
}
