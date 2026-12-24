//! Sample pages, ported from WinUI-Gallery `Samples/<Control>/<Control>Page.xaml`.
//!
//! Each control family registers its pages in its module's `PAGES`.

use gpui::{AnyView, App, Window};

pub mod accessibility;
pub mod basic_input;
pub mod collections;
pub mod date_time;
pub mod design;
pub mod dialogs_flyouts;
pub mod layout;
pub mod media;
pub mod menus_toolbars;
pub mod motion;
pub mod navigation;
pub mod scrolling;
pub mod status_info;
pub mod styles;
pub mod system;
#[cfg(test)]
mod tests;
pub mod text;
pub mod windowing;

/// Creates a sample page view.
pub type PageFn = fn(&mut Window, &mut App) -> AnyView;

/// The registered pages of each group, by the group's module name.
const GROUPS: &[(&str, &[(&str, PageFn)])] = &[
    ("basic_input", basic_input::PAGES),
    ("design", design::PAGES),
    ("layout", layout::PAGES),
    ("media", media::PAGES),
    ("styles", styles::PAGES),
    ("system", system::PAGES),
    ("text", text::PAGES),
    ("scrolling", scrolling::PAGES),
    ("collections", collections::PAGES),
    ("date_time", date_time::PAGES),
    ("dialogs_flyouts", dialogs_flyouts::PAGES),
    ("menus_toolbars", menus_toolbars::PAGES),
    ("navigation", navigation::PAGES),
    ("windowing", windowing::PAGES),
    ("status_info", status_info::PAGES),
    ("motion", motion::PAGES),
    ("accessibility", accessibility::PAGES),
];

/// Every registered sample page, keyed by catalog `UniqueId`.
pub fn pages() -> impl Iterator<Item = (&'static str, PageFn)> {
    GROUPS.iter().flat_map(|(_, pages)| *pages).copied()
}

/// The module name of the group that registers a page.
pub fn group(unique_id: &str) -> Option<&'static str> {
    GROUPS
        .iter()
        .find(|(_, pages)| pages.iter().any(|(id, _)| *id == unique_id))
        .map(|(group, _)| *group)
}

/// The sample page for a catalog item.
pub fn page(unique_id: &str) -> Option<PageFn> {
    pages()
        .find(|(id, _)| *id == unique_id)
        .map(|(_, page)| page)
}
