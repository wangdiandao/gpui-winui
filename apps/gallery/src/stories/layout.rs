//! Interactive Gallery story showcasing ALL 10 WinUI 3 Layout panels plus core Fluent
//! containers wrapped in [`ControlExample`] cards:
//! `StackPanel`, `Grid`, `WrapPanel`, `UniformGrid`, `Canvas`, `TwoPaneView`, `GridSplitter`,
//! `RelativePanel`, `VariableSizedWrapGrid`, `Viewbox`, `Border`, `Card`, `Divider`, `Expander`,
//! `SplitView`, and `Surface`.

use gpui::{
    AnyView, App, AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString,
    Styled, Window, div, px, size,
};
use gpui_winui::{
    Border, Canvas, CanvasItem, Card, ColorRole, ColumnDefinition, CornerRadiusRole, Divider,
    Expander, Grid, GridItem, GridLength, GridSplitter, IconName, Orientation, RelativePanel,
    RelativePanelItem, RowDefinition, SplitView, SplitViewDisplayMode, StackPanel, Stretch,
    StretchDirection, Surface, TextBlock, TwoPaneView, TwoPaneViewMode, TwoPaneViewPriority,
    TwoPaneViewWideModeConfiguration, UniformGrid, VariableSizedWrapGrid,
    VariableSizedWrapGridItem, Viewbox, WrapPanel,
};

use crate::{
    ControlExample, StoryEntry, StoryMeta,
    stories::helpers::{
        demo_tile, option_checkbox, option_choice_button, option_choice_group, story_examples,
    },
};

/// Metadata and constructor for the Layout story.
pub const ENTRY: StoryEntry = StoryEntry {
    meta: StoryMeta {
        id: "layout",
        title: "Layout Panels & Containers",
        category: "Layout",
        icon: IconName::Layout,
        description: "All 10 WinUI 3 layout panels (StackPanel, Grid, WrapPanel, UniformGrid, Canvas, TwoPaneView, GridSplitter, RelativePanel, VariableSizedWrapGrid, Viewbox) plus Border, Card, Divider, Expander, SplitView, and Surface.",
    },
    build: build_view,
};

fn build_view(window: &mut Window, cx: &mut App) -> AnyView {
    build_for_control(None, window, cx)
}

pub(crate) fn build_for_control(
    focus_control: Option<&'static str>,
    _window: &mut Window,
    cx: &mut App,
) -> AnyView {
    cx.new(|_| LayoutStory {
        focus_control,
        stack_orientation: Orientation::Horizontal,
        stack_spacing: 8.0,
        grid_spacing: 8.0,
        wrap_spacing: 8.0,
        uniform_cols: 3,
        canvas_z_front: true,
        two_pane_wide_config: TwoPaneViewWideModeConfiguration::LeftRight,
        two_pane_priority: TwoPaneViewPriority::Pane1,
        two_pane_mode: TwoPaneViewMode::Wide,
        splitter_left_width: 180.0,
        rel_align_end: false,
        var_grid_max_cols: 4,
        viewbox_stretch: Stretch::Uniform,
        viewbox_direction: StretchDirection::Both,
        expander_open: false,
        split_open: true,
    })
    .into()
}

/// Interactive showcase of all 10 WinUI 3 layout panels and layout containers.
pub struct LayoutStory {
    focus_control: Option<&'static str>,
    stack_orientation: Orientation,
    stack_spacing: f32,
    grid_spacing: f32,
    wrap_spacing: f32,
    uniform_cols: usize,
    canvas_z_front: bool,
    two_pane_wide_config: TwoPaneViewWideModeConfiguration,
    two_pane_priority: TwoPaneViewPriority,
    two_pane_mode: TwoPaneViewMode,
    splitter_left_width: f32,
    rel_align_end: bool,
    var_grid_max_cols: usize,
    viewbox_stretch: Stretch,
    viewbox_direction: StretchDirection,
    expander_open: bool,
    split_open: bool,
}

