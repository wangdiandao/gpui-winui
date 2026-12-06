//! Interactive Gallery story showcasing ALL WinUI 3 collection controls wrapped in
//! [`ControlExample`] cards: `ListView`, `GridView`, `ListBox`, `TreeView` (tri-state),
//! `DataGrid` (resizable & multi-select), `ItemsRepeater`, `ItemsView`, `SemanticZoom`,
//! `FlipView` + `PipsPager`, `SwipeControl`, and `RefreshContainer` + `RefreshVisualizer`.

use gpui::{
    AnyView, App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render,
    SharedString, Styled, Window, div, px,
};
use gpui_winui::{
    Border, Button, ColorRole, ComboBox, ComboBoxItem, CornerRadiusRole, DataGrid, DataGridColumn,
    DataGridRow, FlipView, GridView, GridViewItem, Icon, IconName, ItemsRepeater,
    ItemsRepeaterLayout, ItemsView, ItemsViewItem, ItemsViewSelectionMode, LinedFlowLayout,
    ListBox, ListBoxItem, ListBoxSelectionMode, ListSelectionMode, ListView, ListViewItem,
    PipsPager, PullDirection, RefreshContainer, RefreshVisualizer, RefreshVisualizerState,
    SemanticZoom, SemanticZoomGroup, SortDirection, StackLayout, StackPanel, SwipeControl,
    SwipeItem, TextBlock, TreeItem, TreeSelectionMode, TreeState, TreeView, TypeRole,
    UniformGridLayout,
};

use crate::{
    ControlExample, StoryEntry, StoryMeta,
    stories::helpers::{
        option_checkbox, option_choice_button, option_choice_group, story_examples,
    },
};

