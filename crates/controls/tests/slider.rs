//! Slider and RatingControl value input.

mod support;

use gpui::{Context, IntoElement, Render, TestAppContext, Window, div, point, prelude::*, px};
use gpui_winui_controls::basic_input::{RatingControl, Slider, TickPlacement};
use gpui_winui_theme::keys;
use support::{click, open, press};

struct View {
    value: f64,
    rating: Option<f64>,
    clear_enabled: bool,
}

/// Slider at (0, 0), 200 wide; rating control below it at y = 100.
impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let slide = cx.entity();
        let rate = cx.entity();
        div()
            .relative()
            .size_full()
            .child(
                div().absolute().left_0().top_0().child(
                    Slider::new("slider")
                        .w(px(200.0))
                        .step_frequency(10.0)
                        .small_change(10.0)
                        .value(self.value)
                        .on_change(move |value, _, cx| {
                            slide.update(cx, |view, cx| {
                                view.value = value;
                                cx.notify();
                            })
                        }),
                ),
            )
            .child(
                div().absolute().left_0().top(px(100.0)).child(
                    RatingControl::new("rating")
                        .clear_enabled(self.clear_enabled)
                        .value(self.rating)
                        .on_change(move |value, _, cx| {
                            rate.update(cx, |view, cx| {
                                view.rating = value;
                                cx.notify();
                            })
                        }),
                ),
            )
    }
}

fn view() -> View {
    View {
        value: 0.0,
        rating: None,
        clear_enabled: true,
    }
}

#[gpui::test]
fn slider_follows_pointer_and_keys(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, view);
    let (thumb, height) = cx.update(|_, cx| {
        let theme = gpui_winui_core::theme(cx);
        (
            theme.double(keys::SLIDER_HORIZONTAL_THUMB_WIDTH) as f32,
            theme.double(keys::SLIDER_HORIZONTAL_HEIGHT) as f32,
        )
    });
    // The thumb center travels the width minus the thumb.
    let x = thumb / 2.0 + (200.0 - thumb) * 0.5;
    click(cx, point(px(x), px(height / 2.0)));
    assert_eq!(view.read_with(cx, |v, _| v.value), 50.0);
    press(cx, "right");
    assert_eq!(view.read_with(cx, |v, _| v.value), 60.0);
    press(cx, "end");
    assert_eq!(view.read_with(cx, |v, _| v.value), 100.0);
    press(cx, "home");
    assert_eq!(view.read_with(cx, |v, _| v.value), 0.0);
}

#[gpui::test]
fn rating_click_sets_and_clears(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, view);
    let (font, spacing) = cx.update(|_, cx| {
        let theme = gpui_winui_core::theme(cx);
        (
            theme.double(keys::RATING_CONTROL_FONT_SIZE_FOR_RENDERING) as f32,
            theme.double(keys::RATING_CONTROL_ITEM_SPACING) as f32,
        )
    });
    // Third star: two items of half the rendering size plus spacing, then its middle.
    let glyph = font / 2.0;
    let x = 2.0 * (glyph + spacing) + glyph / 2.0;
    let y = 100.0 + font / 2.0;
    click(cx, point(px(x), px(y)));
    assert_eq!(view.read_with(cx, |v, _| v.rating), Some(3.0));
    // Clicking the current rating clears it when IsClearEnabled.
    click(cx, point(px(x), px(y)));
    assert_eq!(view.read_with(cx, |v, _| v.rating), None);
}

struct Reversed {
    value: f64,
}

impl Render for Reversed {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        div().relative().size_full().child(
            div().absolute().left_0().top_0().child(
                Slider::new("reversed")
                    .w(px(200.0))
                    .direction_reversed(true)
                    .step_frequency(10.0)
                    .small_change(10.0)
                    .value(self.value)
                    .on_change(move |value, _, cx| {
                        entity.update(cx, |view, cx| {
                            view.value = value;
                            cx.notify();
                        })
                    }),
            ),
        )
    }
}

#[gpui::test]
fn direction_reversed_puts_the_minimum_at_the_far_end(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, || Reversed { value: 50.0 });
    let (thumb, height) = cx.update(|_, cx| {
        let theme = gpui_winui_core::theme(cx);
        (
            theme.double(keys::SLIDER_HORIZONTAL_THUMB_WIDTH) as f32,
            theme.double(keys::SLIDER_HORIZONTAL_HEIGHT) as f32,
        )
    });
    // A quarter of the way from the left is three quarters of the range.
    let x = thumb / 2.0 + (200.0 - thumb) * 0.25;
    click(cx, point(px(x), px(height / 2.0)));
    assert_eq!(view.read_with(cx, |v, _| v.value), 80.0);
    // Right steps toward the minimum.
    press(cx, "right");
    assert_eq!(view.read_with(cx, |v, _| v.value), 70.0);
}

#[test]
fn tick_placement_defaults_to_inline() {
    // `Slider.TickPlacement` defaults to `Inline`.
    assert_eq!(TickPlacement::default(), TickPlacement::Inline);
}

struct Captioned {
    rating: Option<f64>,
}

impl Render for Captioned {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        div().flex().items_start().child(
            RatingControl::new("rating")
                .caption("Your rating")
                .value(self.rating)
                .on_change(move |value, _, cx| {
                    entity.update(cx, |view, cx| {
                        view.rating = value;
                        cx.notify();
                    })
                }),
        )
    }
}

/// The caption is not part of the items: clicking it changes nothing, and dragging off
/// the left side of the items clears the rating.
#[gpui::test]
fn rating_ignores_its_caption_and_clears_on_a_drag(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, || Captioned { rating: Some(2.0) });
    let bounds = support::bounds(cx, "rating");
    click(cx, point(bounds.right() - px(4.0), bounds.center().y));
    assert_eq!(view.read_with(cx, |v, _| v.rating), Some(2.0));

    let none = gpui::Modifiers::none();
    let star = point(bounds.left() + px(8.0), bounds.center().y);
    cx.simulate_mouse_down(star, gpui::MouseButton::Left, none);
    support::redraw(cx);
    cx.simulate_mouse_up(point(px(-10.0), star.y), gpui::MouseButton::Left, none);
    support::redraw(cx);
    assert_eq!(view.read_with(cx, |v, _| v.rating), None);
}
