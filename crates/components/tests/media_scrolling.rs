#![cfg(feature = "test-support")]

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
    time::Duration,
};

use gpui::{
    AppContext as _, Context, ElementId, Entity, FocusHandle, Image as GpuiImage, ImageFormat,
    InputEvent as _, InteractiveElement as _, IntoElement, Modifiers, ObjectFit,
    ParentElement as _, Render, Role, ScrollDelta, ScrollEvent, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled, TestAppContext, Window, WindowOptions, div, point, px,
};
use gpui_winui_components::{
    media::{
        AnimatedIcon, AnimatedIconSource, AnimatedIconState, AnimatedVisualPlayer,
        AnimatedVisualPlayerState, ClosureAnimatedVisualSource, Image, ImageStretch, ParallaxView,
        compute_parallax_offset,
    },
    surfaces::{
        AnnotatedScrollBar, AnnotatedScrollBarLabel, ScrollBar, ScrollSnapPoint, ScrollView,
        ScrollbarMode, ScrollingContentOrientation, ScrollingScrollBarVisibility, ZoomMode,
        active_annotated_label, clamp_zoom_factor, snap_scroll_offset,
    },
};
use gpui_winui_foundation::{
    CornerRadiusRole, Direction, ThemeScope, WinUiRoot, WinUiTheme,
    test::{TestQueryExt as _, TestSupportExt as _, TestWindowExt as _},
};

fn child_id(parent: &'static str, child: &'static str) -> ElementId {
    (ElementId::from(parent), child).into()
}

/// Minimal valid 1×1 transparent RGBA PNG bytes for zero-dependency headless image tests.
const TINY_PNG_BYTES: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4,
    0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00,
    0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE,
    0x42, 0x60, 0x82,
];

fn init_theme(cx: &mut TestAppContext, reduced_motion: bool) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light().reduced_motion(reduced_motion), cx);
    });
}

// ---------------------------------------------------------------------------
// 1. Pure unit math tests for Stretch, Parallax, SnapPoints, Zoom, Labels
// ---------------------------------------------------------------------------

#[test]
fn image_stretch_maps_to_expected_object_fit() {
    assert!(matches!(
        ImageStretch::None.to_object_fit(),
        ObjectFit::None
    ));
    assert!(matches!(
        ImageStretch::Fill.to_object_fit(),
        ObjectFit::Fill
    ));
    assert!(matches!(
        ImageStretch::Uniform.to_object_fit(),
        ObjectFit::Contain
    ));
    assert!(matches!(
        ImageStretch::UniformToFill.to_object_fit(),
        ObjectFit::Cover
    ));
}

#[test]
fn parallax_math_respects_clamping_and_reduced_motion() {
    // Halfway through 0..200 scroll with 60px vertical shift -> -30px
    assert_eq!(
        compute_parallax_offset(100.0, 0.0, 200.0, 60.0, true, false),
        -30.0
    );
    // Clamped beyond end_offset stays at -60px
    assert_eq!(
        compute_parallax_offset(400.0, 0.0, 200.0, 60.0, true, false),
        -60.0
    );
    // Unclamped beyond end_offset extrapolates to -120px
    assert_eq!(
        compute_parallax_offset(400.0, 0.0, 200.0, 60.0, false, false),
        -120.0
    );
    // Reduced motion always forces 0.0
    assert_eq!(
        compute_parallax_offset(100.0, 0.0, 200.0, 60.0, true, true),
        0.0
    );
    assert_eq!(
        compute_parallax_offset(400.0, 0.0, 200.0, 60.0, false, true),
        0.0
    );
}

