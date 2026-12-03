#![cfg(all(
    feature = "collections",
    feature = "settings",
    feature = "test-support"
))]

use std::{cell::RefCell, rc::Rc, time::Duration};

use gpui::{
    AppContext as _, Context, ElementId, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Render, Role, ScrollDelta, SharedString, Styled, TestAppContext,
    Window, WindowOptions, div, point, px,
};
use gpui_base::TestSupportExt as _;
use gpui_winui_extras::{
    DataGrid, DataGridColumn, DataGridRow, FlipView, GridView, GridViewItem, ItemsRepeater,
    ItemsRepeaterLayout, ItemsView, ItemsViewItem, ItemsViewSelectionMode, LinedFlowLayout,
    ListBox, ListBoxItem, ListBoxSelectionMode, ListSelectionMode, PipsPager, PullDirection,
    RefreshContainer, RefreshVisualizer, RefreshVisualizerState, SemanticZoom, SemanticZoomGroup,
    SettingsExpander, SettingsExpanderItem, StackLayout, SwipeControl, SwipeItem, TreeItem,
    TreeSelectionMode, TreeState, TreeView, UniformGridLayout,
};
use gpui_winui_foundation::{Direction, WinUiRoot, WinUiTheme, test::TestWindowExt as _};
use gpui_winui_icons::IconName;

// ---------------------------------------------------------------------------
// 1. TreeView hierarchical tri-state checkbox propagation + virtualization
// ---------------------------------------------------------------------------

struct TreeTriStateHarness {
    tree_state: Entity<TreeState>,
    selected_ids: Vec<SharedString>,
}

impl Render for TreeTriStateHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().p(px(12.0)).child(
            TreeView::new("tri-tree", &self.tree_state)
                .selection_mode(TreeSelectionMode::Multiple)
                .selected_ids(self.selected_ids.clone())
                .height(px(260.0))
                .accessibility_label("Hierarchical Tri-State Tree")
                .on_selection_change(cx.listener(|this, ids: &[SharedString], _, cx| {
                    this.selected_ids = ids.to_vec();
                    cx.notify();
                })),
        )
    }
}

#[gpui::test]
fn tree_view_hierarchical_tri_state_checkbox_propagation_and_virtualization(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light().reduced_motion(true), cx));
    let view_slot: Rc<RefCell<Option<Entity<TreeTriStateHarness>>>> = Rc::new(RefCell::new(None));
    let slot_clone = view_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let mut roots = vec![
                    TreeItem::new("root", "Workspace").expanded(true).children([
                        TreeItem::new("src", "src").expanded(true).children([
                            TreeItem::new("main", "main.rs"),
                            TreeItem::new("lib", "lib.rs"),
                        ]),
                        TreeItem::new("tests", "tests")
                            .expanded(false)
                            .child(TreeItem::new("it", "integration.rs")),
                    ]),
                ];
                // Add extra items to exercise VirtualList scrolling in TreeView.
                for i in 0..25 {
                    roots.push(TreeItem::new(format!("extra-{i}"), format!("Extra {i}")));
                }
                let tree_state = cx.new(|cx| TreeState::new(cx).items(roots));
                let entity = cx.new(|_| TreeTriStateHarness {
                    tree_state,
                    selected_ids: Vec::new(),
                });
                *slot_clone.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let view = view_slot.borrow().clone().unwrap();

        // Initially everything is unchecked.
        assert_eq!(
            window
                .find(ElementId::Name("tri-tree-check-src".into()))
                .checked(),
            Some(false)
        );
        assert_eq!(
            window
                .find(ElementId::Name("tri-tree-check-root".into()))
                .checked(),
            Some(false)
        );

        // Checking `src` checks both children (`main`, `lib`) and sets ancestor `root` Indeterminate!
        window.click(ElementId::Name("tri-tree-node-src".into()), cx);
        let ids = view.read(cx).selected_ids.clone();
        assert!(ids.contains(&SharedString::from("src")));
        assert!(ids.contains(&SharedString::from("main")));
        assert!(ids.contains(&SharedString::from("lib")));
        assert!(!ids.contains(&SharedString::from("root")));
        assert_eq!(
            window
                .find(ElementId::Name("tri-tree-check-src".into()))
                .checked(),
            Some(true)
        );
        assert_eq!(
            window
                .find(ElementId::Name("tri-tree-check-main".into()))
                .checked(),
            Some(true)
        );
        assert_eq!(
            window
                .find(ElementId::Name("tri-tree-check-root".into()))
                .indeterminate(),
            Some(true)
        );

        // Unchecking `lib` sets both `src` and `root` to Indeterminate while keeping `main` Checked.
        window.click(ElementId::Name("tri-tree-node-lib".into()), cx);
        assert_eq!(
            window
                .find(ElementId::Name("tri-tree-check-main".into()))
                .checked(),
            Some(true)
        );
        assert_eq!(
            window
                .find(ElementId::Name("tri-tree-check-lib".into()))
                .checked(),
            Some(false)
        );
        assert_eq!(
            window
                .find(ElementId::Name("tri-tree-check-src".into()))
                .indeterminate(),
            Some(true)
        );
        assert_eq!(
            window
                .find(ElementId::Name("tri-tree-check-root".into()))
                .indeterminate(),
            Some(true)
        );

        // Checking `root` (currently Indeterminate) checks EVERY descendant including collapsed `it`!
        window.click(ElementId::Name("tri-tree-node-root".into()), cx);
        let ids_all = view.read(cx).selected_ids.clone();
        for expected in ["root", "src", "main", "lib", "tests", "it"] {
            assert!(
                ids_all.contains(&SharedString::from(expected)),
                "expected {expected} to be checked"
            );
        }
        assert_eq!(
            window
                .find(ElementId::Name("tri-tree-check-root".into()))
                .checked(),
            Some(true)
        );

        // Clicking `root` again unchecks the entire subtree.
        window.click(ElementId::Name("tri-tree-node-root".into()), cx);
        assert!(view.read(cx).selected_ids.is_empty());
        assert_eq!(
            window
                .find(ElementId::Name("tri-tree-check-root".into()))
                .checked(),
            Some(false)
        );
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// 2. GridView 2D keyboard roving focus & row-based VirtualList virtualization
// ---------------------------------------------------------------------------

