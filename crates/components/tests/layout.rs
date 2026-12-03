#![cfg(all(feature = "layout", feature = "test-support"))]

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui::{
    AppContext as _, Context, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Render, Role, Styled, TestAppContext, Window, div, point, px, size,
};
use gpui_winui_components::layout::{
    Canvas, CanvasItem, ColumnDefinition, Grid, GridItem, GridLength, GridSplitter, Orientation,
    RelativePanel, RelativePanelItem, RowDefinition, StackPanel, Stretch, StretchDirection,
    TwoPaneView, TwoPaneViewMode, TwoPaneViewPriority, TwoPaneViewTallModeConfiguration,
    TwoPaneViewWideModeConfiguration, UniformGrid, VariableSizedWrapGrid,
    VariableSizedWrapGridItem, Viewbox, WrapPanel,
};
use gpui_winui_foundation::{
    ColorRole, CornerRadiusRole, Direction, LogicalEdges, ThemeScope, WinUiRoot, WinUiTheme,
    test::{TestSupportExt as _, TestWindowExt as _},
};

fn init_test_env(cx: &mut TestAppContext) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light().reduced_motion(true), cx);
    });
}

fn approx_eq(actual: Pixels, expected: f32) {
    let a = f32::from(actual);
    assert!(
        (a - expected).abs() <= 1.0,
        "expected {expected}±1.0, got {a}"
    );
}

fn box_node(id: &'static str, w: f32, h: f32) -> impl IntoElement {
    div()
        .id(id)
        .w(px(w))
        .h(px(h))
        .flex_shrink_0()
        .test_support()
}

fn rtl_scope(child: impl IntoElement) -> ThemeScope {
    ThemeScope::new(child).direction(Direction::Rtl)
}

#[gpui::test]
fn stack_panel_vertical_horizontal_spacing_padding_and_rtl(cx: &mut TestAppContext) {
    init_test_env(cx);

    struct StackHarness;

    impl Render for StackHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .w(px(400.0))
                .flex()
                .flex_col()
                .gap(px(16.0))
                .child(
                    StackPanel::vertical()
                        .spacing(px(8.0))
                        .padding(px(12.0))
                        .background(ColorRole::CardBackgroundFillDefault)
                        .border_brush(ColorRole::CardStrokeDefault)
                        .border_thickness(px(1.0))
                        .corner_radius(CornerRadiusRole::Control)
                        .child(box_node("sp-v-0", 100.0, 20.0))
                        .child(box_node("sp-v-1", 100.0, 30.0)),
                )
                .child(
                    StackPanel::horizontal()
                        .spacing(px(12.0))
                        .padding_edges(LogicalEdges::new(0.0, 4.0, 0.0, 16.0))
                        .child(box_node("sp-h-0", 50.0, 20.0))
                        .child(box_node("sp-h-1", 60.0, 20.0)),
                )
                .child(rtl_scope(
                    StackPanel::horizontal()
                        .w(px(200.0))
                        .spacing(px(12.0))
                        .padding_edges(LogicalEdges::new(0.0, 4.0, 0.0, 16.0))
                        .child(box_node("sp-rtl-0", 50.0, 20.0))
                        .child(box_node("sp-rtl-1", 60.0, 20.0)),
                ))
        }
    }

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |_, cx| cx.new(|_| StackHarness))
        })
        .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        let v0 = window.find("sp-v-0").bounds();
        let v1 = window.find("sp-v-1").bounds();
        approx_eq(v1.origin.y - (v0.origin.y + v0.size.height), 8.0);
        approx_eq(v0.origin.x, 13.0); // 12px padding + 1px border

        let h0 = window.find("sp-h-0").bounds();
        let h1 = window.find("sp-h-1").bounds();
        approx_eq(h0.origin.x, 16.0); // start padding = 16 in LTR
        approx_eq(h1.origin.x - (h0.origin.x + h0.size.width), 12.0);

        let rtl0 = window.find("sp-rtl-0").bounds();
        let rtl1 = window.find("sp-rtl-1").bounds();
        // In RTL horizontal StackPanel, child 0 starts from the right edge (inset by 16px start padding).
        assert!(
            rtl0.origin.x > rtl1.origin.x,
            "RTL StackPanel must place first child to the right of second child"
        );
        approx_eq(rtl0.origin.x + rtl0.size.width, 200.0 - 16.0);
        approx_eq(rtl0.origin.x - (rtl1.origin.x + rtl1.size.width), 12.0);
    })
    .unwrap();
}

