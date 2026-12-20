//! "Collections" sample pages.

use super::PageFn;

pub(crate) mod data;
mod flip_view;
mod grid_view;
mod items_repeater;
mod items_view;
mod list_view;
mod table_view;
mod tree_view;

/// Pages in this group.
pub const PAGES: &[(&str, PageFn)] = &[
    ("FlipView", flip_view::page),
    ("GridView", grid_view::page),
    ("ItemsRepeater", items_repeater::page),
    ("ItemsView", items_view::page),
    ("ListView", list_view::page),
    ("TableView", table_view::page),
    ("TreeView", tree_view::page),
];