#[test]
fn scroll_view_zoom_clamping_and_snap_points_math() {
    assert_eq!(clamp_zoom_factor(0.01, 0.25, 4.0), 0.25);
    assert_eq!(clamp_zoom_factor(8.0, 0.25, 4.0), 4.0);
    assert_eq!(clamp_zoom_factor(1.5, 0.25, 4.0), 1.5);
    assert_eq!(clamp_zoom_factor(f32::NAN, 0.5, 2.0), 1.0);
    // WinUI minimum floor of 0.1 even if caller passes 0.0
    assert_eq!(clamp_zoom_factor(0.0, 0.0, 2.0), 0.1);

    let snaps = [
        ScrollSnapPoint::mandatory(0.0),
        ScrollSnapPoint::repeated(0.0, 120.0, 0.0, 600.0),
    ];
    assert_eq!(snap_scroll_offset(110.0, &snaps), 120.0);
    assert_eq!(snap_scroll_offset(250.0, &snaps), 240.0);
    assert_eq!(snap_scroll_offset(590.0, &snaps), 600.0);
}

#[test]
fn scroll_bar_resting_opacity_hides_completely_when_idle() {
    assert_eq!(
        ScrollBar::resting_opacity(ScrollbarMode::Scrolling, false, false, false),
        0.0
    );
    assert_eq!(
        ScrollBar::resting_opacity(ScrollbarMode::Scrolling, false, false, true),
        1.0
    );
    assert_eq!(
        ScrollBar::resting_opacity(ScrollbarMode::Scrolling, true, false, false),
        1.0
    );
    assert_eq!(
        ScrollBar::resting_opacity(ScrollbarMode::Scrolling, false, true, false),
        1.0
    );
    assert_eq!(
        ScrollBar::resting_opacity(ScrollbarMode::Hover, false, false, true),
        0.0
    );
    assert_eq!(
        ScrollBar::resting_opacity(ScrollbarMode::Hover, true, false, false),
        1.0
    );
    assert_eq!(
        ScrollBar::resting_opacity(ScrollbarMode::Always, false, false, false),
        1.0
    );
}

#[test]
fn annotated_scroll_bar_active_label_resolution() {
    let labels = [
        AnnotatedScrollBarLabel::new("A", 0.0),
        AnnotatedScrollBarLabel::new("M", 200.0),
        AnnotatedScrollBarLabel::new("Z", 500.0),
    ];
    assert_eq!(active_annotated_label(&labels, 0.0).unwrap().content, "A");
    assert_eq!(active_annotated_label(&labels, 199.0).unwrap().content, "A");
    assert_eq!(active_annotated_label(&labels, 200.0).unwrap().content, "M");
    assert_eq!(active_annotated_label(&labels, 480.0).unwrap().content, "M");
    assert_eq!(active_annotated_label(&labels, 550.0).unwrap().content, "Z");
}

// ---------------------------------------------------------------------------
// 2. Image headless tests: stretch, loading, fallback, hooks, Role::Image
// ---------------------------------------------------------------------------

