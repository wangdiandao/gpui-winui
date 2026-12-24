//! Basic input controls (WinUI 3 Gallery "Basic input").

mod button;
mod check_box;
mod color_picker;
mod combo_box;
mod drop_down_button;
mod hyperlink_button;
mod radio_button;
mod radio_buttons;
mod rating_control;
mod repeat_button;
mod slider;
mod split_button;
mod toggle_button;
mod toggle_switch;

use gpui::SharedString;

use crate::common::presenter::Content;

/// The accessible name of a control: `label` (`AutomationProperties.Name`), else its text
/// content or header, as the XAML automation peers' `GetNameCore` falls back to
/// `GetPlainText`. GPUI text exposes no name of its own.
pub(crate) fn accessible_name(
    label: Option<SharedString>,
    content: Option<&Content>,
) -> Option<SharedString> {
    label.or(match content {
        Some(Content::Text(text)) if !text.trim().is_empty() => Some(text.clone()),
        _ => None,
    })
}

pub use button::{Button, ButtonStyle};
pub use check_box::CheckBox;
pub use color_picker::{ColorPicker, ColorSpectrumShape};
pub use combo_box::ComboBox;
pub use drop_down_button::DropDownButton;
pub use hyperlink_button::HyperlinkButton;
pub use radio_button::RadioButton;
pub use radio_buttons::RadioButtons;
pub use rating_control::RatingControl;
pub use repeat_button::RepeatButton;
pub use slider::{Slider, SnapsTo, TickPlacement};
pub use split_button::{SplitButton, ToggleSplitButton};
pub use toggle_button::{ToggleButton, ToggleState};
pub use toggle_switch::ToggleSwitch;
