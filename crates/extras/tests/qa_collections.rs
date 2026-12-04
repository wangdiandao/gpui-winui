//! Regression tests for live `agent-desktop` QA defects in `collections` and `MenuBar`:
//! TreeView checkbox toggling, ListView / GridView / ItemsView selection state, DataGrid table
//! roles, PipsPager / MenuBar / SemanticZoom accessible names.

#![cfg(all(
    feature = "collections",
    feature = "menus-toolbars",
    feature = "test-support"
))]

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AppContext as _, Context, ElementId, Entity, IntoElement, ParentElement as _, Render, Role,
    SharedString, Styled, TestAppContext, Window, WindowOptions, div, px,
};
use gpui_winui_extras::{
    DataGrid, DataGridColumn, DataGridRow, GridView, GridViewItem, ItemsView, ItemsViewItem,
    ItemsViewSelectionMode, ListSelectionMode, ListView, ListViewItem, MenuBar, MenuBarAction,
    MenuBarEntry, MenuBarItem, PipsPager, SemanticZoom, SemanticZoomGroup, TreeItem,
    TreeSelectionMode, TreeState, TreeView,
};
use gpui_winui_foundation::{
    WinUiRoot, WinUiTheme,
    test::{TestQueryExt as _, TestWindowExt as _},
};

fn name(id: &str) -> ElementId {
    ElementId::Name(SharedString::from(id.to_string()))
}

fn open<V: Render + 'static>(
    cx: &mut TestAppContext,
    build: impl FnOnce(&mut gpui::App) -> V + 'static,
) -> (gpui::AnyWindowHandle, Entity<V>) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light().reduced_motion(true), cx));
    let slot: Rc<RefCell<Option<Entity<V>>>> = Rc::new(RefCell::new(None));
    let capture = slot.clone();
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let view = build(cx);
                let entity = cx.new(|_| view);
                *capture.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open window");
    let entity = slot.borrow().clone().expect("harness entity");
    (handle.into(), entity)
}

// ---------------------------------------------------------------------------
// TreeView: checkbox toggle propagates tri-state; leaves expose no expanded state
// ---------------------------------------------------------------------------

struct TreeHarness {
    state: Entity<TreeState>,
    selected: Vec<SharedString>,
}

impl Render for TreeHarness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().p(px(12.0)).child(
            TreeView::new("qa-tree", &self.state)
                .selection_mode(TreeSelectionMode::Multiple)
                .selected_ids(self.selected.clone())
                .height(px(240.0))
                .item_accessibility_id_prefix("qa.tree")
                .on_selection_change(cx.listener(|this, ids: &[SharedString], _, cx| {
                    this.selected = ids.to_vec();
                    cx.notify();
                })),
        )
    }
}

#[gpui::test]
fn tree_view_checkbox_toggle_propagates_tri_state_and_leaves_are_not_expandable(
    cx: &mut TestAppContext,
) {
    let (handle, view) = open(cx, |cx| {
        let state = cx.new(|cx| {
            TreeState::new(cx).items(vec![
                TreeItem::new("root", "Workspace").expanded(true).children([
                    TreeItem::new("src", "src").expanded(true).children([
                        TreeItem::new("main", "main.rs"),
                        TreeItem::new("lib", "lib.rs"),
                    ]),
                    TreeItem::new("readme", "README.md"),
                ]),
            ])
        });
        TreeHarness {
            state,
            selected: Vec::new(),
        }
    });

    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);

        // Folders report expanded state; leaves must not (WinUI leaf `TreeViewItem`s are
        // `ExpandCollapseState.LeafNode`, so no Expand / Collapse affordance is advertised).
        assert_eq!(window.find(name("qa-tree-node-src")).expanded(), Some(true));
        assert_eq!(window.find(name("qa-tree-node-main")).expanded(), None);
        assert_eq!(window.find(name("qa-tree-node-readme")).expanded(), None);
        assert_eq!(
            window.find(name("qa-tree-check-main")).role(),
            Some(Role::CheckBox)
        );

        // Toggling the checkbox itself (the UIA `TogglePattern` target) checks the whole subtree
        // exactly once and turns the ancestor indeterminate.
        window.click(name("qa-tree-check-src"), cx);
        let ids = view.read(cx).selected.clone();
        for expected in ["src", "main", "lib"] {
            assert!(
                ids.contains(&SharedString::from(expected)),
                "{expected} must be checked after toggling src: {ids:?}"
            );
        }
        assert!(!ids.contains(&SharedString::from("root")));
        assert_eq!(window.find(name("qa-tree-check-src")).checked(), Some(true));
        assert_eq!(window.find(name("qa-tree-check-lib")).checked(), Some(true));
        assert_eq!(
            window.find(name("qa-tree-check-root")).indeterminate(),
            Some(true)
        );

        // Toggling a leaf checkbox updates its own state and re-derives both ancestors.
        window.click(name("qa-tree-check-readme"), cx);
        assert_eq!(
            window.find(name("qa-tree-check-readme")).checked(),
            Some(true)
        );
        assert_eq!(
            window.find(name("qa-tree-check-root")).checked(),
            Some(true)
        );

        // Toggling again unchecks the subtree.
        window.click(name("qa-tree-check-root"), cx);
        assert!(view.read(cx).selected.is_empty());
        assert_eq!(
            window.find(name("qa-tree-check-src")).checked(),
            Some(false)
        );
        assert_eq!(
            window.find(name("qa-tree-check-main")).checked(),
            Some(false)
        );
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// ListView / GridView / ItemsView: selectable items expose `selected` (SelectionItemPattern)
// ---------------------------------------------------------------------------