struct Grid2DHarness {
    selected: Vec<SharedString>,
    virtualized: bool,
}

impl Render for Grid2DHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut grid = GridView::new("grid-2d")
            .columns(3)
            .tile_width(px(100.0))
            .tile_min_height(px(64.0))
            .selection_mode(ListSelectionMode::Single)
            .selected_ids(self.selected.clone())
            .items([
                GridViewItem::new("g0", "Tile 0"),
                GridViewItem::new("g1", "Tile 1"),
                GridViewItem::new("g2", "Tile 2"),
                GridViewItem::new("g3", "Tile 3"),
                GridViewItem::new("g4", "Tile 4"),
                GridViewItem::new("g5", "Tile 5"),
            ])
            .on_selection_change(cx.listener(|this, ids: &[SharedString], _, cx| {
                this.selected = ids.to_vec();
                cx.notify();
            }));
        if self.virtualized {
            grid = grid.max_height(px(180.0));
        }
        div().size_full().p(px(12.0)).child(grid)
    }
}

#[gpui::test]
fn grid_view_2d_keyboard_roving_focus_and_virtualization(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light().reduced_motion(true), cx));
    let view_slot: Rc<RefCell<Option<Entity<Grid2DHarness>>>> = Rc::new(RefCell::new(None));
    let slot_clone = view_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let entity = cx.new(|_| Grid2DHarness {
                    selected: vec![SharedString::from("g0")],
                    virtualized: false,
                });
                *slot_clone.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let view = view_slot.borrow().clone().unwrap();

        // Focus g0, press Down -> moves by column count (3) to g3, then Space selects g3.
        window.click(ElementId::Name("grid-2d-tile-g0".into()), cx);
        window.press("down", cx);
        window.press("space", cx);
        assert_eq!(view.read(cx).selected, vec![SharedString::from("g3")]);

        // Press Right -> moves to g4; press Up -> moves by column count (-3) to g1.
        window.press("right", cx);
        window.press("up", cx);
        window.press("space", cx);
        assert_eq!(view.read(cx).selected, vec![SharedString::from("g1")]);

        // Press End -> g5; Home -> g0.
        window.press("end", cx);
        window.press("space", cx);
        assert_eq!(view.read(cx).selected, vec![SharedString::from("g5")]);
        window.press("home", cx);
        window.press("space", cx);
        assert_eq!(view.read(cx).selected, vec![SharedString::from("g0")]);

        // Enable VirtualList virtualization and verify rows still render & click cleanly.
        view.update(cx, |v, cx| {
            v.virtualized = true;
            cx.notify();
        });
        window.render_frame(cx);
        window.click(ElementId::Name("grid-2d-tile-g4".into()), cx);
        assert_eq!(view.read(cx).selected, vec![SharedString::from("g4")]);
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// 3. DataGrid virtualization, resizable columns, multi-select, custom cells
// ---------------------------------------------------------------------------

