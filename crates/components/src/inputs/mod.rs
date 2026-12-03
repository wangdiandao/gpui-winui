//! WinUI 3 text and numeric input controls: [`TextBox`], [`PasswordBox`], [`AutoSuggestBox`], and [`NumberBox`].

mod auto_suggest_box;
mod chrome;
mod number_box;
mod password_box;
mod text_box;

pub use auto_suggest_box::{AutoSuggestBox, AutoSuggestItem, AutoSuggestReason};
pub use gpui_base::input::{
    InputEvent as TextBoxEvent, InputState as TextBoxState, MaskPattern as TextMaskPattern,
    TextareaState as MultiLineTextBoxState,
};
pub use number_box::{NumberBox, SpinButtonPlacementMode};
pub use password_box::{PasswordBox, PasswordRevealMode};
pub use text_box::TextBox;
