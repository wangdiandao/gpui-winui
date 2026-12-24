//! Port of WinUI-Gallery `Samples/ItemsView/ItemsViewPage.xaml`.

use std::rc::Rc;

use gpui::{
    AnyElement, AnyView, App, AppContext, Context, IntoElement, ParentElement, Render,
    SharedString, Styled, Window, div, px,
};
use gpui_winui::{
    CheckBox, ComboBox, Grid, GridItem, GridLength, ItemsView, Layout, LinedFlowItemsStretch,
    LinedFlowLayout, NumberBox, RadioButtons, SelectionMode, SpinButtonPlacement, StackLayout,
    ToggleState, UniformGridLayout, VerticalAlignment, active_theme, paint::hsla, text::TypeRamp,
    theme::keys,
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
    /// The "Layout" radio buttons: LinedFlowLayout (checked), UniformGridLayout, StackLayout.
    layout: usize,
    /// `nbLineSpacing` and `nbMinItemSpacing` (`Value="5"`), and the "Line height"
    /// radio buttons ("Large" is checked).
    line_spacing: f64,
    min_item_spacing: f64,
    small_line_height: bool,
    /// `nbSpacing` (`Value="5"`).
    stack_spacing: f64,
    /// `nbMinColumnSpacing`, `nbMinRowSpacing` (`Value="5"`), and
    /// `nbMaximumRowsOrColumns` (`Value="3"`).
    min_column_spacing: f64,
    min_row_spacing: f64,
    maximum_rows_or_columns: f64,
    /// `cmbSelectionMode` (`SelectedIndex="2"`) and `chkIsItemInvokedEnabled`.
    selection_mode: usize,
    item_invoked_enabled: bool,
}

/// `ItemsViewSelectionMode`, in the order of `cmbSelectionMode`.
const SELECTION_MODES: [(&str, SelectionMode); 4] = [
    ("None", SelectionMode::None),
    ("Single", SelectionMode::Single),
    ("Multiple", SelectionMode::Multiple),
    ("Extended", SelectionMode::Extended),
];

/// A `DefaultNumberBoxStyle` `NumberBox`: inline spin buttons, `SmallChange="1"`,
/// `MaxWidth="250"`, and `Margin="0,0,0,16"`.
fn layout_number_box(
    page: &gpui::Entity<ItemsViewPage>,
    id: &'static str,
    header: &'static str,
    (minimum, maximum): (f64, f64),
    value: f64,
    set: fn(&mut ItemsViewPage, f64),
) -> impl IntoElement {
    let page = page.clone();
    div().mb(px(16.0)).max_w(px(250.0)).child(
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
                    page.update(cx, |page, cx| {
                        set(page, value);
                        cx.notify();
                    })
                }
            }),
    )
}

