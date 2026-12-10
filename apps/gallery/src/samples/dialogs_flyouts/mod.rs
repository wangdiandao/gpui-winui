//! "Dialogs & flyouts" sample pages.

use super::PageFn;

mod content_dialog;
mod flyout;
mod popup;
mod teaching_tip;

/// Pages in this group.
pub const PAGES: &[(&str, PageFn)] = &[
    ("ContentDialog", content_dialog::page),
    ("Flyout", flyout::page),
    ("Popup", popup::page),
    ("TeachingTip", teaching_tip::page),
];
