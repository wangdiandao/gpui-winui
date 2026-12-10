//! `Viewbox`.
//!
//! Port of `Microsoft.UI.Xaml.Controls.Viewbox` (microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`, `dxaml/xcp/core/core/elements/Viewbox.cpp`):
//! the child is measured with unbounded space, scaled by `ComputeScaleFactor`
//! for `Stretch` and `StretchDirection`, and centered in the viewbox.
//!
//! GPUI has no render transform for arbitrary elements, so the child is built by a
//! closure that receives the scale and applies it to its own sizes, font sizes,
//! and images. The child is built twice per frame: once at scale 1 to measure it,
//! then at the computed scale.

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, ContentMask, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Pixels, Style, Window, point, px, size,
};

use crate::common::stretch::scale_factor;
pub use crate::common::stretch::{Stretch, StretchDirection};

/// The horizontal and vertical scale a [`Viewbox`] applies to its child.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewboxScale {
    /// Horizontal scale.
    pub x: f32,
    /// Vertical scale.
    pub y: f32,
}

impl ViewboxScale {
    /// The scale for a length that scales with both axes, such as a font size:
    /// the smaller of the two (they are equal unless `Stretch` is `Fill`).
    pub fn uniform(self) -> f32 {
        self.x.min(self.y)
    }
}

type Content = Box<dyn Fn(ViewboxScale, &mut Window, &mut App) -> AnyElement>;

/// A XAML `Viewbox` of an explicit `Width` and `Height`.
pub struct Viewbox {
    width: f32,
    height: f32,
    stretch: Stretch,
    direction: StretchDirection,
    content: Content,
    child: Option<AnyElement>,
}

impl Viewbox {
    /// A `width` × `height` viewbox whose child `content` builds at a given scale.
    pub fn new<E: IntoElement>(
        width: f32,
        height: f32,
        content: impl Fn(ViewboxScale, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self {
            width,
            height,
            stretch: Stretch::Uniform,
            direction: StretchDirection::Both,
            content: Box::new(move |scale, window, cx| {
                content(scale, window, cx).into_any_element()
            }),
            child: None,
        }
    }

    /// `Stretch` (default `Uniform`).
    pub fn stretch(mut self, stretch: Stretch) -> Self {
        self.stretch = stretch;
        self
    }

    /// `StretchDirection` (default `Both`).
    pub fn stretch_direction(mut self, direction: StretchDirection) -> Self {
        self.direction = direction;
        self
    }
}

impl Element for Viewbox {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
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
        style.size.width = px(self.width).into();
        style.size.height = px(self.height).into();
        style.flex_shrink = 0.0;
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let unbounded = size(AvailableSpace::MaxContent, AvailableSpace::MaxContent);
        let identity = ViewboxScale { x: 1.0, y: 1.0 };
        let natural = (self.content)(identity, window, cx).layout_as_root(unbounded, window, cx);
        let (x, y) = scale_factor(
            (bounds.size.width.into(), bounds.size.height.into()),
            (natural.width.into(), natural.height.into()),
            self.stretch,
            self.direction,
        );
        let mut child = (self.content)(ViewboxScale { x, y }, window, cx);
        let scaled = child.layout_as_root(unbounded, window, cx);
        let origin = point(
            bounds.origin.x + (bounds.size.width - scaled.width) / 2.0,
            bounds.origin.y + (bounds.size.height - scaled.height) / 2.0,
        );
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            child.prepaint_at(origin, window, cx);
        });
        self.child = Some(child);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(child) = self.child.as_mut() {
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                child.paint(window, cx)
            });
        }
    }
}
