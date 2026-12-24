//! Port of WinUI-Gallery `Samples/TableView/TableViewPage.xaml` with its sample data
//! (`TableViewSampleItem.cs`).

use std::{collections::HashSet, rc::Rc};

use gpui::{
    AnyElement, AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render,
    SharedString, Styled, Window, div, px,
};
use gpui_winui::{
    Button, ComboBox, FontIcon, GridLength, HorizontalAlignment, InfoBar, InfoBarSeverity,
    PersonPicture, ProgressBar, RatingControl, SortDirection, TableView,
    TableViewCellEditEndingEvent, TableViewColumn, TableViewDensity, TableViewEditAction,
    TableViewFrozenEdge, TableViewGridLinesVisibility, TableViewGroup, TableViewSelectionMode,
    TableViewSortCycle, TableViewSortedEvent, TextBox, ToggleSwitch, active_theme,
    icons::Glyph,
    paint::hsla,
    text::{TextSpec, TypeRamp},
    theme::keys,
};

use super::data::text;
use crate::{control_example::ControlExample, copy_button::CopyButton, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| TableViewPage::new()).into()
}

/// `TableViewSampleItem`.
#[derive(Clone, Debug)]
struct SampleItem {
    id: usize,
    name: SharedString,
    category: SharedString,
    value: u32,
}

impl SampleItem {
    /// `TableViewSampleItem.CreateItems`.
    fn create(count: usize) -> Vec<Self> {
        const CATEGORIES: [&str; 3] = ["Alpha", "Beta", "Gamma"];
        const VALUES: [u32; 5] = [25, 80, 50, 100, 10];
        (0..count)
            .map(|index| Self {
                id: index + 1,
                name: format!("Item {}", index + 1).into(),
                category: CATEGORIES[index % CATEGORIES.len()].into(),
                value: VALUES[index % VALUES.len()],
            })
            .collect()
    }

    fn status(&self) -> &'static str {
        if self.id.is_multiple_of(2) {
            "Paused"
        } else {
            "Active"
        }
    }

    fn rating(&self) -> u32 {
        ((self.id - 1) % 5 + 1) as u32
    }

    fn automation_name(&self) -> SharedString {
        format!(
            "{}, ID {}, Category {}, Value {}",
            self.name, self.id, self.category, self.value
        )
        .into()
    }
}

/// A sort applied by the application, as `TableViewSource` does for `SortMemberPath`.
#[derive(Clone, Copy, Debug, Default)]
struct Sort {
    column: usize,
    direction: SortDirection,
}

impl Sort {
    fn direction(&self, column: usize) -> SortDirection {
        if self.column == column {
            self.direction
        } else {
            SortDirection::None
        }
    }

    /// The display order of `items` sorted by `key` (a stable sort).
    fn order<K: Ord>(
        &self,
        items: &[SampleItem],
        key: impl Fn(&SampleItem, usize) -> K,
    ) -> Vec<usize> {
        let mut order: Vec<usize> = (0..items.len()).collect();
        match self.direction {
            SortDirection::None => {}
            SortDirection::Ascending => order
                .sort_by(|&a, &b| key(&items[a], self.column).cmp(&key(&items[b], self.column))),
            SortDirection::Descending => order
                .sort_by(|&a, &b| key(&items[b], self.column).cmp(&key(&items[a], self.column))),
        }
        order
    }
}

/// A sort key: text or a number.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Key {
    Number(u64),
    Text(String),
}

struct TableViewPage {
    basic: Rc<Vec<SampleItem>>,
    basic_sort: Sort,
    basic_selected: Option<usize>,
    /// `SelectionModeComboBox`: Single, None.
    selection_mode: usize,
    resize_columns: bool,
    freeze_first: bool,
    sort_status: SharedString,
    selection_status: SharedString,

    grouping: Rc<Vec<SampleItem>>,
    filter: SharedString,
    /// `GroupByComboBox`: None, Category.
    group_by: usize,
    collapsed: HashSet<SharedString>,

    custom: Rc<Vec<SampleItem>>,
    custom_sort: Sort,

    editing: Rc<Vec<SampleItem>>,
    editing_selected: Option<usize>,
    read_only: bool,
    validation: Option<SharedString>,