#[gpui::test]
fn grid_px_auto_star_spans_minmax_and_rtl(cx: &mut TestAppContext) {
    init_test_env(cx);

    struct GridHarness;

    impl Render for GridHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap(px(16.0))
                .child(
                    // Width = 490, 3 gaps * 10 = 30 -> 460 track width
                    // Cols: Px(100), Auto(60), Star(1) -> 100, Star(2) -> 200
                    // Height = 156, 2 gaps * 8 = 16 -> 140 track height
                    // Rows: Px(40), Auto(30), Star(1) -> 70
                    Grid::new()
                        .w(px(490.0))
                        .h(px(156.0))
                        .column_spacing(px(10.0))
                        .row_spacing(px(8.0))
                        .column_definitions([
                            ColumnDefinition::px(100.0),
                            ColumnDefinition::auto(),
                            ColumnDefinition::star(1.0),
                            ColumnDefinition::star(2.0),
                        ])
                        .row_definitions([
                            RowDefinition::px(40.0),
                            RowDefinition::auto(),
                            RowDefinition::star(1.0),
                        ])
                        .item(
                            GridItem::new(div().id("g-c0").size_full().test_support())
                                .row(0)
                                .column(0),
                        )
                        .item(
                            GridItem::new(box_node("g-auto", 60.0, 30.0))
                                .row(1)
                                .column(1),
                        )
                        .item(
                            GridItem::new(div().id("g-span").size_full().test_support())
                                .row(0)
                                .column(2)
                                .row_span(2)
                                .column_span(2),
                        )
                        .item(
                            GridItem::new(div().id("g-star-row").size_full().test_support())
                                .row(2)
                                .column(3),
                        ),
                )
                .child(
                    // Star min/max clamping: 300px total, col0 Star(1) max 50 -> col1 Star(1) gets 250
                    Grid::new()
                        .w(px(300.0))
                        .h(px(40.0))
                        .column_definitions([
                            ColumnDefinition::star(1.0).max_width(50.0),
                            ColumnDefinition::star(1.0),
                        ])
                        .item(
                            GridItem::new(div().id("g-clamp-0").size_full().test_support())
                                .column(0),
                        )
                        .item(
                            GridItem::new(div().id("g-clamp-1").size_full().test_support())
                                .column(1),
                        ),
                )
                .child(
                    // RTL column mirroring: col 0 (100px) sits on the right, col 1 (200px) sits on the left
                    rtl_scope(
                        Grid::new()
                            .w(px(300.0))
                            .h(px(40.0))
                            .column_definitions([
                                ColumnDefinition::px(100.0),
                                ColumnDefinition::px(200.0),
                            ])
                            .item(
                                GridItem::new(div().id("g-rtl-0").size_full().test_support())
                                    .column(0),
                            )
                            .item(
                                GridItem::new(div().id("g-rtl-1").size_full().test_support())
                                    .column(1),
                            ),
                    ),
                )
        }
    }

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |_, cx| cx.new(|_| GridHarness))
        })
        .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        let c0 = window.find("g-c0").bounds();
        approx_eq(c0.size.width, 100.0);
        approx_eq(c0.size.height, 40.0);

        let auto_cell = window.find("g-auto").bounds();
        approx_eq(auto_cell.origin.x, 110.0); // 100 + 10
        approx_eq(auto_cell.origin.y, 48.0); // 40 + 8

        let span = window.find("g-span").bounds();
        // Starts at col 2: 100 + 10 + 60 + 10 = 180; spans col 2 (100) + gap (10) + col 3 (200) = 310
        approx_eq(span.origin.x, 180.0);
        approx_eq(span.size.width, 310.0);
        // Spans row 0 (40) + gap (8) + row 1 (30) = 78
        approx_eq(span.size.height, 78.0);

        let star_row = window.find("g-star-row").bounds();
        approx_eq(star_row.size.width, 200.0);
        approx_eq(star_row.size.height, 70.0);

        let clamp0 = window.find("g-clamp-0").bounds();
        let clamp1 = window.find("g-clamp-1").bounds();
        approx_eq(clamp0.size.width, 50.0);
        approx_eq(clamp1.size.width, 250.0);

        let rtl0 = window.find("g-rtl-0").bounds();
        let rtl1 = window.find("g-rtl-1").bounds();
        approx_eq(rtl0.origin.x, 200.0);
        approx_eq(rtl1.origin.x, 0.0);
    })
    .unwrap();
}