/// A `FontWeight="SemiBold"` settings title with `Margin="0,15,0,10"`.
fn settings_title(text: &'static str) -> impl IntoElement {
    div()
        .mt(px(15.0))
        .mb(px(10.0))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .child(text)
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
            layout: 0,
            line_spacing: 5.0,
            min_item_spacing: 5.0,
            small_line_height: false,
            stack_spacing: 5.0,
            min_column_spacing: 5.0,
            min_row_spacing: 5.0,
            maximum_rows_or_columns: 3.0,
            selection_mode: 2,
            item_invoked_enabled: false,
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

impl ItemsViewPage {
    /// Example 2's options: the layout and the visible layout's settings.
    fn layout_options(&self, entity: &gpui::Entity<Self>) -> impl IntoElement {
        let layout = entity.clone();
        let line_height = entity.clone();
        let settings = match self.layout {
            1 => div()
                .flex()
                .flex_col()
                .child(settings_title("UniformGridLayout settings"))
                .child(layout_number_box(
                    entity,
                    "nbMinColumnSpacing",
                    "Minimum space between columns",
                    (0.0, 100.0),
                    self.min_column_spacing,
                    |page, value| page.min_column_spacing = value,
                ))
                .child(layout_number_box(
                    entity,
                    "nbMinRowSpacing",
                    "Minimum space between rows",
                    (0.0, 100.0),
                    self.min_row_spacing,
                    |page, value| page.min_row_spacing = value,
                ))
                .child(layout_number_box(
                    entity,
                    "nbMaximumRowsOrColumns",
                    "Maximum number of items per row before wrapping",
                    (1.0, 8.0),
                    self.maximum_rows_or_columns,
                    |page, value| page.maximum_rows_or_columns = value,
                )),
            2 => div()
                .flex()
                .flex_col()
                .child(settings_title("StackLayout settings"))
                .child(layout_number_box(
                    entity,
                    "nbSpacing",
                    "Space between rows",
                    (0.0, 100.0),
                    self.stack_spacing,
                    |page, value| page.stack_spacing = value,
                )),
            _ => div()
                .flex()
                .flex_col()
                .child(settings_title("LinedFlowLayout settings"))
                .child(layout_number_box(
                    entity,
                    "nbLineSpacing",
                    "Space between lines",
                    (0.0, 100.0),
                    self.line_spacing,
                    |page, value| page.line_spacing = value,
                ))
                .child(layout_number_box(
                    entity,
                    "nbMinItemSpacing",
                    "Minimum space between items on a line",
                    (0.0, 100.0),
                    self.min_item_spacing,
                    |page, value| page.min_item_spacing = value,
                ))
                .child(
                    RadioButtons::new("LinedFlowLayoutLineHeights")
                        .header("Line height")
                        .items(["Small", "Large"])
                        .selected_index(Some(usize::from(!self.small_line_height)))
                        .on_change(move |index, _, cx| {
                            line_height.update(cx, |page, cx| {
                                page.small_line_height = index == 0;
                                cx.notify();
                            })
                        }),
                ),
        };
        div()
            .min_w(px(300.0))
            .flex()
            .flex_col()
            .child(
                RadioButtons::new("ItemsViewLayouts")
                    .header("Layout")
                    .items(["LinedFlowLayout", "UniformGridLayout", "StackLayout"])
                    .selected_index(Some(self.layout))
                    .on_change(move |index, _, cx| {
                        layout.update(cx, |page, cx| {
                            page.layout = index;
                            cx.notify();
                        })
                    }),
            )
            // Each settings StackPanel has MinHeight="300".
            .child(settings.min_h(px(300.0)))
    }

    /// Example 3's options grid: `ColumnDefinitions="Auto, *"`.
    fn selection_options(&self, entity: &gpui::Entity<Self>) -> impl IntoElement {
        let mode = entity.clone();
        let invoked = entity.clone();
        let label = |text: &'static str, row: usize| {
            GridItem::new(div().mr(px(10.0)).child(text))
                .row(row)
                .vertical_alignment(VerticalAlignment::Center)
        };
        Grid::new("ItemsViewSelectionOptions")
            .min_w(px(200.0))
            .columns(GridLength::parse_list("Auto, *"))
            .rows(GridLength::parse_list("Auto, Auto"))
            .item(label("SelectionMode", 0))
            .item(
                GridItem::new(
                    ComboBox::new("cmbSelectionMode")
                        .accessibility_label("selection mode")
                        .stretch(true)
                        .items(SELECTION_MODES.map(|(name, _)| name))
                        .selected_index(Some(self.selection_mode))
                        .on_selection_changed(move |index, _, cx| {
                            // CmbSelectionMode_SelectionChanged.
                            if let Some(index) = index {
                                mode.update(cx, |page, cx| {
                                    page.selection_mode = index;
                                    cx.notify();
                                })
                            }
                        }),
                )
                .column(1),
            )
            .item(label("IsItemInvokedEnabled", 1))
            .item(
                GridItem::new(
                    CheckBox::new("chkIsItemInvokedEnabled")
                        .accessibility_label("is item invocation enabled?")
                        .checked(self.item_invoked_enabled)
                        .on_change(move |state: ToggleState, _, cx| {
                            // ChkIsItemInvokedEnabled_IsCheckedChanged clears the output.
                            invoked.update(cx, |page, cx| {
                                page.item_invoked_enabled = state.is_checked();
                                page.invocation_output = SharedString::default();
                                cx.notify();
                            })
                        }),
                )
                .row(1)
                .column(1),
            )
    }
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

        // The first item's size (Grid Width="150", the image at its aspect ratio) sizes
        // every item of a UniformGridLayout.
        let item_height = 150.0 / items[0].aspect_ratio();

        // 2. Swappable layouts: RbLayout_Checked swaps the layout and the item template.
        let lined = {
            let data = items.clone();
            let ratios = items.clone();
            let select_entity = entity.clone();
            let kind = self.layout;
            let layout = match kind {
                1 => Layout::UniformGrid(UniformGridLayout {
                    min_item_width: 150.0,
                    min_item_height: item_height,
                    min_column_spacing: self.min_column_spacing as f32,
                    min_row_spacing: self.min_row_spacing as f32,
                    maximum_rows_or_columns: Some(self.maximum_rows_or_columns.max(1.0) as usize),
                    ..UniformGridLayout::default()
                }),
                2 => Layout::Stack(StackLayout {
                    spacing: self.stack_spacing as f32,
                    ..StackLayout::default()
                }),
                _ => {
                    // ApplyLinedFlowLayoutLineHeight: 80 when "Small" is checked, else 160.
                    let line_height = if self.small_line_height { 80.0 } else { 160.0 };
                    let mut layout =
                        LinedFlowLayout::new(line_height, move |ix| ratios[ix].aspect_ratio());
                    layout.line_spacing = self.line_spacing as f32;
                    layout.min_item_spacing = self.min_item_spacing as f32;
                    layout.items_stretch = LinedFlowItemsStretch::Fill;
                    Layout::LinedFlow(layout)
                }
            };
            ItemsView::new(
                "SwappableLayoutsItemsView",
                data.len(),
                move |ix, window, cx| match kind {
                    // UniformGridLayoutItemTemplate.
                    1 => {
                        let image = fill_image(data[ix].image.clone())
                            .size_full()
                            .into_any_element();
                        caption_overlay(&data[ix], image, window, cx)
                    }
                    // StackLayoutItemTemplate: a RelativePanel Width="480" MinHeight="80"
                    // MaxHeight="100".
                    2 => div()
                        .w(px(480.0))
                        .min_h(px(80.0))
                        .max_h(px(100.0))
                        .overflow_hidden()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_start()
                                .child(
                                    fill_image(data[ix].image.clone())
                                        .flex_none()
                                        .w(px(24.0))
                                        .h(px(16.0))
                                        .mt(px(4.0)),
                                )
                                .child(
                                    text(TypeRamp::BodyStrong, data[ix].title.clone(), window, cx)
                                        .ml(px(8.0)),
                                ),
                        )
                        .child(
                            text(TypeRamp::Caption, data[ix].description.clone(), window, cx)
                                .mt(px(4.0))
                                .mr(px(8.0))
                                .mb(px(4.0)),
                        )
                        .into_any_element(),
                    // LinedFlowLayoutItemTemplate.
                    _ => {
                        let image = fill_image(data[ix].image.clone())
                            .size_full()
                            .min_w(px(70.0))
                            .into_any_element();
                        caption_overlay(&data[ix], image, window, cx)
                    }
                },
            )
            .layout(layout)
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

        // 3. Item invocation and selection with a UniformGridLayout.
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
            .selection_mode(SELECTION_MODES[self.selection_mode].1)
            .item_invoked_enabled(self.item_invoked_enabled)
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
                )
                .options(self.layout_options(&entity)),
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
                )
                .options(self.selection_options(&entity)),
            )
    }
}
