//! "Basic input" sample pages.

use super::PageFn;

mod button;
mod combo_box;
mod drop_down_button;
mod split_button;
mod toggle_split_button;

/// Pages in this group.
pub const PAGES: &[(&str, PageFn)] = &[
    ("Button", button::page),
    ("DropDownButton", drop_down_button::page),
    ("SplitButton", split_button::page),
    ("ToggleSplitButton", toggle_split_button::page),
    ("ComboBox", combo_box::page),
];