struct SelectionHarness {
    mode: ListSelectionMode,
    list: Vec<SharedString>,
    grid: Vec<SharedString>,
    items: Vec<SharedString>,
}

impl Render for SelectionHarness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p(px(12.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                ListView::new("qa-list")
                    .selection_mode(self.mode)
                    .selected_ids(self.list.clone())
                    .items([
                        ListViewItem::new("a", "Alpha"),
                        ListViewItem::new("b", "Beta"),
                    ])
                    .on_selection_change(cx.listener(|this, ids: &[SharedString], _, cx| {
                        this.list = ids.to_vec();
                        cx.notify();
                    })),
            )
            .child(
                GridView::new("qa-grid")
                    .selection_mode(self.mode)
                    .selected_ids(self.grid.clone())
                    .items([
                        GridViewItem::new("t1", "Tile One"),
                        GridViewItem::new("t2", "Tile Two"),
                    ])
                    .on_selection_change(cx.listener(|this, ids: &[SharedString], _, cx| {
                        this.grid = ids.to_vec();
                        cx.notify();
                    })),
            )
            .child(
                ItemsView::new("qa-items")
                    .selection_mode(ItemsViewSelectionMode::from(self.mode))
                    .selected_ids(self.items.clone())
                    .items([
                        ItemsViewItem::new("x", "Ex"),
                        ItemsViewItem::new("y", "Why"),
                    ])
                    .on_selection_changed(cx.listener(|this, ids: &[SharedString], _, cx| {
                        this.items = ids.to_vec();
                        cx.notify();
                    })),
            )
    }
}

#[gpui::test]
fn list_grid_and_items_view_expose_selected_state(cx: &mut TestAppContext) {
    let (handle, view) = open(cx, |_| SelectionHarness {
        mode: ListSelectionMode::Single,
        list: vec!["a".into()],
        grid: vec!["t1".into()],
        items: vec!["x".into()],
    });

    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);

        for (selected, unselected) in [
            ("qa-list-item-a", "qa-list-item-b"),
            ("qa-grid-tile-t1", "qa-grid-tile-t2"),
            ("qa-items-item-x", "qa-items-item-y"),
        ] {
            let on = window.find(name(selected));
            let off = window.find(name(unselected));
            assert_eq!(on.role(), Some(Role::ListItem));
            assert_eq!(on.selected(), Some(true), "{selected} must report selected");
            assert_eq!(
                off.selected(),
                Some(false),
                "{unselected} must be selectable"
            );
        }

        // Activation (the SelectionItem `Select` path) moves `selected` to the clicked item.
        window.click(name("qa-list-item-b"), cx);
        window.click(name("qa-grid-tile-t2"), cx);
        window.click(name("qa-items-item-y"), cx);
        assert_eq!(view.read(cx).list, vec![SharedString::from("b")]);
        assert_eq!(view.read(cx).grid, vec![SharedString::from("t2")]);
        assert_eq!(view.read(cx).items, vec![SharedString::from("y")]);
        assert_eq!(window.find(name("qa-list-item-b")).selected(), Some(true));
        assert_eq!(window.find(name("qa-list-item-a")).selected(), Some(false));
        assert_eq!(window.find(name("qa-grid-tile-t2")).selected(), Some(true));
        assert_eq!(window.find(name("qa-items-item-y")).selected(), Some(true));

        // `None` selection mode keeps `selected` unset so UIA exposes `InvokePattern` instead.
        view.update(cx, |v, cx| {
            v.mode = ListSelectionMode::None;
            cx.notify();
        });
        window.render_frame(cx);
        for id in ["qa-list-item-b", "qa-grid-tile-t2", "qa-items-item-y"] {
            assert_eq!(window.find(name(id)).selected(), None, "{id}");
        }
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// DataGrid roles, PipsPager / MenuBar / SemanticZoom accessible names
// ---------------------------------------------------------------------------