    presentation: Rc<Vec<SampleItem>>,
    /// `DensityComboBox`: Compact, Standard, Comfortable.
    density: usize,
    /// `GridLinesComboBox`: All, Horizontal, Vertical, None.
    grid_lines: usize,
    banding: bool,
    empty: bool,
}

impl TableViewPage {
    fn new() -> Self {
        Self {
            basic: Rc::new(SampleItem::create(5)),
            basic_sort: Sort::default(),
            basic_selected: None,
            selection_mode: 0,
            resize_columns: true,
            freeze_first: true,
            sort_status: "Rows are in source order.".into(),
            selection_status: "No row selected.".into(),
            grouping: Rc::new(SampleItem::create(12)),
            filter: SharedString::default(),
            group_by: 1,
            collapsed: HashSet::new(),
            custom: Rc::new(SampleItem::create(5)),
            custom_sort: Sort::default(),
            editing: Rc::new(SampleItem::create(5)),
            editing_selected: None,
            read_only: false,
            validation: None,
            presentation: Rc::new(SampleItem::create(1000)),
            density: 1,
            grid_lines: 0,
            banding: true,
            empty: false,
        }
    }
}

/// A `TextBlock` with `TextWrapping="Wrap"`.
fn body(content: impl Into<SharedString>, window: &Window, cx: &App) -> AnyElement {
    text(TypeRamp::Body, content, window, cx).into_any_element()
}

/// The `TabularControlsResources` snippet in a `SampleCodePresenter` (no background,
/// `Consolas, Cascadia Code`, a `CopyButton` in a `ControlOnImageFillColorDefaultBrush`
/// border at the top right with `Margin="0,0,8,0"`).
const RESOURCE_CODE: &str = "<Application.Resources>
    <ResourceDictionary>
        <ResourceDictionary.MergedDictionaries>
            <XamlControlsResources xmlns=\"using:Microsoft.UI.Xaml.Controls\" />
            <TabularControlsResources xmlns=\"using:Microsoft.UI.Xaml.Controls.Tabular\" />
        </ResourceDictionary.MergedDictionaries>
    </ResourceDictionary>
</Application.Resources>";

fn resource_code(window: &Window, cx: &App) -> impl IntoElement {
    let theme = active_theme(cx);
    let body = TextSpec::ramp(theme, TypeRamp::Body);
    let mono = TextSpec::new("Consolas", f32::from(body.size), 400.0);
    div()
        .relative()
        .min_h(px(30.0))
        .child(
            div()
                .flex()
                .flex_col()
                .font(mono.font())
                .text_size(mono.size)
                .line_height(mono.line_height(window))
                .children(RESOURCE_CODE.lines().map(|line| {
                    div()
                        .whitespace_nowrap()
                        .child(SharedString::from(line.replace(' ', "\u{a0}")))
                })),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .right(px(8.0))
                .rounded(px(theme
                    .corner_radius(keys::CONTROL_CORNER_RADIUS)
                    .top_left))
                .bg(hsla(
                    theme.color(keys::CONTROL_ON_IMAGE_FILL_COLOR_DEFAULT_BRUSH),
                ))
                .child(CopyButton::new("TableViewResourceCode", RESOURCE_CODE)),
        )
}

fn options() -> gpui::Div {
    div().flex().flex_col().gap(px(12.0))
}

