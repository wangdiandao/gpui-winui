//! Port of WinUI-Gallery `Samples/GridView/GridViewPage.xaml`.

use std::{collections::HashMap, rc::Rc};

use gpui::{
    AnyElement, AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render,
    SharedString, Styled, StyledImage, Window, div, px,
};
use gpui_winui::{
    CheckBox, ComboBox, GridView, NumberBox, RadioButtons, SelectionChangedEvent, SelectionMode,
    SpinButtonPlacement, ToggleButton, ToggleState, active_theme,
    paint::hsla,
    text::TypeRamp,
    theme::{Thickness, keys},
};

use super::data::{DataObject, fill_image, output, text};
use crate::{control_example::ControlExample, sample_definition};

/// The `ItemTemplate` `RadioButtons` (their `Tag`s name the templates).
const TEMPLATES: [&str; 4] = ["Image", "Icon/Text", "Image/Text", "Text"];
/// The `SelectionMode` `ComboBox` items, in `ListViewSelectionMode` order.
const SELECTION_MODES: [&str; 4] = ["None", "Single", "Multiple", "Extended"];

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| GridViewPage::new()).into()
}

struct GridViewPage {
    items: Rc<Vec<DataObject>>,
    selection: HashMap<&'static str, Vec<usize>>,
    click_output0: SharedString,
    click_output: SharedString,
    selection_output: SharedString,
    /// `ColumnSpace`, `RowSpace`, and `WrapItemCount` (`Value="5"`, `"5"`, `"3"`).
    column_space: f64,
    row_space: f64,
    wrap_item_count: f64,
    /// The checked `ItemTemplate` radio button (`ImageTemplate` is checked).
    template: usize,
    right_to_left: bool,
    item_click: bool,
    /// The `SelectionMode` `ComboBox` (`SelectedIndex="1"`).
    selection_mode: usize,
}

impl GridViewPage {
    fn new() -> Self {
        Self {
            items: Rc::new(DataObject::all(false)),
            selection: HashMap::new(),
            click_output0: SharedString::default(),
            click_output: SharedString::default(),
            selection_output: SharedString::default(),
            column_space: 5.0,
            row_space: 5.0,
            wrap_item_count: 3.0,
            template: 0,
            right_to_left: false,
            item_click: false,
            selection_mode: 1,
        }
    }
}

/// `ImageTemplate`: a 190x130 `UniformToFill` image.
fn image_template(item: &DataObject) -> AnyElement {
    fill_image(item.image.clone())
        .w(px(190.0))
        .h(px(130.0))
        .into_any_element()
}

/// `IconTextTemplate`: a `RelativePanel` `Width="280"` `MinHeight="160"` with an
/// 18 px image, the title to its right, and the description below the title.
fn icon_text_template(item: &DataObject, window: &Window, cx: &App) -> AnyElement {
    div()
        .w(px(280.0))
        .min_h(px(160.0))
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .flex_row()
                .items_start()
                .child(
                    gpui::img(item.image.clone())
                        .object_fit(gpui::ObjectFit::Contain)
                        .w(px(18.0))
                        .h(px(18.0 / item.aspect_ratio()))
                        .mt(px(4.0)),
                )
                .child(text(TypeRamp::BodyStrong, item.title.clone(), window, cx).ml(px(8.0))),
        )
        .child(
            text(TypeRamp::Caption, item.description.clone(), window, cx)
                .mt(px(4.0))
                .mr(px(8.0)),
        )
        .into_any_element()
}

