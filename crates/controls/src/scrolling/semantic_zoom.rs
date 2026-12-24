//! `SemanticZoom`.
//!
//! Port of the `SemanticZoom` style in `dxaml/xcp/dxaml/themes/generic.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`) and the in-box
//! `SemanticZoom` behavior. The template overlays a `ZoomedInPresenter` and a
//! `ZoomedOutPresenter`; `SemanticZoomStates` shows one of them. Ctrl + mouse wheel and
//! Ctrl + `-`/`+` switch views (`ScrollViewer` with `ZoomMode`), and choosing an item in
//! the zoomed-out view returns to the zoomed-in view at that item, which the application
//! does by calling its view-change handler and scrolling the zoomed-in view.
//! `IsZoomOutButtonEnabled` defaults to `False`, so the zoom-out button is not shown.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, KeyDownEvent, ParentElement,
    RenderOnce, ScrollDelta, ScrollEvent, StyleRefinement, Styled, Window, canvas, div,
};

type ViewHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// A WinUI `SemanticZoom`: switches between a detailed and an overview view of the same
/// content.
///
/// ```
/// # use gpui::{App, IntoElement, Window};
/// use gpui_winui_controls::scrolling::SemanticZoom;
///
/// # fn view(detail: bool, set: impl Fn(bool, &mut Window, &mut App) + 'static) -> impl IntoElement {
/// SemanticZoom::new("contacts")
///     .zoomed_in_view("Every contact")
///     .zoomed_out_view("The letters")
///     .is_zoomed_in_view_active(detail)
///     .on_view_change(set)
/// # }
/// ```
#[derive(IntoElement)]
pub struct SemanticZoom {
    id: ElementId,
    zoomed_in: Option<AnyElement>,
    zoomed_out: Option<AnyElement>,
    is_zoomed_in_view_active: bool,
    can_change_views: bool,
    style: StyleRefinement,
    on_view_change: Option<ViewHandler>,
}

impl SemanticZoom {
    /// A `SemanticZoom` showing its zoomed-in view.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            zoomed_in: None,
            zoomed_out: None,
            is_zoomed_in_view_active: true,
            can_change_views: true,
            style: StyleRefinement::default(),
            on_view_change: None,
        }
    }

    /// Sets `ZoomedInView`.
    pub fn zoomed_in_view(mut self, view: impl IntoElement) -> Self {
        self.zoomed_in = Some(view.into_any_element());
        self
    }

    /// Sets `ZoomedOutView`.
    pub fn zoomed_out_view(mut self, view: impl IntoElement) -> Self {
        self.zoomed_out = Some(view.into_any_element());
        self
    }

    /// Sets `IsZoomedInViewActive`.
    pub fn is_zoomed_in_view_active(mut self, active: bool) -> Self {
        self.is_zoomed_in_view_active = active;
        self
    }

    /// Sets `CanChangeViews`.
    pub fn can_change_views(mut self, can: bool) -> Self {
        self.can_change_views = can;
        self
    }

    /// Handles `ViewChangeStarted` with the requested `IsZoomedInViewActive`.
    pub fn on_view_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_view_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for SemanticZoom {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for SemanticZoom {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let zoomed_in = self.is_zoomed_in_view_active;
        let request = {
            let handler = self.on_view_change.clone();
            let enabled = self.can_change_views;
            move |to_zoomed_in: bool, window: &mut Window, cx: &mut App| {
                if enabled
                    && to_zoomed_in != zoomed_in
                    && let Some(handler) = &handler
                {
                    handler(to_zoomed_in, window, cx);
                }
            }
        };
        let wheel_request = request.clone();
        let active = if zoomed_in {
            self.zoomed_in
        } else {
            self.zoomed_out
        };
        let mut base = div();
        *base.style() = self.style;
        base.id(self.id)
            .relative()
            .flex()
            .flex_col()
            .overflow_hidden()
            .children(active.map(|view| div().size_full().flex().flex_col().child(view)))
            .child(
                canvas(
                    |bounds, _, _| bounds,
                    move |bounds, _, window, _| {
                        let request = wheel_request.clone();
                        window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                            if !phase.capture()
                                || !event.modifiers.control
                                || !bounds.contains(&event.position)
                            {
                                return;
                            }
                            let delta = match event.delta {
                                ScrollDelta::Lines(delta) => delta.y,
                                ScrollDelta::Pixels(delta) => f32::from(delta.y),
                            };
                            // Wheel up zooms in; wheel down zooms out.
                            if delta > 0.0 {
                                request(true, window, cx);
                            } else if delta < 0.0 {
                                request(false, window, cx);
                            }
                            cx.stop_propagation();
                        });
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let keystroke = &event.keystroke;
                if !keystroke.modifiers.control {
                    return;
                }
                match keystroke.key.as_str() {
                    "-" => request(false, window, cx),
                    "+" | "=" => request(true, window, cx),
                    _ => return,
                }
                cx.stop_propagation();
            })
    }
}
