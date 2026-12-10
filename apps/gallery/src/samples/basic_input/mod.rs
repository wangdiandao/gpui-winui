//! "Basic input" sample pages.

use super::PageFn;

mod button;
mod check_box;
mod color_picker;
mod combo_box;
mod drop_down_button;
mod hyperlink_button;
mod radio_button;
mod rating_control;
mod repeat_button;
mod slider;
mod split_button;
mod toggle_button;
mod toggle_split_button;
mod toggle_switch;

/// Pages in this group.
pub const PAGES: &[(&str, PageFn)] = &[
    ("Button", button::page),
    ("DropDownButton", drop_down_button::page),
    ("SplitButton", split_button::page),
    ("ToggleSplitButton", toggle_split_button::page),
    ("ComboBox", combo_box::page),
    ("HyperlinkButton", hyperlink_button::page),
    ("RepeatButton", repeat_button::page),
    ("ToggleButton", toggle_button::page),
    ("CheckBox", check_box::page),
    ("ColorPicker", color_picker::page),
    ("RadioButton", radio_button::page),
    ("RatingControl", rating_control::page),
    ("Slider", slider::page),
    ("ToggleSwitch", toggle_switch::page),
];
