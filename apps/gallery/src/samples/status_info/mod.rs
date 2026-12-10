//! "Status & info" sample pages.

use super::PageFn;

mod info_badge;
mod info_bar;
mod progress_bar;
mod progress_ring;
mod tool_tip;

/// Pages in this group.
pub const PAGES: &[(&str, PageFn)] = &[
    ("InfoBadge", info_badge::page),
    ("InfoBar", info_bar::page),
    ("ProgressBar", progress_bar::page),
    ("ProgressRing", progress_ring::page),
    ("ToolTip", tool_tip::page),
];
