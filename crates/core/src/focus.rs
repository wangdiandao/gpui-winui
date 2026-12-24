//! The system focus visual (`UseSystemFocusVisuals`).
//!
//! WinUI draws two strokes around a focused element, outside its bounds by
//! `FocusVisualMargin`: a primary stroke of `FocusVisualPrimaryThickness` with
//! `SystemControlFocusVisualPrimaryBrush`, and inside it a secondary stroke of
//! `FocusVisualSecondaryThickness` with `SystemControlFocusVisualSecondaryBrush`.
//! The visual appears only for keyboard focus.

use std::cell::Cell;

use gpui::{Bounds, Pixels, Window, point, px, size};
use gpui_winui_theme::{CornerRadius, Theme, Thickness, keys};

use crate::paint::{inset, paint_border};

/// `FrameworkElement.FocusVisualPrimaryThickness` default.
const PRIMARY_THICKNESS: f32 = 2.0;
/// `FrameworkElement.FocusVisualSecondaryThickness` default.
const SECONDARY_THICKNESS: f32 = 1.0;

thread_local! {
    /// Bounds of the element painted with keyboard focus, until a scroll viewer takes them.
    static KEYBOARD_FOCUS_BOUNDS: Cell<Option<Bounds<Pixels>>> = const { Cell::new(None) };
}

/// Reports, while painting, where the element with keyboard focus is, so that the
/// scroll viewers around it can bring it into view. [`paint_focus_visual`] does this;
/// only controls that show keyboard focus in another way need to call it.
pub fn report_keyboard_focus_bounds(bounds: Bounds<Pixels>) {
    KEYBOARD_FOCUS_BOUNDS.set(Some(bounds));
}

/// Takes the bounds passed to [`report_keyboard_focus_bounds`] since the last call.
pub fn take_keyboard_focus_bounds() -> Option<Bounds<Pixels>> {
    KEYBOARD_FOCUS_BOUNDS.take()
}

/// Paints the focus visual for an element with `bounds` and `radius`, given its
/// `FocusVisualMargin` (usually `-3`, which places the visual outside the element).
pub fn paint_focus_visual(
    bounds: Bounds<Pixels>,
    radius: CornerRadius,
    margin: Thickness,
    theme: &Theme,
    window: &mut Window,
) {
    report_keyboard_focus_bounds(bounds);
    let outer = Bounds {
        origin: point(
            bounds.origin.x + px(margin.left),
            bounds.origin.y + px(margin.top),
        ),
        size: size(
            bounds.size.width - px(margin.left + margin.right),
            bounds.size.height - px(margin.top + margin.bottom),
        ),
    };
    let grow = |r: f32, a: f32, b: f32| (r - a.min(b)).max(0.0);
    let outer_radius = CornerRadius::new(
        grow(radius.top_left, margin.left, margin.top),
        grow(radius.top_right, margin.right, margin.top),
        grow(radius.bottom_right, margin.right, margin.bottom),
        grow(radius.bottom_left, margin.left, margin.bottom),
    );
    let primary = Thickness::uniform(PRIMARY_THICKNESS);
    paint_border(
        outer,
        &theme.brush(keys::SYSTEM_CONTROL_FOCUS_VISUAL_PRIMARY_BRUSH),
        primary,
        outer_radius,
        window,
    );
    let (inner, _) = inset(outer, primary, outer_radius);
    // The secondary stroke starts where the primary stroke ends, so its outer
    // radius is the primary's outer radius minus the primary thickness.
    let shrink = |r: f32| (r - PRIMARY_THICKNESS).max(0.0);
    let inner_radius = CornerRadius::new(
        shrink(outer_radius.top_left),
        shrink(outer_radius.top_right),
        shrink(outer_radius.bottom_right),
        shrink(outer_radius.bottom_left),
    );
    paint_border(
        inner,
        &theme.brush(keys::SYSTEM_CONTROL_FOCUS_VISUAL_SECONDARY_BRUSH),
        Thickness::uniform(SECONDARY_THICKNESS),
        inner_radius,
        window,
    );
}
