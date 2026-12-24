//! Wheel input of nested scroll viewers. XAML's innermost viewer that can still scroll
//! handles the wheel; GPUI scrolls every viewer under the pointer.

use std::{cell::Cell, rc::Rc};

use gpui::{
    InteractiveElement, ParentElement, Pixels, Point, ScrollEvent, Styled, canvas, point, px,
};
use gpui_base::ScrollbarHandle;

/// The offset of `handle` limited to its scrollable range, which GPUI applies only when
/// it lays out again.
fn clamped(handle: &impl ScrollbarHandle) -> Point<Pixels> {
    let (offset, content, viewport) = (
        handle.offset(),
        handle.content_size(),
        handle.viewport_bounds().size,
    );
    let axis = |offset: Pixels, content: Pixels, viewport: Pixels| {
        offset.min(px(0.0)).max((viewport - content).min(px(0.0)))
    };
    point(
        axis(offset.x, content.width, viewport.width),
        axis(offset.y, content.height, viewport.height),
    )
}

/// Keeps wheel input that scrolls `handle` from the viewers around `root`, which holds
/// the scrolled element (or is it).
pub(crate) fn contain_wheel<E, H>(root: E, handle: &H) -> E
where
    E: ParentElement + InteractiveElement,
    H: ScrollbarHandle + Clone,
{
    let before = Rc::new(Cell::new(None));
    let (record, recorded) = (before.clone(), handle.clone());
    let handle = handle.clone();
    root
        // Runs after the scrolled element's own handler, which is registered later.
        .on_scroll(move |_, _, cx| {
            if before
                .take()
                .is_some_and(|before| before != clamped(&handle))
            {
                cx.stop_propagation();
            }
        })
        .child(
            canvas(
                |_, _, _| {},
                move |_, _, window, _| {
                    window.on_mouse_event(move |_: &ScrollEvent, phase, _, _| {
                        if phase.capture() {
                            record.set(Some(clamped(&recorded)));
                        }
                    });
                },
            )
            .absolute()
            .size_0(),
        )
}
