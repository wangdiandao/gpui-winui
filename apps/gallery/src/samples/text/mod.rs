//! "Text" sample pages.

use super::PageFn;

mod auto_suggest_box;
mod number_box;
mod password_box;
mod rich_edit_box;
mod rich_text_block;
mod text_block;
mod text_box;

/// Pages in this group, in catalog order.
pub const PAGES: &[(&str, PageFn)] = &[
    ("AutoSuggestBox", auto_suggest_box::page),
    ("NumberBox", number_box::page),
    ("PasswordBox", password_box::page),
    ("RichEditBox", rich_edit_box::page),
    ("RichTextBlock", rich_text_block::page),
    ("TextBlock", text_block::page),
    ("TextBox", text_box::page),
];
