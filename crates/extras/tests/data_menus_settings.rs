#![cfg(all(
    feature = "collections",
    feature = "menus-toolbars",
    feature = "settings",
    feature = "test-support"
))]

use std::{cell::RefCell, rc::Rc, time::Duration};

use gpui::{
    AppContext as _, Context, ElementId, Entity, IntoElement, ParentElement as _, Render, Role,
    SharedString, Styled, TestAppContext, Window, WindowOptions, div, px,
};
use gpui_winui_extras::{
    AppBarButton, AppBarSeparator, AppBarToggleButton, CommandBar, CommandBarButtonItem,
    CommandBarFlyout, CommandBarItem, CommandBarToggleItem, DataGrid, DataGridColumn, DataGridRow,
    DefaultLabelPosition, FlipView, GridView, GridViewItem, ListSelectionMode, ListView,
    ListViewItem, MenuBar, MenuBarAction, MenuBarEntry, MenuBarItem, MenuBarSubMenu, PipsPager,
    RefreshContainer, SettingsCard, SettingsExpander, SettingsExpanderItem, SortDirection,
    SwipeControl, SwipeItem, TreeItem, TreeSelectionMode, TreeState, TreeView,
};
use gpui_winui_foundation::{
    Density, Direction, ThemeMode, ThemeScope, WinUiRoot, WinUiTheme,
    test::{TestQueryExt as _, TestWindowExt as _},
};
use gpui_winui_icons::IconName;

struct ListHarness {
    mode: ListSelectionMode,
    selected: Vec<SharedString>,
    virtualized: bool,
}

impl Render for ListHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut list = ListView::new("test-list")
            .selection_mode(self.mode)
            .selected_ids(self.selected.clone())
            .accessibility_label("Test List")
            .accessibility_id("test.list")
            .items([
                ListViewItem::new("alpha", "Alpha Item")
                    .subtitle("First")
                    .icon(IconName::Mail)
                    .accessibility_id("test.list.alpha"),
                ListViewItem::new("beta", "Beta Item")
                    .subtitle("Second")
                    .icon(IconName::Star)
                    .accessibility_id("test.list.beta"),
                ListViewItem::new("gamma", "Gamma Item")
                    .disabled(true)
                    .accessibility_id("test.list.gamma"),
            ])
            .on_selection_change(cx.listener(|this, ids: &[SharedString], _, cx| {
                this.selected = ids.to_vec();
                cx.notify();
            }));
        if self.virtualized {
            list = list.max_height(px(180.0));
        }
        div().size_full().p(px(12.0)).child(list)
    }
}

#[gpui::test]
fn list_view_selection_modes_and_virtualized_rendering(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));
    let view_slot: Rc<RefCell<Option<Entity<ListHarness>>>> = Rc::new(RefCell::new(None));
    let slot_clone = view_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let entity = cx.new(|_| ListHarness {
                    mode: ListSelectionMode::Single,
                    selected: vec![SharedString::from("alpha")],
                    virtualized: false,
                });
                *slot_clone.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        let alpha = window.find(ElementId::Name("test-list-item-alpha".into()));
        let beta = window.find(ElementId::Name("test-list-item-beta".into()));
        let gamma = window.find(ElementId::Name("test-list-item-gamma".into()));
        assert_eq!(alpha.role(), Some(Role::ListItem));
        assert_eq!(beta.role(), Some(Role::ListItem));
        assert_eq!(gamma.disabled(), Some(true));

        // Single select click on beta replaces alpha.
        window.click(ElementId::Name("test-list-item-beta".into()), cx);
        let view = view_slot.borrow().clone().unwrap();
        assert_eq!(view.read(cx).selected, vec![SharedString::from("beta")]);

        // Disabled item ignores clicks.
        window.click(ElementId::Name("test-list-item-gamma".into()), cx);
        assert_eq!(view.read(cx).selected, vec![SharedString::from("beta")]);

        // Switch to Multiple mode and toggle alpha in addition to beta.
        view.update(cx, |v, cx| {
            v.mode = ListSelectionMode::Multiple;
            cx.notify();
        });
        window.render_frame(cx);
        window.click(ElementId::Name("test-list-item-alpha".into()), cx);
        assert_eq!(
            view.read(cx).selected,
            vec![SharedString::from("beta"), SharedString::from("alpha")]
        );

        // Enable virtualized scrolling via VirtualList and verify items still render.
        view.update(cx, |v, cx| {
            v.virtualized = true;
            cx.notify();
        });
        window.render_frame(cx);
        assert!(
            window
                .try_find(ElementId::Name("test-list-item-alpha".into()))
                .is_some()
        );
    })
    .unwrap();
}