impl TableViewPage {
    fn basic_example(&self, entity: &Entity<Self>, window: &Window, cx: &App) -> ControlExample {
        let items = self.basic.clone();
        let sort = self.basic_sort;
        let order = sort.order(&items, |item, column| match column {
            1 => Key::Text(item.name.to_string()),
            2 => Key::Text(item.category.to_string()),
            _ => Key::Number(u64::from(item.value)),
        });
        let (id_items, name_items, category_items, value_items, label_items) = (
            items.clone(),
            items.clone(),
            items.clone(),
            items.clone(),
            items.clone(),
        );
        let sorted = entity.clone();
        let selected = entity.clone();
        let table = TableView::new(
            "BasicTable",
            [
                TableViewColumn::text("ID", move |i| id_items[i].id.to_string().into())
                    .can_resize(false)
                    .can_sort(false)
                    .frozen_edge(if self.freeze_first {
                        TableViewFrozenEdge::Leading
                    } else {
                        TableViewFrozenEdge::None
                    })
                    .width(GridLength::Pixel(80.0)),
                TableViewColumn::text("Name", move |i| name_items[i].name.clone())
                    .sort_cycle(TableViewSortCycle::AscendingDescendingNone)
                    .sort_direction(sort.direction(1))
                    .width(GridLength::Pixel(220.0)),
                TableViewColumn::text("Category", move |i| category_items[i].category.clone())
                    .sort_cycle(TableViewSortCycle::AscendingDescendingNone)
                    .sort_direction(sort.direction(2))
                    .width(GridLength::Pixel(180.0)),
                TableViewColumn::text("Value", move |i| value_items[i].value.to_string().into())
                    .sort_cycle(TableViewSortCycle::DescendingAscendingNone)
                    .sort_direction(sort.direction(3))
                    .width(GridLength::Pixel(140.0)),
            ],
        )
        .items(order)
        .h(px(280.0))
        .max_w(px(480.0))
        .horizontal_alignment(HorizontalAlignment::Left)
        .accessibility_label("Basic table")
        .row_label(move |i| label_items[i].automation_name())
        .can_user_resize_columns(self.resize_columns)
        .can_user_sort_columns(true)
        .read_only(true)
        .selection_mode(if self.selection_mode == 1 {
            TableViewSelectionMode::None
        } else {
            TableViewSelectionMode::Single
        })
        .selected(self.basic_selected)
        .on_selection_changed(move |item, _, cx| {
            // BasicTable_SelectionChanged.
            selected.update(cx, |page, cx| {
                page.basic_selected = item;
                page.selection_status = match item {
                    Some(item) => {
                        let item = &page.basic[item];
                        format!("Selected: {} (ID {}).", item.name, item.id).into()
                    }
                    None => "No row selected.".into(),
                };
                cx.notify();
            })
        })
        .on_sorted(move |event: &TableViewSortedEvent, _, cx| {
            // BasicTable_Sorted.
            sorted.update(cx, |page, cx| {
                page.basic_sort = Sort {
                    column: event.column,
                    direction: event.direction,
                };
                const HEADERS: [&str; 4] = ["ID", "Name", "Category", "Value"];
                page.sort_status = match event.direction {
                    SortDirection::None => "Rows are in source order.".into(),
                    SortDirection::Ascending => {
                        format!("Sorted by {}, ascending.", HEADERS[event.column]).into()
                    }
                    SortDirection::Descending => {
                        format!("Sorted by {}, descending.", HEADERS[event.column]).into()
                    }
                };
                cx.notify();
            })
        });

        let mode = entity.clone();
        let resize = entity.clone();
        let freeze = entity.clone();
        ControlExample::new("tableview-1", sample_definition!("TableView/BasicTable.txt"))
            .example(
                div()
                    .flex()
                    .flex_col()
                    .max_w_full()
                    .gap(px(12.0))
                    .child(body(
                        "Bind a collection to ItemsSource and define its columns. Select a header to sort or a row to select it. Drag a header's edge to resize. Freeze the first column and scroll horizontally to keep ID visible.",
                        window,
                        cx,
                    ))
                    .child(table)
                    .child(body(
                        "ID cannot be sorted or resized. Value sorts largest first; the third click restores source order.",
                        window,
                        cx,
                    ))
                    .child(body(self.sort_status.clone(), window, cx))
                    .child(body(self.selection_status.clone(), window, cx)),
            )
            .options(
                options()
                    .child(
                        ComboBox::new("SelectionModeComboBox")
                            .accessibility_label("Row selection mode")
                            .header("Selection mode")
                            .items(["Single", "None"])
                            .selected_index(Some(self.selection_mode))
                            .on_selection_change(move |index, _, cx| {
                                if let Some(index) = index {
                                    mode.update(cx, |page, cx| {
                                        page.selection_mode = index;
                                        if index == 1 && page.basic_selected.is_some() {
                                            // SelectionMode None clears the selection.
                                            page.basic_selected = None;
                                            page.selection_status = "No row selected.".into();
                                        }
                                        cx.notify();
                                    })
                                }
                            }),
                    )
                    .child(
                        ToggleSwitch::new("ResizeColumnsToggle")
                            .accessibility_label("Allow column resizing")
                            .header("Column resizing")
                            .is_on(self.resize_columns)
                            .off_content("Disabled")
                            .on_content("Enabled")
                            .on_change(move |on, _, cx| {
                                resize.update(cx, |page, cx| {
                                    page.resize_columns = on;
                                    cx.notify();
                                })
                            }),
                    )
                    .child(
                        ToggleSwitch::new("FreezeFirstColumnToggle")
                            .accessibility_label("Freeze the ID column")
                            .header("First column")
                            .is_on(self.freeze_first)
                            .off_content("Scrollable")
                            .on_content("Frozen")
                            .on_change(move |on, _, cx| {
                                freeze.update(cx, |page, cx| {
                                    page.freeze_first = on;
                                    cx.notify();
                                })
                            }),
                    ),
            )
            .source(include_str!("table_view.rs"))
    }

