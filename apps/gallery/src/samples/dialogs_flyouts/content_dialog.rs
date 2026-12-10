//! Port of WinUI-Gallery `Samples/ContentDialog/ContentDialogPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, SharedString, Styled,
    Window, div, px,
};
use gpui_winui::{
    Button, CheckBox, ContentDialog, ContentDialogButton, ContentDialogResult, ToggleState,
};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ContentDialogPage::default()).into()
}

#[derive(Default)]
struct ContentDialogPage {
    open: Option<u8>,
    dialog_result: SharedString,
    dialog_result_no_default: SharedString,
    /// The dialog's "Upload your content to the cloud." check box.
    upload: bool,
}

/// `ContentDialogContent.xaml`.
fn dialog_content(page: &gpui::Entity<ContentDialogPage>, upload: bool) -> impl IntoElement {
    let page = page.clone();
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .whitespace_normal()
                .child("Lorem ipsum dolor sit amet, adipisicing elit."),
        )
        .child(
            CheckBox::new("UploadCheckBox")
                .content("Upload your content to the cloud.")
                .checked(upload)
                .on_change(move |state: ToggleState, _, cx| {
                    page.update(cx, |page, cx| {
                        page.upload = state.is_checked();
                        cx.notify();
                    })
                }),
        )
}

/// `OutputTextBlockStyle`: `BodyTextBlockStyle` with `Margin="8,8,0,0"`.
fn output(text: SharedString) -> impl IntoElement {
    div().ml(px(8.0)).mt(px(8.0)).child(text)
}

impl Render for ContentDialogPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let show = |which: u8| {
            let entity = entity.clone();
            move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                entity.update(cx, |page, cx| {
                    page.open = Some(which);
                    cx.notify();
                })
            }
        };
        let result_entity = entity.clone();
        let on_result = move |result: ContentDialogResult, _: &mut Window, cx: &mut App| {
            result_entity.update(cx, |page, cx| {
                match page.open {
                    Some(1) => {
                        page.dialog_result = match result {
                            ContentDialogResult::Primary => "User saved their work",
                            ContentDialogResult::Secondary => "User did not save their work",
                            ContentDialogResult::None => "User cancelled the dialog",
                        }
                        .into()
                    }
                    Some(_) => {
                        page.dialog_result_no_default = match result {
                            ContentDialogResult::Primary => "User replaced the file",
                            ContentDialogResult::Secondary => "User kept the file",
                            ContentDialogResult::None => "User cancelled the dialog",
                        }
                        .into()
                    }
                    None => {}
                }
                page.open = None;
                cx.notify();
            })
        };
        let no_default = self.open == Some(2);
        let dialog = ContentDialog::new("ContentDialog")
            .open(self.open.is_some())
            .title(if no_default {
                "Replace file?"
            } else {
                "Save your work?"
            })
            .primary_button_text(if no_default { "Replace" } else { "Save" })
            .secondary_button_text(if no_default { "Keep" } else { "Don't Save" })
            .close_button_text("Cancel")
            .default_button(if no_default {
                ContentDialogButton::None
            } else {
                ContentDialogButton::Primary
            })
            .content(dialog_content(&entity, self.upload))
            .on_result(on_result);

        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "Example1",
                    sample_definition!("ContentDialog/BasicContentDialogContent.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_row()
                        .child(
                            Button::new("ShowDialog")
                                .content("Show dialog")
                                .on_click(show(1)),
                        )
                        .child(output(self.dialog_result.clone())),
                )
                .source(include_str!("content_dialog.rs")),
            )
            .child(
                ControlExample::new(
                    "Example2",
                    sample_definition!("ContentDialog/ContentDialogWithoutDefault.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_row()
                        .child(
                            Button::new("ShowDialogNoDefault")
                                .content("Show dialog without a default action")
                                .on_click(show(2)),
                        )
                        .child(output(self.dialog_result_no_default.clone())),
                ),
            )
            .child(dialog)
    }
}
