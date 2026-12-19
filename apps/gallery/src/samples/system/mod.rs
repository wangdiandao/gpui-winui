//! "System" sample pages.

use super::PageFn;

mod clipboard;

/// Pages in this group.
pub const PAGES: &[(&str, PageFn)] = &[("Clipboard", clipboard::page)];
