//! Building blocks shared by control ports.

pub mod accelerator;
pub mod animated_visual;
pub mod animated_visuals;
pub mod button_base;
pub mod layouts;
pub mod motion;
pub mod overlay;
pub mod pointer;
pub mod presenter;
pub mod slide;
pub mod stretch;
pub mod style;
#[cfg(feature = "collections")]
pub(crate) mod virtual_grid;

/// `Orientation`, shared by panels and layouts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Orientation {
    /// `Vertical`: top to bottom.
    #[default]
    Vertical,
    /// `Horizontal`: left to right.
    Horizontal,
}
