//! Port of WinUI-Gallery `Samples/BreadcrumbBar/BreadcrumbBarPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div,
};
use gpui_winui::{BreadcrumbBar, Button};

use crate::{control_example::ControlExample, sample_definition};

const FOLDERS_STRING: [&str; 8] = [
    "Home",
    "Documents",
    "Design",
    "Northwind",
    "Images",
    "Folder1",
    "Folder2",
    "Folder3",
];

const DEFAULT_FOLDERS: [&str; 4] = ["Home", "Folder1", "Folder2", "Folder3"];

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| BreadcrumbBarPage {
        folders: DEFAULT_FOLDERS.to_vec(),
    })
    .into()
}

struct BreadcrumbBarPage {
    folders: Vec<&'static str>,
}

impl Render for BreadcrumbBarPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let clicked = entity.clone();
        let reset = entity.clone();
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "Example1",
                    sample_definition!("BreadcrumbBar/BreadcrumbbarControl.txt"),
                )
                .example(BreadcrumbBar::new("BreadcrumbBar1").items(FOLDERS_STRING))
                .source(include_str!("breadcrumb_bar.rs")),
            )
            .child(
                ControlExample::new(
                    "Example2",
                    sample_definition!("BreadcrumbBar/BreadcrumbbarControlCustomDatatemplate.txt"),
                )
                .example(
                    BreadcrumbBar::new("BreadcrumbBar2")
                        .items(self.folders.clone())
                        .on_item_clicked(move |index, _, cx| {
                            // BreadcrumbBar2_ItemClicked: remove the items after the clicked one.
                            clicked.update(cx, |page, cx| {
                                page.folders.truncate(index + 1);
                                cx.notify();
                            });
                        }),
                )
                .options(
                    Button::new("ResetSampleBtn")
                        .content("Reset sample")
                        .on_click(move |_, _, cx| {
                            // ResetSampleButton_Click: add back the missing folders.
                            reset.update(cx, |page, cx| {
                                for folder in DEFAULT_FOLDERS {
                                    if !page.folders.contains(&folder) {
                                        page.folders.push(folder);
                                    }
                                }
                                cx.notify();
                            });
                        }),
                ),
            )
    }
}
