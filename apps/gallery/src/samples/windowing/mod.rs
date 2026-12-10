//! "Windowing" sample pages.

use super::PageFn;

mod title_bar;

/// Pages in this group.
pub const PAGES: &[(&str, PageFn)] = &[("TitleBar", title_bar::page)];