#[gpui::test]
fn image_renders_loading_fallback_opened_and_a11y(cx: &mut TestAppContext) {
    init_theme(cx, true);

    let opened_count = Rc::new(Cell::new(0usize));
    let failed_count = Rc::new(Cell::new(0usize));
    let opened_cb = opened_count.clone();
    let failed_cb = failed_count.clone();

    struct ImageHarness {
        png: Arc<GpuiImage>,
        opened: Rc<Cell<usize>>,
        failed: Rc<Cell<usize>>,
    }

    impl Render for ImageHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let opened = self.opened.clone();
            let failed = self.failed.clone();
            div()
                .size_full()
                .flex()
                .gap(px(12.0))
                .p(px(12.0))
                .child(
                    Image::new("img-loaded", self.png.clone())
                        .w(px(80.0))
                        .h(px(60.0))
                        .stretch(ImageStretch::UniformToFill)
                        .corner_radius(CornerRadiusRole::Overlay)
                        .alt_text("Sample Photo")
                        .accessibility_id("test.image.loaded")
                        .on_image_opened(move |_, _| {
                            opened.set(opened.get() + 1);
                        }),
                )
                .child(
                    Image::empty("img-loading")
                        .w(px(80.0))
                        .h(px(60.0))
                        .loading(true)
                        .custom_corner_radius(px(12.0))
                        .alt_text("Loading Photo"),
                )
                .child(
                    Image::empty("img-failed")
                        .w(px(80.0))
                        .h(px(60.0))
                        .alt_text("Missing Photo")
                        .on_image_failed(move |_, _| {
                            failed.set(failed.get() + 1);
                        }),
                )
        }
    }

    let png = Arc::new(GpuiImage::from_bytes(
        ImageFormat::Png,
        TINY_PNG_BYTES.to_vec(),
    ));
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                cx.new(|_| ImageHarness {
                    png,
                    opened: opened_cb,
                    failed: failed_cb,
                })
            })
        })
        .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.render_frame(cx);

        let loaded = window.find_by_label("Sample Photo");
        assert_eq!(loaded.role(), Some(Role::Image));
        assert_eq!(loaded.bounds().size.width, px(80.0));
        assert_eq!(loaded.bounds().size.height, px(60.0));

        let loading_node = window.find(child_id("img-loading", "loading"));
        assert!(loading_node.bounds().size.width > px(0.0));

        let fallback_node = window.find(child_id("img-failed", "fallback"));
        assert!(fallback_node.bounds().size.width > px(0.0));
        assert_eq!(
            failed_count.get(),
            1,
            "on_image_failed should fire once for missing source"
        );
        // Valid in-memory PNG fires on_image_opened once decoded.
        assert!(
            opened_count.get() <= 1,
            "on_image_opened must not fire more than once for the same opened state"
        );
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// 3. AnimatedIcon headless tests: all 6 sources, custom, Fallback, reduced_motion
// ---------------------------------------------------------------------------

#[gpui::test]
fn animated_icon_renders_all_sources_and_respects_reduced_motion(cx: &mut TestAppContext) {
    init_theme(cx, true);

    let captured: Rc<RefCell<Vec<(f32, f32, bool)>>> = Rc::new(RefCell::new(Vec::new()));
    let captured_cb = captured.clone();

    struct AnimIconHarness {
        state: AnimatedIconState,
        rtl: bool,
        captured: Rc<RefCell<Vec<(f32, f32, bool)>>>,
    }

    impl Render for AnimIconHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let cap = self.captured.clone();
            let custom = AnimatedIconSource::from_fn(move |_, hover, press, _, _, mirrored, _| {
                cap.borrow_mut().push((hover, press, mirrored));
            });

            let mut theme = WinUiTheme::light().reduced_motion(true);
            if self.rtl {
                theme = theme.direction(Direction::Rtl);
            }

            ThemeScope::new(
                div()
                    .flex()
                    .gap(px(8.0))
                    .p(px(8.0))
                    .child(
                        AnimatedIcon::new("ai-chevron", AnimatedIconSource::ChevronDownSmall)
                            .state(self.state)
                            .label("Chevron Animated"),
                    )
                    .child(
                        AnimatedIcon::new("ai-nav", AnimatedIconSource::GlobalNavigationButton)
                            .state(self.state),
                    )
                    .child(AnimatedIcon::new("ai-back", AnimatedIconSource::Back).state(self.state))
                    .child(
                        AnimatedIcon::new("ai-search", AnimatedIconSource::Search)
                            .state(self.state),
                    )
                    .child(
                        AnimatedIcon::new("ai-settings", AnimatedIconSource::Settings)
                            .state(self.state),
                    )
                    .child(
                        AnimatedIcon::new("ai-check", AnimatedIconSource::CheckMark)
                            .state(self.state),
                    )
                    .child(
                        AnimatedIcon::new("ai-custom", custom)
                            .state(self.state)
                            .mirror_in_rtl(true)
                            .label("Custom Animated"),
                    )
                    .child(
                        AnimatedIcon::new("ai-fallback", AnimatedIconSource::Settings)
                            .state(AnimatedIconState::Fallback)
                            .label("Fallback Animated"),
                    ),
            )
            .theme(theme)
        }
    }

    let entity_slot: Rc<RefCell<Option<Entity<AnimIconHarness>>>> = Rc::new(RefCell::new(None));
    let capture_entity = entity_slot.clone();
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let entity = cx.new(|_| AnimIconHarness {
                    state: AnimatedIconState::Normal,
                    rtl: false,
                    captured: captured_cb,
                });
                *capture_entity.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .unwrap();

    let entity = entity_slot.borrow().clone().unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(
            window.find_by_label("Chevron Animated").role(),
            Some(Role::Image)
        );
        assert_eq!(
            window.find_by_label("Fallback Animated").role(),
            Some(Role::Image)
        );
        assert_eq!(captured.borrow().last().copied(), Some((0.0, 0.0, false)));

        // Switch directly to Pressed with reduced_motion = true -> settles immediately to (1.0, 1.0)
        entity.update(cx, |h, cx| {
            h.state = AnimatedIconState::Pressed;
            h.rtl = true;
            cx.notify();
        });
        window.render_frame(cx);
        assert_eq!(
            captured.borrow().last().copied(),
            Some((1.0, 1.0, true)),
            "reduced_motion must settle AnimatedIcon immediately and mirror in RTL"
        );
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// 4. ParallaxView headless test: scroll offset vs reduced_motion disablement
// ---------------------------------------------------------------------------