#[gpui::test]
fn wrap_panel_and_uniform_grid_geometry(cx: &mut TestAppContext) {
    init_test_env(cx);

    // Pure UniformGrid dimension resolution checks.
    assert_eq!(UniformGrid::resolve_dimensions(None, None, 1, 0), (1, 1));
    assert_eq!(UniformGrid::resolve_dimensions(None, None, 4, 0), (2, 2));
    assert_eq!(UniformGrid::resolve_dimensions(None, None, 5, 0), (2, 3));
    assert_eq!(UniformGrid::resolve_dimensions(None, Some(3), 5, 1), (2, 3));
    assert_eq!(UniformGrid::resolve_dimensions(Some(2), None, 5, 0), (2, 3));

    // Pure TwoPaneView mode resolution check for WideModeConfiguration::SinglePane override.
    assert_eq!(
        TwoPaneView::resolve_mode(
            px(900.0),
            px(400.0),
            px(641.0),
            px(641.0),
            TwoPaneViewWideModeConfiguration::SinglePane,
            TwoPaneViewTallModeConfiguration::TopBottom,
        ),
        TwoPaneViewMode::SinglePane
    );

    struct WrapUniformHarness;

    impl Render for WrapUniformHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap(px(16.0))
                .child(
                    // WrapPanel width = 220, 100px items + 10px h_gap => 2 items on row 0, 1 wraps to row 1
                    WrapPanel::new()
                        .w(px(220.0))
                        .horizontal_spacing(px(10.0))
                        .vertical_spacing(px(12.0))
                        .item_width(px(100.0))
                        .item_height(px(30.0))
                        .child(div().id("wp-0").size_full().test_support())
                        .child(div().id("wp-1").size_full().test_support())
                        .child(div().id("wp-2").size_full().test_support()),
                )
                .child(
                    // RTL WrapPanel
                    rtl_scope(
                        WrapPanel::new()
                            .w(px(220.0))
                            .horizontal_spacing(px(10.0))
                            .child(box_node("wp-rtl-0", 80.0, 20.0))
                            .child(box_node("wp-rtl-1", 80.0, 20.0)),
                    ),
                )
                .child(
                    // Vertical WrapPanel wraps into column 2 when constrained in height
                    WrapPanel::new()
                        .orientation(Orientation::Vertical)
                        .h(px(70.0))
                        .w(px(200.0))
                        .horizontal_spacing(px(8.0))
                        .vertical_spacing(px(6.0))
                        .item_width(px(60.0))
                        .item_height(px(30.0))
                        .child(div().id("wp-v-0").size_full().test_support())
                        .child(div().id("wp-v-1").size_full().test_support())
                        .child(div().id("wp-v-2").size_full().test_support()),
                )
                .child(
                    // UniformGrid: 2 rows x 3 cols, first_column = 1, 10px spacing in 320 x 110 -> 100 x 50 cells
                    UniformGrid::new()
                        .w(px(320.0))
                        .h(px(110.0))
                        .rows(2)
                        .columns(3)
                        .first_column(1)
                        .row_spacing(px(10.0))
                        .column_spacing(px(10.0))
                        .child(div().id("ug-0").size_full().test_support())
                        .child(div().id("ug-1").size_full().test_support())
                        .child(div().id("ug-2").size_full().test_support()),
                )
        }
    }

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |_, cx| {
                cx.new(|_| WrapUniformHarness)
            })
        })
        .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        let w0 = window.find("wp-0").bounds();
        let w1 = window.find("wp-1").bounds();
        let w2 = window.find("wp-2").bounds();
        approx_eq(w0.size.width, 100.0);
        approx_eq(w0.size.height, 30.0);
        approx_eq(w1.origin.x - w0.origin.x, 110.0);
        approx_eq(w1.origin.y, f32::from(w0.origin.y));
        approx_eq(w2.origin.x, f32::from(w0.origin.x));
        approx_eq(w2.origin.y - w0.origin.y, 42.0); // 30 + 12

        let wr0 = window.find("wp-rtl-0").bounds();
        let wr1 = window.find("wp-rtl-1").bounds();
        assert!(wr0.origin.x > wr1.origin.x);

        let wv0 = window.find("wp-v-0").bounds();
        let wv1 = window.find("wp-v-1").bounds();
        let wv2 = window.find("wp-v-2").bounds();
        approx_eq(wv1.origin.y - wv0.origin.y, 36.0); // 30 + 6
        approx_eq(wv2.origin.x - wv0.origin.x, 68.0); // wrapped to col 1: 60 + 8
        approx_eq(wv2.origin.y, f32::from(wv0.origin.y));

        let u0 = window.find("ug-0").bounds();
        let u1 = window.find("ug-1").bounds();
        let u2 = window.find("ug-2").bounds();
        approx_eq(u0.size.width, 100.0);
        approx_eq(u0.size.height, 50.0);
        approx_eq(u0.origin.x, 110.0); // skipped first_column = 1
        approx_eq(u1.origin.x, 220.0);
        approx_eq(u2.origin.x, 0.0);
        approx_eq(u2.origin.y - u0.origin.y, 60.0); // 50 + 10
    })
    .unwrap();
}

