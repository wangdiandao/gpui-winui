//! Port of WinUI-Gallery `Samples/ItemsView/ItemsViewPage.xaml`.

use std::rc::Rc;

use gpui::{
    AnyElement, AnyView, App, AppContext, Context, IntoElement, ParentElement, Render,
    SharedString, Styled, Window, div, px,
};
use gpui_winui::{
    ItemsView, Layout, LinedFlowItemsStretch, LinedFlowLayout, SelectionMode, UniformGridLayout,
    active_theme, paint::hsla, text::TypeRamp, theme::keys,
};

use super::data::{DataObject, fill_image, output, paragraph, text};
use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ItemsViewPage::new()).into()
}

struct ItemsViewPage {
    items: Rc<Vec<DataObject>>,
    basic_selected: Vec<usize>,
    lined_selected: Vec<usize>,
    modes_selected: Vec<usize>,
    basic_output: SharedString,
    invocation_output: SharedString,
    selection_output: SharedString,
}

impl ItemsViewPage {
    fn new() -> Self {
        Self {
            items: Rc::new(DataObject::all(true)),
            basic_selected: Vec::new(),
            lined_selected: Vec::new(),
            modes_selected: Vec::new(),
            basic_output: SharedString::default(),
            invocation_output: SharedString::default(),
            selection_output: SharedString::default(),
        }
    }
}

/// The translucent caption bar of `LinedFlowLayoutItemTemplate` and
/// `UniformGridLayoutItemTemplate`.
fn caption_overlay(item: &DataObject, image: AnyElement, window: &Window, cx: &App) -> AnyElement {
    let theme = active_theme(cx);
    div()
        .relative()
        .size_full()
        .child(image)
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(px(40.0))
                .px(px(5.0))
                .py(px(1.0))
                .bg(hsla(
                    theme.color(keys::SYSTEM_CONTROL_BACKGROUND_BASE_MEDIUM_BRUSH),
                ))
                .opacity(0.75)
                .text_color(hsla(
                    theme.color(keys::SYSTEM_CONTROL_FOREGROUND_ALT_HIGH_BRUSH),
                ))
                .child(div().child(item.title.clone()))
                .child(text(
                    TypeRamp::Caption,
                    format!("{} Likes", item.likes),
                    window,
                    cx,
                )),
        )
        .into_any_element()
}

