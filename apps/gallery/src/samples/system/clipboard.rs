//! Port of WinUI-Gallery `Samples/Clipboard/ClipboardPage.xaml(.cs)`, on the GPUI
//! clipboard.

use std::{path::Path, sync::Arc, time::Duration};

use gpui::{
    AnyView, App, AppContext, ClipboardEntry, ClipboardItem, Context, Image as GpuiImage,
    ImageFormat, IntoElement, ParentElement, Render, SharedString, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use gpui_winui::{Button, Image, RichEditBox, Stretch, active_theme, paint::hsla, theme::keys};

use crate::{catalog::GALLERY_ROOT, control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ClipboardPage {
        // `richEditBox.Document.SetText(...)` in the constructor.
        text: "This text will be copied to the clipboard.".into(),
        confirmation: false,
        confirmation_generation: 0,
        pasted_text: "Click the button!".into(),
        image_status: None,
        pasted_image: None,
    })
    .into()
}

struct ClipboardPage {
    text: SharedString,
    /// `ConfirmationClipboardVisible`.
    confirmation: bool,
    /// Counts copies, so an older two-second timer does not hide a newer
    /// confirmation.
    confirmation_generation: usize,
    pasted_text: SharedString,
    /// `ImageStatusText` (collapsed while `None`).
    image_status: Option<SharedString>,
    /// `PastedImage` (collapsed while `None`).
    pasted_image: Option<Arc<GpuiImage>>,
}

fn rainier() -> std::path::PathBuf {
    Path::new(GALLERY_ROOT).join("Assets/SampleMedia/rainier.jpg")
}

impl ClipboardPage {
    /// `CopyText_Click`.
    fn copy_text(&mut self, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(self.text.to_string()));
        self.confirmation = true;
        self.confirmation_generation += 1;
        let generation = self.confirmation_generation;
        cx.notify();
        // Hide the confirmation text after 2 seconds.
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(2000))
                .await;
            this.update(cx, |page, cx| {
                if page.confirmation_generation == generation {
                    page.confirmation = false;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// `PasteText_Click`.
    fn paste_text(&mut self, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            self.pasted_text = text.into();
            cx.notify();
        }
    }

    /// `CopyImage_Click`.
    fn copy_image(&mut self, cx: &mut Context<Self>) {
        self.image_status = Some(match std::fs::read(rainier()) {
            Ok(bytes) => {
                cx.write_to_clipboard(ClipboardItem::new_image(&GpuiImage::from_bytes(
                    ImageFormat::Jpeg,
                    bytes,
                )));
                "Image copied to clipboard.".into()
            }
            Err(_) => "Error copying image to clipboard.".into(),
        });
        cx.notify();
    }

    /// `PasteImage_Click`.
    fn paste_image(&mut self, cx: &mut Context<Self>) {
        let image = cx.read_from_clipboard().and_then(|item| {
            item.into_entries().find_map(|entry| match entry {
                ClipboardEntry::Image(image) => Some(image),
                _ => None,
            })
        });
        match image {
            Some(image) => {
                self.pasted_image = Some(Arc::new(image));
                self.image_status = Some("Image pasted from clipboard.".into());
            }
            None => {
                self.image_status = Some("Bitmap format is not available in the clipboard.".into());
                self.pasted_image = None;
            }
        }
        cx.notify();
    }
}

impl Render for ClipboardPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let entity = cx.entity();
        let on = |f: fn(&mut ClipboardPage, &mut Context<ClipboardPage>)| {
            let entity = entity.clone();
            move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                entity.update(cx, f)
            }
        };
        let edit = entity.clone();

        let copy = div()
            .flex()
            .flex_col()
            .items_start()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_start()
                    .child(
                        div().mb(px(10.0)).child(
                            Button::new("CopyText")
                                .content("Copy Text to the Clipboard")
                                .on_click(on(ClipboardPage::copy_text)),
                        ),
                    )
                    .when(self.confirmation, |row| {
                        row.child(
                            div()
                                .pl(px(20.0))
                                .pt(px(5.0))
                                .child("Text copied to clipboard!"),
                        )
                    }),
            )
            .child(
                RichEditBox::new("richEditBox")
                    .accessibility_label("editor with custom menu")
                    .width(800.0)
                    .height(100.0)
                    .text(self.text.clone())
                    .on_text_changed(move |text, _, cx| {
                        let text = text.clone();
                        edit.update(cx, |page, _| page.text = text)
                    }),
            );

        let paste = div()
            .flex()
            .flex_col()
            .items_start()
            .child(
                div().mb(px(10.0)).child(
                    Button::new("PasteText")
                        .content("Paste Text from the Clipboard")
                        .on_click(on(ClipboardPage::paste_text)),
                ),
            )
            .child(
                div()
                    .pl(px(5.0))
                    .pt(px(5.0))
                    .underline()
                    .child("Clipboard:"),
            )
            .child(
                div()
                    .pl(px(5.0))
                    .pt(px(5.0))
                    .child(self.pasted_text.clone()),
            );

        let image = div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(10.0))
            .child(
                Image::new(rainier())
                    .stretch(Stretch::UniformToFill)
                    .w(px(200.0))
                    .h(px(150.0)),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(8.0))
                    .child(
                        Button::new("CopyImage")
                            .content("Copy Image to Clipboard")
                            .on_click(on(ClipboardPage::copy_image)),
                    )
                    .child(
                        Button::new("PasteImage")
                            .content("Paste Image from Clipboard")
                            .on_click(on(ClipboardPage::paste_image)),
                    ),
            )
            .when_some(self.image_status.clone(), |panel, status| {
                panel.child(
                    div()
                        .text_color(hsla(theme.color(keys::SYSTEM_FILL_COLOR_SUCCESS_BRUSH)))
                        .child(status),
                )
            })
            .when_some(self.pasted_image.clone(), |panel, pasted| {
                panel.child(
                    Image::new(pasted)
                        .stretch(Stretch::UniformToFill)
                        .w(px(200.0))
                        .h(px(150.0)),
                )
            });

        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "clipboard-1",
                    sample_definition!("Clipboard/CopyTextClipboard.txt"),
                )
                .example(copy)
                .source(include_str!("clipboard.rs")),
            )
            .child(
                ControlExample::new(
                    "clipboard-2",
                    sample_definition!("Clipboard/PasteTextClipboard.txt"),
                )
                .example(paste),
            )
            .child(
                ControlExample::new(
                    "clipboard-3",
                    sample_definition!("Clipboard/ClipboardCopyPasteImage.txt"),
                )
                .example(image),
            )
    }
}
