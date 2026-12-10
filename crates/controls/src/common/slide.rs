//! A clipping container whose content is translated by a fraction of its size:
//! a `Border` with a composition inset clip and a `CompositeTransform` on its child,
//! as templates use to slide content in and out.

use gpui::{
    AnyElement, App, Bounds, ContentMask, Element, ElementId, FlexDirection, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Pixels, Style, Window, point,
};

/// Lays out `child` normally, clips it to its own bounds, and paints it offset by
/// `offset` times its size. A render transform does not affect layout.
pub struct SlideClip {
    child: AnyElement,
    offset: [f32; 2],
}

impl SlideClip {
    /// Wraps `child`, translated by `offset` (fractions of the clip's width and height).
    pub fn new(child: impl IntoElement, offset: [f32; 2]) -> Self {
        Self {
            child: child.into_any_element(),
            offset,
        }
    }
}

impl Element for SlideClip {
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
        let child = self.child.request_layout(window, cx);
        let style = Style {
            display: gpui::Display::Flex,
            flex_direction: FlexDirection::Column,
            ..Default::default()
        };
        (window.request_layout(style, [child], cx), ())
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
        let offset = point(
            bounds.size.width * self.offset[0],
            bounds.size.height * self.offset[1],
        );
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            window.with_element_offset(offset, |window| self.child.prepaint(window, cx))
        });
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
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            self.child.paint(window, cx)
        });
    }
}