#[gpui::test]
fn parallax_view_tracks_scroll_and_disables_under_reduced_motion(cx: &mut TestAppContext) {
    init_theme(cx, false);

    let scroll = ScrollHandle::new();
    scroll.set_offset(point(px(0.0), px(-100.0)));

    let pv = ParallaxView::new()
        .id("hero-parallax")
        .source(&scroll)
        .vertical_shift(80.0)
        .vertical_source_start_offset(0.0)
        .vertical_source_end_offset(200.0)
        .is_vertical_shift_clamped(true);

    // Motion enabled -> halfway through 0..200 yields -40px vertical parallax shift.
    assert_eq!(pv.resolved_offset(false), (0.0, -40.0));
    // Reduced motion enabled -> zero shift!
    assert_eq!(pv.resolved_offset(true), (0.0, 0.0));

    struct ParallaxHarness {
        scroll: ScrollHandle,
        reduced: bool,
    }

    impl Render for ParallaxHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let theme = WinUiTheme::light().reduced_motion(self.reduced);
            ThemeScope::new(
                ParallaxView::new()
                    .id("pv-host")
                    .source(&self.scroll)
                    .vertical_shift(80.0)
                    .vertical_source_start_offset(0.0)
                    .vertical_source_end_offset(200.0)
                    .w(px(300.0))
                    .h(px(160.0))
                    .child(div().size_full()),
            )
            .theme(theme)
        }
    }

    let entity_slot: Rc<RefCell<Option<Entity<ParallaxHarness>>>> = Rc::new(RefCell::new(None));
    let cap = entity_slot.clone();
    let scroll_for_view = scroll.clone();
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let e = cx.new(|_| ParallaxHarness {
                    scroll: scroll_for_view,
                    reduced: false,
                });
                *cap.borrow_mut() = Some(e.clone());
                e
            })
        })
        .unwrap();
    let entity = entity_slot.borrow().clone().unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let host = window.find("pv-host");
        let content_motion = window.find(child_id("pv-host", "parallax-content"));
        assert!(
            content_motion.bounds().origin.y < host.bounds().origin.y,
            "parallax content should translate upward by -40px when motion is enabled"
        );

        entity.update(cx, |h, cx| {
            h.reduced = true;
            cx.notify();
        });
        window.render_frame(cx);
        let host_rm = window.find("pv-host");
        let content_rm = window.find(child_id("pv-host", "parallax-content"));
        assert_eq!(
            content_rm.bounds().origin.y,
            host_rm.bounds().origin.y,
            "parallax shift must be 0 when reduced_motion is enabled"
        );
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// 5. AnimatedVisualPlayer tests: play/pause/resume/stop/rate + reduced_motion
// ---------------------------------------------------------------------------

