//! `UIElement.BringIntoViewRequested`: XAML raises it when an element gets keyboard
//! focus, and the `ScrollViewer`s around the element scroll it into their viewport.

use std::{cell::Cell, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, ElementId, IntoElement, Pixels, Point, Styled, WeakFocusHandle,
    Window, canvas, px,
};
use gpui_base::ScrollbarHandle;
use gpui_winui_core::focus::{report_keyboard_focus_bounds, take_keyboard_focus_bounds};

/// How far the focus visual reaches outside the focused element (`FocusVisualMargin="-3"`).
const FOCUS_VISUAL_OUTSET: Pixels = px(3.0);

/// The scroll offset (negative, as in GPUI) that shows `target` in `viewport` with the
/// least movement, or `None` when it is visible already.
pub(crate) fn revealing_offset(
    viewport: Bounds<Pixels>,
    target: Bounds<Pixels>,
    offset: Point<Pixels>,
) -> Option<Point<Pixels>> {
    let axis = |view_start: Pixels, view_end: Pixels, start: Pixels, end: Pixels| {
        if start < view_start || end - start > view_end - view_start {
            // The start edge wins when the target does not fit.
            view_start - start
        } else if end > view_end {
            view_end - end
        } else {
            px(0.0)
        }
    };
    let delta = Point {
        x: axis(
            viewport.left(),
            viewport.right(),
            target.left(),
            target.right(),
        ),
        y: axis(
            viewport.top(),
            viewport.bottom(),
            target.top(),
            target.bottom(),
        ),
    };
    (delta.x != px(0.0) || delta.y != px(0.0)).then(|| offset + delta)
}

/// Two probes for a scroll viewer's root: the first goes before the scrolled content
/// and the second after it. When keyboard focus moves to an element of the content that
/// is outside the viewport of `scroll`, the viewer scrolls to it along the `axes` it
/// scrolls on.
pub(crate) fn focus_into_view_probes<H: ScrollbarHandle + Clone + 'static>(
    id: impl Into<ElementId>,
    scroll: &H,
    axes: Point<bool>,
    window: &mut Window,
    cx: &mut App,
) -> (AnyElement, AnyElement) {
    let last = window.use_keyed_state(id, cx, |_, _| None::<WeakFocusHandle>);
    let outside = Rc::new(Cell::new(None));
    let stash = outside.clone();
    let before = canvas(
        |_, _, _| {},
        move |_, _, _, _| stash.set(take_keyboard_focus_bounds()),
    );
    let scroll = scroll.clone();
    let after = canvas(
        |_, _, _| {},
        move |_, _, window, cx| {
            let inside = take_keyboard_focus_bounds();
            // Viewers around this one see the element too.
            if let Some(bounds) = inside.or(outside.take()) {
                report_keyboard_focus_bounds(bounds);
            }
            let focused = window.focused(cx).map(|focus| focus.downgrade());
            if *last.read(cx) == focused {
                return;
            }
            let Some(target) = inside.filter(|_| window.last_input_was_keyboard()) else {
                last.update(cx, |last, _| *last = None);
                return;
            };
            last.update(cx, |last, _| *last = focused);
            let target = target.dilate(FOCUS_VISUAL_OUTSET);
            let current = scroll.offset();
            if let Some(mut offset) = revealing_offset(scroll.viewport_bounds(), target, current) {
                if !axes.x {
                    offset.x = current.x;
                }
                if !axes.y {
                    offset.y = current.y;
                }
                let scroll = scroll.clone();
                window.defer(cx, move |window, _| {
                    scroll.set_offset(offset);
                    window.refresh();
                });
            }
        },
    );
    (
        before.absolute().size_0().into_any_element(),
        after.absolute().size_0().into_any_element(),
    )
}

#[cfg(test)]
mod tests {
    use gpui::{point, size};

    use super::*;

    #[test]
    fn reveals_with_the_least_movement() {
        let viewport = Bounds::new(point(px(0.0), px(100.0)), size(px(200.0), px(300.0)));
        let row = |y: f32, h: f32| Bounds::new(point(px(0.0), px(y)), size(px(200.0), px(h)));
        let at = point(px(0.0), px(-50.0));
        assert_eq!(revealing_offset(viewport, row(150.0, 40.0), at), None);
        assert_eq!(
            revealing_offset(viewport, row(390.0, 40.0), at),
            Some(point(px(0.0), px(-80.0)))
        );
        assert_eq!(
            revealing_offset(viewport, row(80.0, 40.0), at),
            Some(point(px(0.0), px(-30.0)))
        );
        // Taller than the viewport: show the top.
        assert_eq!(
            revealing_offset(viewport, row(390.0, 500.0), at),
            Some(point(px(0.0), px(-340.0)))
        );
    }
}
