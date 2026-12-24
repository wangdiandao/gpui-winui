//! WinUI 3 controls for GPUI, ported from microsoft-ui-xaml.
//!
//! Applications normally depend on the `gpui-winui` crate, which re-exports every
//! control of this one at its root together with the theme, the icons, and the window
//! setup.
//!
//! # Modules
//!
//! Each module is a group of the WinUI 3 Gallery, behind the Cargo feature of the same
//! name in kebab case (all are on by default through `full`):
//!
//! - `basic_input`: buttons, check boxes, combo boxes, sliders, and toggles
//! - `collections`: lists, grids, trees, and tables
//! - `date_time`: calendars and date and time pickers
//! - `dialogs_flyouts`: dialogs, flyouts, menus, popups, and teaching tips
//! - `layout`: panels, `Expander`, and `SplitView`
//! - `media`: `Image` and `PersonPicture`
//! - `menus_toolbars`: command bars, `MenuBar`, and `SwipeControl`
//! - `navigation`: `NavigationView`, `TabView`, `Pivot`, and breadcrumbs
//! - `scrolling`: `ScrollViewer` and related controls
//! - `status_info`: badges, info bars, progress, and tooltips
//! - `styles`: icons, shapes, brushes, and backdrops
//! - `text`: text blocks and text input
//! - `windowing`: title bars
//!
//! [`common`] has the building blocks the controls share.
//!
//! # Using a control
//!
//! Call `gpui_winui_core::init` (`gpui_winui::init`) once at startup. A control is then a
//! GPUI element that a view builds again in every render. Its `new` takes an
//! [`ElementId`](gpui::ElementId) that is unique among its siblings, and its builder
//! methods follow the names of the XAML properties and events:
//!
//! ```
//! # #[cfg(feature = "basic-input")] {
//! use gpui::{Context, IntoElement, Render, Window};
//! use gpui_winui_controls::basic_input::Button;
//!
//! struct Counter(usize);
//!
//! impl Render for Counter {
//!     fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
//!         Button::new("count")
//!             .content(format!("Clicked {} times", self.0))
//!             .on_click(cx.listener(|counter, _, _, cx| {
//!                 counter.0 += 1;
//!                 cx.notify();
//!             }))
//!     }
//! }
//! # }
//! ```
//!
//! Properties such as a selection, a value, or whether a dialog is open belong to the
//! application: a control shows what its builder was given, and reports what the user
//! asked for through its `on_*` handlers. Focus, hover, and running animations are kept
//! by the control, under its element id.
//!
//! Each control is a port of its upstream template and behavior; `docs/component.md` in
//! the repository describes the porting contract.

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
