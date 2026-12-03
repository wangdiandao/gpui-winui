//! Core WinUI 3 (Fluent Design System) control families for GPUI.
#![warn(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]

#[cfg(any(feature = "actions", feature = "selection"))]
pub(crate) mod chrome;

#[cfg(feature = "actions")]
pub mod actions;
#[cfg(feature = "display")]
pub mod display;
#[cfg(feature = "feedback")]
pub mod feedback;
#[cfg(feature = "inputs")]
pub mod inputs;
#[cfg(feature = "navigation")]
pub mod navigation;
#[cfg(feature = "overlays")]
pub mod overlays;
#[cfg(feature = "selection")]
pub mod selection;
#[cfg(feature = "surfaces")]
pub mod surfaces;

#[cfg(feature = "actions")]
pub use actions::{
    Button, ButtonStyle, DEFAULT_REPEAT_DELAY, DEFAULT_REPEAT_INTERVAL, DropDownButton,
    HyperlinkButton, RepeatButton, SplitButton, ToggleButton, ToggleSplitButton,
};
#[cfg(feature = "display")]
pub use display::{Icon, Surface, SurfaceKind, TextBlock};
#[cfg(feature = "selection")]
pub use selection::{
    CheckBox, ComboBox, ComboBoxItem, RadioButton, RadioButtonOption, RadioButtons, RatingControl,
    Slider, SliderEvent, SliderState, SliderValue, TickPlacement, ToggleSwitch,
};

/// Registers component-level key bindings for enabled WinUI 3 control families.
pub fn init(_cx: &mut gpui::App) {}
