//! "Basic input" sample pages.

use super::PageFn;

mod button;

/// Pages in this group.
pub const PAGES: &[(&str, PageFn)] = &[("Button", button::page)];
