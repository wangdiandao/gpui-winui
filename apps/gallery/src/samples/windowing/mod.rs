//! "Windowing" sample pages.

use super::PageFn;

mod app_window;
mod app_window_title_bar;
mod support;
mod title_bar;
mod window;

/// Pages in this group.
pub const PAGES: &[(&str, PageFn)] = &[
    ("AppWindow", app_window::page),
    ("AppWindowTitleBar", app_window_title_bar::page),
    ("TitleBar", title_bar::page),
    ("Windowing", window::page),
];
