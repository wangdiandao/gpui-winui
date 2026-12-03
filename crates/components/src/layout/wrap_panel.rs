use gpui::{
    AnyElement, App, Hsla, IntoElement, ParentElement, Pixels, RenderOnce, StyleRefinement, Styled,
    Window, div, px,
};
use gpui_base::StyledExt as _;
use gpui_winui_foundation::{
    ColorSpec, CornerRadiusRole, Direction, LogicalEdges, current_winui_theme,
};

use crate::layout::{Orientation, common::PanelChrome};

/// WinUI CommunityToolkit [`WrapPanel`] that flows children horizontally or vertically and wraps
/// onto subsequent rows or columns when reaching the container boundary.
#[derive(IntoElement)]
pub struct WrapPanel {
    style: StyleRefinement,
    orientation: Orientation,
    horizontal_spacing: Pixels,
    vertical_spacing: Pixels,
    item_width: Option<Pixels>,
    item_height: Option<Pixels>,
    chrome: PanelChrome,
    children: Vec<AnyElement>,
}

impl WrapPanel {
    /// Creates a horizontal [`WrapPanel`] with `0 epx` spacing (matching WinUI defaults).
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            orientation: Orientation::Horizontal,
            horizontal_spacing: px(0.0),
            vertical_spacing: px(0.0),
            item_width: None,
            item_height: None,
            chrome: PanelChrome::default(),
            children: Vec::new(),
        }
    }

    /// Sets the flow [`Orientation`] (`Horizontal` wraps into rows; `Vertical` wraps into columns).
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets horizontal spacing between items or columns (defaults to `0 epx`).
    pub fn horizontal_spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        self.horizontal_spacing = spacing.into().max(px(0.0));
        self
    }

    /// Sets vertical spacing between items or rows (defaults to `0 epx`).
    pub fn vertical_spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        self.vertical_spacing = spacing.into().max(px(0.0));
        self
    }

    /// Sets equal horizontal and vertical spacing.
    pub fn spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        let spacing = spacing.into().max(px(0.0));
        self.horizontal_spacing = spacing;
        self.vertical_spacing = spacing;
        self
    }

    /// Sets an optional uniform width applied to every child slot.
    pub fn item_width(mut self, width: impl Into<Pixels>) -> Self {
        self.item_width = Some(width.into().max(px(0.0)));
        self
    }

    /// Sets an optional uniform height applied to every child slot.
    pub fn item_height(mut self, height: impl Into<Pixels>) -> Self {
        self.item_height = Some(height.into().max(px(0.0)));
        self
    }

    /// Sets uniform padding on all four sides.
    pub fn padding(mut self, padding: impl Into<Pixels>) -> Self {
        self.chrome.set_padding(padding);
        self
    }

    /// Sets direction-aware [`LogicalEdges`] padding.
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

    /// Sets the semantic border brush [`ColorSpec`].
    pub fn border_brush(mut self, color: impl Into<ColorSpec>) -> Self {
        self.chrome.set_border_brush(color);
        self
    }

    /// Sets an explicit GPUI [`Hsla`] border brush color.
    pub fn border_brush_hsla(mut self, color: impl Into<Hsla>) -> Self {
        self.chrome.set_border_brush_hsla(color);
        self
    }

    /// Sets uniform border thickness in logical pixels.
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

impl Default for WrapPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for WrapPanel {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for WrapPanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for WrapPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let chrome = self.chrome.resolve(&theme);
        let is_rtl = theme.layout.direction == Direction::Rtl;

        let mut el = div()
            .flex()
            .content_start()
            .items_start()
            .gap_x(self.horizontal_spacing)
            .gap_y(self.vertical_spacing);

        el = match (self.orientation, is_rtl) {
            (Orientation::Horizontal, false) => el.flex_row().flex_wrap(),
            (Orientation::Horizontal, true) => el.flex_row_reverse().flex_wrap(),
            (Orientation::Vertical, false) => el.flex_col().flex_wrap(),
            (Orientation::Vertical, true) => el.flex_col().flex_wrap_reverse(),
        };

        let item_w = self.item_width;
        let item_h = self.item_height;

        let el = chrome.apply_to_div(el);
        if item_w.is_some() || item_h.is_some() {
            el.children(self.children.into_iter().map(|child| {
                let mut slot = div().flex_shrink_0();
                if let Some(w) = item_w {
                    slot = slot.w(w);
                }
                if let Some(h) = item_h {
                    slot = slot.h(h);
                }
                slot.child(child)
            }))
            .refine_style(&self.style)
        } else {
            el.children(self.children).refine_style(&self.style)
        }
    }
}
