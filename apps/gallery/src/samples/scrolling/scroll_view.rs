//! Port of WinUI-Gallery `Samples/ScrollView/ScrollViewPage.xaml`.
//!
//! Pending: the first example's options and the animation kind need the `ComboBox`
//! port (the zoom factor `NumberBox` sits in the same options grid); their default values
//! are applied.

use std::time::Duration;

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div,
    img, px,
};
use gpui_winui::{
    Button, ContentOrientation, NumberBox, ScrollAnimation, ScrollView, ScrollViewHandle,
    ScrollingAnimationMode, SpinButtonPlacement, ZoomMode,
};

use crate::{catalog::GALLERY_ROOT, control_example::ControlExample, sample_definition};

/// `cliff.jpg`'s natural size.
const CLIFF_SIZE: (f32, f32) = (400.0, 266.0);
/// `nbVerticalVelocity` `Value="30"`; `nbAnimationDuration` `Value="1500"`.
const INITIAL_VELOCITY: f64 = 30.0;
const INITIAL_DURATION: f64 = 1500.0;

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| {
        let zoom = ScrollViewHandle::new();
        // scrollView1.ZoomTo(4.0f, ...) on Loaded.
        zoom.set_zoom_factor(4.0);
        // ZoomTo without a center point zooms around the viewport center (400 × 266).
        zoom.set_offset(gpui::point(
            (CLIFF_SIZE.0 * 4.0 - 400.0) / 2.0,
            (CLIFF_SIZE.1 * 4.0 - 266.0) / 2.0,
        ));
        ScrollViewPage {
            zoom,
            velocity: ScrollViewHandle::new(),
            animated: ScrollViewHandle::new(),
            vertical_velocity: INITIAL_VELOCITY,
            animation_duration: INITIAL_DURATION,
        }
    })
    .into()
}

struct ScrollViewPage {
    zoom: ScrollViewHandle,
    velocity: ScrollViewHandle,
    animated: ScrollViewHandle,
    vertical_velocity: f64,
    animation_duration: f64,
}

impl ScrollViewPage {
    /// `NbVerticalVelocity_ValueChanged`.
    fn velocity_changed(&mut self, new: f64, window: &mut Window, cx: &mut App) {
        let old = self.vertical_velocity;
        let scroll = &self.velocity;
        scroll.scroll_by(0.0, 0.0, ScrollingAnimationMode::Disabled, window, cx);
        let at_top = scroll.vertical_offset() == 0.0;
        let at_bottom = scroll.vertical_offset() == scroll.scrollable_height();
        let mut velocity = new;
        if (-30.0..=30.0).contains(&new) {
            velocity = if new < old {
                if at_top { 30.0 } else { -30.0 }
            } else if at_bottom {
                -30.0
            } else {
                30.0
            };
        } else if new < 30.0 && at_top {
            velocity = 30.0;
        } else if new > 30.0 && at_bottom {
            velocity = -30.0;
        }
        self.vertical_velocity = velocity;
        scroll.add_scroll_velocity(gpui::point(0.0, velocity as f32), window);
    }
}

/// Options grid row: `TextBlock` and control, `ColumnSpacing="12"`.
fn option_row(label: &'static str, control: impl IntoElement) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .child(div().child(label))
        .child(div().flex_1().child(control))
}

fn media(name: &str) -> std::path::PathBuf {
    std::path::Path::new(GALLERY_ROOT)
        .join("Assets/SampleMedia")
        .join(name)
}

fn image_stack(names: &[&str]) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .w_full()
        .children(names.iter().map(|name| img(media(name)).w_full()))
}

