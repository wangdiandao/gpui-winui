//! `SystemBackdropElement`.
//!
//! Hosts a system backdrop (`MicaBackdrop`, `DesktopAcrylicBackdrop`) in a region
//! of a window, clipped to its `CornerRadius`. GPUI cannot draw a system backdrop
//! inside a window, so the element draws the backdrop's fallback color, as the
//! backdrop controllers do when the material is unavailable: `MicaController`
//! falls back to `SolidBackgroundFillColorBase` (`BaseAlt` for `MicaKind.BaseAlt`),
//! and `DesktopAcrylicController` to the fallback of
//! `AcrylicBackgroundFillColorBaseBrush` (microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`).

use gpui::{
    App, IntoElement, ParentElement, Refineable as _, RenderOnce, StyleRefinement, Styled, Window,
    div,
};
use gpui_winui_core::{
    SystemBackdrop,
    paint::{BackgroundSizing, Chrome},
    theme,
};
use gpui_winui_theme::{Brush, Color, CornerRadius, ResourceKey, Thickness, keys};

use crate::common::presenter::chrome_layer;

/// A XAML `SystemBackdropElement`: a region that shows a system backdrop material.
#[derive(IntoElement)]
pub struct SystemBackdropElement {
    style: StyleRefinement,
    backdrop: SystemBackdrop,
    corner_radius: CornerRadius,
}

impl SystemBackdropElement {
    /// An element hosting `backdrop` (`SystemBackdrop`).
    pub fn new(backdrop: SystemBackdrop) -> Self {
        Self {
            style: StyleRefinement::default(),
            backdrop,
            corner_radius: CornerRadius::default(),
        }
    }

    /// `CornerRadius`.
    pub fn corner_radius(mut self, radius: CornerRadius) -> Self {
        self.corner_radius = radius;
        self
    }

    /// The resource whose color stands in for `backdrop`, if any.
    pub fn fallback_key(backdrop: SystemBackdrop) -> Option<ResourceKey> {
        match backdrop {
            SystemBackdrop::Mica => Some(keys::SOLID_BACKGROUND_FILL_COLOR_BASE_BRUSH),
            SystemBackdrop::MicaAlt => Some(keys::SOLID_BACKGROUND_FILL_COLOR_BASE_ALT_BRUSH),
            SystemBackdrop::DesktopAcrylic => Some(keys::ACRYLIC_BACKGROUND_FILL_COLOR_BASE_BRUSH),
            SystemBackdrop::None => None,
        }
    }
}

impl Styled for SystemBackdropElement {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for SystemBackdropElement {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx);
        let background = Self::fallback_key(self.backdrop)
            .map_or(Brush::Solid(Color::TRANSPARENT), |key| {
                Brush::Solid(theme.color(key))
            });
        let mut element = div().relative().child(chrome_layer(Chrome {
            background,
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: Brush::Solid(Color::TRANSPARENT),
            border_thickness: Thickness::default(),
            corner_radius: self.corner_radius,
        }));
        element.style().refine(&self.style);
        element
    }
}