struct GridAndTreeHarness {
    grid_selected: Vec<SharedString>,
    tree_state: Entity<TreeState>,
    tree_selected: Option<SharedString>,
}

impl Render for GridAndTreeHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p(px(12.0))
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                GridView::new("test-grid")
                    .selection_mode(ListSelectionMode::Single)
                    .selected_ids(self.grid_selected.clone())
                    .accessibility_label("Test Grid")
                    .items([
                        GridViewItem::new("t1", "Tile One").icon(IconName::Home),
                        GridViewItem::new("t2", "Tile Two").icon(IconName::Settings),
                        GridViewItem::new("t3", "Tile Disabled").disabled(true),
                    ])
                    .on_selection_change(cx.listener(|this, ids: &[SharedString], _, cx| {
                        this.grid_selected = ids.to_vec();
                        cx.notify();
                    })),
            )
            .child(
                TreeView::new("test-tree", &self.tree_state)
                    .selection_mode(TreeSelectionMode::Single)
                    .height(px(180.0))
                    .accessibility_label("Test Tree")
                    .on_select(cx.listener(|this, id: &SharedString, _, cx| {
                        this.tree_selected = Some(id.clone());
                        cx.notify();
                    })),
            )
    }
}

#[gpui::test]
fn grid_view_and_tree_view_interactions(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));
    let view_slot: Rc<RefCell<Option<Entity<GridAndTreeHarness>>>> = Rc::new(RefCell::new(None));
    let slot_clone = view_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let tree_state = cx.new(|cx| {
                    TreeState::new(cx).items(vec![
                        TreeItem::new("src", "Source")
                            .expanded(false)
                            .child(TreeItem::new("lib", "lib.rs")),
                    ])
                });
                let entity = cx.new(|_| GridAndTreeHarness {
                    grid_selected: vec![SharedString::from("t1")],
                    tree_state,
                    tree_selected: None,
                });
                *slot_clone.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let view = view_slot.borrow().clone().unwrap();

        // GridView click updates selection; disabled tile ignored.
        window.click(ElementId::Name("test-grid-tile-t2".into()), cx);
        assert_eq!(view.read(cx).grid_selected, vec![SharedString::from("t2")]);
        assert_eq!(
            window
                .find(ElementId::Name("test-grid-tile-t3".into()))
                .disabled(),
            Some(true)
        );
        window.click(ElementId::Name("test-grid-tile-t3".into()), cx);
        assert_eq!(view.read(cx).grid_selected, vec![SharedString::from("t2")]);

        // TreeView folder starts collapsed (child hidden), exposes Role::TreeItem, click expands and selects it.
        let src_before = window.find(ElementId::Name("test-tree-node-src".into()));
        assert_eq!(src_before.role(), Some(Role::TreeItem));
        assert_eq!(src_before.expanded(), Some(false));
        assert!(
            window
                .try_find(ElementId::Name("test-tree-node-lib".into()))
                .is_none()
        );
        window.click(ElementId::Name("test-tree-node-src".into()), cx);
        assert_eq!(view.read(cx).tree_selected, Some(SharedString::from("src")));
        assert_eq!(
            window
                .find(ElementId::Name("test-tree-node-src".into()))
                .expanded(),
            Some(true)
        );
        assert!(
            window
                .try_find(ElementId::Name("test-tree-node-lib".into()))
                .is_some()
        );

        // Clicking revealed leaf selects it and exposes Role::TreeItem + selected state.
        window.click(ElementId::Name("test-tree-node-lib".into()), cx);
        assert_eq!(view.read(cx).tree_selected, Some(SharedString::from("lib")));
        let lib_after = window.find(ElementId::Name("test-tree-node-lib".into()));
        assert_eq!(lib_after.role(), Some(Role::TreeItem));
        assert_eq!(lib_after.selected(), Some(true));
    })
    .unwrap();
}

struct DataGridFlipSwipeRefreshHarness {
    sort_col: SharedString,
    sort_dir: SortDirection,
    selected_row: Option<SharedString>,
    page: usize,
    swipe_revealed: bool,
    swipe_action: SharedString,
    refreshing: bool,
    refresh_calls: usize,
}

impl Render for DataGridFlipSwipeRefreshHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p(px(12.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                DataGrid::new("test-dg")
                    .sort(self.sort_col.clone(), self.sort_dir)
                    .selected_row_id(self.selected_row.clone())
                    .accessibility_label("Packages Table")
                    .columns([
                        DataGridColumn::new("name", "Name"),
                        DataGridColumn::new("count", "Count").align_end(true),
                    ])
                    .rows([
                        DataGridRow::new("r1", ["Alpha", "10"]),
                        DataGridRow::new("r2", ["Beta", "20"]),
                    ])
                    .on_sort(cx.listener(
                        |this, (col, dir): &(SharedString, SortDirection), _, cx| {
                            this.sort_col = col.clone();
                            this.sort_dir = *dir;
                            cx.notify();
                        },
                    ))
                    .on_select(cx.listener(|this, id: &SharedString, _, cx| {
                        this.selected_row = Some(id.clone());
                        cx.notify();
                    })),
            )
            .child(
                FlipView::new("test-flip")
                    .height(px(72.0))
                    .selected_index(self.page)
                    .page(div().child("Slide 1"))
                    .page(div().child("Slide 2"))
                    .page(div().child("Slide 3"))
                    .on_selection_change(cx.listener(|this, ix: &usize, _, cx| {
                        this.page = *ix;
                        cx.notify();
                    })),
            )
            .child(
                PipsPager::new("test-pips", 3)
                    .selected_page_index(self.page)
                    .accessibility_label("Slides Pips")
                    .on_selected_index_changed(cx.listener(|this, ix: &usize, _, cx| {
                        this.page = *ix;
                        cx.notify();
                    })),
            )
            .child(
                SwipeControl::new("test-swipe", div().child("Swipeable Item"))
                    .revealed(self.swipe_revealed)
                    .on_revealed_change(cx.listener(|this, rev: &bool, _, cx| {
                        this.swipe_revealed = *rev;
                        cx.notify();
                    }))
                    .left_item(
                        SwipeItem::new("pin", "Pin")
                            .accent(true)
                            .on_invoke(cx.listener(|this, _, _, cx| {
                                this.swipe_action = SharedString::from("pinned");
                                cx.notify();
                            })),
                    ),
            )
            .child(
                RefreshContainer::new("test-refresh")
                    .refreshing(self.refreshing)
                    .refresh_button_label("Refresh Now")
                    .on_refresh_requested(cx.listener(|this, _, _, cx| {
                        this.refreshing = true;
                        this.refresh_calls += 1;
                        cx.notify();
                    }))
                    .content(div().child("Feed Content")),
            )
    }
}

#[gpui::test]
fn data_grid_flip_pips_swipe_and_refresh_interactions(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));
    let view_slot: Rc<RefCell<Option<Entity<DataGridFlipSwipeRefreshHarness>>>> =
        Rc::new(RefCell::new(None));
    let slot_clone = view_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let entity = cx.new(|_| DataGridFlipSwipeRefreshHarness {
                    sort_col: SharedString::from("name"),
                    sort_dir: SortDirection::Ascending,
                    selected_row: None,
                    page: 0,
                    swipe_revealed: false,
                    swipe_action: SharedString::from("none"),
                    refreshing: false,
                    refresh_calls: 0,
                });
                *slot_clone.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let view = view_slot.borrow().clone().unwrap();

        // DataGrid exposes `Role::Row` for header + data rows, `Role::ColumnHeader` for headers,
        // and `Role::GridCell` for data cells (never raw `Role::Cell`).
        assert_eq!(window.find_all_by_role(Role::Row).len(), 3);
        assert_eq!(window.find_all_by_role(Role::ColumnHeader).len(), 2);
        assert!(window.find_all_by_role(Role::Cell).is_empty());

        // DataGrid sort toggle & row select
        window.click(ElementId::Name("test-dg-col-name".into()), cx);
        assert_eq!(view.read(cx).sort_dir, SortDirection::Descending);
        window.click(ElementId::Name("test-dg-row-r2".into()), cx);
        assert_eq!(view.read(cx).selected_row, Some(SharedString::from("r2")));
        let row2 = window.find(ElementId::Name("test-dg-row-r2".into()));
        assert_eq!(row2.role(), Some(Role::Row));
        let cell2 = window.find(ElementId::Name("test-dg-cell-r2-name".into()));
        assert_eq!(cell2.role(), Some(Role::GridCell));
        assert_eq!(cell2.selected(), Some(true));

        // FlipView Next button advances to page 1; PipsPager pip 2 jumps to page 2.
        window.click(ElementId::Name("test-flip-next".into()), cx);
        assert_eq!(view.read(cx).page, 1);
        window.click(ElementId::Name("test-pips-pip-2".into()), cx);
        assert_eq!(view.read(cx).page, 2);
        assert_eq!(
            window
                .find(ElementId::Name("test-pips-pip-2".into()))
                .selected(),
            Some(true)
        );

        // SwipeControl reveal button shows Pin action; clicking Pin invokes & collapses.
        window.click(ElementId::Name("test-swipe-reveal-btn".into()), cx);
        assert!(view.read(cx).swipe_revealed);
        window.click(ElementId::Name("test-swipe-left-pin".into()), cx);
        assert_eq!(view.read(cx).swipe_action, SharedString::from("pinned"));
        assert!(!view.read(cx).swipe_revealed);

        // RefreshContainer triggers controlled refresh and disables button while refreshing.
        window.click(ElementId::Name("test-refresh-refresh-btn".into()), cx);
        assert!(view.read(cx).refreshing);
        assert_eq!(view.read(cx).refresh_calls, 1);
        assert_eq!(
            window
                .find(ElementId::Name("test-refresh-refresh-btn".into()))
                .disabled(),
            Some(true)
        );
    })
    .unwrap();
}

