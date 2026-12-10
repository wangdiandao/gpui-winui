//! Sample pages, ported from WinUI-Gallery `Samples/<Control>/<Control>Page.xaml`.
//!
//! Each control family registers its pages in its module's `PAGES`.

use gpui::{AnyView, App, Window};

pub mod basic_input;
pub mod collections;
pub mod dialogs_flyouts;
pub mod menus_toolbars;
pub mod navigation;
pub mod scrolling;
pub mod text;
pub mod windowing;

/// Creates a sample page view.
pub type PageFn = fn(&mut Window, &mut App) -> AnyView;

/// Every registered sample page, keyed by catalog `UniqueId`.
pub fn pages() -> impl Iterator<Item = (&'static str, PageFn)> {
    basic_input::PAGES
        .iter()
        .chain(text::PAGES)
        .chain(scrolling::PAGES)
        .chain(collections::PAGES)
        .chain(dialogs_flyouts::PAGES)
        .chain(menus_toolbars::PAGES)
        .chain(navigation::PAGES)
        .chain(windowing::PAGES)
        .copied()
}

/// The sample page for a catalog item.
pub fn page(unique_id: &str) -> Option<PageFn> {
    pages()
        .find(|(id, _)| *id == unique_id)
        .map(|(_, page)| page)
}