struct DataGridExtendedHarness {
    selected: Vec<SharedString>,
    resized: Option<(SharedString, Pixels)>,
}

impl Render for DataGridExtendedHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut rows = vec![
            DataGridRow::new("r1", ["Alpha", "Active"]).cell_renderer(1, |_, _| {
                div()
                    .id("custom-cell-r1-status")
                    .test_support()
                    .child("BADGE:Active")
                    .into_any_element()
            }),
            DataGridRow::new("r2", ["Beta", "Idle"]),
        ];
        for i in 3..30 {
            rows.push(DataGridRow::new(
                format!("r{i}"),
                [format!("Row {i}"), "Pending".into()],
            ));
        }

        div().size_full().p(px(12.0)).child(
            DataGrid::new("dg-ext")
                .max_height(px(180.0))
                .selection_mode(ListSelectionMode::Multiple)
                .selected_row_ids(self.selected.clone())
                .columns([
                    DataGridColumn::new("name", "Name")
                        .width(px(150.0))
                        .min_width(px(80.0))
                        .max_width(px(260.0)),
                    DataGridColumn::new("status", "Status")
                        .width(px(120.0))
                        .cell_renderer(|row, ix, _, _| {
                            div()
                                .id(ElementId::Name(format!("col-tmpl-{}", row.id).into()))
                                .test_support()
                                .child(row.cells.get(ix).cloned().unwrap_or_default())
                                .into_any_element()
                        }),
                ])
                .rows(rows)
                .on_selection_change(cx.listener(|this, ids: &[SharedString], _, cx| {
                    this.selected = ids.to_vec();
                    cx.notify();
                }))
                .on_column_resize(cx.listener(
                    |this, (key, width): &(SharedString, Pixels), _, cx| {
                        this.resized = Some((key.clone(), *width));
                        cx.notify();
                    },
                )),
        )
    }
}

#[gpui::test]
fn data_grid_virtualization_resize_multi_select_and_custom_cells(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light().reduced_motion(true), cx));
    let view_slot: Rc<RefCell<Option<Entity<DataGridExtendedHarness>>>> =
        Rc::new(RefCell::new(None));
    let slot_clone = view_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let entity = cx.new(|_| DataGridExtendedHarness {
                    selected: Vec::new(),
                    resized: None,
                });
                *slot_clone.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let view = view_slot.borrow().clone().unwrap();

        // Custom row-level renderer on r1 & column-level renderer on r2 both mounted inside VirtualList!
        assert!(
            window
                .try_find(ElementId::Name("custom-cell-r1-status".into()))
                .is_some()
        );
        assert!(
            window
                .try_find(ElementId::Name("col-tmpl-r2".into()))
                .is_some()
        );

        // Multi-select toggles both r1 and r2 independently.
        window.click(ElementId::Name("dg-ext-row-r1".into()), cx);
        window.click(ElementId::Name("dg-ext-row-r2".into()), cx);
        assert_eq!(
            view.read(cx).selected,
            vec![SharedString::from("r1"), SharedString::from("r2")]
        );

        // Keyboard resize on the column resize handle widens `name` column by 16 epx (150 -> 166).
        window.click(ElementId::Name("dg-ext-col-resize-name".into()), cx);
        window.press("right", cx);
        assert_eq!(
            view.read(cx).resized,
            Some((SharedString::from("name"), px(166.0)))
        );

        // Pointer drag on the column resize handle resizes by +20 epx (166 -> 186).
        let handle_center = window
            .find(ElementId::Name("dg-ext-col-resize-name".into()))
            .bounds()
            .center();
        window.drag(
            handle_center,
            point(handle_center.x + px(20.0), handle_center.y),
            cx,
        );
        assert_eq!(
            view.read(cx).resized,
            Some((SharedString::from("name"), px(186.0)))
        );
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// 4. ItemsRepeater, ItemsView, and ListBox
// ---------------------------------------------------------------------------

