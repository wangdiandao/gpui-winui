//! "Design" pages.

use super::PageFn;

mod color;
mod geometry;
mod iconography;
mod spacing;
mod typography;

/// Pages in this group.
pub const PAGES: &[(&str, PageFn)] = &[
    ("Color", color::page),
    ("Geometry", geometry::page),
    ("Iconography", iconography::page),
    ("Spacing", spacing::page),
    ("Typography", typography::page),
];
