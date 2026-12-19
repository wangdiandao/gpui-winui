//! Port of WinUI-Gallery `Samples/CompactSizing/CompactSizingPage.xaml` and its
//! frame pages `SampleSupport/SamplePages/Sample{Standard,Compact}SizingPage.xaml`.
//! The compact page merges `DensityStyles/Compact.xaml`, which is a
//! [`ThemeScope`] with [`Density::Compact`] here. Both pages key their fields by
//! the same ids, so values carry over as `CopyState` does.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{
    DatePicker, Inline, Paragraph, PasswordBox, RadioButtons, RichTextBlock, Run, TextBox,
    ThemeScope, theme::Density,
};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    // The "Standard" radio button starts checked.
    cx.new(|_| CompactSizingPage { compact: false }).into()
}

struct CompactSizingPage {
    compact: bool,
}

const CONTROLS: [&str; 10] = [
    "• ListView",
    "• TextBox",
    "• PasswordBox",
    "• AutoSuggestBox",
    "• ComboBox",
    "• DatePicker",
    "• TimePicker",
    "• TreeView",
    "• NavigationView",
    "• MenuBar",
];

/// `SampleStandardSizingPage` (`Spacing="16"`) or `SampleCompactSizingPage`
/// (`Spacing="8"`).
fn sizing_page(compact: bool) -> impl IntoElement {
    let (spacing, title) = if compact {
        (8.0, "Compact Size")
    } else {
        (16.0, "Standard Size")
    };
    div()
        .flex()
        .flex_col()
        .gap(px(spacing))
        // HeaderBlock: FontSize="18".
        .child(div().text_size(px(18.0)).child(title))
        .child(TextBox::new("firstName").header("First Name:"))
        .child(TextBox::new("lastName").header("Last Name:"))
        .child(PasswordBox::new("password").header("Password:"))
        .child(PasswordBox::new("confirmPassword").header("Confirm Password:"))
        .child(DatePicker::new("chosenDate").header("Pick a date"))
}

impl Render for CompactSizingPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = cx.entity();
        let options = RadioButtons::new("ControlSize")
            .header("Fluent Standard and Compact Sizing")
            .items(["Standard", "Compact"])
            .selected_index(Some(usize::from(self.compact)))
            .on_change(move |index, _, cx| {
                page.update(cx, |page, cx| {
                    // Standard_Checked / Compact_Checked navigate the frame.
                    page.compact = index == 1;
                    cx.notify();
                })
            });
        let mut inlines = vec![
            Run::new("Controls that support compact styling:")
                .font_weight(gpui::FontWeight::SEMIBOLD.0)
                .into(),
        ];
        for control in CONTROLS {
            inlines.push(Inline::LineBreak);
            inlines.push(Inline::text(control));
        }
        let density = if self.compact {
            Density::Compact
        } else {
            Density::Standard
        };
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .mt(px(24.0))
                    .child(RichTextBlock::new("controls").paragraph(Paragraph::new(inlines))),
            )
            .child(
                ControlExample::new(
                    "Example1",
                    sample_definition!("CompactSizing/CompactSizingControls.txt"),
                )
                .example(ThemeScope::new(sizing_page(self.compact)).density(density))
                .options(options)
                .source(include_str!("compact_sizing.rs")),
            )
    }
}
