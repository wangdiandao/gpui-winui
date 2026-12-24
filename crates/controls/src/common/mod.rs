//! Building blocks shared by control ports.

// Some helpers are used by only a few control groups.
#![cfg_attr(not(feature = "full"), allow(dead_code))]

pub mod accelerator;
pub mod animated_visual;
pub mod animated_visuals;
pub(crate) mod bring_into_view;
pub mod button_base;
pub mod layouts;
pub mod motion;
pub mod overlay;
#[cfg(any(feature = "layout", feature = "navigation"))]
pub(crate) mod pane_focus;
pub mod pointer;
pub mod presenter;
pub mod slide;
pub mod stretch;
pub mod style;
#[cfg(feature = "collections")]
pub(crate) mod virtual_grid;
pub(crate) mod wheel;

/// Re-renders the views reading `state` once the frame being drawn is finished.
///
/// GPUI drops `cx.notify()` during layout and paint, so a control that records a
/// measured size there would keep the old layout until something else redraws the
/// window (for example after the window is maximized).
pub(crate) fn notify_after_draw<T: 'static>(
    state: &gpui::Entity<T>,
    window: &gpui::Window,
    cx: &mut gpui::App,
) {
    let state = state.clone();
    window.defer(cx, move |_, cx| state.update(cx, |_, cx| cx.notify()));
}

/// `Orientation`, shared by panels and layouts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Orientation {
    /// `Vertical`: top to bottom.
    #[default]
    Vertical,
    /// `Horizontal`: left to right.
    Horizontal,
}
