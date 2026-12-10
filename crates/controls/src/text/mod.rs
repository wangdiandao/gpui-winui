//! Text controls (WinUI 3 Gallery "Text").

mod auto_suggest_box;
mod field;
mod inline;
mod number_box;
mod password_box;
mod rich_edit_box;
mod rich_text_block;
mod text_block;
mod text_box;

pub use auto_suggest_box::{AutoSuggestBox, QuerySubmitted, TextChangeReason};
pub use inline::{Inline, Run};
pub use number_box::{
    DecimalFormatter, NumberBox, SpinButtonPlacement, ValidationMode, evaluate_expression,
};
pub use password_box::{PasswordBox, PasswordRevealMode};
pub use rich_edit_box::RichEditBox;
pub use rich_text_block::{Paragraph, RichTextBlock, TextHighlighter};
pub use text_block::{TextBlock, TextTrimming, TextWrapping};
pub use text_box::TextBox;
