//! Port of WinUI-Gallery `Samples/ScrollView/ScrollViewPage.xaml`.

use std::{rc::Rc, time::Duration};

use gpui::{
    AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window,
    div, img, px,
};
use gpui_base::motion::Easing;
use gpui_winui::{
    Button, ComboBox, ContentOrientation, DecimalFormatter, Grid, GridItem, GridLength,
    HorizontalAlignment, NumberBox, ScrollAnimation, ScrollBarVisibility, ScrollMode, ScrollView,
    ScrollViewHandle, ScrollingAnimationMode, SpinButtonPlacement, VerticalAlignment, ZoomMode,
};

use crate::{catalog::GALLERY_ROOT, control_example::ControlExample, sample_definition};

/// `cliff.jpg`'s natural size.
const CLIFF_SIZE: (f32, f32) = (400.0, 266.0);
/// `nbVerticalVelocity` `Value="30"`; `nbAnimationDuration` `Value="1500"`.
const INITIAL_VELOCITY: f64 = 30.0;
const INITIAL_DURATION: f64 = 1500.0;
/// `nbZoomFactor` `Value="4"`.
const INITIAL_ZOOM: f64 = 4.0;
/// `cmbZoomMode` items, in `ScrollingZoomMode` order.
const ZOOM_MODES: [&str; 2] = ["Enabled", "Disabled"];
/// `cmbHorizontalScrollMode`/`cmbVerticalScrollMode` items, in `ScrollingScrollMode` order.
const SCROLL_MODES: [&str; 3] = ["Enabled", "Disabled", "Auto"];
/// `cmbHorizontalScrollBarVisibility`/`cmbVerticalScrollBarVisibility` items, in
/// `ScrollingScrollBarVisibility` order.
const VISIBILITIES: [&str; 3] = ["Auto", "Visible", "Hidden"];
/// `cmbVerticalAnimation` items.
const ANIMATIONS: [&str; 3] = ["Default", "Accordion", "Teleportation"];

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
            zoom_factor: INITIAL_ZOOM,
            // cmbZoomMode SelectedIndex="0"; the scroll modes "2"; the visibilities "0".
            zoom_mode: 0,
            horizontal_mode: 2,
            vertical_mode: 2,
            horizontal_visibility: 0,
            vertical_visibility: 0,
            // cmbVerticalAnimation SelectedIndex="0".
            animation: 0,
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
    zoom_factor: f64,
    zoom_mode: usize,
    horizontal_mode: usize,
    vertical_mode: usize,
    horizontal_visibility: usize,
    vertical_visibility: usize,
    animation: usize,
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

fn scroll_mode(index: usize) -> ScrollMode {
    [ScrollMode::Enabled, ScrollMode::Disabled, ScrollMode::Auto][index]
}

fn visibility(index: usize) -> ScrollBarVisibility {
    [
        ScrollBarVisibility::Auto,
        ScrollBarVisibility::Visible,
        ScrollBarVisibility::Hidden,
    ][index]
}

/// `ScrollView_ScrollAnimationStarting`: the animation for the `cmbVerticalAnimation`
/// selection, lasting `nbAnimationDuration` milliseconds.
fn scroll_animation(kind: usize, duration: Duration) -> ScrollAnimation {
    let stock = ScrollAnimation::stock(0.0).with_duration(duration);
    match kind {
        // Accordion: key frames at 1 - 0.4 / 2^step overshoot the target by 0.1 of the
        // distance, halving and alternating at each step.
        1 => {
            let mut delta = 0.1f32;
            let mut keyframes = Vec::new();
            for step in 0..3 {
                keyframes.push((1.0 - 0.4 / 2f32.powi(step), 1.0 + delta));
                delta /= -2.0;
            }
            ScrollAnimation { keyframes, ..stock }
        }
        // Teleportation: CubicBezier (1,0)-(1,0) to 0.1 of the distance at 0.499999, a
        // one-step jump to 0.9 at 0.5, then CubicBezier (0,1)-(0,1) to the target.
        2 => {
            let start = Easing::cubic_bezier(1.0, 0.0, 1.0, 0.0).unwrap_or(Easing::Linear);
            let end = Easing::cubic_bezier(0.0, 1.0, 0.0, 1.0).unwrap_or(Easing::Linear);
            ScrollAnimation {
                easing: Easing::Custom(Rc::new(move |t| {
                    if t < 0.499_999 {
                        0.1 * start.sample(t / 0.499_999)
                    } else if t < 0.5 {
                        0.9
                    } else {
                        0.9 + 0.1 * end.sample((t - 0.5) / 0.5)
                    }
                })),
                keyframes: Vec::new(),
                ..stock
            }
        }
        _ => stock,
    }
}