struct MenusAndToolbarsHarness {
    last_command: SharedString,
    pinned: bool,
    bookmarked: bool,
    flyout_open: bool,
}

impl Render for MenusAndToolbarsHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p(px(12.0))
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                MenuBar::new("test-mb")
                    .items([
                        MenuBarItem::new("file", "File").entry(MenuBarEntry::action(
                            MenuBarAction::new("save", "Save").shortcut("Ctrl+S"),
                        )),
                        MenuBarItem::new("edit", "Edit").entry(MenuBarEntry::action(
                            MenuBarAction::new("copy", "Copy").shortcut("Ctrl+C"),
                        )),
                    ])
                    .on_item_activate(cx.listener(|this, id: &SharedString, _, cx| {
                        this.last_command = id.clone();
                        cx.notify();
                    })),
            )
            .child(
                CommandBar::new("test-cb")
                    .default_label_position(DefaultLabelPosition::Right)
                    .max_visible_primary(2)
                    .primary_commands([
                        CommandBarItem::button(
                            CommandBarButtonItem::new("add", "Add")
                                .icon(IconName::Add)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.last_command = SharedString::from("cb-add");
                                    cx.notify();
                                })),
                        ),
                        CommandBarItem::toggle(
                            CommandBarToggleItem::new("pin", "Pin")
                                .icon(IconName::Pin)
                                .checked(self.pinned)
                                .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                    this.pinned = *checked;
                                    cx.notify();
                                })),
                        ),
                        CommandBarItem::button(
                            CommandBarButtonItem::new("overflowed", "Export")
                                .icon(IconName::Share)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.last_command = SharedString::from("cb-overflowed");
                                    cx.notify();
                                })),
                        ),
                    ])
                    .secondary_command(CommandBarItem::button(
                        CommandBarButtonItem::new("delete", "Delete")
                            .icon(IconName::Delete)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.last_command = SharedString::from("cb-delete");
                                cx.notify();
                            })),
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        AppBarButton::new("test-abb", "Sync")
                            .icon(IconName::Sync)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.last_command = SharedString::from("abb-sync");
                                cx.notify();
                            })),
                    )
                    .child(AppBarSeparator::new())
                    .child(
                        AppBarToggleButton::new("test-abtb", "Bookmark")
                            .icon(IconName::Star)
                            .checked(self.bookmarked)
                            .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                this.bookmarked = *checked;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                CommandBarFlyout::new("test-cbf")
                    .open(self.flyout_open)
                    .always_expanded(true)
                    .primary_command(CommandBarItem::button(
                        CommandBarButtonItem::new("cut", "Cut")
                            .icon(IconName::Cut)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.last_command = SharedString::from("cbf-cut");
                                cx.notify();
                            })),
                    ))
                    .secondary_command(CommandBarItem::button(
                        CommandBarButtonItem::new("rename", "Rename")
                            .icon(IconName::Edit)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.last_command = SharedString::from("cbf-rename");
                                cx.notify();
                            })),
                    )),
            )
    }
}

