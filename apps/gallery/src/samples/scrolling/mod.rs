//! "Scrolling" sample pages.

use super::PageFn;

mod annotated_scroll_bar;
mod pager_control;
mod pips_pager;
mod scroll_view;
mod scroll_viewer;
mod semantic_zoom;

/// Pages in this group.
pub const PAGES: &[(&str, PageFn)] = &[
    ("AnnotatedScrollBar", annotated_scroll_bar::page),
    ("PipsPager", pips_pager::page),
    ("PagerControl", pager_control::page),
    ("ScrollView", scroll_view::page),
    ("ScrollViewer", scroll_viewer::page),
    ("SemanticZoom", semantic_zoom::page),
];
