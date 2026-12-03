use gpui::{
    AnyElement, App, Hsla, IntoElement, ParentElement, Pixels, RenderOnce, StyleRefinement, Styled,
    Window, div, px,
};
use gpui_base::StyledExt as _;
use gpui_winui_foundation::{
    ColorSpec, CornerRadiusRole, Direction, LogicalEdges, current_winui_theme,
};

use crate::layout::common::PanelChrome;

/// Positioned child inside a WinUI 3 [`Canvas`] carrying `left`, `top`, and `z_index` attached
/// properties.
pub struct CanvasItem {
    left: Pixels,
    top: Pixels,
    z_index: i32,
    element: AnyElement,
}

impl CanvasItem {
    /// Wraps `child` at `(0, 0)` with `z_index = 0`.
    pub fn new(child: impl IntoElement) -> Self {
        Self {
            left: px(0.0),
            top: px(0.0),
            z_index: 0,
            element: child.into_any_element(),
        }
    }

    /// Sets the horizontal offset from the canvas's leading edge (`left` in LTR, or `right` in
    /// RTL when [`Canvas::rtl_aware`] is enabled).
    pub fn left(mut self, left: impl Into<Pixels>) -> Self {
        self.left = left.into();
        self
    }

    /// Sets the vertical offset from the canvas's top edge.
    pub fn top(mut self, top: impl Into<Pixels>) -> Self {
        self.top = top.into();
        self
    }

    /// Sets the paint stacking order (`Canvas.ZIndex`); higher values paint in front of lower
    /// values, preserving insertion order for equal z-indices.
    pub fn z_index(mut self, z_index: i32) -> Self {
        self.z_index = z_index;
        self
    }
}

/// WinUI 3 [`Canvas`] container positioning children by explicit `(left, top)` coordinates and
/// `z_index` paint order, with optional RTL horizontal coordinate mirroring.
#[derive(IntoElement)]
pub struct Canvas {
    style: StyleRefinement,
    rtl_aware: bool,
    clip_bounds: bool,
    chrome: PanelChrome,
    items: Vec<CanvasItem>,
}

impl Canvas {
    /// Creates an empty [`Canvas`] with RTL-aware coordinate mirroring enabled by default
    /// (matching WinUI 3 `FlowDirection`).
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            rtl_aware: true,
            clip_bounds: false,
            chrome: PanelChrome::default(),
            items: Vec::new(),
        }
    }

    /// Controls whether `CanvasItem::left` mirrors from the right edge in RTL layouts
    /// (defaults to `true`; pass `false` for physical left-origin coordinates).
    pub fn rtl_aware(mut self, rtl_aware: bool) -> Self {
        self.rtl_aware = rtl_aware;
        self
    }

    /// Controls whether child painting is clipped to the canvas bounds (defaults to `false`,
    /// matching WinUI 3 `Canvas`).
    pub fn clip_bounds(mut self, clip: bool) -> Self {
        self.clip_bounds = clip;
        self
    }

    /// Appends a positioned [`CanvasItem`].
    pub fn item(mut self, item: CanvasItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple positioned [`CanvasItem`]s.
    pub fn items(mut self, items: impl IntoIterator<Item = CanvasItem>) -> Self {
        self.items.extend(items);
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

impl Default for Canvas {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for Canvas {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Canvas {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.items.extend(elements.into_iter().map(CanvasItem::new));
    }
}

impl RenderOnce for Canvas {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let chrome = self.chrome.resolve(&theme);
        let mirror_rtl = self.rtl_aware && theme.layout.direction == Direction::Rtl;

        // Stable sort preserves insertion order for equal z-index values.
        self.items.sort_by_key(|item| item.z_index);

        let mut root = div().relative();
        if self.clip_bounds {
            root = root.overflow_hidden();
        }
        root = chrome.apply_to_div(root);

        root.children(self.items.into_iter().map(|item| {
            let mut wrapper = div().absolute().top(item.top);
            wrapper = if mirror_rtl {
                wrapper.right(item.left)
            } else {
                wrapper.left(item.left)
            };
            wrapper.child(item.element)
        }))
        .refine_style(&self.style)
    }
}
