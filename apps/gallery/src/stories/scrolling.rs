//! Interactive Gallery story showcasing WinUI 3 Scrolling controls wrapped in
//! [`ControlExample`] cards: `ScrollView` (ZoomMode + zoom slider + snap points),
//! `AnnotatedScrollBar` (section labels + hover detail pill + jump), `ScrollViewer` / `ScrollBar`,
//! `PipsPager`, and `SemanticZoom`.

use gpui::{
    AnyView, App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render,
    ScrollHandle, SharedString, Styled, Window, div, px,
};
use gpui_winui::{
    AnnotatedScrollBar, AnnotatedScrollBarLabel, Border, Button, ColorRole, CornerRadiusRole,
    IconName, PipsPager, ScrollBar, ScrollSnapPoint, ScrollView, ScrollViewer, ScrollbarAxis,
    ScrollbarMode, ScrollingContentOrientation, ScrollingScrollBarVisibility, SemanticZoom,
    SemanticZoomGroup, Slider, SliderEvent, SliderState, StackPanel, TextBlock, ZoomMode,
};

use crate::{
    ControlExample, StoryEntry, StoryMeta,
    stories::helpers::{
        option_checkbox, option_choice_button, option_choice_group, story_examples,
    },
};

/// Metadata and constructor for the Scrolling story.
pub const ENTRY: StoryEntry = StoryEntry {
    meta: StoryMeta {
        id: "scrolling",
        title: "Scrolling",
        category: "Scrolling",
        icon: IconName::Sort,
        description: "ScrollView with ZoomMode and snap points, AnnotatedScrollBar with jump labels, ScrollViewer/ScrollBar, PipsPager, and SemanticZoom.",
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
    let zoom_slider = cx.new(|_| {
        SliderState::new()
            .min(0.5)
            .max(2.5)
            .step(0.1)
            .default_value(1.0)
    });
    cx.new(|cx| {
        cx.subscribe(
            &zoom_slider,
            |this: &mut ScrollingStory, slider, _: &SliderEvent, cx| {
                this.zoom_factor = slider.read(cx).value().end();
                cx.notify();
            },
        )
        .detach();
        ScrollingStory {
            focus_control,
            scroll_view_handle: ScrollHandle::new(),
            zoom_mode: ZoomMode::Enabled,
            zoom_factor: 1.0,
            zoom_slider,
            snap_enabled: true,
            annotated_handle: ScrollHandle::new(),
            annotated_offset: 0.0,
            annotated_section: SharedString::from("A — Actions"),
            viewer_handle: ScrollHandle::new(),
            scrollbar_mode: ScrollbarMode::Hover,
            pips_index: 0,
            semantic_zoomed_in: true,
            semantic_group: SharedString::from("Controls"),
        }
    })
    .into()
}

/// Interactive Scrolling showcase view.
pub struct ScrollingStory {
    focus_control: Option<&'static str>,
    scroll_view_handle: ScrollHandle,
    zoom_mode: ZoomMode,
    zoom_factor: f32,
    zoom_slider: Entity<SliderState>,
    snap_enabled: bool,
    annotated_handle: ScrollHandle,
    annotated_offset: f32,
    annotated_section: SharedString,
    viewer_handle: ScrollHandle,
    scrollbar_mode: ScrollbarMode,
    pips_index: usize,
    semantic_zoomed_in: bool,
    semantic_group: SharedString,
}

impl Render for ScrollingStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity().clone();

        // 1. ScrollView (ZoomMode + zoom slider + snap points)
        let mut sv = ScrollView::new("story-scroll-view")
            .scroll_handle(&self.scroll_view_handle)
            .content_orientation(ScrollingContentOrientation::Vertical)
            .vertical_scroll_bar_visibility(ScrollingScrollBarVisibility::Visible)
            .zoom_mode(self.zoom_mode)
            .zoom_factor(self.zoom_factor)
            .min_zoom_factor(0.5)
            .max_zoom_factor(2.5)
            .accessibility_label("Zoomable ScrollView")
            .accessibility_id("gallery.scrolling.scroll-view")
            .on_zoom_changed({
                let entity = entity.clone();
                move |factor: f32, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.zoom_factor = factor;
                        cx.notify();
                    });
                }
            });
        if self.snap_enabled {
            sv = sv.vertical_snap_point(ScrollSnapPoint::repeated(0.0, 64.0, 0.0, 512.0));
        }
        let sv =
            sv.content_builder(|zoom, _, _| {
                let tile_h = px(56.0 * zoom);
                StackPanel::vertical()
                    .spacing(px(8.0))
                    .children((1..=8).map(|i| {
                        Border::new()
                            .background(ColorRole::CardBackgroundFillSecondary)
                            .border_color_spec(ColorRole::ControlStrokeDefault)
                            .border_thickness(px(1.0))
                            .corner_radius(CornerRadiusRole::Control)
                            .padding(px(10.0))
                            .child(div().h(tile_h).flex().items_center().child(
                                TextBlock::body_strong(format!(
                                    "Snap Card #{i} · Zoom {:.0}%",
                                    zoom * 100.0
                                )),
                            ))
                    }))
                    .into_any_element()
            });

        let scroll_view_example = ControlExample::new(
            "ex-scroll-view",
            "ScrollView (ZoomMode, ZoomFactor & Snap Points)",
        )
        .description("Modern WinUI 3 scrolling viewport with live ZoomFactor control (Ctrl+Wheel / Ctrl+/- / slider) and repeated scroll snap points.")
        .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/scrollview")
        .source_code(
            "ScrollView::new(\"viewport\")\n\
             \x20   .zoom_mode(ZoomMode::Enabled)\n\
             \x20   .zoom_factor(zoom)\n\
             \x20   .vertical_snap_point(ScrollSnapPoint::repeated(0.0, 64.0, 0.0, 512.0));",
        )
        .preview(
            StackPanel::vertical()
                .spacing(px(10.0))
                .child(div().w_full().h(px(210.0)).child(sv))
                .child(TextBlock::caption(format!(
                    "ZoomMode: {:?} · ZoomFactor: {:.2}x · Snap points: {}",
                    self.zoom_mode, self.zoom_factor, self.snap_enabled
                ))),
        )
        .option(option_checkbox(
            "opt-sv-zoom-mode",
            "gallery.scrolling.opt.zoom-mode",
            "ZoomMode::Enabled",
            self.zoom_mode == ZoomMode::Enabled,
            {
                let entity = entity.clone();
                move |checked, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.zoom_mode = if checked {
                            ZoomMode::Enabled
                        } else {
                            ZoomMode::Disabled
                        };
                        cx.notify();
                    });
                }
            },
        ))
        .option(
            Slider::new("opt-sv-zoom-slider", &self.zoom_slider)
                .header(format!("ZoomFactor ({:.2}x)", self.zoom_factor))
                .disabled(self.zoom_mode == ZoomMode::Disabled)
                .accessibility_id("gallery.scrolling.opt.zoom-slider"),
        )
        .option(option_checkbox(
            "opt-sv-snap",
            "gallery.scrolling.opt.snap",
            "Repeated 64px snap points",
            self.snap_enabled,
            {
                let entity = entity.clone();
                move |checked, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.snap_enabled = checked;
                        cx.notify();
                    });
                }
            },
        ));

        // 2. AnnotatedScrollBar
        let sections = [
            ("A", "A — Actions", 0.0f32),
            ("C", "C — Collections", 160.0),
            ("L", "L — Layout", 320.0),
            ("M", "M — Media & Motion", 480.0),
            ("N", "N — Navigation", 640.0),
            ("S", "S — Scrolling & Status", 800.0),
        ];
        let annotated_example = ControlExample::new(
            "ex-annotated-scrollbar",
            "AnnotatedScrollBar (Section Labels & Jump)",
        )
        .description("Vertical index rail displaying section markers, hover detail pill, and instant offset jump.")
        .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/annotatedscrollbar")
        .source_code(
            "AnnotatedScrollBar::new(\"index\")\n\
             \x20   .labels([AnnotatedScrollBarLabel::new(\"A\", 0.0), AnnotatedScrollBarLabel::new(\"M\", 480.0)])\n\
             \x20   .scrollable_height(960.0)\n\
             \x20   .on_scroll_requested(|offset, _, _| { /* jump */ });",
        )
        .preview(
            StackPanel::vertical()
                .spacing(px(10.0))
                .child(
                    div()
                        .w_full()
                        .h(px(200.0))
                        .flex()
                        .items_stretch()
                        .gap(px(10.0))
                        .child(
                            div().flex_1().min_w_0().child(
                                ScrollViewer::new("story-annotated-content")
                                    .scroll_handle(&self.annotated_handle)
                                    .child(StackPanel::vertical().spacing(px(8.0)).children(
                                        sections.iter().map(|(_, title, offset)| {
                                            Border::new()
                                                .background(ColorRole::CardBackgroundFillSecondary)
                                                .border_color_spec(ColorRole::ControlStrokeDefault)
                                                .border_thickness(px(1.0))
                                                .corner_radius(CornerRadiusRole::Control)
                                                .padding(px(12.0))
                                                .child(
                                                    StackPanel::vertical()
                                                        .spacing(px(4.0))
                                                        .child(TextBlock::body_strong(*title))
                                                        .child(TextBlock::caption(format!(
                                                            "Anchor offset: {offset:.0} epx"
                                                        ))),
                                                )
                                        }),
                                    )),
                            ),
                        )
                        .child(
                            AnnotatedScrollBar::new("story-annotated-rail")
                                .scroll_handle(&self.annotated_handle)
                                .current_offset(self.annotated_offset)
                                .scrollable_height(960.0)
                                .labels(
                                    sections
                                        .iter()
                                        .map(|(short, _, off)| AnnotatedScrollBarLabel::new(*short, *off)),
                                )
                                .detail_label_formatter(|offset, label| {
                                    if let Some(lbl) = label {
                                        SharedString::from(format!("{} ({:.0}px)", lbl.content, offset))
                                    } else {
                                        SharedString::from(format!("Offset {:.0}px", offset))
                                    }
                                })
                                .accessibility_label("Sections AnnotatedScrollBar")
                                .accessibility_id("gallery.scrolling.annotated-bar")
                                .on_scroll_requested({
                                    let entity = entity.clone();
                                    move |offset: f32, _, cx| {
                                        entity.update(cx, |this, cx| {
                                            this.annotated_offset = offset;
                                            this.annotated_section = SharedString::from(format!(
                                                "Jumped to {:.0} epx",
                                                offset
                                            ));
                                            cx.notify();
                                        });
                                    }
                                }),
                        ),
                )
                .child(TextBlock::caption(format!(
                    "Active jump: {} (offset {:.0}px)",
                    self.annotated_section, self.annotated_offset
                ))),
        )
        .option(option_choice_group(
            "Jump to Section",
            sections.iter().take(4).map(|(short, title, offset)| {
                let entity = entity.clone();
                let title = *title;
                let offset = *offset;
                option_choice_button(
                    SharedString::from(format!("opt-ann-jump-{short}")),
                    format!("gallery.scrolling.opt.ann-{short}"),
                    *short,
                    (self.annotated_offset - offset).abs() < 40.0,
                    move |_, cx| {
                        entity.update(cx, |this, cx| {
                            this.annotated_offset = offset;
                            this.annotated_section = SharedString::new_static(title);
                            cx.notify();
                        });
                    },
                )
            }),
        ));

        // 3. ScrollViewer & ScrollBar
        let viewer_example = ControlExample::new("ex-scroll-viewer", "ScrollViewer & ScrollBar")
            .description("Classic scrollable container with Fluent thin-to-expanded overlay ScrollBar.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/scroll-controls")
            .source_code(
                "ScrollViewer::new(\"list\")\n\
                 \x20   .mode(ScrollbarMode::AutoHide)\n\
                 \x20   .scroll_handle(&handle)\n\
                 \x20   .child(content);",
            )
            .preview(
                div()
                    .w_full()
                    .h(px(150.0))
                    .relative()
                    .child(
                        ScrollViewer::new("story-scroll-viewer")
                            .axis(ScrollbarAxis::Vertical)
                            .mode(self.scrollbar_mode)
                            .scroll_handle(&self.viewer_handle)
                            .accessibility_label("Showcase ScrollViewer")
                            .accessibility_id("gallery.scrolling.scroll-viewer")
                            .child(StackPanel::vertical().spacing(px(6.0)).children((1..=12).map(
                                |row| {
                                    TextBlock::body(format!(
                                        "Scrollable row #{row} — hover the right edge to expand the Fluent ScrollBar thumb."
                                    ))
                                },
                            ))),
                    )
                    .child(
                        ScrollBar::vertical(&self.viewer_handle)
                            .id("story-standalone-scrollbar")
                            .mode(self.scrollbar_mode),
                    ),
            )
            .option(option_choice_group(
                "ScrollbarMode",
                [
                    ("Hover", ScrollbarMode::Hover, "hover"),
                    ("Scrolling", ScrollbarMode::Scrolling, "scrolling"),
                    ("Always", ScrollbarMode::Always, "always"),
                ]
                .into_iter()
                .map(|(label, mode, slug)| {
                    let entity = entity.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-sb-mode-{slug}")),
                        format!("gallery.scrolling.opt.sb-{slug}"),
                        label,
                        self.scrollbar_mode == mode,
                        move |_, cx| {
                            entity.update(cx, |this, cx| {
                                this.scrollbar_mode = mode;
                                cx.notify();
                            });
                        },
                    )
                }),
            ));

        // 4. PipsPager & SemanticZoom
        let pager_zoom_example = ControlExample::new("ex-pips-semantic", "PipsPager & SemanticZoom")
            .description("Compact dot pagination paired with a ZoomedIn / ZoomedOut SemanticZoom navigator.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/pipspager")
            .source_code(
                "PipsPager::new(\"pager\", 6).selected_page_index(page).show_navigation_buttons(true);\n\
                 SemanticZoom::new(\"zoom\").is_zoomed_in_view_active(zoomed_in).groups(groups);",
            )
            .preview(
                StackPanel::vertical()
                    .spacing(px(14.0))
                    .child(
                        StackPanel::horizontal()
                            .spacing(px(12.0))
                            .child(
                                PipsPager::new("scrolling-story-pips", 6)
                                    .selected_page_index(self.pips_index)
                                    .max_visible_pips(5)
                                    .show_navigation_buttons(true)
                                    .accessibility_id("gallery.scrolling.pips")
                                    .on_selected_index_changed(cx.listener(
                                        |this, idx: &usize, _, cx| {
                                            this.pips_index = *idx;
                                            cx.notify();
                                        },
                                    )),
                            )
                            .child(TextBlock::caption(format!(
                                "Page {} of 6",
                                self.pips_index + 1
                            ))),
                    )
                    .child(
                        SemanticZoom::new("scrolling-story-semantic-zoom")
                            .header_title(self.semantic_group.clone())
                            .is_zoomed_in_view_active(self.semantic_zoomed_in)
                            .accessibility_id("gallery.scrolling.semantic-zoom")
                            .groups([
                                SemanticZoomGroup::new("Controls", "Controls"),
                                SemanticZoomGroup::new("Layout", "Layout"),
                                SemanticZoomGroup::new("Scrolling", "Scrolling"),
                            ])
                            .zoomed_in_view(
                                Border::new()
                                    .background(ColorRole::LayerFillDefault)
                                    .border_color_spec(ColorRole::ControlStrokeDefault)
                                    .border_thickness(px(1.0))
                                    .corner_radius(CornerRadiusRole::Control)
                                    .padding(px(10.0))
                                    .child(TextBlock::body(format!(
                                        "Viewing group: {}",
                                        self.semantic_group
                                    ))),
                            )
                            .on_view_change_completed(cx.listener(
                                |this, zoomed_in: &bool, _, cx| {
                                    this.semantic_zoomed_in = *zoomed_in;
                                    cx.notify();
                                },
                            ))
                            .on_jump_to_group(cx.listener(|this, g: &SharedString, _, cx| {
                                this.semantic_group = g.clone();
                                this.semantic_zoomed_in = true;
                                cx.notify();
                            })),
                    ),
            )
            .option(
                Button::new("opt-scroll-sz-toggle")
                    .accent()
                    .label(if self.semantic_zoomed_in {
                        "Zoom Out"
                    } else {
                        "Zoom In"
                    })
                    .accessibility_id("gallery.scrolling.opt.sz-toggle")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.semantic_zoomed_in = !this.semantic_zoomed_in;
                        cx.notify();
                    })),
            );

        story_examples(
            self.focus_control,
            vec![
                (&["scroll-view"], scroll_view_example),
                (&["annotated-scroll-bar"], annotated_example),
                (&["scroll-viewer", "scroll-bar"], viewer_example),
                (&["pips-pager", "semantic-zoom"], pager_zoom_example),
            ],
        )
    }
}
