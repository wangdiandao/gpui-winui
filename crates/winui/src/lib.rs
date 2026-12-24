//! WinUI 3 controls for GPUI applications, ported from microsoft-ui-xaml.
//!
//! Applications depend on this crate and on the exact GPUI packages it is built with
//! (`gpui-pre`, `gpui-pre-platform`, and `gpui-base`). Call [`init`] once, then open
//! windows with [`WinUiRoot::open_window`]:
//!
//! ```
//! use gpui::{App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window};
//! use gpui::{WindowOptions, div, px};
//! use gpui_winui::{SystemBackdrop, WinUiRoot};
//!
//! struct Hello {
//!     clicks: usize,
//! }
//!
//! impl Render for Hello {
//!     fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
//! #       #[cfg(feature = "basic-input")]
//! #       let button = {
//! #       use gpui_winui::Button;
//!         let button = Button::new("click-me")
//!             .content("Click me")
//!             .accent()
//!             .on_click(cx.listener(|this, _, _, cx| {
//!                 this.clicks += 1;
//!                 cx.notify();
//!             }));
//! #       button };
//! #       #[cfg(not(feature = "basic-input"))]
//! #       let button = { let _ = cx; "" };
//!         div()
//!             .p(px(24.0))
//!             .child(button)
//!             .child(format!("Clicked {} times", self.clicks))
//!     }
//! }
//!
//! // Pass this to `gpui_platform::application().run`.
//! fn start(cx: &mut App) {
//!     gpui_winui::init(cx);
//!     WinUiRoot::open_window(WindowOptions::default(), SystemBackdrop::Mica, cx, |_, cx| {
//!         cx.new(|_| Hello { clicks: 0 })
//!     })
//!     .detach();
//! }
//! ```
//!
//! # Contents
//!
//! - Every control of the enabled feature groups is exported at the crate root, and
//!   [`common`] holds the building blocks controls share.
//! - [`theme`] contains the WinUI resource dictionaries, [`active_theme`] returns the
//!   resolved theme in use, and [`set_requested_theme`], [`set_density`], and
//!   [`ThemeScope`] override it.
//! - [`icons`] names the Segoe Fluent Icons glyphs.
//! - [`paint`], [`text`], [`shadow`], [`focus`], and [`visual_state`] are the drawing
//!   primitives for applications that draw their own controls.
//!
//! ```
//! use gpui_winui::theme::{Theme, ThemeVariant, keys};
//!
//! let dark = Theme::new(ThemeVariant::Dark);
//! assert_eq!(dark.color(keys::TEXT_FILL_COLOR_PRIMARY).to_argb(), 0xFFFF_FFFF);
//! ```
//!
//! # Features
//!
//! The default `full` feature enables every group: `basic-input`, `collections`,
//! `date-time`, `dialogs-flyouts`, `layout`, `media`, `menus-toolbars`, `navigation`,
//! `scrolling`, `status-info`, `styles`, `text`, and `windowing`. Some groups enable
//! the groups their controls are built from.
//!
//! # Platforms
//!
//! Mica needs Windows 11 22H2 or later. The accent color, contrast themes, and
//! [`AppWindow`] operations are read from and applied to Windows only; elsewhere the
//! default Windows accent color is used and [`AppWindow`] does nothing. The Segoe
//! fonts ship with Windows and are not included.

#![deny(missing_docs)]

#[cfg(feature = "basic-input")]
pub use gpui_winui_controls::basic_input::*;
#[cfg(feature = "collections")]
pub use gpui_winui_controls::collections::*;
pub use gpui_winui_controls::common;
#[cfg(feature = "date-time")]
pub use gpui_winui_controls::date_time::*;
#[cfg(feature = "dialogs-flyouts")]
pub use gpui_winui_controls::dialogs_flyouts::*;
#[cfg(feature = "layout")]
pub use gpui_winui_controls::layout::*;
#[cfg(feature = "media")]
pub use gpui_winui_controls::media::*;
#[cfg(feature = "menus-toolbars")]
pub use gpui_winui_controls::menus_toolbars::*;
#[cfg(feature = "navigation")]
pub use gpui_winui_controls::navigation::*;
#[cfg(feature = "scrolling")]
pub use gpui_winui_controls::scrolling::*;
#[cfg(feature = "status-info")]
pub use gpui_winui_controls::status_info::*;
#[cfg(feature = "styles")]
pub use gpui_winui_controls::styles::*;
#[cfg(feature = "text")]
pub use gpui_winui_controls::text::*;
#[cfg(feature = "windowing")]
pub use gpui_winui_controls::windowing::*;
pub use gpui_winui_core::{
    AppWindow, LocalTime, PixelRect, RequestedTheme, Root, SystemBackdrop, ThemeScope, WinUiRoot,
    WinUiTheme, accent_colors, density, focus, high_contrast_enabled, init, local_time,
    mica_supported, paint, read_system_inputs, requested_theme, set_accent_colors, set_density,
    set_requested_theme, shadow, sync_system, text, theme as active_theme, visual_state,
};
pub use gpui_winui_icons as icons;
pub use gpui_winui_theme as theme;
