//! Port of WinUI-Gallery `Samples/EasingFunction/EasingFunctionPage.xaml`: four
//! storyboards that move a rectangle 200 px with a `DoubleAnimation` on
//! `TranslateTransform.X`, each with its own easing function.

use std::time::Duration;

use gpui::{
    AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window,
    div, px,
};
use gpui_winui::{Button, ComboBox, Inline, NumberBox, Paragraph, RadioButtons, RichTextBlock};

use super::support::{Curve, EasingMode, Tween, XamlEasing, accent};
use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| EasingFunctionPage::new()).into()
}

/// `EasingFunctions` in `EasingFunctionPage.xaml.cs`.
const EASING_FUNCTIONS: [(&str, XamlEasing); 11] = [
    ("BackEase", XamlEasing::Back),
    ("BounceEase", XamlEasing::Bounce),
    ("CircleEase", XamlEasing::Circle),
    ("CubicEase", XamlEasing::Cubic),
    ("ElasticEase", XamlEasing::Elastic),
    // `new ExponentialEase()`: `Exponent` defaults to 2.
    ("ExponentialEase", XamlEasing::Exponential(2.0)),
    ("PowerEase", XamlEasing::Power),
    ("QuadraticEase", XamlEasing::Quadratic),
    ("QuarticEase", XamlEasing::Quartic),
    ("QuinticEase", XamlEasing::Quintic),
    ("SineEase", XamlEasing::Sine),
];

struct EasingFunctionPage {
    translations: [Tween; 4],
    accelerate_exponent: f64,
    decelerate_exponent: f64,
    easing: usize,
    mode: EasingMode,
}

impl EasingFunctionPage {
    fn new() -> Self {
        Self {
            translations: [Tween::new(0.0); 4],
            accelerate_exponent: 4.5,
            decelerate_exponent: 7.0,
            easing: 0,
            mode: EasingMode::EaseOut,
        }
    }

    /// `ButtonN_Click`: from the current X to 0 or 200.
    fn animate(&mut self, index: usize) {
        // Storyboard1..4 `Duration` and `EasingFunction`.
        let (duration, curve) = match index {
            0 => (
                Duration::from_millis(500),
                Curve::Xaml(XamlEasing::Circle, EasingMode::EaseInOut),
            ),
            1 => (
                Duration::from_millis(150),
                Curve::Xaml(
                    XamlEasing::Exponential(self.accelerate_exponent as f32),
                    EasingMode::EaseIn,
                ),
            ),
            2 => (
                Duration::from_millis(300),
                Curve::Xaml(
                    XamlEasing::Exponential(self.decelerate_exponent as f32),
                    EasingMode::EaseOut,
                ),
            ),
            _ => (
                Duration::from_millis(500),
                Curve::Xaml(EASING_FUNCTIONS[self.easing].1, self.mode),
            ),
        };
        let tween = &mut self.translations[index];
        let from = tween.current();
        let to = if from > 0.0 { 0.0 } else { 200.0 };
        tween.animate(from, to, duration, curve);
    }
}

/// The example grid: an "Animate" button and a 50 × 50 accent rectangle centered
/// in a `*` column with `MinWidth="300"`, moved by its `TranslateTransform`.
fn example(
    entity: &Entity<EasingFunctionPage>,
    index: usize,
    label: &'static str,
    x: f32,
    cx: &App,
) -> impl IntoElement {
    let entity = entity.clone();
    div()
        .flex()
        .items_center()
        .child(
            Button::new(("animate", index))
                .content("Animate")
                .accessibility_label(label)
                .on_click(move |_, _, cx| {
                    entity.update(cx, |page, cx| {
                        page.animate(index);
                        cx.notify();
                    })
                }),
        )
        .child(
            div()
                .w(px(300.0))
                .flex()
                .justify_center()
                .child(div().relative().left(px(x)).size(px(50.0)).bg(accent(cx))),
        )
}