    fn grouping_example(&self, entity: &Entity<Self>, window: &Window, cx: &App) -> ControlExample {
        let items = self.grouping.clone();
        // FilterBox_TextChanged.
        let filter = self.filter.trim().to_lowercase();
        let visible: Vec<usize> = (0..items.len())
            .filter(|&i| {
                filter.is_empty()
                    || items[i].name.to_lowercase().contains(&filter)
                    || items[i].category.to_lowercase().contains(&filter)
            })
            .collect();
        let (name_items, category_items, value_items, label_items) =
            (items.clone(), items.clone(), items.clone(), items.clone());
        let mut table = TableView::new(
            "FilteringGroupingTable",
            [
                TableViewColumn::text("Name", move |i| name_items[i].name.clone())
                    .width(GridLength::Star(1.0)),
                TableViewColumn::text("Category", move |i| category_items[i].category.clone())
                    .width(GridLength::Pixel(140.0)),
                TableViewColumn::text("Value", move |i| value_items[i].value.to_string().into())
                    .width(GridLength::Pixel(100.0)),
            ],
        )
        .h(px(320.0))
        .max_w(px(480.0))
        .horizontal_alignment(HorizontalAlignment::Left)
        .accessibility_label("Filtered and grouped items")
        .row_label(move |i| label_items[i].automation_name())
        .can_user_resize_columns(false)
        .can_user_sort_columns(false)
        .read_only(true)
        .selection_mode(TableViewSelectionMode::None)
        .empty_template(|window, cx| {
            text(TypeRamp::Body, "No items match the filter.", window, cx)
                .m(px(24.0))
                .into_any_element()
        });
        if self.group_by == 1 {
            // GroupBy(item => item.Category): groups in order of first appearance.
            let mut buckets: Vec<(SharedString, Vec<usize>)> = Vec::new();
            for &i in &visible {
                let key = &items[i].category;
                match buckets.iter_mut().find(|(group, _)| group == key) {
                    Some((_, members)) => members.push(i),
                    None => buckets.push((key.clone(), vec![i])),
                }
            }
            let keys: Vec<SharedString> = buckets.iter().map(|(key, _)| key.clone()).collect();
            let groups: Vec<TableViewGroup> = buckets
                .into_iter()
                .map(|(key, members)| {
                    let expanded = !self.collapsed.contains(&key);
                    TableViewGroup::new(key, members).expanded(expanded)
                })
                .collect();
            let toggle = entity.clone();
            table =
                table
                    .groups(groups)
                    .on_group_expansion_changed(move |group, expanded, _, cx| {
                        let key = keys[group].clone();
                        toggle.update(cx, |page, cx| {
                            if expanded {
                                page.collapsed.remove(&key);
                            } else {
                                page.collapsed.insert(key);
                            }
                            cx.notify();
                        })
                    });
        } else {
            table = table.items(visible);
        }

        let filter_entity = entity.clone();
        let group_entity = entity.clone();
        let expand = entity.clone();
        let collapse = entity.clone();
        ControlExample::new(
            "tableview-2",
            sample_definition!("TableView/FilteringGroupingTable.txt"),
        )
        .example(
            div()
                .flex()
                .flex_col()
                .max_w_full()
                .gap(px(12.0))
                .child(body(
                    "Use one TableViewSource to filter and group the same collection. Filter by name or category, then change the grouping without clearing the filter.",
                    window,
                    cx,
                ))
                .child(
                    div().flex().child(
                        TextBox::new("FilterBox")
                            .width(300.0)
                            .accessibility_label("Filter by name or category")
                            .header("Filter by name or category")
                            .placeholder("Try Alpha or Item 2")
                            .text(self.filter.clone())
                            .on_text_changed(move |text, _, cx| {
                                let text = text.clone();
                                filter_entity.update(cx, |page, cx| {
                                    page.filter = text;
                                    cx.notify();
                                })
                            }),
                    ),
                )
                .child(table),
        )
        .options(
            options()
                .child(
                    ComboBox::new("GroupByComboBox")
                        .accessibility_label("Group rows by")
                        .header("Group by")
                        .items(["None", "Category"])
                        .selected_index(Some(self.group_by))
                        .on_selection_change(move |index, _, cx| {
                            if let Some(index) = index {
                                group_entity.update(cx, |page, cx| {
                                    page.group_by = index;
                                    cx.notify();
                                })
                            }
                        }),
                )
                .child(
                    div().flex().child(
                        Button::new("TableViewExpandAllGroupsButton")
                            .accessibility_label("Expand all groups")
                            .content("Expand all groups")
                            .on_click(move |_, _, cx| {
                                expand.update(cx, |page, cx| {
                                    page.collapsed.clear();
                                    cx.notify();
                                })
                            }),
                    ),
                )
                .child(
                    div().flex().child(
                        Button::new("TableViewCollapseAllGroupsButton")
                            .accessibility_label("Collapse all groups")
                            .content("Collapse all groups")
                            .on_click(move |_, _, cx| {
                                collapse.update(cx, |page, cx| {
                                    page.collapsed = page
                                        .grouping
                                        .iter()
                                        .map(|item| item.category.clone())
                                        .collect();
                                    cx.notify();
                                })
                            }),
                    ),
                ),
        )
    }

