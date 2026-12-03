//! WinUI 3 core display primitives: [`Icon`], [`TextBlock`], and [`Surface`].

use std::sync::Arc;

use gpui::{
    AnyElement, App, ElementId, Hsla, InteractiveElement, IntoElement, ParentElement, Pixels,
    RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Transformation, Window,
    div, px, size, svg,
};
use gpui_winui_foundation::{
    ColorRole, ColorSpec, CornerRadiusRole, Direction, ElevationLevel, MaterialSurface, TypeRole,
    current_winui_theme, elevation_shadows, resolve_color_role, resolve_color_spec, text_style,
};
use gpui_winui_icons::{IconName, IconVariant};

/// Renders a Fluent UI System Icon SVG or custom embedded SVG bytes.
///
/// Inherits foreground color from its parent slot unless `.color(...)` is set, supports
/// [`IconVariant::Filled`] via `.filled(true)`, mirrors directional glyphs automatically
/// in RTL windows, and remains decorative unless `.label(id, name)` is set.
#[derive(IntoElement)]
pub struct Icon {
    source: IconSource,
    variant: IconVariant,
    size: Pixels,
    color: Option<ColorSpec>,
    custom_color: Option<Hsla>,
    mirror_in_rtl: Option<bool>,
    label: Option<(ElementId, SharedString)>,
    accessibility_id: Option<SharedString>,
}

enum IconSource {
    Builtin(IconName),
    SvgBytes(Arc<[u8]>),
}

impl Icon {
    /// Creates an icon from the built-in [`IconName`] Fluent catalog.
    pub fn new(name: IconName) -> Self {
        Self {
            source: IconSource::Builtin(name),
            variant: IconVariant::Regular,
            size: px(16.0),
            color: None,
            custom_color: None,
            mirror_in_rtl: None,
            label: None,
            accessibility_id: None,
        }
    }

    /// Creates an icon from raw SVG bytes (`fill="currentColor"` recommended for tinting).
    pub fn svg_data(bytes: impl Into<Arc<[u8]>>) -> Self {
        Self {
            source: IconSource::SvgBytes(bytes.into()),
            variant: IconVariant::Regular,
            size: px(16.0),
            color: None,
            custom_color: None,
            mirror_in_rtl: None,
            label: None,
            accessibility_id: None,
        }
    }

    /// Selects the Filled (`true`) or Regular (`false`) Fluent outline variant.
    pub fn filled(mut self, filled: bool) -> Self {
        self.variant = if filled {
            IconVariant::Filled
        } else {
            IconVariant::Regular
        };
        self
    }

    /// Sets the square logical icon size in effective pixels (defaults to `16 epx`).
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = size.into();
        self
    }

    /// Sets a semantic [`ColorRole`] or [`ColorSpec`] tint for this icon.
    pub fn color_spec(mut self, color: impl Into<ColorSpec>) -> Self {
        self.color = Some(color.into());
        self.custom_color = None;
        self
    }

    /// Sets an explicit GPUI [`Hsla`] tint color for this icon.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.custom_color = Some(color.into());
        self.color = None;
        self
    }

    /// Explicitly enables or disables horizontal mirroring in RTL layouts.
    pub fn mirror_in_rtl(mut self, mirror: bool) -> Self {
        self.mirror_in_rtl = Some(mirror);
        self
    }

    /// Promotes this icon from decorative to a semantic `Role::Image` accessibility node.
    pub fn label(mut self, id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        self.label = Some((id.into(), name.into()));
        self
    }

    /// Sets the Windows UIA `AutomationId` when [`Self::label`] is also configured.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

impl RenderOnce for Icon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let (bytes, default_mirror): (&[u8], bool) = match &self.source {
            IconSource::Builtin(name) => (
                name.svg_bytes_for(self.variant),
                name.default_mirror_in_rtl(),
            ),
            IconSource::SvgBytes(bytes) => (bytes.as_ref(), false),
        };
        let should_mirror = theme.layout.direction == Direction::Rtl
            && self.mirror_in_rtl.unwrap_or(default_mirror);

        let mut graphic = svg().data(bytes).size(self.size).flex_shrink_0();
        if let Some(color) = self.custom_color {
            graphic = graphic.text_color(color);
        } else if let Some(spec) = self.color {
            graphic = graphic.text_color(resolve_color_spec(spec, &theme));
        }
        if should_mirror {
            graphic = graphic.with_transformation(Transformation::scale(size(-1.0, 1.0)));
        }

        if let Some((id, label)) = self.label {
            let mut host = div()
                .id(id)
                .role(Role::Image)
                .aria_label(label)
                .flex()
                .items_center()
                .justify_center()
                .size(self.size)
                .child(graphic);
            if let Some(a11y_id) = self.accessibility_id {
                host = host.accessibility_id(a11y_id);
            }
            host.into_any_element()
        } else {
            graphic.into_any_element()
        }
    }
}