#[gpui::test]
fn menu_bar_command_bar_flyout_and_app_bar_interactions(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));
    let view_slot: Rc<RefCell<Option<Entity<MenusAndToolbarsHarness>>>> =
        Rc::new(RefCell::new(None));
    let slot_clone = view_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let entity = cx.new(|_| MenusAndToolbarsHarness {
                    last_command: SharedString::from("none"),
                    pinned: false,
                    bookmarked: false,
                    flyout_open: true,
                });
                *slot_clone.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let view = view_slot.borrow().clone().unwrap();

        // MenuBar: click File opens File menu; hovering Edit switches open menu to Edit!
        window.click(ElementId::Name("test-mb-trigger-file".into()), cx);
        assert_eq!(
            window
                .find(ElementId::Name("test-mb-trigger-file".into()))
                .expanded(),
            Some(true)
        );
        assert!(
            window
                .try_find(ElementId::Name("test-mb-file-act-save".into()))
                .is_some()
        );

        window.hover(ElementId::Name("test-mb-trigger-edit".into()), cx);
        assert_eq!(
            window
                .find(ElementId::Name("test-mb-trigger-edit".into()))
                .expanded(),
            Some(true)
        );
        window.click(ElementId::Name("test-mb-edit-act-copy".into()), cx);
        assert_eq!(view.read(cx).last_command, SharedString::from("copy"));
        assert_eq!(
            window
                .find(ElementId::Name("test-mb-trigger-edit".into()))
                .expanded(),
            Some(false)
        );

        // CommandBar: primary button, toggle button, and overflowed + secondary commands in `...`.
        window.click(ElementId::Name("test-cb-btn-add".into()), cx);
        assert_eq!(view.read(cx).last_command, SharedString::from("cb-add"));

        window.click(ElementId::Name("test-cb-tog-pin".into()), cx);
        assert!(view.read(cx).pinned);
        assert_eq!(
            window
                .find(ElementId::Name("test-cb-tog-pin".into()))
                .checked(),
            Some(true)
        );

        window.click(ElementId::Name("test-cb-more-btn".into()), cx);
        window.click(ElementId::Name("test-cb-ovf-sec-overflowed".into()), cx);
        assert_eq!(
            view.read(cx).last_command,
            SharedString::from("cb-overflowed")
        );

        // Standalone AppBarButton & AppBarToggleButton.
        window.click(ElementId::Name("test-abb".into()), cx);
        assert_eq!(view.read(cx).last_command, SharedString::from("abb-sync"));
        window.click(ElementId::Name("test-abtb".into()), cx);
        assert!(view.read(cx).bookmarked);

        // CommandBarFlyout primary & secondary actions.
        window.click(ElementId::Name("test-cbf-cbf-btn-cut".into()), cx);
        assert_eq!(view.read(cx).last_command, SharedString::from("cbf-cut"));
        window.click(ElementId::Name("test-cbf-cbf-sec-sec-rename".into()), cx);
        assert_eq!(view.read(cx).last_command, SharedString::from("cbf-rename"));
    })
    .unwrap();
}

struct SettingsHarness {
    card_clicks: usize,
    expanded: bool,
    nested_clicks: usize,
}

impl Render for SettingsHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ThemeScope::new(
            div()
                .size_full()
                .p(px(12.0))
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    SettingsCard::new("sc-clickable", "Accounts")
                        .description("Manage sign-in profiles")
                        .header_icon(IconName::Person)
                        .accessibility_label("Open Accounts")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.card_clicks += 1;
                            cx.notify();
                        })),
                )
                .child(
                    SettingsCard::new("sc-disabled", "Locked Policy")
                        .clickable(true)
                        .disabled(true)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.card_clicks += 100;
                            cx.notify();
                        })),
                )
                .child(
                    SettingsExpander::new("se-updates", "Updates")
                        .description("Background download options")
                        .header_icon(IconName::Download)
                        .expanded(self.expanded)
                        .on_expanded_change(cx.listener(|this, next: &bool, _, cx| {
                            this.expanded = *next;
                            cx.notify();
                        }))
                        .item(
                            SettingsExpanderItem::new("se-item-history", "Update History")
                                .description("View installed updates")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.nested_clicks += 1;
                                    cx.notify();
                                })),
                        ),
                ),
        )
        .theme(WinUiTheme::high_contrast())
        .density(Density::Compact)
        .direction(Direction::Rtl)
    }
}