impl Render for ItemsViewPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let items = self.items.clone();

        // 1. Basic ItemsView with the default StackLayout.
        let basic = {
            let data = items.clone();
            let invoked = items.clone();
            let invoke_entity = entity.clone();
            let select_entity = entity.clone();
            ItemsView::new("BasicItemsView", data.len(), move |ix, _, _| {
                fill_image(data[ix].image.clone())
                    .m(px(4.0))
                    .w(px(200.0 - 8.0))
                    .h(px(140.0 - 8.0))
                    .into_any_element()
            })
            // ItemContainer Width="200" Height="140" HorizontalAlignment="Left".
            .item_container(|_, container| container.w(px(200.0)).h(px(140.0)))
            .item_label({
                let data = items.clone();
                move |ix| data[ix].title.clone()
            })
            .item_invoked_enabled(true)
            .on_item_invoked(move |ix, _, cx| {
                let title = invoked[ix].title.clone();
                invoke_entity.update(cx, |page, cx| {
                    page.basic_output = format!("You invoked {title}.").into();
                    cx.notify();
                })
            })
            .selected(self.basic_selected.clone())
            .on_selection_changed(move |event, _, cx| {
                let selected = event.selected.clone();
                select_entity.update(cx, |page, cx| {
                    page.basic_selected = selected;
                    cx.notify();
                })
            })
            .w(px(220.0))
            .h(px(400.0))
        };

        // 2. Swappable layouts: LinedFlowLayout (the layout options are pending
        // RadioButtons and NumberBox).
        let lined = {
            let data = items.clone();
            let ratios = items.clone();
            let select_entity = entity.clone();
            let mut layout = LinedFlowLayout::new(160.0, move |ix| ratios[ix].aspect_ratio());
            layout.line_spacing = 5.0;
            layout.min_item_spacing = 5.0;
            layout.items_stretch = LinedFlowItemsStretch::Fill;
            ItemsView::new(
                "SwappableLayoutsItemsView",
                data.len(),
                move |ix, window, cx| {
                    let image = fill_image(data[ix].image.clone())
                        .size_full()
                        .min_w(px(70.0))
                        .into_any_element();
                    caption_overlay(&data[ix], image, window, cx)
                },
            )
            .layout(Layout::LinedFlow(layout))
            .item_label({
                let data = items.clone();
                move |ix| data[ix].title.clone()
            })
            .selected(self.lined_selected.clone())
            .on_selection_changed(move |event, _, cx| {
                let selected = event.selected.clone();
                select_entity.update(cx, |page, cx| {
                    page.lined_selected = selected;
                    cx.notify();
                })
            })
            .h(px(400.0))
            .w_full()
            .max_w(px(500.0))
        };

        // 3. Item invocation and selection with a UniformGridLayout. The first item's
        // size (Grid Width="150", the image at its aspect ratio) sizes every item.
        let item_height = 150.0 / items[0].aspect_ratio();
        let modes = {
            let data = items.clone();
            let invoked = items.clone();
            let invoke_entity = entity.clone();
            let select_entity = entity.clone();
            ItemsView::new(
                "SwappableSelectionModesItemsView",
                data.len(),
                move |ix, window, cx| {
                    let image = fill_image(data[ix].image.clone())
                        .size_full()
                        .into_any_element();
                    caption_overlay(&data[ix], image, window, cx)
                },
            )
            .layout(Layout::UniformGrid(UniformGridLayout {
                min_item_width: 150.0,
                min_item_height: item_height,
                min_column_spacing: 5.0,
                min_row_spacing: 5.0,
                maximum_rows_or_columns: Some(3),
                ..UniformGridLayout::default()
            }))
            .item_label({
                let data = items.clone();
                move |ix| data[ix].title.clone()
            })
            .selection_mode(SelectionMode::Multiple)
            .on_item_invoked(move |ix, _, cx| {
                let title = invoked[ix].title.clone();
                invoke_entity.update(cx, |page, cx| {
                    page.invocation_output = format!("You invoked {title}.").into();
                    cx.notify();
                })
            })
            .selected(self.modes_selected.clone())
            .on_selection_changed(move |event, _, cx| {
                let selected = event.selected.clone();
                select_entity.update(cx, |page, cx| {
                    page.selection_output =
                        format!("You have selected {} item(s).", selected.len()).into();
                    page.modes_selected = selected;
                    cx.notify();
                })
            })
            .h(px(400.0))
            .w_full()
            .max_w(px(500.0))
        };

        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new("Example1", sample_definition!("ItemsView/BasicItemsview.txt"))
                    .example(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .mb(px(15.0))
                                    .child("This is a basic ItemsView which uses its default StackLayout layout and a simple ItemTemplate.")
                                    .child("Hit the Enter key, double-click or double-tap an item to invoke it."),
                            )
                            .child(basic)
                            .child(output(self.basic_output.clone(), window, cx)),
                    )
                    .source(include_str!("items_view.rs")),
            )
            .child(
                ControlExample::new(
                    "Example2",
                    sample_definition!("ItemsView/ItemsviewSwappableLayouts.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .w_full()
                        .child(div().mb(px(15.0)).child(
                            "Use the options on the right to control different layout customizations to the ItemsView below.",
                        ))
                        .child(lined),
                ),
            )
            .child(
                ControlExample::new(
                    "Example3",
                    sample_definition!("ItemsView/ItemsviewItemInvocationSelection.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .w_full()
                        .child(
                            div()
                                .mb(px(15.0))
                                .child(paragraph(None, "You can enable four different selection modes on the right."))
                                .child(paragraph(Some("None"), "disables selection all together."))
                                .child(paragraph(Some("Single"), "allows for only one item to be selected in the collection."))
                                .child(paragraph(
                                    Some("Multiple"),
                                    "causes checkboxes to appear within the items, so that multiple items can be chosen from the collection.",
                                ))
                                .child(paragraph(
                                    Some("Extended"),
                                    "allows the user to select multiple items by using Ctrl+Click to select the individual items they want, or Shift+Click to select a range of contiguous items.",
                                )),
                        )
                        .child(modes)
                        .child(output(self.invocation_output.clone(), window, cx))
                        .child(output(self.selection_output.clone(), window, cx)),
                ),
            )
    }
}
