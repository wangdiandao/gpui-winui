//! Port of WinUI-Gallery `Samples/HyperlinkButton/HyperlinkButtonPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div,
};
use gpui_winui::{CheckBox, HyperlinkButton, ToggleState};

use crate::{control_example::ControlExample, sample_definition, shell};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| HyperlinkButtonPage::default()).into()
}

#[derive(Default)]
struct HyperlinkButtonPage {
    disable_control1: bool,
}

impl Render for HyperlinkButtonPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "hyperlink-1",
                    sample_definition!("HyperlinkButton/HyperlinkButtonNavigate.txt"),
                )
                .example(
                    HyperlinkButton::new("Control1")
                        .content("Microsoft home page")
                        .navigate_uri("https://www.microsoft.com")
                        .disabled(self.disable_control1),
                )
                .options(
                    CheckBox::new("DisableControl1")
                        .content("Disable hyperlink button")
                        .checked(self.disable_control1)
                        .on_change(move |state: ToggleState, _, cx| {
                            entity.update(cx, |page, cx| {
                                page.disable_control1 = state.is_checked();
                                cx.notify();
                            })
                        }),
                )
                .source(include_str!("hyperlink_button.rs")),
            )
            .child(
                ControlExample::new(
                    "hyperlink-2",
                    sample_definition!("HyperlinkButton/HyperlinkButtonClick.txt"),
                )
                .example(
                    HyperlinkButton::new("Control2")
                        .content("Go to ToggleButton")
                        .on_click(|_, window, cx| shell::navigate("ToggleButton", window, cx)),
                ),
            )
    }
}