struct RepeaterItemsViewListBoxHarness {
    iv_layout: ItemsRepeaterLayout,
    iv_selected: Vec<SharedString>,
    iv_invoked: Vec<SharedString>,
    lb_mode: ListBoxSelectionMode,
    lb_selected: Vec<SharedString>,
}

impl Render for RepeaterItemsViewListBoxHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let keys = ["k1", "k2", "k3", "k4"];
        div()
            .size_full()
            .p(px(12.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                ItemsRepeater::new("rep-stack")
                    .layout(StackLayout::horizontal().spacing(px(6.0)))
                    .item_keys(keys)
                    .keyed_item_builder(|ix, key, _, _| {
                        div()
                            .id(ElementId::Name(format!("rep-card-{key}").into()))
                            .test_support()
                            .child(format!("Card {ix}:{key}"))
                            .into_any_element()
                    }),
            )
            .child(
                ItemsRepeater::new("rep-grid")
                    .layout(
                        UniformGridLayout::new()
                            .min_item_width(px(90.0))
                            .min_item_height(px(40.0))
                            .maximum_rows_or_columns(2),
                    )
                    .max_height(px(100.0))
                    .item_count(6)
                    .item_builder(|ix, _, _| {
                        div()
                            .id(ElementId::Name(format!("rep-grid-cell-{ix}").into()))
                            .test_support()
                            .child(format!("Cell {ix}"))
                            .into_any_element()
                    }),
            )
            .child(
                ItemsRepeater::new("rep-flow")
                    .layout(
                        LinedFlowLayout::new()
                            .line_height(px(36.0))
                            .items_per_line(3),
                    )
                    .item_count(4)
                    .item_builder(|ix, _, _| div().child(format!("Flow {ix}")).into_any_element()),
            )
            .child(
                ItemsView::new("iv-main")
                    .layout(self.iv_layout)
                    .selection_mode(ItemsViewSelectionMode::Multiple)
                    .selected_ids(self.iv_selected.clone())
                    .items([
                        ItemsViewItem::new("a", "Alpha").icon(IconName::Home),
                        ItemsViewItem::new("b", "Beta").icon(IconName::Settings),
                        ItemsViewItem::new("c", "Gamma").disabled(true),
                        ItemsViewItem::new("d", "Delta"),
                    ])
                    .on_item_invoked(cx.listener(|this, id: &SharedString, _, cx| {
                        this.iv_invoked.push(id.clone());
                        cx.notify();
                    }))
                    .on_selection_changed(cx.listener(|this, ids: &[SharedString], _, cx| {
                        this.iv_selected = ids.to_vec();
                        cx.notify();
                    })),
            )
            .child(
                ListBox::new("lb-main")
                    .selection_mode(self.lb_mode)
                    .selected_ids(self.lb_selected.clone())
                    .accessibility_label("Color ListBox")
                    .items([
                        ListBoxItem::new("red", "Red"),
                        ListBoxItem::new("green", "Green"),
                        ListBoxItem::new("blue", "Blue"),
                        ListBoxItem::new("locked", "Locked").disabled(true),
                    ])
                    .on_selection_changed(cx.listener(|this, ids: &[SharedString], _, cx| {
                        this.lb_selected = ids.to_vec();
                        cx.notify();
                    })),
            )
    }
}

