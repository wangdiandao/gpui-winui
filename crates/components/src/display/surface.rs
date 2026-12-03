use gpui::{AnyElement, App, IntoElement, ParentElement, Pixels, RenderOnce, Styled, Window, div};
use gpui_winui_foundation::{
    ColorRole, CornerRadiusRole, ElevationLevel, MaterialSurface, current_winui_theme,
    elevation_shadows, resolve_color_role,
};

/// Visual layering role for a WinUI 3 [`Surface`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SurfaceKind {
    /// Root window backdrop honoring Mica/MicaAlt or official solid fallback.
    WindowBackdrop,
    /// Content layer (`LayerFillDefault`, `CardStrokeDefault`, `OverlayCornerRadius`).
    #[default]
    Layer,
    /// Content layer over a `MicaAlt` backdrop (`LayerOnMicaBaseAltFillDefault`, `CardStrokeDefault`, `OverlayCornerRadius`).
    LayerOnMicaAlt,
    /// Content layer over an Acrylic surface (`LayerOnAcrylicFillDefault`, `CardStrokeDefault`, `OverlayCornerRadius`).
    LayerOnAcrylic,
    /// Translucent card container (`CardBackgroundFillDefault`, `CardStrokeDefault`, `OverlayCornerRadius`).
    Card,
    /// Opaque solid card container (`CardBackgroundFillDefaultSolid`, `CardStrokeDefaultSolid`, `OverlayCornerRadius`).
    CardSolid,
    /// Elevated Desktop Acrylic flyout/overlay container (`AcrylicBackgroundFillDefault`, `SurfaceStrokeFlyout`, `ElevationLevel::Flyout`).
    Acrylic,
    /// Elevated In-App Acrylic container (`AcrylicInAppFillDefault`, `SurfaceStrokeFlyout`, `ElevationLevel::Flyout`).
    InAppAcrylic,
}

/// Themed WinUI 3 surface container implementing Fluent layering, borders, and elevation shadows.
#[derive(IntoElement)]
pub struct Surface {
    kind: SurfaceKind,
    elevation: Option<ElevationLevel>,
    corner_radius: Option<CornerRadiusRole>,
    padding: Option<Pixels>,
    children: Vec<AnyElement>,
}

impl Surface {
    /// Creates a [`Surface`] with the given [`SurfaceKind`].
    pub fn new(kind: SurfaceKind) -> Self {
        Self {
            kind,
            elevation: None,
            corner_radius: None,
            padding: None,
            children: Vec::new(),
        }
    }

    /// Creates a root window backdrop surface (`Mica`/`MicaAlt` or solid fallback).
    pub fn window_backdrop() -> Self {
        Self::new(SurfaceKind::WindowBackdrop)
    }

    /// Creates a WinUI 3 content layer surface (`LayerFillDefault`).
    pub fn layer() -> Self {
        Self::new(SurfaceKind::Layer)
    }

    /// Creates a WinUI 3 content layer over a `MicaAlt` backdrop (`LayerOnMicaBaseAltFillDefault`).
    pub fn layer_on_mica_alt() -> Self {
        Self::new(SurfaceKind::LayerOnMicaAlt)
    }

    /// Creates a WinUI 3 content layer over an Acrylic surface (`LayerOnAcrylicFillDefault`).
    pub fn layer_on_acrylic() -> Self {
        Self::new(SurfaceKind::LayerOnAcrylic)
    }

    /// Creates a WinUI 3 translucent card surface (`CardBackgroundFillDefault`).
    pub fn card() -> Self {
        Self::new(SurfaceKind::Card)
    }

    /// Creates an opaque WinUI 3 solid card surface (`CardBackgroundFillDefaultSolid`).
    pub fn card_solid() -> Self {
        Self::new(SurfaceKind::CardSolid)
    }

    /// Creates an elevated Desktop Acrylic surface (`AcrylicBackgroundFillDefault`).
    pub fn acrylic() -> Self {
        Self::new(SurfaceKind::Acrylic)
    }

    /// Creates an elevated Desktop Acrylic surface (`AcrylicBackgroundFillDefault`).
    pub fn desktop_acrylic() -> Self {
        Self::new(SurfaceKind::Acrylic)
    }