#[gpui::test]
fn canvas_absolute_coordinates_z_index_and_rtl(cx: &mut TestAppContext) {
    init_test_env(cx);

    struct CanvasHarness;

    impl Render for CanvasHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    Canvas::new()
                        .w(px(300.0))
                        .h(px(120.0))
                        .item(
                            CanvasItem::new(box_node("cv-front", 40.0, 40.0))
                                .left(px(25.0))
                                .top(px(15.0))
                                .z_index(10),
                        )
                        .item(
                            CanvasItem::new(box_node("cv-back", 60.0, 30.0))
                                .left(px(120.0))
                                .top(px(50.0))
                                .z_index(1),
                        ),
                )
                .child(rtl_scope(
                    Canvas::new().w(px(300.0)).h(px(60.0)).rtl_aware(true).item(
                        CanvasItem::new(box_node("cv-rtl-mirror", 50.0, 20.0))
                            .left(px(30.0))
                            .top(px(10.0)),
                    ),
                ))
                .child(rtl_scope(
                    Canvas::new()
                        .w(px(300.0))
                        .h(px(60.0))
                        .rtl_aware(false)
                        .item(
                            CanvasItem::new(box_node("cv-rtl-physical", 50.0, 20.0))
                                .left(px(30.0))
                                .top(px(10.0)),
                        ),
                ))
        }
    }

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |_, cx| cx.new(|_| CanvasHarness))
        })
        .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        let front = window.find("cv-front").bounds();
        approx_eq(front.origin.x, 25.0);
        approx_eq(front.origin.y, 15.0);

        let back = window.find("cv-back").bounds();
        approx_eq(back.origin.x, 120.0);
        approx_eq(back.origin.y, 50.0);

        // RTL mirrored: x = 300 - 30 - 50 = 220
        let mirrored = window.find("cv-rtl-mirror").bounds();
        approx_eq(mirrored.origin.x, 220.0);

        // RTL disabled (physical): x = 30
        let physical = window.find("cv-rtl-physical").bounds();
        approx_eq(physical.origin.x, 30.0);
    })
    .unwrap();
}

