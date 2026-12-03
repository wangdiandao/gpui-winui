//! WinUI 3 rich text and markdown controls (`RichTextBlock`, `RichParagraph`, `RichSpan`, `MarkdownView`).

mod markdown_view;
mod rich_text_block;

pub use markdown_view::{MarkdownView, winui_markdown_style};
pub use rich_text_block::{RichParagraph, RichSpan, RichTextBlock};