impl Render for ScrollViewPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let velocity_entity = entity.clone();
        let duration_entity = entity.clone();
        let duration = Duration::from_millis(self.animation_duration.max(0.0) as u64);
        let zoom = self.zoom.zoom_factor();
        let text = |content: &'static str| div().w_full().child(content);
        let animated = self.animated.clone();
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "scroll-view-1",
                    sample_definition!("ScrollView/ContentInsideScrollview.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(16.0))
                        .child(text("This ScrollView allows horizontal and vertical scrolling, as well as zooming. Change the settings on the right to alter those capabilities or the built-in scrollbars' visibility."))
                        .child(
                            ScrollView::new("scrollView1")
                                .track_scroll(&self.zoom)
                                .w(px(400.0))
                                .h(px(266.0))
                                .content_orientation(ContentOrientation::None)
                                .tab_stop(true)
                                .zoom_mode(ZoomMode::Enabled)
                                .child(
                                    img(media("cliff.jpg"))
                                        .flex_none()
                                        .w(px(CLIFF_SIZE.0 * zoom))
                                        .h(px(CLIFF_SIZE.1 * zoom)),
                                ),
                        ),
                ),
            )
            .child(
                ControlExample::new(
                    "scroll-view-2",
                    sample_definition!("ScrollView/ScrollViewConstantVelocityScrolling.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(16.0))
                        .child(text("Set the vertical velocity to a value greater than 30 to scroll down, or a value smaller than -30 to scroll up at a constant speed."))
                        .child(
                            ScrollView::new("scrollView2")
                                .track_scroll(&self.velocity)
                                .w(px(400.0))
                                .h(px(300.0))
                                .tab_stop(true)
                                .child(image_stack(&[
                                    "grapes.jpg",
                                    "rainier.jpg",
                                    "sunset.jpg",
                                    "treetops.jpg",
                                    "valley.jpg",
                                    "cliff.jpg",
                                ])),
                        ),
                )
                .options(
                    div().min_w(px(200.0)).child(option_row(
                        "Vertical velocity",
                        NumberBox::new("nbVerticalVelocity")
                            .accessibility_label("vertical velocity")
                            .spin_button_placement(SpinButtonPlacement::Inline)
                            .minimum(-200.0)
                            .maximum(200.0)
                            .small_change(10.0)
                            .large_change(30.0)
                            .value(self.vertical_velocity)
                            .on_value_changed(move |value, window, cx| {
                                velocity_entity.update(cx, |page, cx| {
                                    page.velocity_changed(value, window, cx);
                                    cx.notify();
                                })
                            }),
                    )),
                ),
            )
            .child(
                ControlExample::new(
                    "scroll-view-3",
                    sample_definition!("ScrollView/ScrollViewProgrammaticScrollCustomAnimation.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(16.0))
                        .child(text("Pick an animation type and its duration and then click the button on the right to launch a programmatic scroll."))
                        .child(
                            ScrollView::new("scrollView3")
                                .track_scroll(&self.animated)
                                .w(px(400.0))
                                .h(px(300.0))
                                .tab_stop(true)
                                .child(image_stack(&[
                                    "LandscapeImage1.jpg",
                                    "LandscapeImage2.jpg",
                                    "LandscapeImage3.jpg",
                                    "LandscapeImage4.jpg",
                                    "LandscapeImage5.jpg",
                                    "LandscapeImage6.jpg",
                                    "LandscapeImage7.jpg",
                                    "LandscapeImage8.jpg",
                                ])),
                        ),
                )
                .options(
                    div()
                        .min_w(px(320.0))
                        .flex()
                        .flex_col()
                        .gap(px(16.0))
                        .child(option_row(
                            "Animation duration (msec)",
                            NumberBox::new("nbAnimationDuration")
                                .accessibility_label("animation duration")
                                .spin_button_placement(SpinButtonPlacement::Inline)
                                .minimum(1000.0)
                                .maximum(5000.0)
                                .small_change(500.0)
                                .large_change(1000.0)
                                .value(self.animation_duration)
                                .on_value_changed(move |value, _, cx| {
                                    duration_entity.update(cx, |page, cx| {
                                        page.animation_duration = value;
                                        cx.notify();
                                    })
                                }),
                        ))
                        .child(
                        Button::new("btnScrollWithAnimation")
                            .accessibility_label("scroll with animation")
                            .content("Scroll with animation")
                            .on_click(move |_, window, cx| {
                                // GetTargetVerticalOffset.
                                let scrollable = animated.scrollable_height();
                                let target = if animated.vertical_offset() > scrollable / 2.0 {
                                    scrollable / 5.0
                                } else {
                                    4.0 * scrollable / 5.0
                                };
                                // "Default" animation: the stock animation with the chosen duration.
                                let animation = ScrollAnimation::stock(0.0)
                                    .with_duration(duration);
                                animated.scroll_to_with(
                                    animated.horizontal_offset(),
                                    target,
                                    ScrollingAnimationMode::Enabled,
                                    animation,
                                    window,
                                    cx,
                                );
                            }),
                    ),
                ),
            )
    }
}
