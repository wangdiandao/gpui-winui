//! "Menus & toolbars" sample pages.

use super::PageFn;

mod app_bar_button;
mod app_bar_separator;
mod app_bar_toggle_button;
mod command_bar;
mod command_bar_flyout;
mod menu_bar;
mod menu_flyout;
mod standard_ui_command;
mod swipe_control;
mod xaml_ui_command;

/// Pages in this group.
pub const PAGES: &[(&str, PageFn)] = &[
    ("AppBarButton", app_bar_button::page),
    ("AppBarSeparator", app_bar_separator::page),
    ("AppBarToggleButton", app_bar_toggle_button::page),
    ("CommandBar", command_bar::page),
    ("CommandBarFlyout", command_bar_flyout::page),
    ("MenuBar", menu_bar::page),
    ("MenuFlyout", menu_flyout::page),
    ("SwipeControl", swipe_control::page),
    ("StandardUICommand", standard_ui_command::page),
    ("XamlUICommand", xaml_ui_command::page),
];
