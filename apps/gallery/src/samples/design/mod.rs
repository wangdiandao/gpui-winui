//! "Design" pages.

use super::PageFn;

mod iconography;
mod spacing;
mod typography;

/// Pages in this group.
pub const PAGES: &[(&str, PageFn)] = &[
    ("Iconography", iconography::page),
    ("Spacing", spacing::page),
    ("Typography", typography::page),
];
