//! Interactive Gallery story showcasing WinUI 3 collection controls (`ListView`, `GridView`,
//! `TreeView`, `DataGrid`, `FlipView`, `PipsPager`, `SwipeControl`, and `RefreshContainer`).

use gpui::{
    AnyView, App, AppContext as _, Context, Entity, InteractiveElement, IntoElement,
    ParentElement as _, Render, Role, SharedString, StatefulInteractiveElement, Styled, Toggled,
    Window, div, px,
};
use gpui_winui::{
    ColorRole, ControlColors, DataGrid, DataGridColumn, DataGridRow, FlipView, GridView,
    GridViewItem, Icon, IconName, ListSelectionMode, ListView, ListViewItem, PipsPager,
    RefreshContainer, SortDirection, Surface, SwipeControl, SwipeItem, TextBlock, TreeItem,
    TreeSelectionMode, TreeState, TreeView, TypeRole, WinUiTheme, current_winui_theme,
    resolve_color_role,
};

use crate::{StoryEntry, StoryMeta};

/// Metadata and constructor for the Collections story.
pub const ENTRY: StoryEntry = StoryEntry {
    meta: StoryMeta {
        id: "collections",
        title: "Collections",
        category: "Data & Collections",
        icon: IconName::List,
        description: "ListView, GridView, TreeView, DataGrid, FlipView, PipsPager, SwipeControl, and RefreshContainer.",
    },
    build: build_view,
};

fn build_view(_window: &mut Window, cx: &mut App) -> AnyView {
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
        list_mode: ListSelectionMode::Single,
        list_selected: vec![SharedString::from("inbox")],
        grid_selected: vec![SharedString::from("fluent-mica")],
        tree_state,
        tree_selected: Some(SharedString::from("workspace")),
        sort_col: SharedString::from("name"),
        sort_dir: SortDirection::Ascending,
        grid_row_selected: Some(SharedString::from("pkg-theme")),
        flip_page: 0,
        swipe_revealed: false,
        swipe_last_action: SharedString::from("None"),
        refreshing: false,
        refresh_count: 0,
    })
    .into()
}

/// Interactive Collections showcase view.
pub struct CollectionsStory {
    list_mode: ListSelectionMode,
    list_selected: Vec<SharedString>,
    grid_selected: Vec<SharedString>,
    tree_state: Entity<TreeState>,
    tree_selected: Option<SharedString>,
    sort_col: SharedString,
    sort_dir: SortDirection,
    grid_row_selected: Option<SharedString>,
    flip_page: usize,
    swipe_revealed: bool,
    swipe_last_action: SharedString,
    refreshing: bool,
    refresh_count: usize,
}

impl CollectionsStory {
    fn mode_button(
        id: &'static str,
        a11y_id: &'static str,
        a11y_label: &'static str,
        text: &'static str,
        active: bool,
        theme: &WinUiTheme,
        on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        let colors = if active {
            ControlColors::accent(theme, false, false, false)
        } else {
            ControlColors::standard(theme, false, false, false)
        };
        let hover = if active {
            ControlColors::accent(theme, true, false, false)
        } else {
            ControlColors::standard(theme, true, false, false)
        };
        div()
            .id(id)
            .role(Role::Button)
            .aria_label(a11y_label)
            .accessibility_id(a11y_id)
            .aria_toggled(if active {
                Toggled::True
            } else {
                Toggled::False
            })
            .focusable()
            .cursor_pointer()
            .h(px(theme.layout.metrics().control_height))
            .px(px(10.0))
            .rounded(px(4.0))
            .bg(colors.background)
            .text_color(colors.foreground)
            .border_1()
            .border_color(colors.border.top)
            .hover(move |s| s.bg(hover.background))
            .flex()
            .items_center()
            .justify_center()
            .on_click(on_click)
            .child(text)
    }