#[gpui::test]
fn two_pane_view_responsive_modes_priority_and_rtl(cx: &mut TestAppContext) {
    init_test_env(cx);

    struct TwoPaneHarness {
        width: Pixels,
        height: Pixels,
        wide_config: TwoPaneViewWideModeConfiguration,
        tall_config: TwoPaneViewTallModeConfiguration,
        priority: TwoPaneViewPriority,
        rtl: bool,
        modes: Rc<RefCell<Vec<TwoPaneViewMode>>>,
    }

    impl Render for TwoPaneHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let modes = self.modes.clone();
            let view = TwoPaneView::new("tpv")
                .w(self.width)
                .h(self.height)
                .pane1_length(GridLength::px(200.0))
                .pane2_length(GridLength::star(1.0))
                .wide_mode_configuration(self.wide_config)
                .tall_mode_configuration(self.tall_config)
                .pane_priority(self.priority)
                .on_mode_changed(move |mode, _, _| modes.borrow_mut().push(mode))
                .pane1(div().id("tp-pane1").size_full().test_support())
                .pane2(div().id("tp-pane2").size_full().test_support());

            if self.rtl {
                rtl_scope(view).into_any_element()
            } else {
                view.into_any_element()
            }
        }
    }

    let modes = Rc::new(RefCell::new(Vec::new()));
    let mut entity_ref = None;
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |_, cx| {
                let entity = cx.new(|_| TwoPaneHarness {
                    width: px(800.0),
                    height: px(400.0),
                    wide_config: TwoPaneViewWideModeConfiguration::LeftRight,
                    tall_config: TwoPaneViewTallModeConfiguration::TopBottom,
                    priority: TwoPaneViewPriority::Pane1,
                    rtl: false,
                    modes: modes.clone(),
                });
                entity_ref = Some(entity.clone());
                entity
            })
        })
        .unwrap();
    let entity = entity_ref.unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        // 1. Wide LeftRight (800 x 400 >= 641)
        window.render_frame(cx);
        let p1 = window.find("tp-pane1").bounds();
        let p2 = window.find("tp-pane2").bounds();
        approx_eq(p1.origin.x, 0.0);
        approx_eq(p1.size.width, 200.0);
        approx_eq(p2.origin.x, 200.0);
        approx_eq(p2.size.width, 600.0);
        assert_eq!(*modes.borrow(), vec![TwoPaneViewMode::Wide]);

        // 2. Wide RightLeft swaps Pane2 to left and Pane1 to right
        entity.update(cx, |h, cx| {
            h.wide_config = TwoPaneViewWideModeConfiguration::RightLeft;
            cx.notify();
        });
        window.render_frame(cx);
        let p1 = window.find("tp-pane1").bounds();
        let p2 = window.find("tp-pane2").bounds();
        approx_eq(p2.origin.x, 0.0);
        approx_eq(p1.origin.x, 600.0);

        // 3. RTL + LeftRight mirrors Pane1 to right edge
        entity.update(cx, |h, cx| {
            h.wide_config = TwoPaneViewWideModeConfiguration::LeftRight;
            h.rtl = true;
            cx.notify();
        });
        window.render_frame(cx);
        let p1 = window.find("tp-pane1").bounds();
        let p2 = window.find("tp-pane2").bounds();
        assert!(p1.origin.x > p2.origin.x);

        // 4. Tall TopBottom (400 x 700, height >= 641)
        entity.update(cx, |h, cx| {
            h.rtl = false;
            h.width = px(400.0);
            h.height = px(700.0);
            cx.notify();
        });
        window.render_frame(cx);
        let p1 = window.find("tp-pane1").bounds();
        let p2 = window.find("tp-pane2").bounds();
        approx_eq(p1.origin.y, 0.0);
        approx_eq(p1.size.height, 200.0);
        approx_eq(p2.origin.y, 200.0);
        approx_eq(p2.size.height, 500.0);
        assert_eq!(modes.borrow().last(), Some(&TwoPaneViewMode::Tall));

        // 5. Tall BottomTop puts Pane2 on top
        entity.update(cx, |h, cx| {
            h.tall_config = TwoPaneViewTallModeConfiguration::BottomTop;
            cx.notify();
        });
        window.render_frame(cx);
        let p1 = window.find("tp-pane1").bounds();
        let p2 = window.find("tp-pane2").bounds();
        approx_eq(p2.origin.y, 0.0);
        approx_eq(p1.origin.y, 500.0);

        // 6. SinglePane (400 x 400 < 641): only prioritized pane mounts
        entity.update(cx, |h, cx| {
            h.width = px(400.0);
            h.height = px(400.0);
            h.priority = TwoPaneViewPriority::Pane2;
            cx.notify();
        });
        window.render_frame(cx);
        assert!(window.try_find("tp-pane1").is_none());
        let p2 = window.find("tp-pane2").bounds();
        approx_eq(p2.size.width, 400.0);
        approx_eq(p2.size.height, 400.0);
        assert_eq!(modes.borrow().last(), Some(&TwoPaneViewMode::SinglePane));
    })
    .unwrap();
}