    fn custom_example(&self, entity: &Entity<Self>, window: &Window, cx: &App) -> ControlExample {
        let items = self.custom.clone();
        let sort = self.custom_sort;
        let order = sort.order(&items, |item, column| match column {
            0 => Key::Number(item.id as u64),
            1 => Key::Text(item.name.to_string()),
            2 => Key::Text(item.status().to_string()),
            3 => Key::Number(u64::from(item.value)),
            _ => Key::Number(u64::from(item.rating())),
        });
        let (id_items, item_items, tooltip_items, status_items, value_items, rating_items, labels) = (
            items.clone(),
            items.clone(),
            items.clone(),
            items.clone(),
            items.clone(),
            items.clone(),
            items.clone(),
        );
        let sorted = entity.clone();
        let table = TableView::new(
            "CustomColumnsTable",
            [
                TableViewColumn::text("ID", move |i| id_items[i].id.to_string().into())
                    .sort_direction(sort.direction(0))
                    .width(GridLength::Pixel(64.0)),
                TableViewColumn::template("Item", move |i, window, cx| {
                    let item = &item_items[i];
                    let theme = active_theme(cx);
                    // StackPanel Padding="12,6" Orientation="Horizontal" Spacing="12".
                    div()
                        .flex()
                        .flex_row()
                        .gap(px(12.0))
                        .px(px(12.0))
                        .py(px(6.0))
                        .child(
                            PersonPicture::new(("ItemPicture", i))
                                .size(32.0)
                                .display_name(item.name.clone()),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .justify_center()
                                .child(text(TypeRamp::BodyStrong, item.name.clone(), window, cx))
                                .child(
                                    text(TypeRamp::Caption, item.category.clone(), window, cx)
                                        .text_color(hsla(
                                            theme.color(keys::TEXT_FILL_COLOR_SECONDARY_BRUSH),
                                        )),
                                ),
                        )
                        .into_any_element()
                })
                .cell_tooltip(move |i| tooltip_items[i].name.clone())
                .header_tooltip("The item's name and category")
                .sort_direction(sort.direction(1))
                .width(GridLength::Pixel(200.0)),
                TableViewColumn::template("Status", move |i, window, cx| {
                    let theme = active_theme(cx);
                    // Border Margin="12,0" Padding="8,4" HorizontalAlignment="Left".
                    div()
                        .flex()
                        .child(
                            div()
                                .mx(px(12.0))
                                .px(px(8.0))
                                .py(px(4.0))
                                .rounded(px(theme
                                    .corner_radius(keys::CONTROL_CORNER_RADIUS)
                                    .top_left))
                                .bg(hsla(theme.color(keys::SUBTLE_FILL_COLOR_SECONDARY_BRUSH)))
                                .child(text(
                                    TypeRamp::Caption,
                                    status_items[i].status(),
                                    window,
                                    cx,
                                )),
                        )
                        .into_any_element()
                })
                .sort_direction(sort.direction(2))
                .width(GridLength::Pixel(120.0)),
                TableViewColumn::template("Value", move |i, window, cx| {
                    let value = value_items[i].value;
                    // Grid Padding="12,0" ColumnSpacing="12" with columns "*, 32".
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(12.0))
                        .px(px(12.0))
                        .child(
                            div().flex_1().child(
                                ProgressBar::new(("ItemProgress", i))
                                    .range(0.0, 100.0)
                                    .value(f64::from(value)),
                            ),
                        )
                        .child(div().w(px(32.0)).flex().justify_end().child(text(
                            TypeRamp::Body,
                            value.to_string(),
                            window,
                            cx,
                        )))
                        .into_any_element()
                })
                .sort_direction(sort.direction(3))
                .width(GridLength::Pixel(220.0)),
                TableViewColumn::template("Rating", move |i, _, _| {
                    // RatingControl Margin="12,0" IsReadOnly="True" MaxRating="5".
                    div()
                        .flex()
                        .mx(px(12.0))
                        .child(
                            RatingControl::new(("ItemRating", i))
                                .accessibility_label("Item rating")
                                .read_only(true)
                                .max_rating(5)
                                .value(Some(f64::from(rating_items[i].rating()))),
                        )
                        .into_any_element()
                })
                .sort_direction(sort.direction(4))
                .width(GridLength::Pixel(180.0)),
            ],
        )
        .items(order)
        .h(px(340.0))
        .max_w(px(900.0))
        .horizontal_alignment(HorizontalAlignment::Left)
        .accessibility_label("Table with custom cell templates")
        .row_label(move |i| labels[i].automation_name())
        .can_user_resize_columns(false)
        .can_user_sort_columns(true)
        .grid_lines_visibility(TableViewGridLinesVisibility::None)
        .read_only(true)
        .selection_mode(TableViewSelectionMode::None)
        .on_sorted(move |event: &TableViewSortedEvent, _, cx| {
            sorted.update(cx, |page, cx| {
                page.custom_sort = Sort {
                    column: event.column,
                    direction: event.direction,
                };
                cx.notify();
            })
        });
        ControlExample::new(
            "tableview-3",
            sample_definition!("TableView/CustomColumnsTable.txt"),
        )
        .example(
            div()
                .flex()
                .flex_col()
                .max_w_full()
                .gap(px(12.0))
                .child(body(
                    "Combine a text column with custom cells: an avatar and two lines of text, a status badge, a progress bar, and a read-only rating. SortMemberPath lets template columns sort by their underlying values.",
                    window,
                    cx,
                ))
                .child(table),
        )
    }

    fn editing_example(&self, entity: &Entity<Self>, window: &Window, cx: &App) -> ControlExample {
        let items = self.editing.clone();
        let (id_items, name_items, category_items, labels) =
            (items.clone(), items.clone(), items.clone(), items.clone());
        let beginning = entity.clone();
        let ending = entity.clone();
        let selected = entity.clone();
        let table = TableView::new(
            "EditingTable",
            [
                TableViewColumn::text("ID", move |i| id_items[i].id.to_string().into())
                    .read_only(true)
                    .width(GridLength::Pixel(80.0)),
                TableViewColumn::text("Name", move |i| name_items[i].name.clone())
                    .width(GridLength::Pixel(180.0)),
                TableViewColumn::text("Category", move |i| category_items[i].category.clone())
                    .width(GridLength::Pixel(180.0)),
            ],
        )
        .items(0..items.len())
        .h(px(260.0))
        .accessibility_label("Editable cells")
        .row_label(move |i| labels[i].automation_name())
        .can_user_resize_columns(false)
        .can_user_sort_columns(false)
        .read_only(self.read_only)
        .selection_mode(TableViewSelectionMode::Single)
        .selected(self.editing_selected)
        .on_selection_changed(move |item, _, cx| {
            selected.update(cx, |page, cx| {
                page.editing_selected = item;
                cx.notify();
            })
        })
        .on_beginning_edit(move |_, _, _, cx| {
            // EditingTable_BeginningEdit: ClearValidationMessage.
            beginning.update(cx, |page, cx| {
                page.validation = None;
                cx.notify();
            })
        })
        .on_cell_edit_ending(move |event: &TableViewCellEditEndingEvent, _, cx| {
            ending.update(cx, |page, cx| {
                cx.notify();
                if event.action == TableViewEditAction::Cancel {
                    page.validation = None;
                    return true;
                }
                let mut items = (*page.editing).clone();
                let item = &mut items[event.item];
                if event.column == 1 {
                    // TableViewSampleItem.Name: a blank name is an error.
                    if event.text.trim().is_empty() {
                        page.validation = Some(
                            "Name is required. Enter a name or press Esc to cancel the edit."
                                .into(),
                        );
                        return false;
                    }
                    item.name = event.text.clone();
                } else {
                    item.category = event.text.clone();
                }
                page.editing = Rc::new(items);
                page.validation = None;
                true
            })
        });
        let read_only = entity.clone();
        ControlExample::new(
            "tableview-4",
            sample_definition!("TableView/EditingCellsTable.txt"),
        )
        .example(
            div()
                .flex()
                .flex_col()
                .max_w_full()
                .gap(px(12.0))
                .child(body(
                    "Double-click a Name or Category cell, or press F2, to edit. Press Enter to save or Esc to cancel. ID is always read-only. Clear a name to try INotifyDataErrorInfo validation, or make the whole table read-only.",
                    window,
                    cx,
                ))
                .child(
                    InfoBar::new("ValidationInfoBar")
                        .closable(false)
                        .is_open(self.validation.is_some())
                        .severity(InfoBarSeverity::Error)
                        .title("Invalid value")
                        .message(self.validation.clone().unwrap_or_default()),
                )
                .child(table),
        )
        .options(
            ToggleSwitch::new("ReadOnlyToggle")
                .accessibility_label("Make the table read-only")
                .header("Read-only")
                .is_on(self.read_only)
                .off_content("Editable")
                .on_content("Read-only")
                .on_change(move |on, _, cx| {
                    read_only.update(cx, |page, cx| {
                        page.read_only = on;
                        cx.notify();
                    })
                }),
        )
    }

    fn presentation_example(
        &self,
        entity: &Entity<Self>,
        window: &Window,
        cx: &App,
    ) -> ControlExample {
        let theme = active_theme(cx);
        let items = self.presentation.clone();
        let (id_items, name_items, category_items, value_items, labels) = (
            items.clone(),
            items.clone(),
            items.clone(),
            items.clone(),
            items.clone(),
        );
        let count = if self.empty { 0 } else { items.len() };
        let table = TableView::new(
            "PresentationTable",
            [
                TableViewColumn::text("ID", move |i| id_items[i].id.to_string().into())
                    .width(GridLength::Pixel(80.0)),
                TableViewColumn::text("Name", move |i| name_items[i].name.clone())
                    .width(GridLength::Pixel(180.0)),
                TableViewColumn::text("Category", move |i| category_items[i].category.clone())
                    .width(GridLength::Pixel(140.0)),
                TableViewColumn::text("Value", move |i| value_items[i].value.to_string().into())
                    .width(GridLength::Pixel(100.0)),
            ],
        )
        .items(0..count)
        .h(px(320.0))
        .accessibility_label("Advanced table presentation and empty state")
        .row_label(move |i| labels[i].automation_name())
        .alternating_row_background(
            self.banding
                .then(|| theme.color(keys::SUBTLE_FILL_COLOR_SECONDARY_BRUSH)),
        )
        .row_background(Some(
            theme.color(keys::CARD_BACKGROUND_FILL_COLOR_DEFAULT_BRUSH),
        ))
        .can_user_resize_columns(false)
        .can_user_sort_columns(false)
        .density(
            [
                TableViewDensity::Compact,
                TableViewDensity::Standard,
                TableViewDensity::Comfortable,
            ][self.density],
        )
        .grid_lines_visibility(
            [
                TableViewGridLinesVisibility::All,
                TableViewGridLinesVisibility::Horizontal,
                TableViewGridLinesVisibility::Vertical,
                TableViewGridLinesVisibility::None,
            ][self.grid_lines],
        )
        .read_only(true)
        .selection_mode(TableViewSelectionMode::None)
        .empty_template(|window, cx| {
            // StackPanel Padding="32" Spacing="8", centered.
            div()
                .p(px(32.0))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(8.0))
                .child(FontIcon::new(Glyph::new('\u{E9D9}')).font_size(32.0))
                .child(text(TypeRamp::Subtitle, "No items", window, cx))
                .child(
                    text(
                        TypeRamp::Body,
                        "Turn off the empty-state option to restore 1,000 items.",
                        window,
                        cx,
                    )
                    .max_w(px(320.0))
                    .text_center(),
                )
                .into_any_element()
        });

        let density = entity.clone();
        let grid_lines = entity.clone();
        let banding = entity.clone();
        let empty = entity.clone();
        ControlExample::new(
            "tableview-5",
            sample_definition!("TableView/PresentationTable.txt"),
        )
        .example(
            div()
                .flex()
                .flex_col()
                .max_w_full()
                .gap(px(12.0))
                .child(body(
                    "Change density, grid lines, and row banding, or clear the collection to show EmptyTemplate. This table has 1,000 items; only rows near the viewport are realized.",
                    window,
                    cx,
                ))
                .child(table),
        )
        .options(
            options()
                .w(px(240.0))
                .child(
                    ComboBox::new("DensityComboBox")
                        .accessibility_label("Table density")
                        .header("Density")
                        .items(["Compact", "Standard", "Comfortable"])
                        .selected_index(Some(self.density))
                        .on_selection_change(move |index, _, cx| {
                            if let Some(index) = index {
                                density.update(cx, |page, cx| {
                                    page.density = index;
                                    cx.notify();
                                })
                            }
                        }),
                )
                .child(
                    ComboBox::new("GridLinesComboBox")
                        .accessibility_label("Table grid lines")
                        .header("Grid lines")
                        .items(["All", "Horizontal", "Vertical", "None"])
                        .selected_index(Some(self.grid_lines))
                        .on_selection_change(move |index, _, cx| {
                            if let Some(index) = index {
                                grid_lines.update(cx, |page, cx| {
                                    page.grid_lines = index;
                                    cx.notify();
                                })
                            }
                        }),
                )
                .child(
                    ToggleSwitch::new("RowBandingToggle")
                        .accessibility_label("Show alternating row backgrounds")
                        .header("Row banding")
                        .is_on(self.banding)
                        .off_content("Off")
                        .on_content("Alternating rows")
                        .on_change(move |on, _, cx| {
                            banding.update(cx, |page, cx| {
                                page.banding = on;
                                cx.notify();
                            })
                        }),
                )
                .child(
                    ToggleSwitch::new("EmptyStateToggle")
                        .accessibility_label("Show the table empty state")
                        .header("Data")
                        .is_on(self.empty)
                        .off_content("1,000 items")
                        .on_content("Empty state")
                        .on_change(move |on, _, cx| {
                            empty.update(cx, |page, cx| {
                                page.empty = on;
                                cx.notify();
                            })
                        }),
                ),
        )
    }
}

impl Render for TableViewPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        // StackPanel Margin="0,16,0,0" Spacing="16".
        div()
            .mt(px(16.0))
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(body(
                "Before using TableView, add TabularControlsResources to the merged resource dictionaries in App.xaml, after XamlControlsResources:",
                window,
                cx,
            ))
            .child(resource_code(window, cx))
            .child(self.basic_example(&entity, window, cx))
            .child(self.grouping_example(&entity, window, cx))
            .child(self.custom_example(&entity, window, cx))
            .child(self.editing_example(&entity, window, cx))
            .child(self.presentation_example(&entity, window, cx))
    }
}