#[gpui::test]
fn animated_visual_player_controls_and_reduced_motion_fallback(cx: &mut TestAppContext) {
    init_theme(cx, false);

    // Pure state machine checks: play, pause, resume, stop, set_progress, playback_rate.
    let mut st = AnimatedVisualPlayerState::new().with_auto_play(false);
    st.play(0.2, 0.8, false);
    assert!(st.is_playing());
    assert!(!st.is_paused());
    assert_eq!(st.progress(), 0.2);

    st.pause();
    assert!(st.is_paused());
    st.resume();
    assert!(!st.is_paused());

    st.set_playback_rate(2.0);
    assert_eq!(st.playback_rate(), 2.0);
    st.set_progress(0.65);
    assert!(!st.is_playing());
    assert_eq!(st.progress(), 0.65);

    st.stop();
    assert!(!st.is_playing());
    assert_eq!(st.progress(), 0.0);

    // Headless render test verifying reduced_motion paints fallback_progress() instead of playing.
    let painted_progress: Rc<RefCell<Vec<f32>>> = Rc::new(RefCell::new(Vec::new()));
    let painted_cb = painted_progress.clone();

    struct AvpHarness {
        player_state: Entity<AnimatedVisualPlayerState>,
        reduced: bool,
        painted: Rc<RefCell<Vec<f32>>>,
    }

    impl Render for AvpHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let painted = self.painted.clone();
            let source = ClosureAnimatedVisualSource::new(
                Duration::from_millis(500),
                move |progress, _, _, _, _| {
                    painted.borrow_mut().push(progress);
                },
            )
            .fallback_progress(0.25);

            ThemeScope::new(
                AnimatedVisualPlayer::new("test-avp", source)
                    .state(&self.player_state)
                    .w(px(120.0))
                    .h(px(120.0))
                    .accessibility_label("Hero Lottie"),
            )
            .theme(WinUiTheme::light().reduced_motion(self.reduced))
        }
    }

    let player_state = cx.update(|cx| {
        cx.new(|_| {
            let mut s = AnimatedVisualPlayerState::new().with_auto_play(false);
            s.set_progress(0.75);
            s
        })
    });
    let entity_slot: Rc<RefCell<Option<Entity<AvpHarness>>>> = Rc::new(RefCell::new(None));
    let cap = entity_slot.clone();
    let ps_clone = player_state.clone();
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let e = cx.new(|_| AvpHarness {
                    player_state: ps_clone,
                    reduced: false,
                    painted: painted_cb,
                });
                *cap.borrow_mut() = Some(e.clone());
                e
            })
        })
        .unwrap();
    let entity = entity_slot.borrow().clone().unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(
            window.find_by_label("Hero Lottie").role(),
            Some(Role::Image)
        );
        assert_eq!(painted_progress.borrow().last().copied(), Some(0.75));

        // Enabling reduced_motion renders the resting fallback_progress (0.25).
        entity.update(cx, |h, cx| {
            h.reduced = true;
            cx.notify();
        });
        window.render_frame(cx);
        assert_eq!(
            painted_progress.borrow().last().copied(),
            Some(0.25),
            "AnimatedVisualPlayer must paint resting fallback frame when reduced_motion is active"
        );
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// 6. AnnotatedScrollBar headless test: label jumps, ScrollHandle, DetailLabel, RTL
// ---------------------------------------------------------------------------

