//! Pieces shared by the Accessibility pages: accessible headings and the
//! explanatory `RichTextBlock`s.

use gpui::{
    ElementId, InteractiveElement, ParentElement, Role, SharedString, StatefulInteractiveElement,
    Styled, div, px,
};
use gpui_winui::{Inline, Paragraph, RichTextBlock, Run, TextBlock, TextWrapping, text::TypeRamp};

/// A `TextBlock` with `AutomationProperties.HeadingLevel` and a type ramp style,
/// below a top margin.
pub fn heading(
    id: impl Into<ElementId>,
    text: &'static str,
    level: usize,
    ramp: TypeRamp,
    margin_top: f32,
) -> gpui::Stateful<gpui::Div> {
    heading_block(
        id,
        text,
        level,
        TextBlock::new(text)
            .style(ramp)
            .wrapping(TextWrapping::WrapWholeWords),
    )
    .mt(px(margin_top))
}

/// `block` (showing `text`) with `AutomationProperties.HeadingLevel`.
pub fn heading_block(
    id: impl Into<ElementId>,
    text: &'static str,
    level: usize,
    block: TextBlock,
) -> gpui::Stateful<gpui::Div> {
    region(id, Role::Heading, text)
        .aria_level(level)
        .child(block)
}

/// A `RichTextBlock` with one paragraph per item.
pub fn rich(
    id: impl Into<ElementId>,
    paragraphs: impl IntoIterator<Item = Vec<Inline>>,
) -> RichTextBlock {
    paragraphs
        .into_iter()
        .fold(RichTextBlock::new(id), |block, inlines| {
            block.paragraph(Paragraph::new(inlines))
        })
}

/// Plain text.
pub fn t(text: &'static str) -> Inline {
    Inline::text(text)
}

/// `<Bold>`.
pub fn b(text: &'static str) -> Inline {
    Run::new(text).bold().into()
}

/// `<Italic>`.
pub fn i(text: &'static str) -> Inline {
    Run::new(text).italic().into()
}

/// `<Hyperlink NavigateUri="…">`.
pub fn link(text: &'static str, uri: &'static str) -> Inline {
    Inline::hyperlink(text, uri)
}

/// `<LineBreak />`.
pub fn br() -> Inline {
    Inline::LineBreak
}

/// The paragraph every Accessibility page opens with.
pub fn overview() -> Vec<Inline> {
    vec![
        t(
            "Accessibility is about building experiences that make your Windows application usable by people of all abilities. For more information about designing accessible apps: ",
        ),
        link(
            "Accessibility overview",
            "https://learn.microsoft.com/windows/apps/design/accessibility/accessibility-overview",
        ),
        t(" ."),
        br(),
    ]
}

/// A labeled container (`AutomationProperties.Name`) exposed with `role`.
pub fn region(
    id: impl Into<ElementId>,
    role: Role,
    name: impl Into<SharedString>,
) -> gpui::Stateful<gpui::Div> {
    div().id(id).role(role).aria_label(name)
}
