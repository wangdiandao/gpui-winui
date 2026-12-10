//! Port of WinUI-Gallery `Samples/PasswordBox/PasswordBoxPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, SharedString, Styled,
    Window, div, px,
};
use gpui_winui::{
    CheckBox, PasswordBox, PasswordRevealMode, TextBlock, ToggleState, text::TypeRamp,
};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| PasswordBoxPage::default()).into()
}

#[derive(Default)]
struct PasswordBoxPage {
    password: SharedString,
    /// `Control1Output`; `None` while collapsed.
    output: Option<SharedString>,
    /// `revealModeCheckBox.IsChecked`.
    reveal: bool,
}

impl Render for PasswordBoxPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "Example1",
                    sample_definition!("PasswordBox/SimplePasswordbox.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            PasswordBox::new("simple")
                                .width(300.0)
                                .accessibility_label("Simple PasswordBox")
                                .password(self.password.clone())
                                // PasswordBox_PasswordChanged.
                                .on_password_changed(move |password, _, cx| {
                                    entity.update(cx, |page, cx| {
                                        if password.is_empty() || password == "Password" {
                                            page.output = Some("'Password' is not allowed.".into());
                                            page.password = SharedString::default();
                                        } else {
                                            page.output = None;
                                            page.password = password.clone();
                                        }
                                        cx.notify();
                                    })
                                }),
                        )
                        // OutputTextBlockStyle: BodyTextBlockStyle, Margin="8,8,0,0".
                        .children(self.output.clone().map(|output| {
                            div()
                                .ml(px(8.0))
                                .mt(px(8.0))
                                .child(TextBlock::new(output).style(TypeRamp::Body))
                        })),
                )
                .source(include_str!("password_box.rs")),
            )
            .child(
                ControlExample::new(
                    "Example2",
                    sample_definition!("PasswordBox/PasswordboxHeaderPlaceholderText.txt"),
                )
                .example(
                    PasswordBox::new("header")
                        .width(300.0)
                        .header("Password")
                        .placeholder("Enter your password"),
                ),
            )
            .child(
                ControlExample::new(
                    "Example3",
                    sample_definition!("PasswordBox/PasswordboxRevealMode.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_row()
                        .child(
                            div().mr(px(8.0)).child(
                                PasswordBox::new("passworBoxWithRevealmode")
                                    .width(250.0)
                                    .accessibility_label("Sample password box")
                                    .reveal_mode(if self.reveal {
                                        PasswordRevealMode::Visible
                                    } else {
                                        PasswordRevealMode::Hidden
                                    }),
                            ),
                        )
                        .child({
                            let entity = cx.entity();
                            CheckBox::new("revealModeCheckBox")
                                .content("Show password")
                                .checked(self.reveal)
                                .on_change(move |state: ToggleState, _, cx| {
                                    // RevealModeCheckbox_Changed.
                                    entity.update(cx, |page, cx| {
                                        page.reveal = state.is_checked();
                                        cx.notify();
                                    })
                                })
                        }),
                ),
            )
    }
}
