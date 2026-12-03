use gpui::{
    AnyElement, App, Hsla, IntoElement, ParentElement, Pixels, RenderOnce, StyleRefinement, Styled,
    Window, div, px,
};
use gpui_base::StyledExt as _;
use gpui_winui_foundation::{
    ColorSpec, CornerRadiusRole, Direction, LogicalEdges, current_winui_theme,
};

use crate::layout::{Orientation, common::PanelChrome};

/// WinUI 3 [`StackPanel`] arranging children sequentially in a vertical column or horizontal row
/// with configurable `spacing`, RTL-aware flow and padding, and optional container chrome.
#[derive(IntoElement)]
pub struct StackPanel {
    style: StyleRefinement,
    orientation: Orientation,
    spacing: Pixels,
    chrome: PanelChrome,
    children: Vec<AnyElement>,
}

impl StackPanel {
    /// Creates a vertical [`StackPanel`] with `0 epx` spacing (matching WinUI 3 defaults).
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            orientation: Orientation::Vertical,
            spacing: px(0.0),
            chrome: PanelChrome::default(),
            children: Vec::new(),
        }
    }

    /// Creates a vertical [`StackPanel`].
    pub fn vertical() -> Self {
        Self::new().orientation(Orientation::Vertical)
    }

    /// Creates a horizontal [`StackPanel`] (flows left-to-right in LTR and right-to-left in RTL).
    pub fn horizontal() -> Self {
        Self::new().orientation(Orientation::Horizontal)
    }

    /// Sets the stacking [`Orientation`] (`Vertical` or `Horizontal`).
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets uniform gap spacing between adjacent children (defaults to `0 epx`, aligned to the
    /// WinUI 4 epx grid).
    pub fn spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        self.spacing = spacing.into().max(px(0.0));
        self
    }

    /// Sets uniform padding on all four sides.
    pub fn padding(mut self, padding: impl Into<Pixels>) -> Self {
        self.chrome.set_padding(padding);
        self
    }

    /// Sets direction-aware [`LogicalEdges`] padding (mirrors `start`/`end` in RTL).
    pub fn padding_edges(mut self, edges: LogicalEdges) -> Self {
        self.chrome.set_padding_edges(edges);
        self
    }

    /// Sets the semantic background [`ColorSpec`] or [`gpui_winui_foundation::ColorRole`].
    pub fn background(mut self, color: impl Into<ColorSpec>) -> Self {
        self.chrome.set_background(color);
        self
    }

    /// Sets an explicit GPUI [`Hsla`] background fill.
    pub fn background_hsla(mut self, color: impl Into<Hsla>) -> Self {
        self.chrome.set_background_hsla(color);
        self
    }

    /// Sets the semantic border brush [`ColorSpec`] or [`gpui_winui_foundation::ColorRole`].
    pub fn border_brush(mut self, color: impl Into<ColorSpec>) -> Self {
        self.chrome.set_border_brush(color);
        self
    }

    /// Sets an explicit GPUI [`Hsla`] border brush color.
    pub fn border_brush_hsla(mut self, color: impl Into<Hsla>) -> Self {
        self.chrome.set_border_brush_hsla(color);
        self
    }

    /// Sets uniform border stroke thickness in logical pixels (defaults to `0 epx`).
    pub fn border_thickness(mut self, thickness: impl Into<Pixels>) -> Self {
        self.chrome.set_border_thickness(thickness);
        self
    }

    /// Sets the corner radius from a WinUI [`CornerRadiusRole`].
    pub fn corner_radius(mut self, role: CornerRadiusRole) -> Self {
        self.chrome.set_corner_radius(role);
        self
    }

    /// Sets an explicit uniform corner radius in logical pixels.
    pub fn corner_radius_px(mut self, radius: impl Into<Pixels>) -> Self {
        self.chrome.set_corner_radius_px(radius);
        self
    }
}

impl Default for StackPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for StackPanel {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for StackPanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for StackPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let chrome = self.chrome.resolve(&theme);
        let is_rtl = theme.layout.direction == Direction::Rtl;

        let mut el = div().flex().gap(self.spacing);
        el = match self.orientation {
            Orientation::Vertical => el.flex_col(),
            Orientation::Horizontal if is_rtl => el.flex_row_reverse(),
            Orientation::Horizontal => el.flex_row(),
        };

        chrome
            .apply_to_div(el)
            .children(self.children)
            .refine_style(&self.style)
    }
}
