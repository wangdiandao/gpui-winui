use gpui::{
    AnyElement, App, IntoElement, ParentElement, Pixels, RenderOnce, Styled, Window, div, px,
};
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
    /// Card container (`CardBackgroundFillDefault`, `CardStrokeDefault`, `ControlCornerRadius`).
    Card,
    /// Elevated flyout/Acrylic container (`SurfaceStrokeFlyout`, `ElevationLevel::Flyout`).
    Acrylic,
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

    /// Creates a WinUI 3 card surface (`CardBackgroundFillDefault`).
    pub fn card() -> Self {
        Self::new(SurfaceKind::Card)
    }

    /// Creates an elevated Acrylic surface.
    pub fn acrylic() -> Self {
        Self::new(SurfaceKind::Acrylic)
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
            SurfaceKind::Card => MaterialSurface::card(container, &theme),
            SurfaceKind::Acrylic => MaterialSurface::flyout(container, &theme, window),
        };
        if let Some(level) = self.elevation {
            container = container.shadow(elevation_shadows(level, theme.mode()));
        }
        if let Some(radius) = self.corner_radius.and_then(CornerRadiusRole::radius) {
            container = container.rounded(px(radius));
        }
        if let Some(padding) = self.padding {
            container = container.p(padding);
        }
        container.children(self.children)
    }
}
