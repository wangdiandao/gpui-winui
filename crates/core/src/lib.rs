//! Window root, theme, and rendering primitives for GPUI WinUI.
//!
//! Applications normally use this crate through the `gpui-winui` facade.
//!
//! - **Windows.** Call [`init`] once and open windows with
//!   [`WinUiRoot::open_window`], which sets the [`SystemBackdrop`], the default text
//!   style, and the native frame theme. [`AppWindow`] adds native window operations
//!   that GPUI does not expose; they act on Windows only.
//! - **Theme.** [`theme()`] returns the active theme, which follows the system.
//!   [`set_requested_theme`] and [`set_density`] override it for the application, and
//!   [`ThemeScope`] for a part of a window.
//! - **Drawing.** Controls paint with the helpers in [`paint`], [`text`], [`shadow`],
//!   [`focus`], and [`visual_state`].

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
pub use gpui_base::Root;
pub use gpui_winui_icons as icons;
pub use gpui_winui_theme as resources;
pub use root::{SystemBackdrop, WinUiRoot, mica_supported};
pub use system::{LocalTime, high_contrast_enabled, local_time, read_system_inputs};
pub use theme::{
    RequestedTheme, ThemeScope, WinUiTheme, accent_colors, density, requested_theme,
    set_accent_colors, set_density, set_requested_theme, sync_system, theme,
};

/// Initializes `gpui-base` and installs the WinUI theme. Call once before opening windows.
pub fn init(cx: &mut gpui::App) {
    gpui_base::init(cx);
    theme::install(cx);
}