#[gpui::test]
fn relative_panel_constraints_topological_stretch_and_rtl(cx: &mut TestAppContext) {
    init_test_env(cx);

    struct RelativeHarness;

    impl Render for RelativeHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap(px(16.0))
                .child(
                    RelativePanel::new()
                        .w(px(400.0))
                        .h(px(200.0))
                        // Declare "middle" BEFORE its sibling references to verify topological sorting!
                        .item(
                            RelativePanelItem::new(
                                "middle",
                                div().id("rp-mid").size_full().test_support(),
                            )
                            .right_of("left")
                            .left_of("right")
                            .below("header")
                            .above("footer"),
                        )
                        .item(
                            RelativePanelItem::new("header", box_node("rp-header", 120.0, 30.0))
                                .align_top_with_panel(true)
                                .align_horizontal_center_with_panel(true),
                        )
                        .item(
                            RelativePanelItem::new("footer", box_node("rp-footer", 100.0, 20.0))
                                .align_bottom_with_panel(true)
                                .align_right_with_panel(true),
                        )
                        .item(
                            RelativePanelItem::new("left", box_node("rp-left", 80.0, 50.0))
                                .align_left_with_panel(true)
                                .align_vertical_center_with_panel(true),
                        )
                        .item(
                            RelativePanelItem::new("right", box_node("rp-right", 60.0, 40.0))
                                .align_right_with_panel(true)
                                .align_top_with("left"),
                        ),
                )
                .child(
                    // Cyclic constraints must not panic
                    RelativePanel::new()
                        .w(px(200.0))
                        .h(px(60.0))
                        .item(
                            RelativePanelItem::new("a", box_node("rp-cyc-a", 40.0, 20.0))
                                .right_of("b"),
                        )
                        .item(
                            RelativePanelItem::new("b", box_node("rp-cyc-b", 40.0, 20.0))
                                .right_of("a"),
                        ),
                )
                .child(
                    // RTL mirrors left-aligned item to physical right edge
                    rtl_scope(
                        RelativePanel::new().w(px(300.0)).h(px(40.0)).item(
                            RelativePanelItem::new("lead", box_node("rp-rtl-lead", 70.0, 20.0))
                                .align_left_with_panel(true),
                        ),
                    ),
                )
        }
    }

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |_, cx| cx.new(|_| RelativeHarness))
        })
        .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        let header = window.find("rp-header").bounds();
        approx_eq(header.origin.x, 140.0); // (400 - 120) / 2
        approx_eq(header.origin.y, 0.0);

        let footer = window.find("rp-footer").bounds();
        approx_eq(footer.origin.x, 300.0); // 400 - 100
        approx_eq(footer.origin.y, 180.0); // 200 - 20

        let left = window.find("rp-left").bounds();
        approx_eq(left.origin.x, 0.0);
        approx_eq(left.origin.y, 75.0); // (200 - 50) / 2

        let right = window.find("rp-right").bounds();
        approx_eq(right.origin.x, 340.0); // 400 - 60
        approx_eq(right.origin.y, 75.0); // align_top_with("left")

        let mid = window.find("rp-mid").bounds();
        // Stretched between left.right (80) and right.left (340) => x=80, w=260
        // Stretched between header.bottom (30) and footer.top (180) => y=30, h=150
        approx_eq(mid.origin.x, 80.0);
        approx_eq(mid.size.width, 260.0);
        approx_eq(mid.origin.y, 30.0);
        approx_eq(mid.size.height, 150.0);

        assert!(window.try_find("rp-cyc-a").is_some());
        assert!(window.try_find("rp-cyc-b").is_some());

        let rtl_lead = window.find("rp-rtl-lead").bounds();
        approx_eq(rtl_lead.origin.x, 230.0); // 300 - 70
    })
    .unwrap();
}

#[gpui::test]
fn variable_sized_wrap_grid_packing_horizontal_and_vertical(cx: &mut TestAppContext) {
    init_test_env(cx);

    struct VariableGridHarness;

    impl Render for VariableGridHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap(px(16.0))
                .child(
                    VariableSizedWrapGrid::new()
                        .orientation(Orientation::Horizontal)
                        .maximum_rows_or_columns(3)
                        .item_width(px(50.0))
                        .item_height(px(50.0))
                        .spacing(px(10.0))
                        .item(
                            VariableSizedWrapGridItem::new(
                                div().id("vsg-a").size_full().test_support(),
                            )
                            .row_span(2)
                            .column_span(2),
                        )
                        .item(VariableSizedWrapGridItem::new(
                            div().id("vsg-b").size_full().test_support(),
                        ))
                        .item(VariableSizedWrapGridItem::new(
                            div().id("vsg-c").size_full().test_support(),
                        ))
                        .item(
                            VariableSizedWrapGridItem::new(
                                div().id("vsg-d").size_full().test_support(),
                            )
                            .column_span(2),
                        ),
                )
                .child(
                    VariableSizedWrapGrid::new()
                        .orientation(Orientation::Vertical)
                        .maximum_rows_or_columns(2)
                        .item_width(px(40.0))
                        .item_height(px(40.0))
                        .item(VariableSizedWrapGridItem::new(
                            div().id("vsg-v0").size_full().test_support(),
                        ))
                        .item(VariableSizedWrapGridItem::new(
                            div().id("vsg-v1").size_full().test_support(),
                        ))
                        .item(VariableSizedWrapGridItem::new(
                            div().id("vsg-v2").size_full().test_support(),
                        )),
                )
        }
    }

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |_, cx| {
                cx.new(|_| VariableGridHarness)
            })
        })
        .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        let a = window.find("vsg-a").bounds();
        let b = window.find("vsg-b").bounds();
        let c = window.find("vsg-c").bounds();
        let d = window.find("vsg-d").bounds();

        approx_eq(a.size.width, 110.0); // 2 * 50 + 10
        approx_eq(a.size.height, 110.0);
        approx_eq(b.origin.x - a.origin.x, 120.0); // col 2
        approx_eq(b.origin.y, f32::from(a.origin.y));
        approx_eq(c.origin.x - a.origin.x, 120.0); // fills gap at (row 1, col 2)
        approx_eq(c.origin.y - a.origin.y, 60.0);
        approx_eq(d.origin.x, f32::from(a.origin.x)); // wraps to (row 2, col 0)
        approx_eq(d.origin.y - a.origin.y, 120.0);
        approx_eq(d.size.width, 110.0);

        let v0 = window.find("vsg-v0").bounds();
        let v1 = window.find("vsg-v1").bounds();
        let v2 = window.find("vsg-v2").bounds();
        approx_eq(v1.origin.x, f32::from(v0.origin.x));
        approx_eq(v1.origin.y - v0.origin.y, 40.0);
        approx_eq(v2.origin.x - v0.origin.x, 40.0); // wraps into col 1
        approx_eq(v2.origin.y, f32::from(v0.origin.y));
    })
    .unwrap();
}