/// Metadata and constructor for the Collections story.
pub const ENTRY: StoryEntry = StoryEntry {
    meta: StoryMeta {
        id: "collections",
        title: "Collections",
        category: "Data & Collections",
        icon: IconName::List,
        description: "ListView, GridView, ListBox, TreeView (tri-state), DataGrid (resizable/multi-select), ItemsRepeater, ItemsView, SemanticZoom, FlipView, PipsPager, SwipeControl, and RefreshContainer/RefreshVisualizer.",
    },
    build: build_view,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RepeaterLayoutChoice {
    Stack,
    UniformGrid,
    LinedFlow,
}

fn build_view(window: &mut Window, cx: &mut App) -> AnyView {
    build_for_control(None, window, cx)
}

pub(crate) fn build_for_control(
    focus_control: Option<&'static str>,
    _window: &mut Window,
    cx: &mut App,
) -> AnyView {
    let tree_state = cx.new(|cx| {
        TreeState::new(cx).items(vec![
            TreeItem::new("workspace", "Workspace")
                .expanded(true)
                .child(
                    TreeItem::new("crates", "Crates")
                        .expanded(true)
                        .child(TreeItem::new("foundation", "foundation.rs"))
                        .child(TreeItem::new("extras", "extras.rs")),
                )
                .child(
                    TreeItem::new("docs", "Design Docs")
                        .child(TreeItem::new("winui-spec", "winui-spec.md")),
                ),
            TreeItem::new("samples", "Samples").child(TreeItem::new("gallery-app", "gallery.rs")),
        ])
    });

    cx.new(|_| CollectionsStory {
        focus_control,
        basic_list_selected: vec![SharedString::from("kendall")],
        list_mode: ListSelectionMode::Single,
        list_selected: vec![SharedString::from("kendall")],
        grid_selected: vec![SharedString::from("fluent-mica")],
        grid_mode: ListSelectionMode::Single,
        listbox_mode: ListBoxSelectionMode::Single,
        listbox_selected: vec![SharedString::from("segoe")],
        tree_state,
        tree_mode: TreeSelectionMode::Multiple,
        tree_selected: vec![SharedString::from("foundation")],
        sort_col: SharedString::from("name"),
        sort_dir: SortDirection::Ascending,
        datagrid_mode: ListSelectionMode::Extended,
        datagrid_selected: vec![SharedString::from("pkg-theme")],
        datagrid_striped: true,
        repeater_layout: RepeaterLayoutChoice::UniformGrid,
        items_view_layout: RepeaterLayoutChoice::UniformGrid,
        items_view_mode: ItemsViewSelectionMode::Single,
        items_view_selected: vec![SharedString::from("iv-mica")],
        items_view_last_invoked: SharedString::from("None"),
        semantic_zoomed_in: true,
        semantic_active_group: SharedString::from("A"),
        flip_page: 0,
        swipe_revealed: false,
        swipe_last_action: SharedString::from("None"),
        refreshing: false,
        refresh_count: 0,
        visualizer_state: RefreshVisualizerState::Interacting,
        visualizer_progress: 0.65,
    })
    .into()
}

/// Interactive Collections showcase view.
pub struct CollectionsStory {
    focus_control: Option<&'static str>,
    basic_list_selected: Vec<SharedString>,
    list_mode: ListSelectionMode,
    list_selected: Vec<SharedString>,
    grid_selected: Vec<SharedString>,
    grid_mode: ListSelectionMode,
    listbox_mode: ListBoxSelectionMode,
    listbox_selected: Vec<SharedString>,
    tree_state: Entity<TreeState>,
    tree_mode: TreeSelectionMode,
    tree_selected: Vec<SharedString>,
    sort_col: SharedString,
    sort_dir: SortDirection,
    datagrid_mode: ListSelectionMode,
    datagrid_selected: Vec<SharedString>,
    datagrid_striped: bool,
    repeater_layout: RepeaterLayoutChoice,
    items_view_layout: RepeaterLayoutChoice,
    items_view_mode: ItemsViewSelectionMode,
    items_view_selected: Vec<SharedString>,
    items_view_last_invoked: SharedString,
    semantic_zoomed_in: bool,
    semantic_active_group: SharedString,
    flip_page: usize,
    swipe_revealed: bool,
    swipe_last_action: SharedString,
    refreshing: bool,
    refresh_count: usize,
    visualizer_state: RefreshVisualizerState,
    visualizer_progress: f32,
}

impl CollectionsStory {
    fn sorted_rows(&self) -> Vec<DataGridRow> {
        let mut raw = vec![
            ("pkg-theme", "gpui-winui-theme", "Tokens", "18", "Ready"),
            ("pkg-icons", "gpui-winui-icons", "Assets", "145", "Ready"),
            (
                "pkg-found",
                "gpui-winui-foundation",
                "Runtime",
                "42",
                "Ready",
            ),
            (
                "pkg-comp",
                "gpui-winui-components",
                "Controls",
                "48",
                "Ready",
            ),
            ("pkg-extras", "gpui-winui-extras", "Extras", "28", "Active"),
        ];

        raw.sort_by(|a, b| {
            let ord = match self.sort_col.as_ref() {
                "category" => a.2.cmp(b.2),
                "items" => {
                    a.3.parse::<usize>()
                        .unwrap_or(0)
                        .cmp(&b.3.parse::<usize>().unwrap_or(0))
                }
                "status" => a.4.cmp(b.4),
                _ => a.1.cmp(b.1),
            };
            match self.sort_dir {
                SortDirection::Ascending => ord,
                SortDirection::Descending => ord.reverse(),
            }
        });

        raw.into_iter()
            .map(|(id, name, category, count, status)| {
                DataGridRow::new(id, [name, category, count, status])
                    .accessibility_label(format!("Package row {name}, {category}, {count} items"))
                    .accessibility_id(format!("gallery.collections.datagrid.row.{id}"))
            })
            .collect()
    }
}

fn layout_for_choice(choice: RepeaterLayoutChoice) -> ItemsRepeaterLayout {
    match choice {
        RepeaterLayoutChoice::Stack => StackLayout::vertical().spacing(px(6.0)).into(),
        RepeaterLayoutChoice::UniformGrid => UniformGridLayout::new()
            .min_item_width(px(140.0))
            .min_item_height(px(58.0))
            .spacing(px(8.0))
            .into(),
        RepeaterLayoutChoice::LinedFlow => LinedFlowLayout::new()
            .line_height(px(58.0))
            .min_item_spacing(px(8.0))
            .line_spacing(px(8.0))
            .items_per_line(3)
            .into(),
    }
}

impl Render for CollectionsStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity().clone();

        let join_ids = |ids: &[SharedString]| -> String {
            if ids.is_empty() {
                "None".to_owned()
            } else {
                ids.iter().map(AsRef::as_ref).collect::<Vec<_>>().join(", ")
            }
        };

        // 1a. Basic ListView with Simple DataTemplate (matching ListViewPage.xaml)
        let list_basic_example = ControlExample::new(
            "ex-list-view",
            "Basic ListView with Simple DataTemplate",
        )
        .source_code(
            "ListView::new(\"basic-contacts\")\n\
             \x20   .selection_mode(ListSelectionMode::Single)\n\
             \x20   .selected_ids(selected)\n\
             \x20   .items([\n\
             \x20       ListViewItem::new(\"kendall\", \"Kendall Collins\"),\n\
             \x20       ListViewItem::new(\"arlene\", \"Arlene Huff\"),\n\
             \x20   ]);",
        )
        .preview(
            StackPanel::vertical()
                .spacing(px(12.0))
                .child(
                    TextBlock::body(
                        "This is a basic ListView that has the full source code below. Other samples on this page display only the additional markup needed to customize a simple ListView like this one.",
                    )
                    .wrap(true),
                )
                .child(
                    Border::new()
                        .w(px(320.0))
                        .border_color_spec(ColorRole::ControlStrongStrokeDefault)
                        .border_thickness(px(1.0))
                        .corner_radius(CornerRadiusRole::Control)
                        .child(
                            ListView::new("story-listview-basic")
                                .selection_mode(ListSelectionMode::Single)
                                .selected_ids(self.basic_list_selected.clone())
                                .max_height(px(280.0))
                                .accessibility_label("Basic Contacts ListView")
                                .accessibility_id("gallery.collections.listview.basic")
                                .items([
                                    ListViewItem::new("kendall", "Kendall Collins")
                                        .accessibility_id("gallery.collections.listview.basic.kendall"),
                                    ListViewItem::new("arlene", "Arlene Huff")
                                        .accessibility_id("gallery.collections.listview.basic.arlene"),
                                    ListViewItem::new("wangari", "Wangari Maathai")
                                        .accessibility_id("gallery.collections.listview.basic.wangari"),
                                    ListViewItem::new("soren", "Soren Lindqvist")
                                        .accessibility_id("gallery.collections.listview.basic.soren"),
                                    ListViewItem::new("priya", "Priya Nair")
                                        .accessibility_id("gallery.collections.listview.basic.priya"),
                                    ListViewItem::new("mateo", "Mateo Silva")
                                        .accessibility_id("gallery.collections.listview.basic.mateo"),
                                    ListViewItem::new("elena", "Elena Rostova")
                                        .accessibility_id("gallery.collections.listview.basic.elena"),
                                ])
                                .on_selection_change(cx.listener(|this, ids: &[SharedString], _, cx| {
                                    this.basic_list_selected = ids.to_vec();
                                    cx.notify();
                                })),
                        ),
                ),
        );

        // 1b. ListView with Selection Support (matching ListViewPage.xaml with SelectionMode ComboBox)
        let list_mode_index = match self.list_mode {
            ListSelectionMode::None => 0,
            ListSelectionMode::Single => 1,
            ListSelectionMode::Multiple => 2,
            ListSelectionMode::Extended => 3,
        };
        let entity_list_mode = entity.clone();
        let list_selection_example = ControlExample::new(
            "ex-list-view-selection",
            "ListView with Selection Support",
        )
        .source_code(
            "ListView::new(\"selectable-contacts\")\n\
             \x20   .selection_mode(ListSelectionMode::Multiple)\n\
             \x20   .selected_ids(selected)\n\
             \x20   .items([\n\
             \x20       ListViewItem::new(\"kendall\", \"Kendall Collins\").subtitle(\"Contoso\").icon(IconName::Person),\n\
             \x20   ]);",
        )
        .preview(
            StackPanel::vertical()
                .spacing(px(12.0))
                .child(
                    TextBlock::body(
                        "Choose None, Single, Multiple, or Extended from the SelectionMode combo box on the right.",
                    )
                    .wrap(true),
                )
                .child(
                    Border::new()
                        .w(px(380.0))
                        .border_color_spec(ColorRole::ControlStrongStrokeDefault)
                        .border_thickness(px(1.0))
                        .corner_radius(CornerRadiusRole::Control)
                        .child(
                            ListView::new("story-listview")
                                .selection_mode(self.list_mode)
                                .selected_ids(self.list_selected.clone())
                                .max_height(px(280.0))
                                .accessibility_label("Selectable Contacts ListView")
                                .accessibility_id("gallery.collections.listview")
                                .items([
                                    ListViewItem::new("kendall", "Kendall Collins")
                                        .subtitle("Contoso Design")
                                        .icon(IconName::Person)
                                        .accessibility_id("gallery.collections.listview.kendall"),
                                    ListViewItem::new("arlene", "Arlene Huff")
                                        .subtitle("Northwind Traders")
                                        .icon(IconName::Person)
                                        .accessibility_id("gallery.collections.listview.arlene"),
                                    ListViewItem::new("wangari", "Wangari Maathai")
                                        .subtitle("Fabrikam Labs")
                                        .icon(IconName::Person)
                                        .accessibility_id("gallery.collections.listview.wangari"),
                                    ListViewItem::new("soren", "Soren Lindqvist")
                                        .subtitle("Adventure Works")
                                        .icon(IconName::Person)
                                        .accessibility_id("gallery.collections.listview.soren"),
                                    ListViewItem::new("priya", "Priya Nair")
                                        .subtitle("Tailspin Toys")
                                        .icon(IconName::Person)
                                        .accessibility_id("gallery.collections.listview.priya"),
                                ])
                                .on_selection_change(cx.listener(|this, ids: &[SharedString], _, cx| {
                                    this.list_selected = ids.to_vec();
                                    cx.notify();
                                })),
                        ),
                )
                .child(TextBlock::caption(format!(
                    "Selected ({:?}): {}",
                    self.list_mode,
                    join_ids(&self.list_selected)
                ))),
        )
        .option(
            StackPanel::vertical()
                .spacing(px(6.0))
                .child(TextBlock::body("SelectionMode"))
                .child(
                    ComboBox::new("opt-list-selection-mode")
                        .width(px(180.0))
                        .selected_index(Some(list_mode_index))
                        .accessibility_label("ListView SelectionMode")
                        .accessibility_id("gallery.collections.opt.list-selection-mode")
                        .item(ComboBoxItem::new("None"))
                        .item(ComboBoxItem::new("Single"))
                        .item(ComboBoxItem::new("Multiple"))
                        .item(ComboBoxItem::new("Extended"))
                        .on_select(move |idx, _, _, cx| {
                            let mode = match idx {
                                0 => ListSelectionMode::None,
                                1 => ListSelectionMode::Single,
                                2 => ListSelectionMode::Multiple,
                                _ => ListSelectionMode::Extended,
                            };
                            entity_list_mode.update(cx, |this, cx| {
                                this.list_mode = mode;
                                match mode {
                                    ListSelectionMode::None => this.list_selected.clear(),
                                    ListSelectionMode::Single => this.list_selected.truncate(1),
                                    ListSelectionMode::Multiple | ListSelectionMode::Extended => {}
                                }
                                cx.notify();
                            });
                        }),
                ),
        );

        // 2. GridView & ListBox
        let grid_listbox_example = ControlExample::new("ex-grid-listbox", "GridView & ListBox")
            .description("Multi-column tile GridView paired with a compact inline ListBox.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/listview-and-gridview")
            .source_code(
                "GridView::new(\"templates\")\n\
                 \x20   .tile_width(px(148.0))\n\
                 \x20   .items([GridViewItem::new(\"mica\", \"Mica Surface\").icon(IconName::Home)]);\n\n\
                 ListBox::new(\"fonts\")\n\
                 \x20   .selection_mode(ListBoxSelectionMode::Single)\n\
                 \x20   .items([ListBoxItem::new(\"segoe\", \"Segoe UI Variable\")]);",
            )
            .preview(
                StackPanel::vertical()
                    .spacing(px(14.0))
                    .child(
                        GridView::new("story-gridview")
                            .selection_mode(self.grid_mode)
                            .selected_ids(self.grid_selected.clone())
                            .tile_width(px(152.0))
                            .tile_min_height(px(72.0))
                            .accessibility_label("Material Templates GridView")
                            .accessibility_id("gallery.collections.gridview")
                            .items([
                                GridViewItem::new("fluent-mica", "Mica Surface")
                                    .subtitle("Primary window chrome")
                                    .icon(IconName::Home)
                                    .accessibility_id("gallery.collections.gridview.mica"),
                                GridViewItem::new("fluent-acrylic", "Acrylic Overlay")
                                    .subtitle("Transient flyout menus")
                                    .icon(IconName::Sparkle)
                                    .accessibility_id("gallery.collections.gridview.acrylic"),
                                GridViewItem::new("fluent-card", "Settings Card")
                                    .subtitle("Grouped configuration")
                                    .icon(IconName::Settings)
                                    .accessibility_id("gallery.collections.gridview.card"),
                                GridViewItem::new("fluent-code", "Fluent Icons")
                                    .subtitle("Regular and Filled SVGs")
                                    .icon(IconName::Code)
                                    .accessibility_id("gallery.collections.gridview.icons"),
                            ])
                            .on_selection_change(cx.listener(|this, ids: &[SharedString], _, cx| {
                                this.grid_selected = ids.to_vec();
                                cx.notify();
                            })),
                    )
                    .child(TextBlock::caption(format!(
                        "GridView selected: {}",
                        join_ids(&self.grid_selected)
                    )))
                    .child(
                        div().w(px(280.0)).child(
                            ListBox::new("story-listbox")
                                .selection_mode(self.listbox_mode)
                                .selected_ids(self.listbox_selected.clone())
                                .max_height(px(148.0))
                                .accessibility_label("Font ListBox")
                                .accessibility_id("gallery.collections.listbox")
                                .items([
                                    ListBoxItem::new("segoe", "Segoe UI Variable")
                                        .accessibility_id("gallery.collections.listbox.segoe"),
                                    ListBoxItem::new("cascadia", "Cascadia Code")
                                        .accessibility_id("gallery.collections.listbox.cascadia"),
                                    ListBoxItem::new("consolas", "Consolas")
                                        .accessibility_id("gallery.collections.listbox.consolas"),
                                    ListBoxItem::new("yahei", "Microsoft YaHei UI")
                                        .accessibility_id("gallery.collections.listbox.yahei"),
                                ])
                                .on_selection_changed(cx.listener(
                                    |this, ids: &[SharedString], _, cx| {
                                        this.listbox_selected = ids.to_vec();
                                        cx.notify();
                                    },
                                )),
                        ),
                    )
                    .child(TextBlock::caption(format!(
                        "ListBox ({:?}) selected: {}",
                        self.listbox_mode,
                        join_ids(&self.listbox_selected)
                    ))),
            )
            .option(option_choice_group(
                "GridView Mode",
                [
                    ("Single", ListSelectionMode::Single, "single"),
                    ("Multiple", ListSelectionMode::Multiple, "multiple"),
                ]
                .into_iter()
                .map(|(label, mode, slug)| {
                    let entity = entity.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-grid-mode-{slug}")),
                        format!("gallery.collections.opt.grid-{slug}"),
                        label,
                        self.grid_mode == mode,
                        move |_, cx| {
                            entity.update(cx, |this, cx| {
                                this.grid_mode = mode;
                                if mode == ListSelectionMode::Single {
                                    this.grid_selected.truncate(1);
                                }
                                cx.notify();
                            });
                        },
                    )
                }),
            ))
            .option(option_choice_group(
                "ListBox Mode",
                [
                    ("Single", ListBoxSelectionMode::Single, "single"),
                    ("Multiple", ListBoxSelectionMode::Multiple, "multiple"),
                    ("Extended", ListBoxSelectionMode::Extended, "extended"),
                ]
                .into_iter()
                .map(|(label, mode, slug)| {
                    let entity = entity.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-listbox-mode-{slug}")),
                        format!("gallery.collections.opt.listbox-{slug}"),
                        label,
                        self.listbox_mode == mode,
                        move |_, cx| {
                            entity.update(cx, |this, cx| {
                                this.listbox_mode = mode;
                                if mode == ListBoxSelectionMode::Single {
                                    this.listbox_selected.truncate(1);
                                }
                                cx.notify();
                            });
                        },
                    )
                }),
            ));

        // 3. TreeView (Tri-state Multiple selection)
        let tree_example = ControlExample::new("ex-tree-view", "TreeView (Tri-State Selection)")
            .description("Expandable hierarchical tree with parent/child tri-state checkboxes in Multiple mode.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/tree-view")
            .source_code(
                "TreeView::new(\"explorer\", &tree_state)\n\
                 \x20   .selection_mode(TreeSelectionMode::Multiple)\n\
                 \x20   .selected_ids(selected)\n\
                 \x20   .height(px(190.0));",
            )
            .preview(
                StackPanel::vertical()
                    .spacing(px(10.0))
                    .child(
                        TreeView::new("story-treeview", &self.tree_state)
                            .selection_mode(self.tree_mode)
                            .selected_ids(self.tree_selected.clone())
                            .height(px(196.0))
                            .accessibility_label("Project Explorer TreeView")
                            .accessibility_id("gallery.collections.treeview")
                            .item_accessibility_id_prefix("gallery.collections.treeview")
                            .on_selection_change(cx.listener(
                                |this, ids: &[SharedString], _, cx| {
                                    this.tree_selected = ids.to_vec();
                                    cx.notify();
                                },
                            )),
                    )
                    .child(TextBlock::caption(format!(
                        "Selected ({:?}): {}",
                        self.tree_mode,
                        join_ids(&self.tree_selected)
                    ))),
            )
            .option(option_choice_group(
                "TreeSelectionMode",
                [
                    ("Single", TreeSelectionMode::Single, "single"),
                    ("Multiple (Tri-State)", TreeSelectionMode::Multiple, "multi"),
                    ("None", TreeSelectionMode::None, "none"),
                ]
                .into_iter()
                .map(|(label, mode, slug)| {
                    let entity = entity.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-tree-mode-{slug}")),
                        format!("gallery.collections.opt.tree-{slug}"),
                        label,
                        self.tree_mode == mode,
                        move |_, cx| {
                            entity.update(cx, |this, cx| {
                                this.tree_mode = mode;
                                if mode == TreeSelectionMode::Single {
                                    this.tree_selected.truncate(1);
                                }
                                cx.notify();
                            });
                        },
                    )
                }),
            ));

        // 4. DataGrid (Resizable & Multi-Select)
        let datagrid_example = ControlExample::new("ex-data-grid", "DataGrid (Resizable & Multi-Select)")
            .description("Sortable, resizable multi-column table supporting Single, Multiple, and Extended selection.")
            .doc_url("https://learn.microsoft.com/en-us/windows/communitytoolkit/controls/datagrid")
            .source_code(
                "DataGrid::new(\"packages\")\n\
                 \x20   .selection_mode(ListSelectionMode::Extended)\n\
                 \x20   .columns([DataGridColumn::new(\"name\", \"Crate\").resizable(true)])\n\
                 \x20   .rows(rows);",
            )
            .preview(
                StackPanel::vertical()
                    .spacing(px(10.0))
                    .child(
                        DataGrid::new("story-datagrid")
                            .accessibility_label("Workspace Packages DataGrid")
                            .accessibility_id("gallery.collections.datagrid")
                            .sort(self.sort_col.clone(), self.sort_dir)
                            .selection_mode(self.datagrid_mode)
                            .selected_row_ids(self.datagrid_selected.clone())
                            .striped(self.datagrid_striped)
                            .columns([
                                DataGridColumn::new("name", "Crate")
                                    .resizable(true)
                                    .accessibility_id("gallery.collections.datagrid.col.name"),
                                DataGridColumn::new("category", "Layer")
                                    .width(px(96.0))
                                    .resizable(true)
                                    .accessibility_id("gallery.collections.datagrid.col.category"),
                                DataGridColumn::new("items", "Items")
                                    .width(px(72.0))
                                    .align_end(true)
                                    .accessibility_id("gallery.collections.datagrid.col.items"),
                                DataGridColumn::new("status", "Status")
                                    .width(px(80.0))
                                    .accessibility_id("gallery.collections.datagrid.col.status"),
                            ])
                            .rows(self.sorted_rows())
                            .on_sort(cx.listener(
                                |this, (col, dir): &(SharedString, SortDirection), _, cx| {
                                    this.sort_col = col.clone();
                                    this.sort_dir = *dir;
                                    cx.notify();
                                },
                            ))
                            .on_selection_change(cx.listener(
                                |this, ids: &[SharedString], _, cx| {
                                    this.datagrid_selected = ids.to_vec();
                                    cx.notify();
                                },
                            )),
                    )
                    .child(TextBlock::caption(format!(
                        "Sort: {} ({:?}) · Selected: {}",
                        self.sort_col,
                        self.sort_dir,
                        join_ids(&self.datagrid_selected)
                    ))),
            )
            .option(option_choice_group(
                "SelectionMode",
                [
                    ("Single", ListSelectionMode::Single, "single"),
                    ("Multiple", ListSelectionMode::Multiple, "multiple"),
                    ("Extended", ListSelectionMode::Extended, "extended"),
                ]
                .into_iter()
                .map(|(label, mode, slug)| {
                    let entity = entity.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-dg-mode-{slug}")),
                        format!("gallery.collections.opt.dg-{slug}"),
                        label,
                        self.datagrid_mode == mode,
                        move |_, cx| {
                            entity.update(cx, |this, cx| {
                                this.datagrid_mode = mode;
                                if mode == ListSelectionMode::Single {
                                    this.datagrid_selected.truncate(1);
                                }
                                cx.notify();
                            });
                        },
                    )
                }),
            ))
            .option(option_checkbox(
                "opt-dg-striped",
                "gallery.collections.opt.dg-striped",
                "Alternating row stripes",
                self.datagrid_striped,
                {
                    let entity = entity.clone();
                    move |checked, _, cx| {
                        entity.update(cx, |this, cx| {
                            this.datagrid_striped = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        // 5. ItemsRepeater (NEW!)
        let repeater_items = [
            ("Fluent Mica", "Backdrop"),
            ("Acrylic Menu", "Overlay"),
            ("Type Ramp", "Typography"),
            ("CornerShape", "Geometry"),
            ("Spring Motion", "Animation"),
            ("High Contrast", "Accessibility"),
        ];
        let repeater_example = ControlExample::new("ex-items-repeater", "ItemsRepeater")
            .description("Data-driven lightweight repeater switching live between StackLayout, UniformGridLayout, and LinedFlowLayout.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/items-repeater")
            .source_code(
                "ItemsRepeater::new(\"tokens\")\n\
                 \x20   .item_count(6)\n\
                 \x20   .layout(UniformGridLayout::new().min_item_width(px(140.0)).spacing(px(8.0)))\n\
                 \x20   .item_builder(|idx, _, _| Border::new().child(TextBlock::body(format!(\"Item {idx}\"))));",
            )
            .preview(
                ItemsRepeater::new("story-items-repeater")
                    .item_count(repeater_items.len())
                    .layout(layout_for_choice(self.repeater_layout))
                    .max_height(px(180.0))
                    .accessibility_label("Tokens ItemsRepeater")
                    .accessibility_id("gallery.collections.items-repeater")
                    .item_builder(move |idx, _, _| {
                        let (title, tag) = repeater_items[idx];
                        Border::new()
                            .background(ColorRole::CardBackgroundFillDefault)
                            .border_color_spec(ColorRole::ControlStrokeDefault)
                            .border_thickness(px(1.0))
                            .corner_radius(CornerRadiusRole::Control)
                            .padding(px(10.0))
                            .child(
                                StackPanel::vertical()
                                    .spacing(px(2.0))
                                    .child(TextBlock::body_strong(title))
                                    .child(TextBlock::caption(tag)),
                            )
                            .into_any_element()
                    }),
            )
            .option(option_choice_group(
                "Layout",
                [
                    ("Stack", RepeaterLayoutChoice::Stack, "stack"),
                    ("UniformGrid", RepeaterLayoutChoice::UniformGrid, "uniform"),
                    ("LinedFlow", RepeaterLayoutChoice::LinedFlow, "lined"),
                ]
                .into_iter()
                .map(|(label, choice, slug)| {
                    let entity = entity.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-rep-layout-{slug}")),
                        format!("gallery.collections.opt.rep-{slug}"),
                        label,
                        self.repeater_layout == choice,
                        move |_, cx| {
                            entity.update(cx, |this, cx| {
                                this.repeater_layout = choice;
                                cx.notify();
                            });
                        },
                    )
                }),
            ));

        // 6. ItemsView (NEW!)
        let items_view_example = ControlExample::new("ex-items-view", "ItemsView")
            .description("Modern WinUI 3 collection view pairing pluggable layouts with rich selection and item invocation.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/itemsview")
            .source_code(
                "ItemsView::new(\"gallery-items\")\n\
                 \x20   .layout(UniformGridLayout::new().min_item_width(px(150.0)))\n\
                 \x20   .selection_mode(ItemsViewSelectionMode::Single)\n\
                 \x20   .items([ItemsViewItem::new(\"mica\", \"Mica\").icon(IconName::Layers)]);",
            )
            .preview(
                StackPanel::vertical()
                    .spacing(px(10.0))
                    .child(
                        ItemsView::new("story-items-view")
                            .layout(layout_for_choice(self.items_view_layout))
                            .selection_mode(self.items_view_mode)
                            .selected_ids(self.items_view_selected.clone())
                            .is_item_invoked_enabled(true)
                            .max_height(px(184.0))
                            .accessibility_label("Showcase ItemsView")
                            .accessibility_id("gallery.collections.items-view")
                            .items([
                                ItemsViewItem::new("iv-mica", "Mica Material")
                                    .subtitle("Window backdrop")
                                    .icon(IconName::Layers),
                                ItemsViewItem::new("iv-acrylic", "Acrylic")
                                    .subtitle("Translucent flyout")
                                    .icon(IconName::Sparkle),
                                ItemsViewItem::new("iv-icons", "Fluent Icons")
                                    .subtitle("145 SVG glyphs")
                                    .icon(IconName::Color),
                                ItemsViewItem::new("iv-motion", "Motion")
                                    .subtitle("Springs & Bézier")
                                    .icon(IconName::Animation),
                                ItemsViewItem::new("iv-a11y", "Accessibility")
                                    .subtitle("UIA & High Contrast")
                                    .icon(IconName::Accessibility),
                                ItemsViewItem::new("iv-layout", "Layout Panels")
                                    .subtitle("10 WinUI panels")
                                    .icon(IconName::Layout),
                            ])
                            .on_selection_changed(cx.listener(
                                |this, ids: &[SharedString], _, cx| {
                                    this.items_view_selected = ids.to_vec();
                                    cx.notify();
                                },
                            ))
                            .on_item_invoked(cx.listener(|this, id: &SharedString, _, cx| {
                                this.items_view_last_invoked = id.clone();
                                cx.notify();
                            })),
                    )
                    .child(TextBlock::caption(format!(
                        "Selected: {} · Last invoked: {}",
                        join_ids(&self.items_view_selected),
                        self.items_view_last_invoked
                    ))),
            )
            .option(option_choice_group(
                "Layout",
                [
                    ("Stack", RepeaterLayoutChoice::Stack, "stack"),
                    ("UniformGrid", RepeaterLayoutChoice::UniformGrid, "uniform"),
                    ("LinedFlow", RepeaterLayoutChoice::LinedFlow, "lined"),
                ]
                .into_iter()
                .map(|(label, choice, slug)| {
                    let entity = entity.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-iv-layout-{slug}")),
                        format!("gallery.collections.opt.iv-layout-{slug}"),
                        label,
                        self.items_view_layout == choice,
                        move |_, cx| {
                            entity.update(cx, |this, cx| {
                                this.items_view_layout = choice;
                                cx.notify();
                            });
                        },
                    )
                }),
            ))
            .option(option_choice_group(
                "SelectionMode",
                [
                    ("Single", ItemsViewSelectionMode::Single, "single"),
                    ("Multiple", ItemsViewSelectionMode::Multiple, "multiple"),
                    ("Extended", ItemsViewSelectionMode::Extended, "extended"),
                    ("None", ItemsViewSelectionMode::None, "none"),
                ]
                .into_iter()
                .map(|(label, mode, slug)| {
                    let entity = entity.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-iv-mode-{slug}")),
                        format!("gallery.collections.opt.iv-mode-{slug}"),
                        label,
                        self.items_view_mode == mode,
                        move |_, cx| {
                            entity.update(cx, |this, cx| {
                                this.items_view_mode = mode;
                                cx.notify();
                            });
                        },
                    )
                }),
            ));

        // 7. SemanticZoom (NEW!)
        let semantic_zoom_example = ControlExample::new("ex-semantic-zoom", "SemanticZoom")
            .description("Switches between detailed grouped content (ZoomedInView) and a quick jump-index overview (ZoomedOutView).")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/semantic-zoom")
            .source_code(
                "SemanticZoom::new(\"contacts-zoom\")\n\
                 \x20   .is_zoomed_in_view_active(zoomed_in)\n\
                 \x20   .groups([SemanticZoomGroup::new(\"A\", \"A\"), SemanticZoomGroup::new(\"B\", \"B\")])\n\
                 \x20   .zoomed_in_view(detail_list);",
            )
            .preview(
                StackPanel::vertical()
                    .spacing(px(10.0))
                    .child(
                        SemanticZoom::new("story-semantic-zoom")
                            .header_title(format!("Group {}", self.semantic_active_group))
                            .is_zoomed_in_view_active(self.semantic_zoomed_in)
                            .accessibility_label("Controls Directory SemanticZoom")
                            .accessibility_id("gallery.collections.semantic-zoom")
                            .groups([
                                SemanticZoomGroup::new("A", "A").subtitle("AutoSuggestBox, AppBarButton"),
                                SemanticZoomGroup::new("B", "B").subtitle("Button, Border, BreadcrumbBar"),
                                SemanticZoomGroup::new("C", "C").subtitle("CalendarView, CheckBox, ComboBox"),
                                SemanticZoomGroup::new("D", "D").subtitle("DataGrid, DatePicker, Divider"),
                                SemanticZoomGroup::new("N", "N").subtitle("NavigationView, NumberBox"),
                                SemanticZoomGroup::new("S", "S").subtitle("ScrollView, SemanticZoom, Slider"),
                            ])
                            .zoomed_in_view(
                                Border::new()
                                    .background(ColorRole::LayerFillDefault)
                                    .border_color_spec(ColorRole::ControlStrokeDefault)
                                    .border_thickness(px(1.0))
                                    .corner_radius(CornerRadiusRole::Control)
                                    .padding(px(12.0))
                                    .child(
                                        StackPanel::vertical()
                                            .spacing(px(4.0))
                                            .child(TextBlock::body_strong(format!(
                                                "Zoomed-In Detail · Section {}",
                                                self.semantic_active_group
                                            )))
                                            .child(TextBlock::caption(
                                                "Click the header button above (or toggle in Options) to zoom out and jump to another letter.",
                                            )),
                                    ),
                            )
                            .on_view_change_completed(cx.listener(|this, zoomed_in: &bool, _, cx| {
                                this.semantic_zoomed_in = *zoomed_in;
                                cx.notify();
                            }))
                            .on_jump_to_group(cx.listener(|this, group_id: &SharedString, _, cx| {
                                this.semantic_active_group = group_id.clone();
                                this.semantic_zoomed_in = true;
                                cx.notify();
                            })),
                    )
                    .child(TextBlock::caption(format!(
                        "ZoomedIn: {} · Active group: {}",
                        self.semantic_zoomed_in, self.semantic_active_group
                    ))),
            )
            .option(
                Button::new("opt-sz-toggle")
                    .accent()
                    .label(if self.semantic_zoomed_in {
                        "Zoom Out (Index)"
                    } else {
                        "Zoom In (Detail)"
                    })
                    .accessibility_id("gallery.collections.opt.sz-toggle")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.semantic_zoomed_in = !this.semantic_zoomed_in;
                        cx.notify();
                    })),
            );

        // 8. FlipView & PipsPager
        let slides = [
            (
                "Fluent Mica",
                "Wallpaper-tinted Windows 11 window backdrop",
                IconName::Sparkle,
            ),
            (
                "Acrylic Flyouts",
                "Translucent elevated overlays with hairline strokes",
                IconName::Contrast,
            ),
            (
                "Type Ramp",
                "Segoe UI Variable optical scale across 9 semantic roles",
                IconName::Document,
            ),
            (
                "Compact Density",
                "Information-dense desktop mode matching Compact.xaml",
                IconName::Grid,
            ),
            (
                "High Contrast",
                "Deterministic opaque SystemColor pairs with zero shadows",
                IconName::Eye,
            ),
        ];
        let slide_count = slides.len();
        let flip_example = ControlExample::new("ex-flip-pips", "FlipView & PipsPager")
            .description("One-item-at-a-time paged showcase synchronized with PipsPager dot navigation.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/flipview")
            .source_code(
                "FlipView::new(\"slides\").selected_index(page).pages(pages);\n\
                 PipsPager::new(\"pips\", count).selected_page_index(page).show_navigation_buttons(true);",
            )
            .preview(
                StackPanel::vertical()
                    .spacing(px(10.0))
                    .child(
                        FlipView::new("story-flipview")
                            .height(px(124.0))
                            .selected_index(self.flip_page)
                            .accessibility_label("Feature Highlights FlipView")
                            .accessibility_id("gallery.collections.flipview")
                            .pages(slides.into_iter().map(|(title, desc, icon)| {
                                Border::new()
                                    .background(ColorRole::SubtleFillSecondary)
                                    .corner_radius(CornerRadiusRole::Control)
                                    .padding(px(14.0))
                                    .child(
                                        StackPanel::vertical()
                                            .spacing(px(4.0))
                                            .child(
                                                Icon::new(icon)
                                                    .size(px(22.0))
                                                    .color_spec(ColorRole::AccentTextFillPrimary),
                                            )
                                            .child(TextBlock::new(title).type_role(TypeRole::BodyLargeStrong))
                                            .child(TextBlock::caption(desc)),
                                    )
                                    .into_any_element()
                            }))
                            .on_selection_change(cx.listener(|this, ix: &usize, _, cx| {
                                this.flip_page = *ix;
                                cx.notify();
                            })),
                    )
                    .child(
                        div().w_full().flex().justify_center().child(
                            PipsPager::new("story-pips", slide_count)
                                .selected_page_index(self.flip_page)
                                .max_visible_pips(5)
                                .show_navigation_buttons(true)
                                .accessibility_label("Feature Slides PipsPager")
                                .accessibility_id("gallery.collections.pips")
                                .on_selected_index_changed(cx.listener(|this, ix: &usize, _, cx| {
                                    this.flip_page = *ix;
                                    cx.notify();
                                })),
                        ),
                    ),
            )
            .option(
                TextBlock::caption(format!("Active slide: {} / {slide_count}", self.flip_page + 1)),
            );

        // 9. SwipeControl & RefreshContainer + RefreshVisualizer
        let swipe_refresh_example = ControlExample::new(
            "ex-swipe-refresh",
            "SwipeControl, RefreshContainer & RefreshVisualizer",
        )
        .description("Swipe gesture action reveal paired with pull-to-refresh container and standalone RefreshVisualizer states.")
        .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/pull-to-refresh")
        .source_code(
            "RefreshContainer::new(\"feed\")\n\
             \x20   .refreshing(refreshing)\n\
             \x20   .on_refresh_requested(|_, _| { /* reload */ })\n\
             \x20   .content(feed_items);\n\n\
             RefreshVisualizer::new(\"viz\")\n\
             \x20   .state(RefreshVisualizerState::Interacting)\n\
             \x20   .pull_progress(0.65);",
        )
        .preview(
            StackPanel::vertical()
                .spacing(px(14.0))
                .child(
                    SwipeControl::new(
                        "story-swipe",
                        StackPanel::vertical()
                            .spacing(px(2.0))
                            .child(TextBlock::body_strong("Quarterly Architecture Spec"))
                            .child(TextBlock::caption(format!(
                                "Revealed: {} · Last action: {}",
                                self.swipe_revealed, self.swipe_last_action
                            ))),
                    )
                    .revealed(self.swipe_revealed)
                    .accessibility_label("Architecture Spec SwipeControl")
                    .accessibility_id("gallery.collections.swipe")
                    .on_revealed_change(cx.listener(|this, revealed: &bool, _, cx| {
                        this.swipe_revealed = *revealed;
                        cx.notify();
                    }))
                    .left_item(
                        SwipeItem::new("pin", "Pin")
                            .icon(IconName::Pin)
                            .accent(true)
                            .accessibility_id("gallery.collections.swipe.pin")
                            .on_invoke(cx.listener(|this, _, _, cx| {
                                this.swipe_last_action = SharedString::from("Pinned");
                                cx.notify();
                            })),
                    )
                    .right_item(
                        SwipeItem::new("delete", "Delete")
                            .icon(IconName::Delete)
                            .destructive(true)
                            .accessibility_id("gallery.collections.swipe.delete")
                            .on_invoke(cx.listener(|this, _, _, cx| {
                                this.swipe_last_action = SharedString::from("Deleted");
                                cx.notify();
                            })),
                    ),
                )
                .child(
                    RefreshContainer::new("story-refresh")
                        .refreshing(self.refreshing)
                        .pull_direction(PullDirection::TopToBottom)
                        .status_text(if self.refreshing {
                            format!("Refreshing feed (request #{})...", self.refresh_count)
                        } else {
                            format!("Up to date · Refreshes: {}", self.refresh_count)
                        })
                        .refresh_button_label("Refresh Feed")
                        .accessibility_label("Activity Feed RefreshContainer")
                        .accessibility_id("gallery.collections.refresh")
                        .on_refresh_requested(cx.listener(|this, _, _, cx| {
                            this.refreshing = true;
                            this.refresh_count += 1;
                            cx.notify();
                        }))
                        .content(
                            StackPanel::vertical()
                                .spacing(px(4.0))
                                .child(TextBlock::body(format!(
                                    "Latest sync cycle: #{}",
                                    self.refresh_count
                                )))
                                .child(TextBlock::caption("Pull down or click Refresh Feed (F5).")),
                        ),
                )
                .child(
                    StackPanel::horizontal()
                        .spacing(px(12.0))
                        .child(
                            RefreshVisualizer::new("story-refresh-visualizer")
                                .state(self.visualizer_state)
                                .pull_progress(self.visualizer_progress)
                                .size(px(36.0))
                                .accessibility_id("gallery.collections.refresh-visualizer"),
                        )
                        .child(
                            StackPanel::vertical()
                                .spacing(px(2.0))
                                .child(TextBlock::body_strong("Standalone RefreshVisualizer"))
                                .child(TextBlock::caption(format!(
                                    "State: {:?} · Pull progress: {:.0}%",
                                    self.visualizer_state,
                                    self.visualizer_progress * 100.0
                                ))),
                        ),
                ),
        )
        .option(
            Button::new("opt-refresh-complete")
                .accent()
                .label(if self.refreshing {
                    "Finish Refresh"
                } else {
                    "Trigger Refresh"
                })
                .accessibility_id("gallery.collections.opt.refresh-toggle")
                .on_click(cx.listener(|this, _, _, cx| {
                    if this.refreshing {
                        this.refreshing = false;
                    } else {
                        this.refreshing = true;
                        this.refresh_count += 1;
                    }
                    cx.notify();
                })),
        )
        .option(option_choice_group(
            "RefreshVisualizerState",
            [
                ("Idle", RefreshVisualizerState::Idle, "idle"),
                ("Peeking", RefreshVisualizerState::Peeking, "peeking"),
                ("Interacting", RefreshVisualizerState::Interacting, "interacting"),
                ("Pending", RefreshVisualizerState::Pending, "pending"),
                ("Refreshing", RefreshVisualizerState::Refreshing, "refreshing"),
            ]
            .into_iter()
            .map(|(label, state, slug)| {
                let entity = entity.clone();
                option_choice_button(
                    SharedString::from(format!("opt-rv-state-{slug}")),
                    format!("gallery.collections.opt.rv-{slug}"),
                    label,
                    self.visualizer_state == state,
                    move |_, cx| {
                        entity.update(cx, |this, cx| {
                            this.visualizer_state = state;
                            cx.notify();
                        });
                    },
                )
            }),
        ));

        story_examples(
            self.focus_control,
            vec![
                (&["list-view"], list_basic_example),
                (&["list-view"], list_selection_example),
                (&["grid-view", "list-box"], grid_listbox_example),
                (&["tree-view"], tree_example),
                (&["data-grid"], datagrid_example),
                (&["items-repeater"], repeater_example),
                (&["items-view"], items_view_example),
                (&["semantic-zoom"], semantic_zoom_example),
                (&["flip-view", "pips-pager"], flip_example),
                (&["pull-to-refresh", "swipe-control"], swipe_refresh_example),
            ],
        )
    }
}