impl Render for LayoutStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity().clone();

        // 1. StackPanel
        let stack_example = ControlExample::new("ex-stack-panel", "StackPanel")
            .description("Sequential vertical or RTL-aware horizontal stack with configurable spacing.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/layout/layout-panels#stackpanel")
            .source_code(
                "StackPanel::horizontal()\n\
                 \x20   .spacing(px(8.0))\n\
                 \x20   .child(tile_1).child(tile_2).child(tile_3);",
            )
            .preview(
                StackPanel::new()
                    .orientation(self.stack_orientation)
                    .spacing(px(self.stack_spacing))
                    .child(demo_tile(
                        "Item 1",
                        ColorRole::AccentFillDefault,
                        ColorRole::TextOnAccentFillPrimary,
                    ))
                    .child(demo_tile(
                        "Item 2",
                        ColorRole::CardBackgroundFillSecondary,
                        ColorRole::TextFillPrimary,
                    ))
                    .child(demo_tile(
                        "Item 3",
                        ColorRole::CardBackgroundFillSecondary,
                        ColorRole::TextFillPrimary,
                    )),
            )
            .option(option_choice_group(
                "Orientation",
                [
                    ("Horizontal", Orientation::Horizontal, "h"),
                    ("Vertical", Orientation::Vertical, "v"),
                ]
                .into_iter()
                .map(|(label, orient, slug)| {
                    let entity = entity.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-stack-dir-{slug}")),
                        format!("gallery.layout.opt.stack-{slug}"),
                        label,
                        self.stack_orientation == orient,
                        move |_, cx| {
                            entity.update(cx, |this, cx| {
                                this.stack_orientation = orient;
                                cx.notify();
                            });
                        },
                    )
                }),
            ))
            .option(option_choice_group(
                "Spacing",
                [(4.0f32, "4px"), (8.0, "8px"), (16.0, "16px")]
                    .into_iter()
                    .map(|(sp, label)| {
                        let entity = entity.clone();
                        option_choice_button(
                            SharedString::from(format!("opt-stack-sp-{label}")),
                            format!("gallery.layout.opt.stack-sp-{label}"),
                            label,
                            (self.stack_spacing - sp).abs() < 0.5,
                            move |_, cx| {
                                entity.update(cx, |this, cx| {
                                    this.stack_spacing = sp;
                                    cx.notify();
                                });
                            },
                        )
                    }),
            ));

        // 2. Grid
        let grid_example = ControlExample::new("ex-grid", "Grid (Auto, Px & Star Tracks + Spans)")
            .description("Two-dimensional track layout supporting Auto, Pixel, and proportional Star sizing with row/column spans.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/layout/layout-panels#grid")
            .source_code(
                "Grid::new()\n\
                 \x20   .column_definitions([ColumnDefinition::px(110.0), ColumnDefinition::star(1.0), ColumnDefinition::star(2.0)])\n\
                 \x20   .row_definitions([RowDefinition::auto(), RowDefinition::px(54.0)])\n\
                 \x20   .spacing(px(8.0))\n\
                 \x20   .item(GridItem::new(header).row(0).column(0).column_span(3));",
            )
            .preview(
                Grid::new()
                    .id("story-layout-grid")
                    .column_definitions([
                        ColumnDefinition::px(108.0),
                        ColumnDefinition::star(1.0),
                        ColumnDefinition::star(2.0),
                    ])
                    .row_definitions([RowDefinition::auto(), RowDefinition::px(54.0)])
                    .spacing(px(self.grid_spacing))
                    .item(
                        GridItem::new(demo_tile(
                            "Header (column_span = 3)",
                            ColorRole::AccentFillDefault,
                            ColorRole::TextOnAccentFillPrimary,
                        ))
                        .row(0)
                        .column(0)
                        .column_span(3),
                    )
                    .item(
                        GridItem::new(demo_tile(
                            "108px",
                            ColorRole::CardBackgroundFillSecondary,
                            ColorRole::TextFillPrimary,
                        ))
                        .row(1)
                        .column(0),
                    )
                    .item(
                        GridItem::new(demo_tile(
                            "1*",
                            ColorRole::CardBackgroundFillSecondary,
                            ColorRole::TextFillPrimary,
                        ))
                        .row(1)
                        .column(1),
                    )
                    .item(
                        GridItem::new(demo_tile(
                            "2*",
                            ColorRole::CardBackgroundFillSecondary,
                            ColorRole::TextFillPrimary,
                        ))
                        .row(1)
                        .column(2),
                    ),
            )
            .option(option_choice_group(
                "Row/Column Spacing",
                [(4.0f32, "4px"), (8.0, "8px"), (16.0, "16px")]
                    .into_iter()
                    .map(|(sp, label)| {
                        let entity = entity.clone();
                        option_choice_button(
                            SharedString::from(format!("opt-grid-sp-{label}")),
                            format!("gallery.layout.opt.grid-sp-{label}"),
                            label,
                            (self.grid_spacing - sp).abs() < 0.5,
                            move |_, cx| {
                                entity.update(cx, |this, cx| {
                                    this.grid_spacing = sp;
                                    cx.notify();
                                });
                            },
                        )
                    }),
            ));

        // 3. WrapPanel & UniformGrid
        let wrap_uniform_example =
            ControlExample::new("ex-wrap-uniform", "WrapPanel & UniformGrid")
                .description("Flow-wrapping tag container paired with an equal-cell UniformGrid.")
                .doc_url(
                    "https://learn.microsoft.com/en-us/windows/communitytoolkit/controls/wrappanel",
                )
                .source_code(
                    "WrapPanel::new().spacing(px(8.0)).children(tags);\n\
                 UniformGrid::new().columns(3).spacing(px(8.0)).children(cells);",
                )
                .preview(
                    StackPanel::vertical()
                        .spacing(px(14.0))
                        .child(TextBlock::caption("WrapPanel"))
                        .child(
                            WrapPanel::new().spacing(px(self.wrap_spacing)).children(
                                [
                                    "Mica",
                                    "Acrylic",
                                    "Typography",
                                    "Elevation",
                                    "Accessibility",
                                    "Motion",
                                ]
                                .into_iter()
                                .map(|tag| {
                                    demo_tile(
                                        tag,
                                        ColorRole::CardBackgroundFillSecondary,
                                        ColorRole::TextFillPrimary,
                                    )
                                }),
                            ),
                        )
                        .child(Divider::horizontal())
                        .child(TextBlock::caption(format!(
                            "UniformGrid ({} columns)",
                            self.uniform_cols
                        )))
                        .child(
                            UniformGrid::new()
                                .columns(self.uniform_cols)
                                .spacing(px(8.0))
                                .children((1..=6).map(|n| {
                                    demo_tile(
                                        format!("Cell {n}"),
                                        ColorRole::SubtleFillSecondary,
                                        ColorRole::TextFillPrimary,
                                    )
                                })),
                        ),
                )
                .option(option_choice_group(
                    "UniformGrid Columns",
                    [2usize, 3, 4].into_iter().map(|cols| {
                        let entity = entity.clone();
                        option_choice_button(
                            SharedString::from(format!("opt-ug-cols-{cols}")),
                            format!("gallery.layout.opt.ug-{cols}"),
                            format!("{cols} cols"),
                            self.uniform_cols == cols,
                            move |_, cx| {
                                entity.update(cx, |this, cx| {
                                    this.uniform_cols = cols;
                                    cx.notify();
                                });
                            },
                        )
                    }),
                ))
                .option(option_choice_group(
                    "WrapPanel Spacing",
                    [(4.0f32, "4px"), (8.0, "8px"), (14.0, "14px")]
                        .into_iter()
                        .map(|(sp, label)| {
                            let entity = entity.clone();
                            option_choice_button(
                                SharedString::from(format!("opt-wrap-sp-{label}")),
                                format!("gallery.layout.opt.wrap-sp-{label}"),
                                label,
                                (self.wrap_spacing - sp).abs() < 0.5,
                                move |_, cx| {
                                    entity.update(cx, |this, cx| {
                                        this.wrap_spacing = sp;
                                        cx.notify();
                                    });
                                },
                            )
                        }),
                ));

        // 4. Canvas & RelativePanel
        let canvas_relative_example =
            ControlExample::new("ex-canvas-relative", "Canvas & RelativePanel")
                .description(
                    "Absolute left/top/z-index positioning (Canvas) paired with sibling-constrained positioning (RelativePanel).",
                )
                .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/layout/layout-panels#canvas")
                .source_code(
                    "Canvas::new()\n\
                     \x20   .item(CanvasItem::new(box_a).left(px(16.0)).top(px(12.0)).z_index(2))\n\
                     \x20   .item(CanvasItem::new(box_b).left(px(64.0)).top(px(36.0)).z_index(1));\n\n\
                     RelativePanel::new()\n\
                     \x20   .item(RelativePanelItem::new(\"lead\", a).align_left_with_panel(true))\n\
                     \x20   .item(RelativePanelItem::new(\"next\", b).right_of(\"lead\"));",
                )
                .preview(
                    StackPanel::vertical()
                        .spacing(px(14.0))
                        .child(TextBlock::caption("Canvas (absolute coordinates + z_index)"))
                        .child(
                            div().w_full().h(px(120.0)).child(
                                Canvas::new()
                                    .background(ColorRole::LayerFillDefault)
                                    .border_brush(ColorRole::ControlStrokeDefault)
                                    .border_thickness(px(1.0))
                                    .corner_radius(CornerRadiusRole::Control)
                                    .clip_bounds(true)
                                    .item(
                                        CanvasItem::new(demo_tile(
                                            "Accent Layer",
                                            ColorRole::AccentFillDefault,
                                            ColorRole::TextOnAccentFillPrimary,
                                        ))
                                        .left(px(18.0))
                                        .top(px(16.0))
                                        .z_index(if self.canvas_z_front { 2 } else { 0 }),
                                    )
                                    .item(
                                        CanvasItem::new(demo_tile(
                                            "Secondary Layer",
                                            ColorRole::CardBackgroundFillDefault,
                                            ColorRole::TextFillPrimary,
                                        ))
                                        .left(px(88.0))
                                        .top(px(46.0))
                                        .z_index(1),
                                    ),
                            ),
                        )
                        .child(TextBlock::caption("RelativePanel (sibling alignment constraints)"))
                        .child(
                            div().w_full().h(px(110.0)).child(
                                RelativePanel::new()
                                    .background(ColorRole::LayerFillDefault)
                                    .border_brush(ColorRole::ControlStrokeDefault)
                                    .border_thickness(px(1.0))
                                    .corner_radius(CornerRadiusRole::Control)
                                    .padding(px(10.0))
                                    .item(
                                        RelativePanelItem::new(
                                            "anchor",
                                            demo_tile(
                                                "Anchor",
                                                ColorRole::AccentFillDefault,
                                                ColorRole::TextOnAccentFillPrimary,
                                            ),
                                        )
                                        .align_left_with_panel(!self.rel_align_end)
                                        .align_right_with_panel(self.rel_align_end)
                                        .align_top_with_panel(true),
                                    )
                                    .item({
                                        let item = RelativePanelItem::new(
                                            "neighbor",
                                            demo_tile(
                                                "Relative Neighbor",
                                                ColorRole::CardBackgroundFillDefault,
                                                ColorRole::TextFillPrimary,
                                            ),
                                        )
                                        .below("anchor");
                                        if self.rel_align_end {
                                            item.align_right_with("anchor")
                                        } else {
                                            item.align_left_with("anchor")
                                        }
                                    }),
                            ),
                        ),
                )
                .option(option_checkbox(
                    "opt-canvas-z",
                    "gallery.layout.opt.canvas-z",
                    "Bring Accent Layer to front",
                    self.canvas_z_front,
                    {
                        let entity = entity.clone();
                        move |checked, _, cx| {
                            entity.update(cx, |this, cx| {
                                this.canvas_z_front = checked;
                                cx.notify();
                            });
                        }
                    },
                ))
                .option(option_checkbox(
                    "opt-rel-end",
                    "gallery.layout.opt.rel-end",
                    "Align RelativePanel anchor to end",
                    self.rel_align_end,
                    {
                        let entity = entity.clone();
                        move |checked, _, cx| {
                            entity.update(cx, |this, cx| {
                                this.rel_align_end = checked;
                                cx.notify();
                            });
                        }
                    },
                ));

        // 5. TwoPaneView & GridSplitter
        let twopane_splitter_example = ControlExample::new(
            "ex-twopane-splitter",
            "TwoPaneView & GridSplitter",
        )
        .description("Adaptive dual-pane master/detail layout paired with an interactive drag & keyboard-resizable GridSplitter.")
        .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/two-pane-view")
        .source_code(
            "TwoPaneView::new(\"master-detail\")\n\
             \x20   .pane1(master_pane)\n\
             \x20   .pane2(detail_pane)\n\
             \x20   .wide_mode_configuration(TwoPaneViewWideModeConfiguration::LeftRight);\n\n\
             GridSplitter::vertical(\"split\")\n\
             \x20   .value(width).min(100.0).max(340.0)\n\
             \x20   .on_value_change(|next, _, _| { /* resize */ });",
        )
        .preview(
            StackPanel::vertical()
                .spacing(px(14.0))
                .child(
                    div().w_full().h(px(120.0)).child(
                        TwoPaneView::new("story-two-pane-view")
                            .pane1_length(GridLength::star(1.0))
                            .pane2_length(GridLength::star(2.0))
                            .wide_mode_configuration(self.two_pane_wide_config)
                            .pane_priority(self.two_pane_priority)
                            .spacing(px(8.0))
                            .accessibility_id("gallery.layout.two-pane-view")
                            .on_mode_changed({
                                let entity = entity.clone();
                                move |mode: TwoPaneViewMode, _, cx| {
                                    entity.update(cx, |this, cx| {
                                        if this.two_pane_mode != mode {
                                            this.two_pane_mode = mode;
                                            cx.notify();
                                        }
                                    });
                                }
                            })
                            .pane1(demo_tile(
                                "Pane 1 (Primary)",
                                ColorRole::AccentFillDefault,
                                ColorRole::TextOnAccentFillPrimary,
                            ))
                            .pane2(demo_tile(
                                "Pane 2 (Detail)",
                                ColorRole::CardBackgroundFillSecondary,
                                ColorRole::TextFillPrimary,
                            )),
                    ),
                )
                .child(TextBlock::caption(format!(
                    "TwoPaneView mode: {:?} · Wide config: {:?}",
                    self.two_pane_mode, self.two_pane_wide_config
                )))
                .child(Divider::horizontal())
                .child(
                    div()
                        .w_full()
                        .h(px(88.0))
                        .flex()
                        .items_stretch()
                        .gap(px(4.0))
                        .child(div().w(px(self.splitter_left_width)).child(demo_tile(
                            format!("Left ({:.0}px)", self.splitter_left_width),
                            ColorRole::LayerFillDefault,
                            ColorRole::TextFillPrimary,
                        )))
                        .child(
                            GridSplitter::vertical("story-grid-splitter")
                                .value(self.splitter_left_width)
                                .min(100.0)
                                .max(320.0)
                                .accessibility_label("Resize Split Panes")
                                .accessibility_id("gallery.layout.grid-splitter")
                                .on_value_change({
                                    let entity = entity.clone();
                                    move |val: f32, _, cx| {
                                        entity.update(cx, |this, cx| {
                                            this.splitter_left_width = val;
                                            cx.notify();
                                        });
                                    }
                                }),
                        )
                        .child(div().flex_1().min_w_0().child(demo_tile(
                            "Right (Flexible) — drag splitter or press Left/Right",
                            ColorRole::LayerFillDefault,
                            ColorRole::TextFillPrimary,
                        ))),
                ),
        )
        .option(option_choice_group(
            "WideModeConfiguration",
            [
                ("LeftRight", TwoPaneViewWideModeConfiguration::LeftRight, "lr"),
                ("RightLeft", TwoPaneViewWideModeConfiguration::RightLeft, "rl"),
                ("SinglePane", TwoPaneViewWideModeConfiguration::SinglePane, "single"),
            ]
            .into_iter()
            .map(|(label, cfg, slug)| {
                let entity = entity.clone();
                option_choice_button(
                    SharedString::from(format!("opt-tpv-cfg-{slug}")),
                    format!("gallery.layout.opt.tpv-{slug}"),
                    label,
                    self.two_pane_wide_config == cfg,
                    move |_, cx| {
                        entity.update(cx, |this, cx| {
                            this.two_pane_wide_config = cfg;
                            cx.notify();
                        });
                    },
                )
            }),
        ))
        .option(option_choice_group(
            "PanePriority",
            [
                ("Pane1", TwoPaneViewPriority::Pane1, "p1"),
                ("Pane2", TwoPaneViewPriority::Pane2, "p2"),
            ]
            .into_iter()
            .map(|(label, prio, slug)| {
                let entity = entity.clone();
                option_choice_button(
                    SharedString::from(format!("opt-tpv-prio-{slug}")),
                    format!("gallery.layout.opt.tpv-prio-{slug}"),
                    label,
                    self.two_pane_priority == prio,
                    move |_, cx| {
                        entity.update(cx, |this, cx| {
                            this.two_pane_priority = prio;
                            cx.notify();
                        });
                    },
                )
            }),
        ));

        // 6. VariableSizedWrapGrid & Viewbox
        let vargrid_viewbox_example = ControlExample::new(
            "ex-vargrid-viewbox",
            "VariableSizedWrapGrid & Viewbox",
        )
        .description("Mosaic tile grid with per-item row/column spans paired with a scaling Viewbox.")
        .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/layout/layout-panels#variablesizedwrapgrid")
        .source_code(
            "VariableSizedWrapGrid::new()\n\
             \x20   .item_width(px(88.0)).item_height(px(52.0)).spacing(px(6.0))\n\
             \x20   .item(VariableSizedWrapGridItem::new(hero).column_span(2).row_span(2));\n\n\
             Viewbox::new().stretch(Stretch::Uniform).content_size(size(px(160.0), px(80.0))).child(box_el);",
        )
        .preview(
            StackPanel::vertical()
                .spacing(px(14.0))
                .child(TextBlock::caption("VariableSizedWrapGrid (2×2 hero + 1×1 / 2×1 tiles)"))
                .child(
                    VariableSizedWrapGrid::new()
                        .id("story-var-wrap-grid")
                        .item_width(px(84.0))
                        .item_height(px(46.0))
                        .maximum_rows_or_columns(self.var_grid_max_cols)
                        .spacing(px(6.0))
                        .item(
                            VariableSizedWrapGridItem::new(demo_tile(
                                "2×2 Hero",
                                ColorRole::AccentFillDefault,
                                ColorRole::TextOnAccentFillPrimary,
                            ))
                            .column_span(2)
                            .row_span(2),
                        )
                        .item(VariableSizedWrapGridItem::new(demo_tile(
                            "1×1",
                            ColorRole::CardBackgroundFillSecondary,
                            ColorRole::TextFillPrimary,
                        )))
                        .item(VariableSizedWrapGridItem::new(demo_tile(
                            "1×1",
                            ColorRole::CardBackgroundFillSecondary,
                            ColorRole::TextFillPrimary,
                        )))
                        .item(
                            VariableSizedWrapGridItem::new(demo_tile(
                                "2×1 Wide",
                                ColorRole::SubtleFillSecondary,
                                ColorRole::TextFillPrimary,
                            ))
                            .column_span(2),
                        ),
                )
                .child(Divider::horizontal())
                .child(TextBlock::caption(format!(
                    "Viewbox ({:?} / {:?})",
                    self.viewbox_stretch, self.viewbox_direction
                )))
                .child(
                    div().w(px(260.0)).h(px(96.0)).child(
                        Viewbox::new()
                            .id("story-viewbox")
                            .stretch(self.viewbox_stretch)
                            .stretch_direction(self.viewbox_direction)
                            .content_size(size(px(140.0), px(56.0)))
                            .background(ColorRole::LayerFillDefault)
                            .border_brush(ColorRole::ControlStrokeDefault)
                            .border_thickness(px(1.0))
                            .corner_radius(CornerRadiusRole::Control)
                            .child(demo_tile(
                                "Scaled Content",
                                ColorRole::AccentFillDefault,
                                ColorRole::TextOnAccentFillPrimary,
                            )),
                    ),
                ),
        )
        .option(option_choice_group(
            "Viewbox Stretch",
            [
                ("Uniform", Stretch::Uniform, "uniform"),
                ("UniformToFill", Stretch::UniformToFill, "utofill"),
                ("Fill", Stretch::Fill, "fill"),
                ("None", Stretch::None, "none"),
            ]
            .into_iter()
            .map(|(label, stretch, slug)| {
                let entity = entity.clone();
                option_choice_button(
                    SharedString::from(format!("opt-vb-stretch-{slug}")),
                    format!("gallery.layout.opt.vb-{slug}"),
                    label,
                    self.viewbox_stretch == stretch,
                    move |_, cx| {
                        entity.update(cx, |this, cx| {
                            this.viewbox_stretch = stretch;
                            cx.notify();
                        });
                    },
                )
            }),
        ))
        .option(option_choice_group(
            "StretchDirection",
            [
                ("Both", StretchDirection::Both, "both"),
                ("UpOnly", StretchDirection::UpOnly, "up"),
                ("DownOnly", StretchDirection::DownOnly, "down"),
            ]
            .into_iter()
            .map(|(label, dir, slug)| {
                let entity = entity.clone();
                option_choice_button(
                    SharedString::from(format!("opt-vb-dir-{slug}")),
                    format!("gallery.layout.opt.vb-dir-{slug}"),
                    label,
                    self.viewbox_direction == dir,
                    move |_, cx| {
                        entity.update(cx, |this, cx| {
                            this.viewbox_direction = dir;
                            cx.notify();
                        });
                    },
                )
            }),
        ));

        // 7. Border, Card, Divider, Expander, SplitView & Surface
        let containers_example = ControlExample::new(
            "ex-layout-containers",
            "Border, Card, Divider, Expander, SplitView & Surface",
        )
        .description("Core WinUI 3 container surfaces and disclosure controls.")
        .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/expander")
        .source_code(
            "Expander::new(\"info\").title(\"Details\").expanded(open).content(Card::new().child(body));\n\
             SplitView::new(\"nav\").display_mode(SplitViewDisplayMode::Inline).open(true);",
        )
        .preview(
            StackPanel::vertical()
                .spacing(px(12.0))
                .child(
                    WrapPanel::new()
                        .horizontal_spacing(px(10.0))
                        .vertical_spacing(px(10.0))
                        .child(
                            Border::new()
                                .background(ColorRole::LayerFillDefault)
                                .border_color_spec(ColorRole::ControlStrokeDefault)
                                .border_thickness(px(1.0))
                                .corner_radius(CornerRadiusRole::Control)
                                .padding(px(10.0))
                                .child(TextBlock::body("Border container")),
                        )
                        .child(
                            Card::new()
                                .padding(px(10.0))
                                .child(TextBlock::body("Card container")),
                        )
                        .child(
                            Surface::layer()
                                .padding(px(10.0))
                                .child(TextBlock::body("Surface::layer()")),
                        ),
                )
                .child(Divider::horizontal())
                .child(
                    Expander::new("layout-story-expander")
                        .icon(IconName::Layout)
                        .title("Expandable Layout Section")
                        .expanded(self.expander_open)
                        .on_change({
                            let entity = entity.clone();
                            move |open: bool, _, cx| {
                                entity.update(cx, |this, cx| {
                                    this.expander_open = open;
                                    cx.notify();
                                });
                            }
                        })
                        .content(TextBlock::caption(
                            "Hosted inside Layout category alongside SplitView.",
                        )),
                )
                .child(
                    div().w_full().h(px(110.0)).child(
                        SplitView::new("layout-story-splitview")
                            .display_mode(SplitViewDisplayMode::CompactInline)
                            .open(self.split_open)
                            .open_pane_length(px(150.0))
                            .compact_pane_length(px(44.0))
                            .pane(
                                Surface::card().padding(px(8.0)).child(TextBlock::caption("Pane")),
                            )
                            .content(
                                Surface::layer()
                                    .padding(px(10.0))
                                    .child(TextBlock::body("SplitView content area")),
                            ),
                    ),
                ),
        )
        .option(option_checkbox(
            "opt-layout-split-open",
            "gallery.layout.opt.split-open",
            "SplitView IsPaneOpen",
            self.split_open,
            {
                let entity = entity.clone();
                move |checked, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.split_open = checked;
                        cx.notify();
                    });
                }
            },
        ));

        story_examples(
            self.focus_control,
            vec![
                (&["stack-panel"], stack_example),
                (&["grid"], grid_example),
                (&["wrap-panel", "uniform-grid"], wrap_uniform_example),
                (&["canvas", "relative-panel"], canvas_relative_example),
                (
                    &["two-pane-view", "grid-splitter"],
                    twopane_splitter_example,
                ),
                (
                    &["variable-sized-wrap-grid", "viewbox"],
                    vargrid_viewbox_example,
                ),
                (
                    &[
                        "border",
                        "card",
                        "divider",
                        "expander",
                        "split-view",
                        "surface",
                    ],
                    containers_example,
                ),
            ],
        )
    }
}
