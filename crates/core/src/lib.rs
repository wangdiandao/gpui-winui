//! Window root, theme, and rendering primitives for GPUI WinUI.
//!
//! Applications call [`init`] once and open windows with [`WinUiRoot::open_window`].
//! Controls read the active [`theme`] and paint with the helpers in [`paint`],
//! [`focus`], and [`visual_state`].

#![deny(missing_docs)]

mod app_window;
pub mod focus;
pub mod paint;
mod root;
pub mod shadow;
mod system;
pub mod text;
mod theme;
pub mod visual_state;

pub use app_window::{AppWindow, PixelRect};
pub use gpui_winui_icons as icons;
pub use gpui_winui_theme as resources;
pub use root::{SystemBackdrop, WinUiRoot, mica_supported};
pub use system::{LocalTime, high_contrast_enabled, local_time, read_system_inputs};
pub use theme::{
    RequestedTheme, ThemeScope, WinUiTheme, density, requested_theme, set_density,
    set_requested_theme, sync_system, theme,
};

/// Initializes `gpui-base` and installs the WinUI theme. Call once before opening windows.
pub fn init(cx: &mut gpui::App) {
    gpui_base::init(cx);
    theme::install(cx);
}