/// `ImageTextTemplate`: a `Width="280"` grid with a 100 px tall image and the title,
/// views, and likes beside it.
fn image_text_template(item: &DataObject, window: &Window, cx: &App) -> AnyElement {
    let height = 100.0;
    let width = height * item.aspect_ratio();
    div()
        .w(px(280.0))
        .flex()
        .flex_row()
        .items_start()
        .child(
            gpui::img(item.image.clone())
                .object_fit(gpui::ObjectFit::Fill)
                .flex_none()
                .w(px(width))
                .h(px(height)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .ml(px(8.0))
                .mb(px(8.0))
                .flex()
                .flex_col()
                .child(text(TypeRamp::Subtitle, item.title.clone(), window, cx).mb(px(8.0)))
                .child(text(
                    TypeRamp::Caption,
                    format!("{} Views ", item.views),
                    window,
                    cx,
                ))
                .child(text(
                    TypeRamp::Caption,
                    format!("{} Likes", item.likes),
                    window,
                    cx,
                )),
        )
        .into_any_element()
}

/// `TextTemplate`: a `Width="240"` horizontal `StackPanel` with the title.
fn text_template(item: &DataObject, window: &Window, cx: &App) -> AnyElement {
    div()
        .w(px(240.0))
        .flex()
        .flex_row()
        .child(text(TypeRamp::Title, item.title.clone(), window, cx).ml(px(8.0)))
        .into_any_element()
}

/// `ImageOverlayTemplate`: a 100 px wide image with a translucent caption bar.
fn image_overlay_template(item: &DataObject, height: f32, window: &Window, cx: &App) -> AnyElement {
    let theme = active_theme(cx);
    let alt = hsla(theme.color(keys::SYSTEM_CONTROL_FOREGROUND_ALT_HIGH_BRUSH));
    div()
        .relative()
        .w(px(100.0))
        .h(px(height))
        .child(fill_image(item.image.clone()).size_full())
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
                .text_color(alt)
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

fn selection_mode(index: usize) -> SelectionMode {
    [
        SelectionMode::None,
        SelectionMode::Single,
        SelectionMode::Multiple,
        SelectionMode::Extended,
    ][index]
}

impl GridViewPage {
    fn bind(
        &self,
        key: &'static str,
        entity: &Entity<Self>,
        count_output: bool,
    ) -> (
        Vec<usize>,
        impl Fn(&SelectionChangedEvent, &mut Window, &mut App) + 'static,
    ) {
        let selected = self.selection.get(key).cloned().unwrap_or_default();
        let entity = entity.clone();
        (
            selected,
            move |event: &SelectionChangedEvent, _: &mut Window, cx: &mut App| {
                entity.update(cx, |page, cx| {
                    page.selection.insert(key, event.selected.clone());
                    if count_output {
                        page.selection_output =
                            format!("You have selected {} item(s).", event.selected.len()).into();
                    }
                    cx.notify();
                })
            },
        )
    }

    /// A `DefaultNumberBoxStyle` `NumberBox` (inline spin buttons, `SmallChange="1"`,
    /// stretched up to `MaxWidth="250"`, `Margin="0,0,0,16"`) for a layout option.
    fn layout_number_box(
        entity: &Entity<Self>,
        id: &'static str,
        header: &'static str,
        (minimum, maximum): (f64, f64),
        value: f64,
        set: fn(&mut Self, f64),
    ) -> impl IntoElement {
        let entity = entity.clone();
        div().mb(px(16.0)).max_w(px(208.0)).child(
            NumberBox::new(id)
                .header(header)
                .accessibility_label(header)
                .spin_button_placement(SpinButtonPlacement::Inline)
                .small_change(1.0)
                .minimum(minimum)
                .maximum(maximum)
                .value(value)
                .on_value_changed(move |value, _, cx| {
                    if value.is_finite() {
                        entity.update(cx, |page, cx| {
                            set(page, value);
                            cx.notify();
                        })
                    }
                }),
        )
    }
}

impl Render for GridViewPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();

        let basic = {
            let (selected, on_change) = self.bind("BasicGridView", &entity, false);
            let data = self.items.clone();
            let click_data = self.items.clone();
            let click_entity = entity.clone();
            GridView::new("BasicGridView", data.len(), move |ix, _, _| {
                image_template(&data[ix])
            })
            .item_label({
                let data = self.items.clone();
                move |ix| data[ix].title.clone()
            })
            .item_click_enabled(true)
            .on_item_click(move |ix, _, cx| {
                let title = click_data[ix].title.clone();
                click_entity.update(cx, |page, cx| {
                    page.click_output0 = format!("You clicked {title}.").into();
                    cx.notify();
                })
            })
            .selected(selected)
            .on_selection_changed(on_change)
        };

        // ItemsWrapGrid gives every item the size of the first.
        let overlay_height = 100.0 / self.items[0].aspect_ratio();
        let styled = {
            let (selected, on_change) = self.bind("StyledGrid", &entity, false);
            let data = self.items.clone();
            // NumberBox_ValueChanged: Margin = (column, row, column, row) on every item,
            // MaximumRowsOrColumns = WrapItemCount.
            let column = self.column_space as i32 as f32;
            let row = self.row_space as i32 as f32;
            GridView::new("StyledGrid", data.len(), move |ix, window, cx| {
                image_overlay_template(&data[ix], overlay_height, window, cx)
            })
            .item_label({
                let items = self.items.clone();
                move |ix| items[ix].title.clone().into()
            })
            .item_margin(Thickness::new(column, row, column, row))
            .maximum_columns(self.wrap_item_count as usize)
            .selected(selected)
            .on_selection_changed(on_change)
        };

        let content = {
            let (selected, on_change) = self.bind("ContentGridView", &entity, true);
            let data = self.items.clone();
            let click_data = self.items.clone();
            let click_entity = entity.clone();
            let template = self.template;
            GridView::new("ContentGridView", data.len(), move |ix, window, cx| {
                // ItemTemplate_Checked: ContentGridView.ItemTemplate = Resources[Tag].
                match template {
                    1 => icon_text_template(&data[ix], window, cx),
                    2 => image_text_template(&data[ix], window, cx),
                    3 => text_template(&data[ix], window, cx),
                    _ => image_template(&data[ix]),
                }
            })
            .item_label({
                let data = self.items.clone();
                move |ix| data[ix].title.clone()
            })
            .right_to_left(self.right_to_left)
            .item_click_enabled(self.item_click)
            .on_item_click(move |ix, _, cx| {
                // ContentGridView_ItemClick.
                let title = click_data[ix].title.clone();
                click_entity.update(cx, |page, cx| {
                    page.click_output = format!("You clicked {title}.").into();
                    cx.notify();
                })
            })
            .selection_mode(selection_mode(self.selection_mode))
            .selected(selected)
            .on_selection_changed(on_change)
        };

        let layout_options = div()
            .flex()
            .flex_col()
            .child(Self::layout_number_box(
                &entity,
                "ColumnSpace",
                "Space between columns",
                (0.0, 100.0),
                self.column_space,
                |page, value| page.column_space = value,
            ))
            .child(Self::layout_number_box(
                &entity,
                "RowSpace",
                "Space between rows",
                (0.0, 100.0),
                self.row_space,
                |page, value| page.row_space = value,
            ))
            .child(Self::layout_number_box(
                &entity,
                "WrapItemCount",
                "Maximum number of items before wrapping",
                (1.0, 8.0),
                self.wrap_item_count,
                |page, value| page.wrap_item_count = value,
            ));

        let template_entity = entity.clone();
        let flow_entity = entity.clone();
        let click_entity = entity.clone();
        let mode_entity = entity.clone();
        let small = |content: &'static str| {
            // MaxWidth="150" FontSize="13" TextWrapping="Wrap", ending in a LineBreak.
            div()
                .max_w(px(150.0))
                .text_size(px(13.0))
                .child(content)
                .child(div().child("\u{200B}"))
        };
        let content_options = div()
            .flex()
            .flex_col()
            .child(
                RadioButtons::new("ItemTemplate")
                    .header("ItemTemplate")
                    .items(TEMPLATES)
                    .selected_index(Some(self.template))
                    .on_change(move |index, _, cx| {
                        template_entity.update(cx, |page, cx| {
                            page.template = index;
                            cx.notify();
                        })
                    }),
            )
            .child(
                div().mt(px(8.0)).child(
                    ToggleButton::new("FlowDirectionToggle")
                        .content("Reverse FlowDirection")
                        .checked(self.right_to_left)
                        .on_change(move |_, _, cx| {
                            // FlowDirectionCheckBox_Click flips LeftToRight and RightToLeft.
                            flow_entity.update(cx, |page, cx| {
                                page.right_to_left = !page.right_to_left;
                                cx.notify();
                            })
                        }),
                ),
            )
            .child(div().mt(px(18.0)).mb(px(10.0)).child("GridView Properties"))
            .child(small(
                "Turning on IsItemClickEnabled will allow the user to click on an item (and print output below the GridView), regardless of selection mode.",
            ))
            .child(
                CheckBox::new("ItemClickCheckBox")
                    .content("IsItemClickEnabled")
                    .checked(self.item_click)
                    .on_change(move |state: ToggleState, _, cx| {
                        // ItemClickCheckBox_Click clears ClickOutput.
                        click_entity.update(cx, |page, cx| {
                            page.item_click = state.is_checked();
                            page.click_output = SharedString::default();
                            cx.notify();
                        })
                    }),
            )
            .child(
                div().mt(px(12.0)).child(
                    ComboBox::new("SelectionModeComboBox")
                        .header("SelectionMode")
                        .items(SELECTION_MODES)
                        .selected_index(Some(self.selection_mode))
                        .on_selection_changed(move |index, _, cx| {
                            let Some(index) = index else { return };
                            // SelectionModeComboBox_SelectionChanged.
                            mode_entity.update(cx, |page, cx| {
                                page.selection_mode = index;
                                if index == 0 {
                                    page.selection_output = SharedString::default();
                                }
                                cx.notify();
                            })
                        }),
                ),
            );

        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "gridview-1",
                    sample_definition!("GridView/BasicGridviewSimpleDatatemplate.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .mb(px(15.0))
                                .child("This is a basic GridView that has the full source code below.")
                                .child("Other samples on this page display only the additional markup needed to customize the specific GridView."),
                        )
                        .child(basic)
                        .child(output(self.click_output0.clone(), window, cx)),
                )
                .source(include_str!("grid_view.rs")),
            )
            .child(
                ControlExample::new(
                    "gridview-2",
                    sample_definition!("GridView/GridviewLayoutCustomization.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .child(div().mb(px(15.0)).child(
                            "Use the options on the right to control different layout customizations to the GridView below.",
                        ))
                        .child(styled),
                )
                .options(layout_options),
            )
            .child(
                ControlExample::new(
                    "gridview-3",
                    sample_definition!("GridView/ContentInsideGridview.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .child(content)
                        .child(output(self.click_output.clone(), window, cx))
                        .child(output(self.selection_output.clone(), window, cx)),
                )
                .options(content_options),
            )
    }
}
