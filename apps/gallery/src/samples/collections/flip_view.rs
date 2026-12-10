//! Port of WinUI-Gallery `Samples/FlipView/FlipViewPage.xaml`.

use std::rc::Rc;

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ObjectFit, ParentElement, Render, Rgba,
    SharedString, Styled, StyledImage, Window, div, img, px, rgba,
};
use gpui_winui::{FlipView, Orientation, text::TypeRamp, theme::Color};

use super::data::{media, text};
use crate::{
    catalog::{self, Item},
    control_example::ControlExample,
    sample_definition,
};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| FlipViewPage::default()).into()
}

#[derive(Default)]
struct FlipViewPage {
    selected: [usize; 3],
}

const IMAGES: [(&str, &str); 5] = [
    ("Cliff", "cliff.jpg"),
    ("Grapes", "grapes.jpg"),
    ("Rainier", "rainier.jpg"),
    ("Sunset", "sunset.jpg"),
    ("Valley", "valley.jpg"),
];

impl FlipViewPage {
    fn image_flip_view(
        &self,
        id: &'static str,
        slot: usize,
        orientation: Orientation,
        cx: &mut Context<Self>,
    ) -> FlipView {
        let entity = cx.entity();
        FlipView::new(id, IMAGES.len(), |ix, _, _| {
            // Image Stretch="Uniform" (the default).
            img(media(IMAGES[ix].1))
                .size_full()
                .object_fit(ObjectFit::Contain)
                .into_any_element()
        })
        .item_label(|ix| SharedString::from(IMAGES[ix].0))
        .orientation(orientation)
        .selected_index(self.selected[slot])
        .on_selection_changed(move |ix, _, cx| {
            entity.update(cx, |page, cx| {
                page.selected[slot] = ix;
                cx.notify();
            })
        })
        .h(px(270.0))
        .max_w(px(400.0))
        .w_full()
        .accessibility_label("list")
    }
}

impl Render for FlipViewPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Items = ControlInfoDataSource.Instance.Groups.Take(3).SelectMany(g => g.Items).
        let items: Rc<Vec<&'static Item>> = Rc::new(
            catalog::groups()
                .iter()
                .take(3)
                .flat_map(|group| &group.items)
                .collect(),
        );
        let entity = cx.entity();
        let bound =
            {
                let data = items.clone();
                FlipView::new("FlipView2", items.len(), move |ix, window, cx| {
                    let item = data[ix];
                    div()
                        .size_full()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .items_center()
                                .justify_center()
                                .children(item.image_file().map(|path| {
                                    img(path).w(px(36.0)).object_fit(ObjectFit::Contain)
                                })),
                        )
                        .child(
                            div()
                                .h(px(60.0))
                                .flex()
                                .justify_center()
                                .bg(rgba(0xFFFFFFA5))
                                .child(
                                    text(TypeRamp::Title, item.title.clone(), window, cx)
                                        .px(px(12.0))
                                        .py(px(12.0))
                                        .text_color(Rgba {
                                            r: 0.0,
                                            g: 0.0,
                                            b: 0.0,
                                            a: 1.0,
                                        }),
                                ),
                        )
                        .into_any_element()
                })
                .item_label({
                    let data = items.clone();
                    move |ix| data[ix].title.clone().into()
                })
                .border(Color::from_argb(0xFF00_0000), 1.0)
                .selected_index(self.selected[1])
                .on_selection_changed(move |ix, _, cx| {
                    entity.update(cx, |page, cx| {
                        page.selected[1] = ix;
                        cx.notify();
                    })
                })
                .h(px(180.0))
                .max_w(px(400.0))
                .w_full()
                .accessibility_label("list")
            };

        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "Example1",
                    sample_definition!("FlipView/SimpleFlipviewItemsDeclared.txt"),
                )
                .example(self.image_flip_view("FlipView1", 0, Orientation::Horizontal, cx))
                .source(include_str!("flip_view.rs")),
            )
            .child(
                ControlExample::new(
                    "Example2",
                    sample_definition!("FlipView/FlipviewShowingBoundData.txt"),
                )
                .example(bound),
            )
            .child(
                ControlExample::new(
                    "Example3",
                    sample_definition!("FlipView/VerticalFlipview.txt"),
                )
                .example(self.image_flip_view(
                    "FlipView3",
                    2,
                    Orientation::Vertical,
                    cx,
                )),
            )
    }
}
