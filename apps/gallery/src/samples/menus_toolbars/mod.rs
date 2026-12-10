//! "Menus & toolbars" sample pages.

use super::PageFn;

mod menu_flyout;

/// Pages in this group.
pub const PAGES: &[(&str, PageFn)] = &[("MenuFlyout", menu_flyout::page)];