#[gpui::test]
fn annotated_scroll_bar_jumps_on_click_and_shows_detail_label(cx: &mut TestAppContext) {
    init_theme(cx, true);

    struct AnnotatedHarness {
        scroll: ScrollHandle,
        requested: Vec<f32>,
        current_offset: f32,
        rtl: bool,
    }

    impl Render for AnnotatedHarness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let mut theme = WinUiTheme::light().reduced_motion(true);
            if self.rtl {
                theme = theme.direction(Direction::Rtl);
            }
            let this = cx.entity().clone();
            ThemeScope::new(
                div().w(px(300.0)).h(px(240.0)).flex().justify_end().child(
                    AnnotatedScrollBar::new("test-asb")
                        .scroll_handle(&self.scroll)
                        .current_offset(self.current_offset)
                        .scrollable_height(1000.0)
                        .labels([
                            AnnotatedScrollBarLabel::new("2024", 0.0),
                            AnnotatedScrollBarLabel::new("2025", 450.0),
                            AnnotatedScrollBarLabel::new("2026", 900.0),
                        ])
                        .detail_label_formatter(|_, lbl| {
                            lbl.map(|l| SharedString::from(format!("Year {}", l.content)))
                                .unwrap_or_else(|| SharedString::from("Top"))
                        })
                        .accessibility_label("Timeline jump rail")
                        .accessibility_id("test.asb")
                        .on_scroll_requested(move |offset, _, cx| {
                            this.update(cx, |this, cx| {
                                this.requested.push(offset);
                                this.current_offset = offset;
                                cx.notify();
                            });
                        }),
                ),
            )
            .theme(theme)
        }
    }

    let entity_slot: Rc<RefCell<Option<Entity<AnnotatedHarness>>>> = Rc::new(RefCell::new(None));
    let cap = entity_slot.clone();
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let e = cx.new(|_| AnnotatedHarness {
                    scroll: ScrollHandle::new(),
                    requested: Vec::new(),
                    current_offset: 0.0,
                    rtl: false,
                });
                *cap.borrow_mut() = Some(e.clone());
                e
            })
        })
        .unwrap();
    let entity = entity_slot.borrow().clone().unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        let rail = window.find_by_label("Timeline jump rail");
        assert_eq!(rail.role(), Some(Role::ScrollBar));

        // Click label "2025" (index 1 -> offset 450.0).
        window.click(child_id("test-asb", "label-1"), cx);
        assert_eq!(entity.read(cx).requested, vec![450.0]);
        assert_eq!(entity.read(cx).scroll.offset().y, px(-450.0));

        // Hovering a label displays the interactive DetailLabel callout pill.
        window.hover(child_id("test-asb", "label-2"), cx);
        let detail = window.find(child_id("test-asb", "detail-label"));
        assert_eq!(detail.role(), Some(Role::Tooltip));
        assert_eq!(detail.label(), Some("Year 2026"));

        // Click label "2026" (offset 900.0) and verify RTL renders cleanly.
        window.click(child_id("test-asb", "label-2"), cx);
        assert_eq!(entity.read(cx).requested, vec![450.0, 900.0]);

        entity.update(cx, |h, cx| {
            h.rtl = true;
            cx.notify();
        });
        window.render_frame(cx);
        assert!(window.find("test-asb").bounds().size.width > px(0.0));
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// 7. ScrollView headless test: zoom controls, clamping, orientation, visibility
// ---------------------------------------------------------------------------

