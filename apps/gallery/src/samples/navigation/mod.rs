//! "Navigation" sample pages.

use super::PageFn;

mod breadcrumb_bar;
mod navigation_view;
mod pivot;
mod selector_bar;
mod tab_view;

/// Pages in this group.
pub const PAGES: &[(&str, PageFn)] = &[
    ("BreadcrumbBar", breadcrumb_bar::page),
    ("NavigationView", navigation_view::page),
    ("Pivot", pivot::page),
    ("SelectorBar", selector_bar::page),
    ("TabView", tab_view::page),
];
