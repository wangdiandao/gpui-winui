//! "Styles" sample pages.

use super::PageFn;

mod animated_icon;
mod icon_element;
mod line;
mod shape;

/// Pages in this group.
pub const PAGES: &[(&str, PageFn)] = &[
    ("AnimatedIcon", animated_icon::page),
    ("IconElement", icon_element::page),
    ("Line", line::page),
    ("Shape", shape::page),
];
