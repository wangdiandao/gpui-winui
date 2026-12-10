//! Port of WinUI-Gallery `Samples/RichEditBox/RichEditBoxPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div,
};
use gpui_winui::RichEditBox;

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| RichEditBoxPage).into()
}

struct RichEditBoxPage;

impl Render for RichEditBoxPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "simple",
                    sample_definition!("RichEditBox/SimpleTextEditorRicheditbox.txt"),
                )
                // HorizontalContentAlignment="Stretch".
                .example(
                    div().w_full().flex().flex_col().child(
                        RichEditBox::new("simple").accessibility_label("simple text editor"),
                    ),
                )
                .source(include_str!("rich_edit_box.rs")),
            )
            .child(
                ControlExample::new(
                    "custom-menu",
                    sample_definition!(
                        "RichEditBox/CustomizingRicheditboxCommandbarflyoutAdding.txt"
                    ),
                )
                .example(
                    RichEditBox::new("REBCustom")
                        .width(800.0)
                        .height(200.0)
                        .accessibility_label("editor with custom menu"),
                ),
            )
    }
}
