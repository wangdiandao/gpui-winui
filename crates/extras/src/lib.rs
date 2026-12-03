//! Optional desktop WinUI 3 component families for GPUI.
#![warn(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]

#[cfg(feature = "collections")]
pub mod collections;
#[cfg(feature = "color-picker")]
pub mod color_picker;
#[cfg(feature = "date-time")]
pub mod date_time;
#[cfg(feature = "menus-toolbars")]
pub mod menus_toolbars;
#[cfg(feature = "rich-text")]
pub mod rich_text;
#[cfg(feature = "settings")]
pub mod settings;
#[cfg(feature = "window-chrome")]
pub mod window_chrome;

#[cfg(any(
    feature = "collections",
    feature = "menus-toolbars",
    feature = "settings",
    feature = "date-time",
    feature = "color-picker",
    feature = "rich-text",
))]
#[allow(unused_imports)]
use gpui_winui_components as _;

/// Registers key bindings for enabled optional WinUI 3 component families.
pub fn init(_cx: &mut gpui::App) {}
