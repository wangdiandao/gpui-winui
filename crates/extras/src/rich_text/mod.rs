//! WinUI 3 rich text and markdown controls (`RichTextBlock`, `RichEditBox`, `RichParagraph`, `RichSpan`, `MarkdownView`).

mod markdown_view;
mod rich_edit_box;
mod rich_text_block;

pub use markdown_view::{MarkdownView, winui_markdown_style};
pub use rich_edit_box::{
    RichEditBox, RichEditBoxState, RichEditDocument, RichEditSpan, RichTextAlignment,
    RichTextFormat,
};
pub use rich_text_block::{RichParagraph, RichSpan, RichTextBlock};
