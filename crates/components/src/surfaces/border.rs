use gpui::{
    AnyElement, App, Hsla, IntoElement, ParentElement, Pixels, RenderOnce, StyleRefinement, Styled,
    Window, div, px,
};
use gpui_base::StyledExt as _;
use gpui_winui_foundation::{
    ColorRole, ColorSpec, CornerRadiusRole, LogicalEdges, current_winui_theme, resolve_color_spec,
    resolve_edges,
};

/// Structural WinUI 3 [`Border`] frame providing themed background, border stroke, corner radius,
/// and RTL-aware padding around child content.
#[derive(IntoElement)]
pub struct Border {
    style: StyleRefinement,
    background: Option<ColorSpec>,
    background_hsla: Option<Hsla>,
    border_color: ColorSpec,
    border_thickness: Pixels,
    corner_radius: Option<Pixels>,
    corner_role: CornerRadiusRole,
    padding: Option<LogicalEdges>,
    children: Vec<AnyElement>,
}

impl Border {
    /// Creates a structural [`Border`] with `1 epx` `CardStrokeDefault` and `ControlCornerRadius` (`4 epx`).
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            background: None,
            background_hsla: None,
            border_color: ColorSpec::Role(ColorRole::CardStrokeDefault),
            border_thickness: px(1.0),
            corner_radius: None,
            corner_role: CornerRadiusRole::Control,
            padding: None,
            children: Vec::new(),
        }
    }

    /// Sets the semantic background [`ColorRole`] or [`ColorSpec`].
    pub fn background(mut self, color: impl Into<ColorSpec>) -> Self {
        self.background = Some(color.into());
        self.background_hsla = None;
        self
    }

    /// Sets an explicit GPUI [`Hsla`] background fill.
    pub fn background_hsla(mut self, color: impl Into<Hsla>) -> Self {
        self.background_hsla = Some(color.into());
        self.background = None;
        self
    }

    /// Sets the semantic border [`ColorRole`] or [`ColorSpec`].
    pub fn border_color_spec(mut self, color: impl Into<ColorSpec>) -> Self {
        self.border_color = color.into();
        self
    }

    /// Sets the uniform border thickness in logical pixels (defaults to `1 epx`).
    pub fn border_thickness(mut self, thickness: impl Into<Pixels>) -> Self {
        self.border_thickness = thickness.into();
        self
    }

    /// Sets the corner radius from a WinUI [`CornerRadiusRole`].
    pub fn corner_radius(mut self, role: CornerRadiusRole) -> Self {
        self.corner_role = role;
        self.corner_radius = None;
        self
    }

    /// Sets an explicit uniform corner radius in logical pixels.
    pub fn corner_radius_px(mut self, radius: impl Into<Pixels>) -> Self {
        self.corner_radius = Some(radius.into());
        self
    }

    /// Sets uniform padding on all four sides.
    pub fn padding(mut self, padding: impl Into<Pixels>) -> Self {
        let p = f32::from(padding.into());
        self.padding = Some(LogicalEdges::all(p));
        self
    }

    /// Sets direction-aware [`LogicalEdges`] padding (mirrors `start`/`end` in RTL).
    pub fn padding_edges(mut self, edges: LogicalEdges) -> Self {
        self.padding = Some(edges);
        self
    }
}

impl Default for Border {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for Border {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Border {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Border {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let stroke = resolve_color_spec(self.border_color, &theme);
        let radius = self
            .corner_radius
            .unwrap_or_else(|| px(self.corner_role.radius().unwrap_or(4.0)));

        let mut el = div()
            .border(self.border_thickness)
            .border_color(stroke)
            .rounded(radius);

        if let Some(bg) = self.background_hsla {
            el = el.bg(bg);
        } else if let Some(spec) = self.background {
            el = el.bg(resolve_color_spec(spec, &theme));
        }

        if let Some(edges) = self.padding {
            let resolved = resolve_edges(edges, theme.layout.direction);
            el = el
                .pt(resolved.top)
                .pr(resolved.right)
                .pb(resolved.bottom)
                .pl(resolved.left);
        }

        el.children(self.children).refine_style(&self.style)
    }
}