#[gpui::test]
fn items_repeater_items_view_and_list_box_interactions(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light().reduced_motion(true), cx));
    let view_slot: Rc<RefCell<Option<Entity<RepeaterItemsViewListBoxHarness>>>> =
        Rc::new(RefCell::new(None));
    let slot_clone = view_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let entity = cx.new(|_| RepeaterItemsViewListBoxHarness {
                    iv_layout: ItemsRepeaterLayout::UniformGrid(
                        UniformGridLayout::new()
                            .min_item_width(px(90.0))
                            .min_item_height(px(48.0))
                            .maximum_rows_or_columns(2),
                    ),
                    iv_selected: Vec::new(),
                    iv_invoked: Vec::new(),
                    lb_mode: ListBoxSelectionMode::Single,
                    lb_selected: vec![SharedString::from("red")],
                });
                *slot_clone.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let view = view_slot.borrow().clone().unwrap();

        // ItemsRepeater renders keyed items (Stack, UniformGrid virtualized, LinedFlow) cleanly.
        assert!(
            window
                .try_find(ElementId::Name("rep-stack-item-k1".into()))
                .is_some()
        );
        assert!(
            window
                .try_find(ElementId::Name("rep-card-k4".into()))
                .is_some()
        );
        assert!(
            window
                .try_find(ElementId::Name("rep-grid-cell-0".into()))
                .is_some()
        );
        assert!(
            window
                .try_find(ElementId::Name("rep-flow-item-3".into()))
                .is_some()
        );

        // ItemsView fires both on_item_invoked and on_selection_changed; skips disabled `c`.
        window.click(ElementId::Name("iv-main-item-c".into()), cx);
        assert!(view.read(cx).iv_selected.is_empty());
        window.click(ElementId::Name("iv-main-item-a".into()), cx);
        window.click(ElementId::Name("iv-main-item-b".into()), cx);
        assert_eq!(
            view.read(cx).iv_selected,
            vec![SharedString::from("a"), SharedString::from("b")]
        );
        assert_eq!(
            view.read(cx).iv_invoked,
            vec![SharedString::from("a"), SharedString::from("b")]
        );

        // ItemsView 2D keyboard navigation in UniformGrid (2 columns): from `b` (ix 1), Down -> `d` (ix 3).
        window.press("down", cx);
        window.press("space", cx);
        assert!(view.read(cx).iv_selected.contains(&SharedString::from("d")));
        assert_eq!(
            view.read(cx).iv_invoked,
            vec![
                SharedString::from("a"),
                SharedString::from("b"),
                SharedString::from("d"),
            ]
        );

        // ListBox exposes Role::ListBox + Role::ListBoxOption and Up/Down/End/Space navigation.
        assert_eq!(
            window.find(ElementId::Name("lb-main".into())).role(),
            Some(Role::ListBox)
        );
        assert_eq!(
            window
                .find(ElementId::Name("lb-main-item-red".into()))
                .role(),
            Some(Role::ListBoxOption)
        );
        window.click(ElementId::Name("lb-main-item-red".into()), cx);
        window.press("down", cx);
        window.press("space", cx);
        assert_eq!(view.read(cx).lb_selected, vec![SharedString::from("green")]);
        window.press("end", cx);
        window.press("space", cx);
        // `locked` is disabled, so End lands on `blue`.
        assert_eq!(view.read(cx).lb_selected, vec![SharedString::from("blue")]);

        // ListBox Multiple mode toggles independently.
        view.update(cx, |v, cx| {
            v.lb_mode = ListBoxSelectionMode::Multiple;
            cx.notify();
        });
        window.render_frame(cx);
        window.click(ElementId::Name("lb-main-item-red".into()), cx);
        assert_eq!(
            view.read(cx).lb_selected,
            vec![SharedString::from("blue"), SharedString::from("red")]
        );
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// 5. SemanticZoom toggle, Ctrl+- / Ctrl++, can_change_views, jump-to-group
// ---------------------------------------------------------------------------

struct SemanticZoomHarness {
    zoomed_in: bool,
    can_change: bool,
    jumped_group: Option<SharedString>,
}

impl Render for SemanticZoomHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().p(px(12.0)).child(
            SemanticZoom::new("sz-demo")
                .header_title("Contacts A–Z")
                .is_zoomed_in_view_active(self.zoomed_in)
                .can_change_views(self.can_change)
                .zoomed_in_view(
                    div()
                        .id("sz-in-list")
                        .test_support()
                        .child("Alice, Bob, Charlie"),
                )
                .groups([
                    SemanticZoomGroup::new("A", "A").subtitle("3 items"),
                    SemanticZoomGroup::new("B", "B").subtitle("2 items"),
                    SemanticZoomGroup::new("Z", "Z").disabled(true),
                ])
                .on_view_change_started(cx.listener(|this, next: &bool, _, cx| {
                    this.zoomed_in = *next;
                    cx.notify();
                }))
                .on_jump_to_group(cx.listener(|this, group: &SharedString, _, cx| {
                    this.jumped_group = Some(group.clone());
                    cx.notify();
                })),
        )
    }
}