impl Render for EasingFunctionPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let xs = self.translations.map(|tween| tween.sample(window, cx));
        let source = include_str!("easing_function.rs");
        let accelerate = {
            let entity = entity.clone();
            NumberBox::new("AccelerateEasingExponent")
                .header("Exponent")
                .accessibility_label("Accelerate easing exponent")
                .value(self.accelerate_exponent)
                .on_value_changed(move |value, _, cx| {
                    entity.update(cx, |page, cx| {
                        page.accelerate_exponent = value;
                        cx.notify();
                    })
                })
        };
        let decelerate = {
            let entity = entity.clone();
            NumberBox::new("DecelerateEasingExponent")
                .header("Exponent")
                .accessibility_label("Decelerate easing exponent")
                .value(self.decelerate_exponent)
                .on_value_changed(move |value, _, cx| {
                    entity.update(cx, |page, cx| {
                        page.decelerate_exponent = value;
                        cx.notify();
                    })
                })
        };
        // GetEaseValue: easeOutRB (checked), easeInRB, easeInOutRB.
        let modes = {
            let entity = entity.clone();
            let selected = match self.mode {
                EasingMode::EaseOut => 0,
                EasingMode::EaseIn => 1,
                EasingMode::EaseInOut => 2,
            };
            RadioButtons::new("ease-mode")
                .items(["EaseOut", "EaseIn", "EaseInOut"])
                .selected_index(Some(selected))
                .on_change(move |index, _, cx| {
                    entity.update(cx, |page, cx| {
                        page.mode = match index {
                            0 => EasingMode::EaseOut,
                            1 => EasingMode::EaseIn,
                            _ => EasingMode::EaseInOut,
                        };
                        cx.notify();
                    })
                })
        };
        let easing = {
            let entity = entity.clone();
            ComboBox::new("EasingComboBox")
                .items(EASING_FUNCTIONS.iter().map(|(name, _)| *name))
                .selected_index(Some(self.easing))
                .accessibility_label("Easing type")
                .on_selection_changed(move |index, _, cx| {
                    entity.update(cx, |page, cx| {
                        page.easing = index.unwrap_or(0);
                        cx.notify();
                    })
                })
        };
        div()
            .flex()
            .flex_col()
            .child(
                RichTextBlock::new("guidance")
                    .paragraph(Paragraph::new([Inline::text(
                        "- Use the Standard easing function for animating general property changes.",
                    )]))
                    .paragraph(Paragraph::new([Inline::text(
                        "- Use the Accelerate easing function to animate objects that are exiting the scene.",
                    )]))
                    .paragraph(Paragraph::new([Inline::text(
                        "- Use the Decelerate easing function to animate objects that are entering the scene.",
                    )])),
            )
            .child(
                ControlExample::new(
                    "Example1",
                    sample_definition!("EasingFunction/StandardEasingFunction.txt"),
                )
                .example(example(
                    &entity,
                    0,
                    "Animate rectangle using Standard Easing Function",
                    xs[0],
                    cx,
                ))
                .source(source),
            )
            .child(
                ControlExample::new(
                    "Example2",
                    sample_definition!("EasingFunction/AccelerateEasingFunction.txt"),
                )
                .example(example(
                    &entity,
                    1,
                    "Animate rectangle using Accelerate Easing Function",
                    xs[1],
                    cx,
                ))
                .options(accelerate)
                .source(source),
            )
            .child(
                ControlExample::new(
                    "Example3",
                    sample_definition!("EasingFunction/DecelerateEasingFunction.txt"),
                )
                .example(example(
                    &entity,
                    2,
                    "Animate rectangle using Decelerate Easing Function",
                    xs[2],
                    cx,
                ))
                .options(decelerate)
                .source(source),
            )
            .child(
                ControlExample::new(
                    "Example4",
                    sample_definition!("EasingFunction/OtherXamlEasingFunctions.txt"),
                )
                .example(example(
                    &entity,
                    3,
                    "Animate rectangle using an Easing Function",
                    xs[3],
                    cx,
                ))
                .options(div().flex().flex_col().child(easing).child(modes))
                .source(source),
            )
    }
}