#[gpui::test]
fn settings_card_and_expander_interactions_in_high_contrast_compact_rtl(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::new(ThemeMode::Dark), cx));
    let view_slot: Rc<RefCell<Option<Entity<SettingsHarness>>>> = Rc::new(RefCell::new(None));
    let slot_clone = view_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let entity = cx.new(|_| SettingsHarness {
                    card_clicks: 0,
                    expanded: false,
                    nested_clicks: 0,
                });
                *slot_clone.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let view = view_slot.borrow().clone().unwrap();

        // Clickable card works; disabled card exposes disabled flag and ignores clicks.
        window.click(ElementId::Name("sc-clickable".into()), cx);
        assert_eq!(view.read(cx).card_clicks, 1);
        assert_eq!(
            window
                .find(ElementId::Name("sc-disabled".into()))
                .disabled(),
            Some(true)
        );
        window.click(ElementId::Name("sc-disabled".into()), cx);
        assert_eq!(view.read(cx).card_clicks, 1);

        // Expander starts collapsed (nested item absent), toggles open on click, nested item clickable.
        let trigger_id = ElementId::Name("se-updates-trigger".into());
        assert_eq!(window.find(trigger_id.clone()).expanded(), Some(false));
        assert!(
            window
                .try_find(ElementId::Name("se-item-history".into()))
                .is_none()
        );

        window.click(trigger_id.clone(), cx);
        assert!(view.read(cx).expanded);
        assert_eq!(window.find(trigger_id).expanded(), Some(true));
    })
    .unwrap();

    // Advance past the 250 ms Collapsible::reveal height animation so nested items are fully revealed.
    cx.background_executor
        .advance_clock(Duration::from_millis(300));

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let view = view_slot.borrow().clone().unwrap();
        assert!(window.try_find_by_label("Update History").is_some());

        window.click(ElementId::Name("se-item-history".into()), cx);
        assert_eq!(view.read(cx).nested_clicks, 1);
    })
    .unwrap();
}

struct KeyboardAndSubmenuHarness {
    selected: Vec<SharedString>,
    last_menu: SharedString,
}

impl Render for KeyboardAndSubmenuHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p(px(12.0))
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                ListView::new("kb-list")
                    .selection_mode(ListSelectionMode::Extended)
                    .selected_ids(self.selected.clone())
                    .items([
                        ListViewItem::new("i1", "Row 1"),
                        ListViewItem::new("i2", "Row 2"),
                        ListViewItem::new("i3", "Row 3"),
                    ])
                    .on_selection_change(cx.listener(|this, ids: &[SharedString], _, cx| {
                        this.selected = ids.to_vec();
                        cx.notify();
                    })),
            )
            .child(
                MenuBar::new("kb-mb")
                    .item(
                        MenuBarItem::new("file", "File").entry(MenuBarEntry::sub_menu(
                            MenuBarSubMenu::new("export", "Export")
                                .entry(MenuBarEntry::action(MenuBarAction::new("pdf", "PDF"))),
                        )),
                    )
                    .on_item_activate(cx.listener(|this, id: &SharedString, _, cx| {
                        this.last_menu = id.clone();
                        cx.notify();
                    })),
            )
    }
}

#[gpui::test]
fn roving_keyboard_navigation_and_cascading_submenu(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));
    let view_slot: Rc<RefCell<Option<Entity<KeyboardAndSubmenuHarness>>>> =
        Rc::new(RefCell::new(None));
    let slot_clone = view_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let entity = cx.new(|_| KeyboardAndSubmenuHarness {
                    selected: vec![SharedString::from("i1")],
                    last_menu: SharedString::from("none"),
                });
                *slot_clone.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let view = view_slot.borrow().clone().unwrap();

        // Click Row 1 to focus it, press Down then Space -> selects Row 2.
        window.click(ElementId::Name("kb-list-item-i1".into()), cx);
        window.press("down", cx);
        window.press("space", cx);
        assert_eq!(view.read(cx).selected, vec![SharedString::from("i2")]);

        // Press End then Space -> selects Row 3.
        window.press("end", cx);
        window.press("space", cx);
        assert_eq!(view.read(cx).selected, vec![SharedString::from("i3")]);

        // MenuBar cascading submenu: open File -> click Export submenu -> click PDF -> closes.
        window.click(ElementId::Name("kb-mb-trigger-file".into()), cx);
        window.click(ElementId::Name("kb-mb-file-sub-export".into()), cx);
        window.click(ElementId::Name("kb-mb-file-export-act-pdf".into()), cx);
        assert_eq!(view.read(cx).last_menu, SharedString::from("pdf"));
        assert_eq!(
            window
                .find(ElementId::Name("kb-mb-trigger-file".into()))
                .expanded(),
            Some(false)
        );
    })
    .unwrap();
}