#[gpui::test]
fn semantic_zoom_toggle_shortcuts_and_jump_to_group(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light().reduced_motion(true), cx));
    let view_slot: Rc<RefCell<Option<Entity<SemanticZoomHarness>>>> = Rc::new(RefCell::new(None));
    let slot_clone = view_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let entity = cx.new(|_| SemanticZoomHarness {
                    zoomed_in: true,
                    can_change: true,
                    jumped_group: None,
                });
                *slot_clone.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let view = view_slot.borrow().clone().unwrap();

        // Starts zoomed-in.
        assert!(
            window
                .try_find(ElementId::Name("sz-in-list".into()))
                .is_some()
        );
        assert!(
            window
                .try_find(ElementId::Name("sz-demo-group-A".into()))
                .is_none()
        );

        // Header toggle switches to ZoomedOutView.
        window.click(ElementId::Name("sz-demo-toggle-btn".into()), cx);
        assert!(!view.read(cx).zoomed_in);
        assert!(
            window
                .try_find(ElementId::Name("sz-demo-group-A".into()))
                .is_some()
        );

        // Clicking group B fires on_jump_to_group and zooms back in!
        window.click(ElementId::Name("sz-demo-group-B".into()), cx);
        assert_eq!(view.read(cx).jumped_group, Some(SharedString::from("B")));
        assert!(view.read(cx).zoomed_in);

        // Ctrl+- zooms out; Ctrl+= zooms back in!
        window.click(ElementId::Name("sz-demo".into()), cx);
        window.press("ctrl--", cx);
        assert!(!view.read(cx).zoomed_in);
        window.press("ctrl-=", cx);
        assert!(view.read(cx).zoomed_in);

        // Disabling `can_change_views` prevents switching.
        view.update(cx, |v, cx| {
            v.can_change = false;
            cx.notify();
        });
        window.render_frame(cx);
        window.click(ElementId::Name("sz-demo-toggle-btn".into()), cx);
        assert!(view.read(cx).zoomed_in);
        window.press("ctrl--", cx);
        assert!(view.read(cx).zoomed_in);
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// 6. Reduced-motion in PipsPager / FlipView / SwipeControl / RefreshContainer
//    + RefreshVisualizer states & SettingsExpander slots & animation
// ---------------------------------------------------------------------------

struct MotionVisualizerAndSettingsHarness {
    page: usize,
    swipe_revealed: bool,
    refreshing: bool,
    refresh_count: usize,
    expander_open: bool,
}

impl Render for MotionVisualizerAndSettingsHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p(px(12.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                FlipView::new("rm-flip")
                    .height(px(64.0))
                    .selected_index(self.page)
                    .show_pips_pager(true)
                    .page(div().child("Slide A"))
                    .page(div().child("Slide B"))
                    .on_selection_change(cx.listener(|this, ix: &usize, _, cx| {
                        this.page = *ix;
                        cx.notify();
                    })),
            )
            .child(
                PipsPager::new("rm-pips", 4)
                    .selected_page_index(self.page)
                    .on_selected_index_changed(cx.listener(|this, ix: &usize, _, cx| {
                        this.page = *ix;
                        cx.notify();
                    })),
            )
            .child(
                SwipeControl::new("rm-swipe", div().child("Swipe body"))
                    .revealed(self.swipe_revealed)
                    .on_revealed_change(cx.listener(|this, rev: &bool, _, cx| {
                        this.swipe_revealed = *rev;
                        cx.notify();
                    }))
                    .right_item(SwipeItem::new("archive", "Archive").accent(true)),
            )
            .child(
                RefreshContainer::new("rm-refresh")
                    .pull_direction(PullDirection::TopToBottom)
                    .refreshing(self.refreshing)
                    .on_refresh_requested(cx.listener(|this, _, _, cx| {
                        this.refreshing = true;
                        this.refresh_count += 1;
                        cx.notify();
                    }))
                    .content(div().child("Pullable feed")),
            )
            .child(
                div()
                    .flex()
                    .gap(px(8.0))
                    .child(
                        RefreshVisualizer::new("rv-peeking")
                            .pull_direction(PullDirection::LeftToRight)
                            .state(RefreshVisualizerState::Peeking)
                            .pull_progress(0.25),
                    )
                    .child(
                        RefreshVisualizer::new("rv-pending")
                            .pull_direction(PullDirection::BottomToTop)
                            .state(RefreshVisualizerState::Pending)
                            .pull_progress(1.0),
                    )
                    .child(
                        RefreshVisualizer::new("rv-refreshing")
                            .pull_direction(PullDirection::RightToLeft)
                            .state(RefreshVisualizerState::Refreshing),
                    ),
            )
            .child(
                SettingsExpander::new("se-slots", "Advanced Settings")
                    .expanded(self.expander_open)
                    .items_header(
                        div()
                            .id("se-custom-header")
                            .test_support()
                            .child("Items Header Slot"),
                    )
                    .item(SettingsExpanderItem::new("se-child-1", "Telemetry"))
                    .items_footer(
                        div()
                            .id("se-custom-footer")
                            .test_support()
                            .child("Items Footer Slot"),
                    )
                    .on_expanded_change(cx.listener(|this, next: &bool, _, cx| {
                        this.expander_open = *next;
                        cx.notify();
                    })),
            )
    }
}