/// An options `Grid`: `ColumnDefinitions="Auto, *"`, `ColumnSpacing="12"`,
/// `RowSpacing="16"`.
fn options_grid(id: &'static str, rows: usize) -> Grid {
    Grid::new(id)
        .columns(GridLength::parse_list("Auto, *"))
        .rows(vec![GridLength::Auto; rows])
        .column_spacing(12.0)
        .row_spacing(16.0)
}

/// A `TextBlock` in the `Auto` column, `VerticalAlignment="Center"`.
fn label(text: &'static str, row: usize) -> GridItem {
    GridItem::new(div().child(text))
        .row(row)
        .vertical_alignment(VerticalAlignment::Center)
}

/// A centered title spanning both columns.
fn title(text: &'static str, row: usize) -> GridItem {
    GridItem::new(div().child(text))
        .row(row)
        .column_span(2)
        .horizontal_alignment(HorizontalAlignment::Center)
}

/// A `HorizontalAlignment="Stretch"` `ComboBox` in column 1 whose `SelectionChanged`
/// stores the index with `set`.
fn combo(
    page: &Entity<ScrollViewPage>,
    id: &'static str,
    label: &'static str,
    items: &'static [&'static str],
    selected: usize,
    row: usize,
    set: fn(&mut ScrollViewPage, usize),
) -> GridItem {
    let page = page.clone();
    GridItem::new(
        ComboBox::new(id)
            .accessibility_label(label)
            .stretch(true)
            .items(items.iter().copied())
            .selected_index(Some(selected))
            .on_selection_changed(move |index, _, cx| {
                if let Some(index) = index {
                    page.update(cx, |page, cx| {
                        set(page, index);
                        cx.notify();
                    })
                }
            }),
    )
    .row(row)
    .column(1)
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
        let zoom_entity = entity.clone();
        let zoom_scroll = self.zoom.clone();
        let duration = Duration::from_millis(self.animation_duration.max(0.0) as u64);
        let animation = scroll_animation(self.animation, duration);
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
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(16.0))
                        .child(text("This ScrollView allows horizontal and vertical scrolling, as well as zooming. Change the settings on the right to alter those capabilities or the built-in scrollbars' visibility."))
                        .child(
                            ScrollView::new("scrollView1")
                                .track_scroll(&self.zoom)
                                .w(px(400.0))
                                .max_w_full()
                                .h(px(266.0))
                                .content_orientation(ContentOrientation::None)
                                .tab_stop(true)
                                .zoom_mode(if self.zoom_mode == 0 {
                                    ZoomMode::Enabled
                                } else {
                                    ZoomMode::Disabled
                                })
                                .horizontal_scroll_mode(scroll_mode(self.horizontal_mode))
                                .vertical_scroll_mode(scroll_mode(self.vertical_mode))
                                .horizontal_scroll_bar_visibility(visibility(
                                    self.horizontal_visibility,
                                ))
                                .vertical_scroll_bar_visibility(visibility(
                                    self.vertical_visibility,
                                ))
                                .child(
                                    img(media("cliff.jpg"))
                                        .flex_none()
                                        .w(px(CLIFF_SIZE.0 * zoom))
                                        .h(px(CLIFF_SIZE.1 * zoom)),
                                ),
                        ),
                )
                .options(
                    options_grid("ScrollViewOptions", 8)
                        .min_w(px(200.0))
                        .item(label("ZoomMode", 0))
                        .item(combo(
                            &entity,
                            "cmbZoomMode",
                            "zoom mode",
                            &ZOOM_MODES,
                            self.zoom_mode,
                            0,
                            |page, index| page.zoom_mode = index,
                        ))
                        .item(label("ZoomFactor", 1))
                        .item(
                            GridItem::new(
                                NumberBox::new("nbZoomFactor")
                                    .accessibility_label("zoom factor")
                                    .spin_button_placement(SpinButtonPlacement::Inline)
                                    .minimum(0.1)
                                    .maximum(10.0)
                                    .small_change(1.0)
                                    .large_change(10.0)
                                    // ScrollViewPage_Loaded: IntegerDigits 2, FractionDigits 1,
                                    // IncrementNumberRounder 0.1 (RoundHalfUp).
                                    .number_formatter(DecimalFormatter {
                                        integer_digits: 2,
                                        fraction_digits: 1,
                                        increment: Some(0.1),
                                    })
                                    .value(self.zoom_factor)
                                    .on_value_changed(move |value, window, cx| {
                                        // NbZoomFactor_ValueChanged: ZoomTo((float)e.NewValue, null).
                                        zoom_scroll.zoom_to(value as f32, None, window);
                                        zoom_entity.update(cx, |page, cx| {
                                            page.zoom_factor = value;
                                            cx.notify();
                                        })
                                    }),
                            )
                            .row(1)
                            .column(1),
                        )
                        .item(title("ScrollMode", 2))
                        .item(label("Horizontal", 3))
                        .item(combo(
                            &entity,
                            "cmbHorizontalScrollMode",
                            "horizontal scroll mode",
                            &SCROLL_MODES,
                            self.horizontal_mode,
                            3,
                            |page, index| page.horizontal_mode = index,
                        ))
                        .item(label("Vertical", 4))
                        .item(combo(
                            &entity,
                            "cmbVerticalScrollMode",
                            "vertical scroll mode",
                            &SCROLL_MODES,
                            self.vertical_mode,
                            4,
                            |page, index| page.vertical_mode = index,
                        ))
                        .item(title("ScrollbarVisibility", 5))
                        .item(label("Horizontal", 6))
                        .item(combo(
                            &entity,
                            "cmbHorizontalScrollBarVisibility",
                            "horizontal scroll bar visibility",
                            &VISIBILITIES,
                            self.horizontal_visibility,
                            6,
                            |page, index| page.horizontal_visibility = index,
                        ))
                        .item(label("Vertical", 7))
                        .item(combo(
                            &entity,
                            "cmbVerticalScrollBarVisibility",
                            "vertical scroll bar visibility",
                            &VISIBILITIES,
                            self.vertical_visibility,
                            7,
                            |page, index| page.vertical_visibility = index,
                        )),
                ),
            )
            .child(
                ControlExample::new(
                    "scroll-view-2",
                    sample_definition!("ScrollView/ScrollViewConstantVelocityScrolling.txt"),
                )
                .example(
                    div()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(16.0))
                        .child(text("Set the vertical velocity to a value greater than 30 to scroll down, or a value smaller than -30 to scroll up at a constant speed."))
                        .child(
                            ScrollView::new("scrollView2")
                                .track_scroll(&self.velocity)
                                .w(px(400.0))
                                .max_w_full()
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
                    options_grid("ScrollViewVelocityOptions", 1)
                        .min_w(px(200.0))
                        .item(label("Vertical velocity", 0))
                        .item(
                            GridItem::new(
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
                            )
                            .column(1),
                        ),
                ),
            )
            .child(
                ControlExample::new(
                    "scroll-view-3",
                    sample_definition!("ScrollView/ScrollViewProgrammaticScrollCustomAnimation.txt"),
                )
                .example(
                    div()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(16.0))
                        .child(text("Pick an animation type and its duration and then click the button on the right to launch a programmatic scroll."))
                        .child(
                            ScrollView::new("scrollView3")
                                .track_scroll(&self.animated)
                                .w(px(400.0))
                                .max_w_full()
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
                    options_grid("ScrollViewAnimationOptions", 3)
                        .min_w(px(320.0))
                        .item(label("Scroll with animation", 0))
                        .item(combo(
                            &entity,
                            "cmbVerticalAnimation",
                            "vertical animation options",
                            &ANIMATIONS,
                            self.animation,
                            0,
                            |page, index| page.animation = index,
                        ))
                        .item(label("Animation duration (msec)", 1))
                        .item(
                            GridItem::new(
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
                            )
                            .row(1)
                            .column(1),
                        )
                        .item(
                            GridItem::new(
                                Button::new("btnScrollWithAnimation")
                                    .accessibility_label("scroll with animation")
                                    .content("Scroll with animation")
                                    .stretch(true)
                                    .on_click(move |_, window, cx| {
                                        // GetTargetVerticalOffset.
                                        let scrollable = animated.scrollable_height();
                                        let target =
                                            if animated.vertical_offset() > scrollable / 2.0 {
                                                scrollable / 5.0
                                            } else {
                                                4.0 * scrollable / 5.0
                                            };
                                        animated.scroll_to_with(
                                            animated.horizontal_offset(),
                                            target,
                                            ScrollingAnimationMode::Enabled,
                                            animation.clone(),
                                            window,
                                            cx,
                                        );
                                    }),
                            )
                            .row(2)
                            .column_span(2),
                        ),
                ),
            )
    }
}