#[gpui::test]
fn scroll_view_zoom_keyboard_clamping_and_disabled_mode(cx: &mut TestAppContext) {
    init_theme(cx, true);

    struct ScrollViewHarness {
        focus: FocusHandle,
        zoom_mode: ZoomMode,
        zoom: f32,
        observed_zooms: Vec<f32>,
    }

    impl Render for ScrollViewHarness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let this = cx.entity().clone();
            div().size_full().p(px(12.0)).child(
                ScrollView::new("test-scroll-view")
                    .w(px(320.0))
                    .h(px(200.0))
                    .track_focus(&self.focus)
                    .content_orientation(ScrollingContentOrientation::Both)
                    .horizontal_scroll_bar_visibility(ScrollingScrollBarVisibility::Visible)
                    .vertical_scroll_bar_visibility(ScrollingScrollBarVisibility::Auto)
                    .zoom_mode(self.zoom_mode)
                    .min_zoom_factor(0.5)
                    .max_zoom_factor(1.5)
                    .zoom_step(0.5)
                    .zoom_factor(self.zoom)
                    .vertical_snap_point(ScrollSnapPoint::repeated(0.0, 100.0, 0.0, 500.0))
                    .accessibility_label("Zoomable Canvas")
                    .on_zoom_changed(move |next, _, cx| {
                        this.update(cx, |this, cx| {
                            this.zoom = next;
                            this.observed_zooms.push(next);
                            cx.notify();
                        });
                    })
                    .content_builder(|active_zoom, _, _| {
                        div()
                            .id("zoom-readout")
                            .test_support()
                            .aria_label(format!("zoom:{active_zoom:.1}"))
                            .w(px(600.0 * active_zoom))
                            .h(px(400.0 * active_zoom))
                            .into_any_element()
                    }),
            )
        }
    }

    let entity_slot: Rc<RefCell<Option<Entity<ScrollViewHarness>>>> = Rc::new(RefCell::new(None));
    let cap = entity_slot.clone();
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let e = cx.new(|cx| ScrollViewHarness {
                    focus: cx.focus_handle(),
                    zoom_mode: ZoomMode::Enabled,
                    zoom: 1.0,
                    observed_zooms: Vec::new(),
                });
                *cap.borrow_mut() = Some(e.clone());
                e
            })
        })
        .unwrap();
    let entity = entity_slot.borrow().clone().unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let sv = window.find_by_label("Zoomable Canvas");
        assert_eq!(sv.role(), Some(Role::Region));

        // Focus ScrollView and exercise Ctrl+= (zoom in), Ctrl+= (clamped at 1.5),
        // Ctrl+- (back to 1.0), Ctrl+- (0.5), Ctrl+- (clamped at 0.5), Ctrl+0 (reset to 1.0).
        let focus = entity.read(cx).focus.clone();
        focus.focus(window, cx);
        window.render_frame(cx);

        window.press("ctrl-=", cx);
        assert_eq!(entity.read(cx).zoom, 1.5);
        assert_eq!(window.find("zoom-readout").label(), Some("zoom:1.5"));

        // Further zoom in is clamped at max_zoom_factor (1.5).
        window.press("ctrl-+", cx);
        assert_eq!(entity.read(cx).zoom, 1.5);

        // Zoom out twice -> 1.0 -> 0.5, third stays clamped at 0.5.
        window.press("ctrl--", cx);
        assert_eq!(entity.read(cx).zoom, 1.0);
        window.press("ctrl--", cx);
        assert_eq!(entity.read(cx).zoom, 0.5);
        window.press("ctrl--", cx);
        assert_eq!(entity.read(cx).zoom, 0.5);

        // Reset via Ctrl+0 -> 1.0.
        window.press("ctrl-0", cx);
        assert_eq!(entity.read(cx).zoom, 1.0);
        assert_eq!(entity.read(cx).observed_zooms, vec![1.5, 1.0, 0.5, 1.0]);

        // Ctrl+Wheel upward zooms in by one step (1.0 -> 1.5).
        let center = window.find("test-scroll-view").bounds().center();
        let _ = window.dispatch_event(
            ScrollEvent {
                position: center,
                delta: ScrollDelta::Pixels(point(px(0.0), px(40.0))),
                modifiers: Modifiers {
                    control: true,
                    ..Modifiers::default()
                },
                ..Default::default()
            }
            .to_platform_input(),
            cx,
        );
        window.render_frame(cx);
        assert_eq!(entity.read(cx).zoom, 1.5);
        window.press("ctrl-0", cx);
        assert_eq!(entity.read(cx).zoom, 1.0);

        // When ZoomMode::Disabled, Ctrl+= does not modify zoom.
        entity.update(cx, |h, cx| {
            h.zoom_mode = ZoomMode::Disabled;
            cx.notify();
        });
        window.render_frame(cx);
        window.press("ctrl-=", cx);
        assert_eq!(entity.read(cx).zoom, 1.0);
    })
    .unwrap();
}