#[gpui::test]
fn reduced_motion_transitions_refresh_visualizer_and_settings_expander_slots(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        WinUiRoot::init(
            WinUiTheme::light()
                .direction(Direction::Ltr)
                .reduced_motion(true),
            cx,
        )
    });
    let view_slot: Rc<RefCell<Option<Entity<MotionVisualizerAndSettingsHarness>>>> =
        Rc::new(RefCell::new(None));
    let slot_clone = view_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let entity = cx.new(|_| MotionVisualizerAndSettingsHarness {
                    page: 0,
                    swipe_revealed: false,
                    refreshing: false,
                    refresh_count: 0,
                    expander_open: false,
                });
                *slot_clone.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let view = view_slot.borrow().clone().unwrap();

        // Integrated RefreshVisualizer inside RefreshContainer + standalone visualizers render with ProgressIndicator role.
        assert_eq!(
            window
                .find(ElementId::Name("rm-refresh-visualizer".into()))
                .role(),
            Some(Role::ProgressIndicator)
        );
        assert_eq!(
            window.find(ElementId::Name("rv-peeking".into())).role(),
            Some(Role::ProgressIndicator)
        );
        assert_eq!(
            window.find(ElementId::Name("rv-pending".into())).role(),
            Some(Role::ProgressIndicator)
        );
        assert_eq!(
            window.find(ElementId::Name("rv-refreshing".into())).role(),
            Some(Role::ProgressIndicator)
        );

        // FlipView, PipsPager, and SwipeControl settle immediately under reduced_motion.
        window.click(ElementId::Name("rm-flip-next".into()), cx);
        assert_eq!(view.read(cx).page, 1);
        window.click(ElementId::Name("rm-pips-pip-3".into()), cx);
        assert_eq!(view.read(cx).page, 3);
        window.click(ElementId::Name("rm-swipe-reveal-btn".into()), cx);
        assert!(view.read(cx).swipe_revealed);
        assert!(
            window
                .try_find(ElementId::Name("rm-swipe-right-archive".into()))
                .is_some()
        );

        // Overscroll pull past threshold triggers RefreshContainer::on_refresh_requested.
        window.scroll(
            ElementId::Name("rm-refresh".into()),
            ScrollDelta::Pixels(point(px(0.0), px(56.0))),
            cx,
        );
        assert!(view.read(cx).refreshing);
        assert_eq!(view.read(cx).refresh_count, 1);

        // SettingsExpander under reduced_motion reveals items_header, items, and items_footer immediately on frame 0!
        assert!(
            window
                .try_find(ElementId::Name("se-custom-header".into()))
                .is_none()
        );
        assert!(
            window
                .try_find(ElementId::Name("se-custom-footer".into()))
                .is_none()
        );
        window.click(ElementId::Name("se-slots-trigger".into()), cx);
        assert!(view.read(cx).expander_open);
        assert!(
            window
                .try_find(ElementId::Name("se-custom-header".into()))
                .is_some()
        );
        assert!(
            window
                .try_find(ElementId::Name("se-child-1".into()))
                .is_some()
        );
        assert!(
            window
                .try_find(ElementId::Name("se-custom-footer".into()))
                .is_some()
        );
    })
    .unwrap();

    // Also verify smooth motion completion (reduced_motion = false) when clock advances.
    cx.update(|cx| {
        gpui_winui_foundation::set_winui_theme(WinUiTheme::light().reduced_motion(false), cx);
    });
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click(ElementId::Name("se-slots-trigger".into()), cx);
    })
    .unwrap();
    cx.background_executor
        .advance_clock(Duration::from_millis(300));
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let view = view_slot.borrow().clone().unwrap();
        assert!(!view.read(cx).expander_open);
        assert!(
            window
                .try_find(ElementId::Name("se-custom-header".into()))
                .is_none()
        );
    })
    .unwrap();
}