struct NamesHarness {
    selected_row: Option<SharedString>,
}

impl Render for NamesHarness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p(px(12.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                DataGrid::new("qa-dg")
                    .selection_mode(ListSelectionMode::Single)
                    .selected_row_id(self.selected_row.clone())
                    .columns([
                        DataGridColumn::new("name", "Name"),
                        DataGridColumn::new("count", "Count"),
                    ])
                    .rows([
                        DataGridRow::new("r1", ["Alpha", "10"]),
                        DataGridRow::new("r2", ["Beta", "20"]),
                    ])
                    .on_select(cx.listener(|this, id: &SharedString, _, cx| {
                        this.selected_row = Some(id.clone());
                        cx.notify();
                    })),
            )
            .child(
                PipsPager::new("story-pips", 4)
                    .selected_page_index(1)
                    .show_navigation_buttons(true),
            )
            .child(
                MenuBar::new("story-menubar").items([MenuBarItem::new("file", "File")
                    .entry(MenuBarEntry::action(MenuBarAction::new("save", "Save")))]),
            )
            .child(
                SemanticZoom::new("qa-sz")
                    .zoomed_in_view(div().child("Items"))
                    .groups([SemanticZoomGroup::new("A", "A")]),
            )
    }
}

#[gpui::test]
fn data_grid_roles_and_clean_accessible_names(cx: &mut TestAppContext) {
    let (handle, view) = open(cx, |_| NamesHarness {
        selected_row: Some("r1".into()),
    });

    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);

        // DataGrid: header row + data rows are `Row`, headers `ColumnHeader`, cells `GridCell`.
        assert_eq!(
            window.find(name("qa-dg-header-row")).role(),
            Some(Role::Row)
        );
        assert_eq!(
            window.find(name("qa-dg-col-name")).role(),
            Some(Role::ColumnHeader)
        );
        assert_eq!(window.find(name("qa-dg-row-r1")).role(), Some(Role::Row));
        let cell = window.find(name("qa-dg-cell-r1-name"));
        assert_eq!(cell.role(), Some(Role::GridCell));
        assert_eq!(cell.selected(), Some(true));
        assert_eq!(
            window.find(name("qa-dg-cell-r2-count")).selected(),
            Some(false)
        );
        window.click(name("qa-dg-cell-r2-count"), cx);
        assert_eq!(view.read(cx).selected_row, Some(SharedString::from("r2")));
        assert_eq!(
            window.find(name("qa-dg-cell-r2-name")).selected(),
            Some(true)
        );

        // PipsPager navigation buttons never leak the internal element id.
        assert_eq!(
            window.find(name("story-pips-prev")).label(),
            Some("Previous page")
        );
        assert_eq!(
            window.find(name("story-pips-next")).label(),
            Some("Next page")
        );

        // MenuBar popup menus are named after their title, not the element-id prefix.
        window.click(name("story-menubar-trigger-file"), cx);
        assert_eq!(
            window.find(name("story-menubar-file-menu")).label(),
            Some("File menu")
        );
        assert!(
            window
                .try_find_by_label("story-menubar-file menu")
                .is_none()
        );

        // SemanticZoom exposes a default accessible name.
        assert_eq!(window.find(name("qa-sz")).label(), Some("SemanticZoom"));
    })
    .unwrap();
}