    /// Creates an elevated In-App Acrylic surface (`AcrylicInAppFillDefault`).
    pub fn in_app_acrylic() -> Self {
        Self::new(SurfaceKind::InAppAcrylic)
    }

    /// Overrides the [`ElevationLevel`] shadow tier.
    pub fn elevation(mut self, level: ElevationLevel) -> Self {
        self.elevation = Some(level);
        self
    }

    /// Overrides the [`CornerRadiusRole`].
    pub fn corner_radius(mut self, role: CornerRadiusRole) -> Self {
        self.corner_radius = Some(role);
        self
    }

    /// Sets uniform padding on all four edges.
    pub fn padding(mut self, padding: impl Into<Pixels>) -> Self {
        self.padding = Some(padding.into());
        self
    }
}

impl ParentElement for Surface {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Surface {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let mut container =
            div().text_color(resolve_color_role(ColorRole::TextFillPrimary, &theme));
        container = match self.kind {
            SurfaceKind::WindowBackdrop => {
                MaterialSurface::window_root(container.size_full(), &theme, window)
            }
            SurfaceKind::Layer => MaterialSurface::layer(container, &theme),
            SurfaceKind::LayerOnMicaAlt => MaterialSurface::layer_on_mica_alt(container, &theme),
            SurfaceKind::LayerOnAcrylic => MaterialSurface::layer_on_acrylic(container, &theme),
            SurfaceKind::Card => MaterialSurface::card(container, &theme),
            SurfaceKind::CardSolid => MaterialSurface::card_solid(container, &theme),
            SurfaceKind::Acrylic => MaterialSurface::desktop_acrylic(container, &theme, window),
            SurfaceKind::InAppAcrylic => MaterialSurface::in_app_acrylic(container, &theme, window),
        };
        if let Some(level) = self.elevation {
            container = container.shadow(elevation_shadows(level, theme.mode()));
        }
        if let Some(role) = self.corner_radius {
            container = container.rounded(MaterialSurface::corner_radius_pixels(role));
        }
        if let Some(padding) = self.padding {
            container = container.p(padding);
        }
        container.children(self.children)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Context, Render, TestAppContext, WindowOptions, px};
    use gpui_winui_foundation::{WinUiRoot, WinUiTheme, test::TestWindowExt as _};

    use super::*;

    #[test]
    fn surface_constructors_map_to_expected_kinds() {
        assert_eq!(Surface::window_backdrop().kind, SurfaceKind::WindowBackdrop);
        assert_eq!(Surface::layer().kind, SurfaceKind::Layer);
        assert_eq!(
            Surface::layer_on_mica_alt().kind,
            SurfaceKind::LayerOnMicaAlt
        );
        assert_eq!(
            Surface::layer_on_acrylic().kind,
            SurfaceKind::LayerOnAcrylic
        );
        assert_eq!(Surface::card().kind, SurfaceKind::Card);
        assert_eq!(Surface::card_solid().kind, SurfaceKind::CardSolid);
        assert_eq!(Surface::acrylic().kind, SurfaceKind::Acrylic);
        assert_eq!(Surface::desktop_acrylic().kind, SurfaceKind::Acrylic);
        assert_eq!(Surface::in_app_acrylic().kind, SurfaceKind::InAppAcrylic);
    }

    struct SurfaceShowcase;

    impl Render for SurfaceShowcase {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            Surface::window_backdrop().child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(Surface::layer().padding(px(8.0)))
                    .child(Surface::layer_on_mica_alt().padding(px(8.0)))
                    .child(Surface::layer_on_acrylic().padding(px(8.0)))
                    .child(Surface::card().padding(px(8.0)))
                    .child(Surface::card_solid().padding(px(8.0)))
                    .child(Surface::desktop_acrylic().padding(px(8.0)))
                    .child(Surface::in_app_acrylic().padding(px(8.0))),
            )
        }
    }

    #[gpui::test]
    fn surface_variants_render_headlessly(cx: &mut TestAppContext) {
        cx.update(|cx| WinUiRoot::init(WinUiTheme::dark(), cx));
        let handle = cx
            .update(|cx| {
                WinUiRoot::open_window(WindowOptions::default(), cx, |_, cx| {
                    cx.new(|_| SurfaceShowcase)
                })
            })
            .expect("open surface showcase window");
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
        })
        .expect("render surface showcase");
    }
}