/// Non-editable WinUI 3 text element styled with the official Windows Type Ramp.
#[derive(IntoElement)]
pub struct TextBlock {
    text: SharedString,
    role: TypeRole,
    color: ColorSpec,
    wrap: bool,
    truncate: bool,
}

impl TextBlock {
    /// Creates a [`TextBlock`] with [`TypeRole::Body`] and [`ColorRole::TextFillPrimary`].
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            role: TypeRole::Body,
            color: ColorSpec::Role(ColorRole::TextFillPrimary),
            wrap: false,
            truncate: false,
        }
    }

    /// Creates a `Caption` (`12/16`, Regular) text block.
    pub fn caption(text: impl Into<SharedString>) -> Self {
        Self::new(text)
            .type_role(TypeRole::Caption)
            .color(ColorRole::TextFillSecondary)
    }

    /// Creates a `Body` (`14/20`, Regular) text block.
    pub fn body(text: impl Into<SharedString>) -> Self {
        Self::new(text).type_role(TypeRole::Body)
    }

    /// Creates a `BodyStrong` (`14/20`, SemiBold) text block.
    pub fn body_strong(text: impl Into<SharedString>) -> Self {
        Self::new(text).type_role(TypeRole::BodyStrong)
    }

    /// Creates a `BodyLarge` (`18/24`, Regular) text block.
    pub fn body_large(text: impl Into<SharedString>) -> Self {
        Self::new(text).type_role(TypeRole::BodyLarge)
    }

    /// Creates a `BodyLargeStrong` (`18/24`, SemiBold) text block.
    pub fn body_large_strong(text: impl Into<SharedString>) -> Self {
        Self::new(text).type_role(TypeRole::BodyLargeStrong)
    }

    /// Creates a `Subtitle` (`20/28`, SemiBold) text block.
    pub fn subtitle(text: impl Into<SharedString>) -> Self {
        Self::new(text).type_role(TypeRole::Subtitle)
    }

    /// Creates a `Title` (`28/36`, SemiBold) text block.
    pub fn title(text: impl Into<SharedString>) -> Self {
        Self::new(text).type_role(TypeRole::Title)
    }

    /// Creates a `TitleLarge` (`40/52`, SemiBold) text block.
    pub fn title_large(text: impl Into<SharedString>) -> Self {
        Self::new(text).type_role(TypeRole::TitleLarge)
    }

    /// Creates a `Display` (`68/92`, SemiBold) text block.
    pub fn display(text: impl Into<SharedString>) -> Self {
        Self::new(text).type_role(TypeRole::Display)
    }

    /// Overrides the Windows Type Ramp [`TypeRole`].
    pub fn type_role(mut self, role: TypeRole) -> Self {
        self.role = role;
        self
    }

    /// Overrides the foreground [`ColorSpec`] (accepts [`ColorRole`] or [`gpui_winui_foundation::Argb`]).
    pub fn color(mut self, color: impl Into<ColorSpec>) -> Self {
        self.color = color.into();
        self
    }

    /// Enables multi-line text wrapping (`whitespace_normal`).
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Enables single-line ellipsis truncation.
    pub fn truncate(mut self, truncate: bool) -> Self {
        self.truncate = truncate;
        self
    }
}

impl RenderOnce for TextBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let color = resolve_color_spec(self.color, &theme);
        let mut el = text_style(div().min_w_0(), self.role, window, cx).text_color(color);
        if self.wrap {
            el = el.whitespace_normal();
        }
        if self.truncate {
            el = el.truncate();
        }
        el.child(self.text)
    }
}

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
            SurfaceKind::WindowBackdrop => MaterialSurface::window_root(container, &theme, window),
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