    fn sorted_rows(&self) -> Vec<DataGridRow> {
        let mut raw = vec![
            ("pkg-theme", "gpui-winui-theme", "Tokens", "18", "Ready"),
            ("pkg-icons", "gpui-winui-icons", "Assets", "92", "Ready"),
            (
                "pkg-found",
                "gpui-winui-foundation",
                "Runtime",
                "42",
                "Ready",
            ),
            (
                "pkg-extras",
                "gpui-winui-extras",
                "Controls",
                "16",
                "Active",
            ),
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

impl Render for CollectionsStory {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let subtle_bg = resolve_color_role(ColorRole::SubtleFillSecondary, &theme);

        let list_summary = if self.list_selected.is_empty() {
            "None".to_owned()
        } else {
            self.list_selected
                .iter()
                .map(|s| s.as_ref())
                .collect::<Vec<_>>()
                .join(", ")
        };

        let grid_summary = if self.grid_selected.is_empty() {
            "None".to_owned()
        } else {
            self.grid_selected
                .iter()
                .map(|s| s.as_ref())
                .collect::<Vec<_>>()
                .join(", ")
        };

        let tree_summary = self.tree_selected.as_deref().unwrap_or("None").to_owned();

        let sort_dir_label = match self.sort_dir {
            SortDirection::Ascending => "Ascending",
            SortDirection::Descending => "Descending",
        };
        let dg_selected_label = self
            .grid_row_selected
            .as_deref()
            .unwrap_or("None")
            .to_owned();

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
            (
                "Bidirectional RTL",
                "Logical margins, anchors, chevrons, and arrow keys",
                IconName::Globe,
            ),
        ];
        let slide_count = slides.len();

        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .w_full()
            // 1. ListView
            .child(
                Surface::card().padding(px(16.0)).child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(8.0))
                                .child(TextBlock::subtitle("ListView"))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(6.0))
                                        .child(Self::mode_button(
                                            "list-mode-single",
                                            "gallery.collections.listview.mode.single",
                                            "ListView Single Selection Mode",
                                            "Single",
                                            self.list_mode == ListSelectionMode::Single,
                                            &theme,
                                            cx.listener(|this, _, _, cx| {
                                                this.list_mode = ListSelectionMode::Single;
                                                this.list_selected.truncate(1);
                                                cx.notify();
                                            }),
                                        ))
                                        .child(Self::mode_button(
                                            "list-mode-multiple",
                                            "gallery.collections.listview.mode.multiple",
                                            "ListView Multiple Selection Mode",
                                            "Multiple",
                                            self.list_mode == ListSelectionMode::Multiple,
                                            &theme,
                                            cx.listener(|this, _, _, cx| {
                                                this.list_mode = ListSelectionMode::Multiple;
                                                cx.notify();
                                            }),
                                        )),
                                ),
                        )
                        .child(TextBlock::caption(format!(
                            "Selected ({:?}): {list_summary}",
                            self.list_mode
                        )))
                        .child(
                            ListView::new("story-listview")
                                .selection_mode(self.list_mode)
                                .selected_ids(self.list_selected.clone())
                                .accessibility_label("Messages ListView")
                                .accessibility_id("gallery.collections.listview")
                                .items([
                                    ListViewItem::new("inbox", "Design Review Notes")
                                        .subtitle("Updated 5 minutes ago by Fluent Team")
                                        .icon(IconName::Mail)
                                        .trailing_text("10:24")
                                        .accessibility_label("List item Design Review Notes")
                                        .accessibility_id("gallery.collections.listview.inbox"),
                                    ListViewItem::new("release", "WinUI 3 Token Sync")
                                        .subtitle("Verified Light, Dark, and High Contrast tokens")
                                        .icon(IconName::Sparkle)
                                        .trailing_text("09:10")
                                        .accessibility_label("List item WinUI 3 Token Sync")
                                        .accessibility_id("gallery.collections.listview.release"),
                                    ListViewItem::new("a11y", "Accessibility Audit")
                                        .subtitle("Keyboard focus rings and UIA AutomationIds")
                                        .icon(IconName::CheckmarkCircle)
                                        .trailing_text("Yesterday")
                                        .accessibility_label("List item Accessibility Audit")
                                        .accessibility_id("gallery.collections.listview.a11y"),
                                    ListViewItem::new("archived", "Legacy Archive (Disabled)")
                                        .subtitle("Read-only archived snapshot")
                                        .icon(IconName::Lock)
                                        .disabled(true)
                                        .accessibility_label("List item Legacy Archive Disabled")
                                        .accessibility_id("gallery.collections.listview.archived"),
                                ])
                                .on_selection_change(cx.listener(|this, ids: &[SharedString], _, cx| {
                                    this.list_selected = ids.to_vec();
                                    cx.notify();
                                })),
                        ),
                ),
            )
            // 2. GridView
            .child(
                Surface::card().padding(px(16.0)).child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(TextBlock::subtitle("GridView"))
                        .child(TextBlock::caption(format!("Selected tile: {grid_summary}")))
                        .child(
                            GridView::new("story-gridview")
                                .selection_mode(ListSelectionMode::Single)
                                .selected_ids(self.grid_selected.clone())
                                .accessibility_label("Material Templates GridView")
                                .accessibility_id("gallery.collections.gridview")
                                .items([
                                    GridViewItem::new("fluent-mica", "Mica Surface")
                                        .subtitle("Primary window chrome")
                                        .icon(IconName::Home)
                                        .accessibility_label("Grid tile Mica Surface")
                                        .accessibility_id("gallery.collections.gridview.mica"),
                                    GridViewItem::new("fluent-acrylic", "Acrylic Overlay")
                                        .subtitle("Transient flyout menus")
                                        .icon(IconName::Sparkle)
                                        .accessibility_label("Grid tile Acrylic Overlay")
                                        .accessibility_id("gallery.collections.gridview.acrylic"),
                                    GridViewItem::new("fluent-card", "Settings Card")
                                        .subtitle("Grouped configuration")
                                        .icon(IconName::Settings)
                                        .accessibility_label("Grid tile Settings Card")
                                        .accessibility_id("gallery.collections.gridview.card"),
                                    GridViewItem::new("fluent-code", "Fluent Icons")
                                        .subtitle("Regular and Filled SVGs")
                                        .icon(IconName::Code)
                                        .accessibility_label("Grid tile Fluent Icons")
                                        .accessibility_id("gallery.collections.gridview.icons"),
                                ])
                                .on_selection_change(cx.listener(|this, ids: &[SharedString], _, cx| {
                                    this.grid_selected = ids.to_vec();
                                    cx.notify();
                                })),
                        ),
                ),
            )
            // 3. TreeView
            .child(
                Surface::card().padding(px(16.0)).child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(TextBlock::subtitle("TreeView"))
                        .child(TextBlock::caption(format!("Selected tree node: {tree_summary}")))
                        .child(
                            TreeView::new("story-treeview", &self.tree_state)
                                .selection_mode(TreeSelectionMode::Single)
                                .height(px(210.0))
                                .accessibility_label("Project Explorer TreeView")
                                .accessibility_id("gallery.collections.treeview")
                                .item_accessibility_id_prefix("gallery.collections.treeview")
                                .on_select(cx.listener(|this, id: &SharedString, _, cx| {
                                    this.tree_selected = Some(id.clone());
                                    cx.notify();
                                })),
                        ),
                ),
            )
            // 4. DataGrid
            .child(
                Surface::card().padding(px(16.0)).child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(TextBlock::subtitle("DataGrid"))
                        .child(TextBlock::caption(format!(
                            "Sorted by {} ({sort_dir_label}) · Selected row: {dg_selected_label}",
                            self.sort_col
                        )))
                        .child(
                            DataGrid::new("story-datagrid")
                                .accessibility_label("Workspace Packages DataGrid")
                                .accessibility_id("gallery.collections.datagrid")
                                .sort(self.sort_col.clone(), self.sort_dir)
                                .selected_row_id(self.grid_row_selected.clone())
                                .columns([
                                    DataGridColumn::new("name", "Crate")
                                        .accessibility_label("Sort DataGrid by Crate")
                                        .accessibility_id("gallery.collections.datagrid.col.name"),
                                    DataGridColumn::new("category", "Layer")
                                        .width(px(120.0))
                                        .accessibility_label("Sort DataGrid by Layer")
                                        .accessibility_id(
                                            "gallery.collections.datagrid.col.category",
                                        ),
                                    DataGridColumn::new("items", "Items")
                                        .width(px(90.0))
                                        .align_end(true)
                                        .accessibility_label("Sort DataGrid by Items")
                                        .accessibility_id("gallery.collections.datagrid.col.items"),
                                    DataGridColumn::new("status", "Status")
                                        .width(px(100.0))
                                        .accessibility_label("Sort DataGrid by Status")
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
                                .on_select(cx.listener(|this, row_id: &SharedString, _, cx| {
                                    this.grid_row_selected = Some(row_id.clone());
                                    cx.notify();
                                })),
                        ),
                ),
            )
            // 5. FlipView + PipsPager
            .child(
                Surface::card().padding(px(16.0)).child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(TextBlock::subtitle("FlipView & PipsPager"))
                        .child(TextBlock::caption(format!(
                            "Active slide: {} of {slide_count} ({})",
                            self.flip_page + 1,
                            slides[self.flip_page].0
                        )))
                        .child(
                            FlipView::new("story-flipview")
                                .height(px(140.0))
                                .selected_index(self.flip_page)
                                .accessibility_label("Feature Highlights FlipView")
                                .accessibility_id("gallery.collections.flipview")
                                .pages(slides.into_iter().map(|(title, desc, icon)| {
                                    div()
                                        .w_full()
                                        .h_full()
                                        .rounded(px(4.0))
                                        .bg(subtle_bg)
                                        .p(px(16.0))
                                        .flex()
                                        .flex_col()
                                        .items_center()
                                        .justify_center()
                                        .gap(px(6.0))
                                        .child(
                                            Icon::new(icon)
                                                .size(px(28.0))
                                                .color_spec(ColorRole::AccentTextFillPrimary),
                                        )
                                        .child(TextBlock::new(title).type_role(TypeRole::BodyLargeStrong))
                                        .child(TextBlock::caption(desc))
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
                                    .on_selected_index_changed(cx.listener(
                                        |this, ix: &usize, _, cx| {
                                            this.flip_page = *ix;
                                            cx.notify();
                                        },
                                    )),
                            ),
                        ),
                ),
            )
            // 6. SwipeControl
            .child(
                Surface::card().padding(px(16.0)).child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(TextBlock::subtitle("SwipeControl"))
                        .child(TextBlock::caption(format!(
                            "Swipe actions revealed: {} · Last invoked: {}",
                            self.swipe_revealed, self.swipe_last_action
                        )))
                        .child(
                            SwipeControl::new(
                                "story-swipe",
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.0))
                                    .child(TextBlock::body_strong("Quarterly Architecture Spec"))
                                    .child(TextBlock::caption(
                                        "Drag horizontally or activate the trailing actions button to reveal commands.",
                                    )),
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
                                    .accessibility_label("Swipe Pin Document")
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
                                    .accessibility_label("Swipe Delete Document")
                                    .accessibility_id("gallery.collections.swipe.delete")
                                    .on_invoke(cx.listener(|this, _, _, cx| {
                                        this.swipe_last_action = SharedString::from("Deleted");
                                        cx.notify();
                                    })),
                            ),
                        ),
                ),
            )
            // 7. RefreshContainer
            .child(
                Surface::card().padding(px(16.0)).child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(TextBlock::subtitle("RefreshContainer"))
                                .child(Self::mode_button(
                                    "refresh-complete-btn",
                                    "gallery.collections.refresh.complete",
                                    "Complete Active Refresh",
                                    if self.refreshing {
                                        "Finish Refresh"
                                    } else {
                                        "Idle"
                                    },
                                    self.refreshing,
                                    &theme,
                                    cx.listener(|this, _, _, cx| {
                                        if this.refreshing {
                                            this.refreshing = false;
                                            cx.notify();
                                        }
                                    }),
                                )),
                        )
                        .child(
                            RefreshContainer::new("story-refresh")
                                .refreshing(self.refreshing)
                                .status_text(if self.refreshing {
                                    format!("Refreshing feed (request #{})...", self.refresh_count)
                                } else {
                                    format!("Feed up to date · Refreshes completed: {}", self.refresh_count)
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
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(4.0))
                                        .p(px(6.0))
                                        .child(TextBlock::body(format!(
                                            "Latest sync cycle: #{}",
                                            self.refresh_count
                                        )))
                                        .child(TextBlock::caption(
                                            "Use Refresh Feed, pull down via wheel, or press F5 to trigger a controlled refresh.",
                                        )),
                                ),
                        ),
                ),
            )
    }
}