#[gpui::test]
fn viewbox_stretch_and_direction_modes(cx: &mut TestAppContext) {
    init_test_env(cx);

    let natural = size(px(100.0), px(50.0));
    let large = size(px(400.0), px(100.0));
    let small = size(px(50.0), px(25.0));

    assert_eq!(
        Viewbox::compute_scale(natural, large, Stretch::None, StretchDirection::Both),
        (1.0, 1.0)
    );
    assert_eq!(
        Viewbox::compute_scale(natural, large, Stretch::Fill, StretchDirection::Both),
        (4.0, 2.0)
    );
    assert_eq!(
        Viewbox::compute_scale(natural, large, Stretch::Uniform, StretchDirection::Both),
        (2.0, 2.0)
    );
    assert_eq!(
        Viewbox::compute_scale(
            natural,
            large,
            Stretch::UniformToFill,
            StretchDirection::Both
        ),
        (4.0, 4.0)
    );
    assert_eq!(
        Viewbox::compute_scale(natural, large, Stretch::Uniform, StretchDirection::DownOnly),
        (1.0, 1.0)
    );
    assert_eq!(
        Viewbox::compute_scale(natural, small, Stretch::Uniform, StretchDirection::UpOnly),
        (1.0, 1.0)
    );

    struct ViewboxHarness;

    impl Render for ViewboxHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let basis = size(px(100.0), px(50.0));
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    Viewbox::new()
                        .w(px(400.0))
                        .h(px(100.0))
                        .content_size(basis)
                        .stretch(Stretch::Uniform)
                        .child(div().id("vb-uniform").size_full().test_support()),
                )
                .child(
                    Viewbox::new()
                        .w(px(400.0))
                        .h(px(100.0))
                        .content_size(basis)
                        .stretch(Stretch::Fill)
                        .child(div().id("vb-fill").size_full().test_support()),
                )
                .child(
                    Viewbox::new()
                        .w(px(400.0))
                        .h(px(100.0))
                        .content_size(basis)
                        .stretch(Stretch::Uniform)
                        .stretch_direction(StretchDirection::DownOnly)
                        .child(div().id("vb-downonly").size_full().test_support()),
                )
        }
    }

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |_, cx| cx.new(|_| ViewboxHarness))
        })
        .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        let uniform = window.find("vb-uniform").bounds();
        approx_eq(uniform.size.width, 200.0);
        approx_eq(uniform.size.height, 100.0);
        approx_eq(uniform.origin.x, 100.0); // centered in 400px

        let fill = window.find("vb-fill").bounds();
        approx_eq(fill.size.width, 400.0);
        approx_eq(fill.size.height, 100.0);

        let down_only = window.find("vb-downonly").bounds();
        approx_eq(down_only.size.width, 100.0);
        approx_eq(down_only.size.height, 50.0);
        approx_eq(down_only.origin.x, 150.0);
    })
    .unwrap();
}

