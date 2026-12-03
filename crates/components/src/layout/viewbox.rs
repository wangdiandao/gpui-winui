use gpui::{
    AnyElement, App, AvailableSpace, Bounds, ContentMask, Element, ElementId, GlobalElementId,
    Hsla, InspectorElementId, IntoElement, LayoutId, Length, ParentElement, Pixels,
    Refineable as _, RenderOnce, Size, Style, StyleRefinement, Styled, Window, point, px, size,
};
use gpui_winui_foundation::{ColorSpec, CornerRadiusRole, LogicalEdges, current_winui_theme};

use crate::layout::common::{PanelChrome, ResolvedPanelChrome};

/// WinUI 3 content stretch mode for [`Viewbox`] (`Microsoft.UI.Xaml.Media.Stretch`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Stretch {
    /// Content preserves its natural measured size (`1.0 × 1.0`).
    None,
    /// Content scales independently along X and Y to fill the container without preserving aspect ratio.
    Fill,
    /// Content scales uniformly to fit within the container while preserving aspect ratio (default).
    #[default]
    Uniform,
    /// Content scales uniformly to cover the entire container while preserving aspect ratio,
    /// clipping any overflow.
    UniformToFill,
}

/// WinUI 3 scaling direction constraint for [`Viewbox`]
/// (`Microsoft.UI.Xaml.Controls.StretchDirection`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StretchDirection {
    /// Scales content up only when the container is larger than the content; never scales down.
    UpOnly,
    /// Scales content down only when the container is smaller than the content; never scales up.
    DownOnly,
    /// Scales content both up and down to satisfy [`Stretch`] (default).
    #[default]
    Both,
}

/// WinUI 3 [`Viewbox`] scaling container supporting [`Stretch`] and [`StretchDirection`].
///
/// # GPUI Layout-Scaling Boundary
///
/// Unlike WinUI 3's DirectComposition / XAML visual tree, GPUI does not expose an arbitrary 2D
/// affine transform matrix over an element subtree. [`Viewbox`] therefore measures its child's
/// natural content size (or uses an explicit [`Viewbox::content_size`]), computes WinUI 3's exact
/// `(scale_x, scale_y)` factors for [`Stretch`] × [`StretchDirection`], lays out the child at the
/// resulting scaled box centered inside the container, and clips painted output to the `Viewbox`'s
/// inner bounds. Responsive children (`w_full().h_full()`), SVGs, icons, and vector paths adapt to
/// the exact WinUI 3 target rect, whereas fixed-pixel fonts or borders inside the child do not
/// undergo GPU raster/matrix scaling.
#[derive(IntoElement)]
pub struct Viewbox {
    id: Option<ElementId>,
    style: StyleRefinement,
    stretch: Stretch,
    stretch_direction: StretchDirection,
    content_size: Option<Size<Pixels>>,
    chrome: PanelChrome,
    child: Option<AnyElement>,
}

impl Viewbox {
    /// Creates a [`Viewbox`] defaulting to [`Stretch::Uniform`] and [`StretchDirection::Both`].
    pub fn new() -> Self {
        Self {
            id: None,
            style: StyleRefinement::default(),
            stretch: Stretch::Uniform,
            stretch_direction: StretchDirection::Both,
            content_size: None,
            chrome: PanelChrome::default(),
            child: None,
        }
    }

    /// Assigns an optional [`ElementId`].
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the [`Stretch`] policy (`None`, `Fill`, `Uniform`, `UniformToFill`).
    pub fn stretch(mut self, stretch: Stretch) -> Self {
        self.stretch = stretch;
        self
    }

    /// Sets the [`StretchDirection`] constraint (`UpOnly`, `DownOnly`, `Both`).
    pub fn stretch_direction(mut self, direction: StretchDirection) -> Self {
        self.stretch_direction = direction;
        self
    }

