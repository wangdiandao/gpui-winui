//! WinUI 3 controls for GPUI, ported from microsoft-ui-xaml.
//!
//! Each control is a port of its upstream template and behavior; see
//! `docs/component.md` for the porting contract. Cargo features follow the
//! WinUI 3 Gallery groups.

#![deny(missing_docs)]

pub mod common;

#[cfg(feature = "basic-input")]
pub mod basic_input;

#[cfg(feature = "dialogs-flyouts")]
pub mod dialogs_flyouts;

#[cfg(feature = "layout")]
pub mod layout;

#[cfg(feature = "media")]
pub mod media;

#[cfg(feature = "styles")]
pub mod styles;

#[cfg(feature = "scrolling")]
pub mod scrolling;
#[cfg(feature = "status-info")]
pub mod status_info;
#[cfg(feature = "text")]
pub mod text;

#[cfg(feature = "collections")]
pub mod collections;
#[cfg(feature = "navigation")]
pub mod navigation;

#[cfg(feature = "windowing")]
pub mod windowing;

#[cfg(feature = "menus-toolbars")]
pub mod menus_toolbars;

#[cfg(feature = "date-time")]
pub mod date_time;