#[gpui::test]
fn grid_splitter_pointer_drag_keyboard_double_click_disabled_and_rtl(cx: &mut TestAppContext) {
    init_test_env(cx);

    struct SplitterHarness {
        width: f32,
        height: f32,
        rtl_width: f32,
        resets: Rc<Cell<usize>>,
        v_focus: FocusHandle,
        h_focus: FocusHandle,
        rtl_focus: FocusHandle,
    }

    impl Render for SplitterHarness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let view_v = cx.entity().clone();
            let view_h = cx.entity().clone();
            let view_rtl = cx.entity().clone();
            let resets = self.resets.clone();

            div()
                .w(px(500.0))
                .flex()
                .flex_col()
                .gap(px(16.0))
                .child(
                    div()
                        .h(px(80.0))
                        .flex()
                        .flex_row()
                        .child(div().w(px(self.width)).h_full())
                        .child(
                            GridSplitter::vertical("gs-vert")
                                .value(self.width)
                                .min(100.0)
                                .max(300.0)
                                .default_value(200.0)
                                .track_focus(&self.v_focus)
                                .accessibility_label("Column Splitter")
                                .accessibility_id("test.splitter.vert")
                                .on_value_change(move |next, _, cx| {
                                    view_v.update(cx, |this, cx| {
                                        this.width = next;
                                        cx.notify();
                                    });
                                })
                                .on_reset(move |_, _| {
                                    resets.set(resets.get() + 1);
                                }),
                        ),
                )
                .child(
                    div().w(px(200.0)).h(px(60.0)).flex().flex_col().child(
                        GridSplitter::horizontal("gs-horiz")
                            .value(self.height)
                            .min(50.0)
                            .max(250.0)
                            .track_focus(&self.h_focus)
                            .accessibility_label("Row Splitter")
                            .on_value_change(move |next, _, cx| {
                                view_h.update(cx, |this, cx| {
                                    this.height = next;
                                    cx.notify();
                                });
                            }),
                    ),
                )
                .child(
                    div().h(px(40.0)).child(
                        GridSplitter::vertical("gs-disabled")
                            .disabled(true)
                            .value(200.0)
                            .accessibility_label("Disabled Splitter"),
                    ),
                )
                .child(rtl_scope(
                    div().h(px(40.0)).child(
                        GridSplitter::vertical("gs-rtl")
                            .value(self.rtl_width)
                            .track_focus(&self.rtl_focus)
                            .on_value_change(move |next, _, cx| {
                                view_rtl.update(cx, |this, cx| {
                                    this.rtl_width = next;
                                    cx.notify();
                                });
                            }),
                    ),
                ))
        }
    }

    let resets = Rc::new(Cell::new(0));
    let mut harness_ref = None;
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |_, cx| {
                let entity = cx.new(|cx| SplitterHarness {
                    width: 200.0,
                    height: 120.0,
                    rtl_width: 200.0,
                    resets: resets.clone(),
                    v_focus: cx.focus_handle(),
                    h_focus: cx.focus_handle(),
                    rtl_focus: cx.focus_handle(),
                });
                harness_ref = Some(entity.clone());
                entity
            })
        })
        .unwrap();
    let harness = harness_ref.unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        // Accessibility role, label, disabled state
        let vert = window.find("gs-vert");
        assert_eq!(vert.role(), Some(Role::Splitter));
        assert_eq!(vert.label(), Some("Column Splitter"));
        assert_eq!(window.find("gs-disabled").disabled(), Some(true));

        // Pointer drag right by +60px -> width goes 200 -> 260
        let start = vert.bounds().center();
        window.drag(start, point(start.x + px(60.0), start.y), cx);
        assert!(
            (harness.read(cx).width - 260.0).abs() <= 1.0,
            "expected width ~260 after drag, got {}",
            harness.read(cx).width
        );

        // Double-click resets to default_value (200) and invokes on_reset
        window.double_click("gs-vert", cx);
        assert_eq!(harness.read(cx).width, 200.0);
        assert_eq!(resets.get(), 1);

        // Keyboard arrow resize on vertical splitter: Right (+16), Shift+Right (+48), Left (-16)
        let v_focus = harness.read(cx).v_focus.clone();
        v_focus.focus(window, cx);
        window.render_frame(cx);
        window.press("right", cx);
        assert_eq!(harness.read(cx).width, 216.0);
        window.press("shift-right", cx);
        assert_eq!(harness.read(cx).width, 264.0);
        window.press("left", cx);
        assert_eq!(harness.read(cx).width, 248.0);

        // Horizontal splitter keyboard resize: Down (+16), Up (-16)
        let h_focus = harness.read(cx).h_focus.clone();
        h_focus.focus(window, cx);
        window.render_frame(cx);
        window.press("down", cx);
        assert_eq!(harness.read(cx).height, 136.0);
        window.press("up", cx);
        assert_eq!(harness.read(cx).height, 120.0);

        // RTL vertical splitter mirrors horizontal arrow keys (Right = -16, Left = +16)
        let rtl_focus = harness.read(cx).rtl_focus.clone();
        rtl_focus.focus(window, cx);
        window.render_frame(cx);
        window.press("right", cx);
        assert_eq!(harness.read(cx).rtl_width, 184.0);
        window.press("left", cx);
        assert_eq!(harness.read(cx).rtl_width, 200.0);
    })
    .unwrap();
}