    /// Supplies an explicit natural content size used as the aspect-ratio basis for responsive
    /// children (when omitted, the child is measured with `AvailableSpace::MinContent`).
    pub fn content_size(mut self, content_size: Size<Pixels>) -> Self {
        self.content_size = Some(content_size);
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

    /// Computes WinUI 3 `(scale_x, scale_y)` factors for `content` inside `available`.
    pub fn compute_scale(
        content: Size<Pixels>,
        available: Size<Pixels>,
        stretch: Stretch,
        direction: StretchDirection,
    ) -> (f32, f32) {
        let cw = f32::from(content.width);
        let ch = f32::from(content.height);
        let aw = f32::from(available.width).max(0.0);
        let ah = f32::from(available.height).max(0.0);

        if stretch == Stretch::None || cw <= 0.0 || ch <= 0.0 {
            return (1.0, 1.0);
        }

        let raw_x = aw / cw;
        let raw_y = ah / ch;

        let (sx, sy) = match stretch {
            Stretch::None => (1.0, 1.0),
            Stretch::Fill => (raw_x, raw_y),
            Stretch::Uniform => {
                let s = raw_x.min(raw_y);
                (s, s)
            }
            Stretch::UniformToFill => {
                let s = raw_x.max(raw_y);
                (s, s)
            }
        };

        match direction {
            StretchDirection::UpOnly => (sx.max(1.0), sy.max(1.0)),
            StretchDirection::DownOnly => (sx.min(1.0), sy.min(1.0)),
            StretchDirection::Both => (sx, sy),
        }
    }
}

impl Default for Viewbox {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for Viewbox {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Viewbox {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        if let Some(last) = elements.into_iter().last() {
            self.child = Some(last);
        }
    }
}

impl RenderOnce for Viewbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let chrome = self.chrome.resolve(&theme);

        ViewboxElement {
            id: self.id,
            style: self.style,
            stretch: self.stretch,
            stretch_direction: self.stretch_direction,
            content_size: self.content_size,
            chrome,
            child: self.child,
        }
    }
}

struct ViewboxElement {
    id: Option<ElementId>,
    style: StyleRefinement,
    stretch: Stretch,
    stretch_direction: StretchDirection,
    content_size: Option<Size<Pixels>>,
    chrome: ResolvedPanelChrome,
    child: Option<AnyElement>,
}

impl Element for ViewboxElement {
    type RequestLayoutState = Size<Pixels>;
    type PrepaintState = Bounds<Pixels>;

    fn id(&self) -> Option<ElementId> {
        self.id.clone()
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.refine(&self.style);

        let natural = if let Some(explicit) = self.content_size {
            explicit
        } else if let Some(child) = &mut self.child {
            child.layout_as_root(
                size(AvailableSpace::MinContent, AvailableSpace::MinContent),
                window,
                cx,
            )
        } else {
            size(px(0.0), px(0.0))
        };

        if matches!(style.size.width, Length::Auto) {
            style.size.width = (natural.width + self.chrome.horizontal_inset()).into();
        }
        if matches!(style.size.height, Length::Auto) {
            style.size.height = (natural.height + self.chrome.vertical_inset()).into();
        }

        (window.request_layout(style, None, cx), natural)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        natural: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let inner_origin = bounds.origin + point(self.chrome.inset_left(), self.chrome.inset_top());
        let inner_size = size(
            (bounds.size.width - self.chrome.horizontal_inset()).max(px(0.0)),
            (bounds.size.height - self.chrome.vertical_inset()).max(px(0.0)),
        );
        let inner_bounds = Bounds {
            origin: inner_origin,
            size: inner_size,
        };

        if let Some(child) = &mut self.child {
            let (sx, sy) =
                Viewbox::compute_scale(*natural, inner_size, self.stretch, self.stretch_direction);
            let target_w = px((f32::from(natural.width) * sx).max(0.0));
            let target_h = px((f32::from(natural.height) * sy).max(0.0));

            let laid_out = child.layout_as_root(
                size(
                    AvailableSpace::Definite(target_w),
                    AvailableSpace::Definite(target_h),
                ),
                window,
                cx,
            );
            let offset_x = (inner_size.width - laid_out.width) * 0.5;
            let offset_y = (inner_size.height - laid_out.height) * 0.5;

            window.with_content_mask(
                Some(ContentMask {
                    bounds: inner_bounds,
                }),
                |window| {
                    child.prepaint_at(inner_origin + point(offset_x, offset_y), window, cx);
                },
            );
        }

        inner_bounds
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        inner_bounds: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.chrome.paint(bounds, window);
        if let Some(child) = &mut self.child {
            window.with_content_mask(
                Some(ContentMask {
                    bounds: *inner_bounds,
                }),
                |window| {
                    child.paint(window, cx);
                },
            );
        }
    }
}
