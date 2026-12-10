//! "Media" sample pages.

use super::PageFn;

mod image;
mod person_picture;

/// Pages in this group.
pub const PAGES: &[(&str, PageFn)] = &[
    ("Image", image::page),
    ("PersonPicture", person_picture::page),
];
