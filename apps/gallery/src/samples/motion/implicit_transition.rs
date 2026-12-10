//! Port of WinUI-Gallery `Samples/ImplicitTransition/ImplicitTransitionPage.xaml`:
//! `ScalarTransition` on `Opacity` and `Rotation`, `Vector3Transition` on `Scale`
//! and `Translation`, and `BrushTransition` on `Background`.

use std::time::Duration;

use gpui::{
    AnyView, App, AppContext, Bounds, Context, Entity, IntoElement, ParentElement, PathBuilder,
    Pixels, Render, Styled, Window, canvas, div, linear_color_stop, linear_gradient, point, px,
};
use gpui_winui::{
    Button, CheckBox, NumberBox, RequestedTheme, ThemeScope, ToggleState, active_theme,
    paint::hsla,
    text::{TextSpec, TypeRamp},
    theme::{Color, Theme, ThemeVariant, keys},
};

use super::support::{Curve, Tween, accent, named};
use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ImplicitTransitionPage::new()).into()
}

/// The default `Duration` of `ScalarTransition` and `Vector3Transition`.
const SCALAR_DURATION: Duration = Duration::from_millis(300);
/// The default `Duration` of `BrushTransition`.
const BRUSH_DURATION: Duration = Duration::from_millis(150);
/// `SharedTransitionAnimations::EnsureEasingFunction`: scalar and vector3
/// transitions ease on cubic-bezier(0.8, 0, 0.2, 1); brush transitions are linear.
const SCALAR_CURVE: Curve = Curve::Bezier(0.8, 0.0, 0.2, 1.0);

struct ImplicitTransitionPage {
    opacity_input: f64,
    opacity: Tween,
    rotation_input: f64,
    rotation: Tween,
    scale_input: f64,
    scale: Vector3,
    translation_input: f64,
    translation: Vector3,
    /// `BrushPresenter.Background` is blue (`false`) or yellow (`true`).
    yellow: bool,
    background: Tween,
    /// `ThemeExampleGrid.RequestedTheme`.
    grid_dark: bool,
    grid_background: Tween,
}

impl ImplicitTransitionPage {
    fn new() -> Self {
        Self {
            opacity_input: 0.5,
            opacity: Tween::new(0.5),
            rotation_input: 45.0,
            rotation: Tween::new(0.0),
            scale_input: 1.0,
            scale: Vector3::new(1.0),
            translation_input: 1.0,
            translation: Vector3::new(0.0),
            yellow: false,
            background: Tween::new(1.0),
            grid_dark: false,
            grid_background: Tween::new(1.0),
        }
    }
}

/// A `Vector3Transition` and its `Components` (the "Animate X/Y/Z" check boxes):
/// components that are not animated jump to the new value.
struct Vector3 {
    axes: [Tween; 3],
    components: [bool; 3],
}

impl Vector3 {
    fn new(value: f32) -> Self {
        Self {
            axes: [Tween::new(value); 3],
            components: [true; 3],
        }
    }

    /// Sets `Scale`/`Translation` to `(value, value, value)`.
    fn set(&mut self, value: f32) {
        for (axis, animate) in self.axes.iter_mut().zip(self.components) {
            if animate {
                axis.animate_to(value, SCALAR_DURATION, SCALAR_CURVE);
            } else {
                *axis = Tween::new(value);
            }
        }
    }

    /// X and Y this frame (Z has no visible effect without a perspective).
    fn sample(&self, window: &mut Window, cx: &App) -> (f32, f32) {
        (
            self.axes[0].sample(window, cx),
            self.axes[1].sample(window, cx),
        )
    }
}

/// The "Animate X/Y/Z" check boxes of a `Vector3Transition`.
fn components(
    id: &'static str,
    components: [bool; 3],
    entity: &Entity<ImplicitTransitionPage>,
    vector: fn(&mut ImplicitTransitionPage) -> &mut Vector3,
) -> impl Iterator<Item = gpui::AnyElement> {
    let entity = entity.clone();
    ["Animate X", "Animate Y", "Animate Z"]
        .into_iter()
        .enumerate()
        .map(move |(axis, label)| {
            let entity = entity.clone();
            CheckBox::new((id, axis))
                .content(label)
                .checked(components[axis])
                .on_change(move |state, _, cx| {
                    entity.update(cx, |page, cx| {
                        vector(page).components[axis] = state == ToggleState::Checked;
                        cx.notify();
                    })
                })
                .into_any_element()
        })
}

/// `EnsureValueIsNumber`: a cleared `NumberBox` (NaN) reads as 0.
fn number(value: f64) -> f32 {
    if value.is_nan() { 0.0 } else { value as f32 }
}

fn lerp_color(from: Color, to: Color, t: f32) -> Color {
    let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
    Color {
        a: mix(from.a, to.a),
        r: mix(from.r, to.r),
        g: mix(from.g, to.g),
        b: mix(from.b, to.b),
    }
}

/// The 50 × 50 rectangle of each example, `Margin="45,5,5,5"`.
fn slot() -> gpui::Div {
    div()
        .relative()
        .flex_none()
        .size(px(50.0))
        .mt(px(5.0))
        .mr(px(5.0))
        .mb(px(5.0))
        .ml(px(45.0))
}

/// Paints `RotationRectangle`: a gradient from `LightGray` to `SystemAccentColor`,
/// rotated by `degrees` about its center.
fn paint_rotated(bounds: Bounds<Pixels>, degrees: f32, accent: gpui::Hsla, window: &mut Window) {
    let center = bounds.center();
    let (sin, cos) = degrees.to_radians().sin_cos();
    let half = f32::from(bounds.size.width) / 2.0;
    let corner = |x: f32, y: f32| {
        point(
            center.x + px(x * cos - y * sin),
            center.y + px(x * sin + y * cos),
        )
    };
    let mut path = PathBuilder::fill();
    path.move_to(corner(-half, -half));
    path.line_to(corner(half, -half));
    path.line_to(corner(half, half));
    path.line_to(corner(-half, half));
    path.close();
    if let Ok(path) = path.build() {
        // StartPoint="0.5,0" EndPoint="0.5,1", turned with the element.
        window.paint_path(
            path,
            linear_gradient(
                180.0 + degrees,
                linear_color_stop(hsla(named("LightGray")), 0.0),
                linear_color_stop(accent, 1.0),
            ),
        );
    }
}

fn number_box(
    id: &'static str,
    header: &'static str,
    value: f64,
    range: (f64, f64),
    entity: &Entity<ImplicitTransitionPage>,
    set: fn(&mut ImplicitTransitionPage, f64),
) -> impl IntoElement {
    let entity = entity.clone();
    div().m(px(5.0)).child(
        NumberBox::new(id)
            .header(header)
            .minimum(range.0)
            .maximum(range.1)
            .value(value)
            .on_value_changed(move |value, _, cx| {
                entity.update(cx, |page, cx| {
                    set(page, value);
                    cx.notify();
                })
            }),
    )
}

fn button(
    id: impl Into<gpui::ElementId>,
    label: &'static str,
    entity: &Entity<ImplicitTransitionPage>,
    apply: impl Fn(&mut ImplicitTransitionPage) + 'static,
) -> impl IntoElement {
    let entity = entity.clone();
    div()
        .m(px(5.0))
        .child(
            Button::new(id)
                .content(label)
                .stretch(true)
                .on_click(move |_, _, cx| {
                    entity.update(cx, |page, cx| {
                        apply(page);
                        cx.notify();
                    })
                }),
        )
}

fn options(children: impl IntoIterator<Item = gpui::AnyElement>) -> impl IntoElement {
    div().flex().flex_col().children(children)
}

impl Render for ImplicitTransitionPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let theme = active_theme(cx).clone();
        let source = include_str!("implicit_transition.rs");
        let accent = accent(cx);

        let opacity = self.opacity.sample(window, cx);
        let rotation = self.rotation.sample(window, cx);
        let (scale_x, scale_y) = self.scale.sample(window, cx);
        let (translate_x, translate_y) = self.translation.sample(window, cx);

        let blue = named("Blue");
        let yellow = named("Yellow");
        let (from, to) = if self.yellow {
            (blue, yellow)
        } else {
            (yellow, blue)
        };
        let background = lerp_color(from, to, self.background.sample(window, cx));

        // ThemeExampleGrid: RequestedTheme="Light", toggled by "Change Theme".
        let grid_theme = |dark: bool| {
            let variant = if dark {
                ThemeVariant::Dark
            } else {
                ThemeVariant::Light
            };
            Theme::with_options(variant, theme.density(), *theme.inputs())
        };
        let local = grid_theme(self.grid_dark);
        let previous = grid_theme(!self.grid_dark);
        let grid_background = lerp_color(
            previous.color(keys::SOLID_BACKGROUND_FILL_COLOR_BASE_BRUSH),
            local.color(keys::SOLID_BACKGROUND_FILL_COLOR_BASE_BRUSH),
            self.grid_background.sample(window, cx),
        );
        let subtitle = TextSpec::ramp(&local, TypeRamp::Subtitle);
        let body = TextSpec::ramp(&local, TypeRamp::Body);
        let theme_grid = div()
            .w(px(300.0))
            .min_h(px(200.0))
            .bg(hsla(grid_background))
            .border_1()
            .border_color(hsla(named("DimGray")))
            .text_color(hsla(local.color(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH)))
            .child(
                div()
                    .m(px(12.0))
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap(px(6.0))
                    .child(
                        div()
                            .font(subtitle.font())
                            .text_size(subtitle.size)
                            .line_height(subtitle.line_height(window))
                            .child("Lorem Ipsum"),
                    )
                    .child(
                        div()
                            .font(body.font())
                            .text_size(body.size)
                            .line_height(body.line_height(window))
                            .child("The background of this grid animates when the theme changes."),
                    )
                    .child(Button::new("grid-action").content("Action"))
                    .child(CheckBox::new("grid-option").content("Option")),
            );

        // VerticalAlignment="Center" on the opacity rectangle; the rotation rectangle
        // stretches, so a 50 px one is centered too.
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "opacity",
                    sample_definition!(
                        "ImplicitTransition/ImplicitTransitionAutomaticallyAnimateChangesOpacity.txt"
                    ),
                )
                .example(div().my_auto().child(slot().bg(accent).opacity(opacity)))
                .options(options([
                    number_box(
                        "OpacityNumberBox",
                        "Opacity (0.0 to 1.0)",
                        self.opacity_input,
                        (0.0, 1.0),
                        &entity,
                        |page, value| page.opacity_input = value,
                    )
                    .into_any_element(),
                    button("OpacityBtn", "Set Opacity", &entity, |page| {
                        let value = number(page.opacity_input);
                        page.opacity.animate_to(value, SCALAR_DURATION, SCALAR_CURVE);
                    })
                    .into_any_element(),
                ]))
                .source(source),
            )
            .child(
                ControlExample::new(
                    "rotation",
                    sample_definition!(
                        "ImplicitTransition/ImplicitTransitionAutomaticallyAnimateChangesRotation.txt"
                    ),
                )
                .example(
                    div().my_auto().child(slot().child(
                        canvas(
                            |_, _, _| {},
                            move |bounds, _, window, _| {
                                paint_rotated(bounds, rotation, accent, window)
                            },
                        )
                        .size_full(),
                    )),
                )
                .options(options([
                    number_box(
                        "RotationNumberBox",
                        "Rotation (0.0 to 360.0)",
                        self.rotation_input,
                        (0.0, 360.0),
                        &entity,
                        |page, value| page.rotation_input = value,
                    )
                    .into_any_element(),
                    button("RotateBtn", "Set Rotation", &entity, |page| {
                        let value = number(page.rotation_input);
                        page.rotation.animate_to(value, SCALAR_DURATION, SCALAR_CURVE);
                    })
                    .into_any_element(),
                ]))
                .source(source),
            )
            .child(
                ControlExample::new(
                    "scale",
                    sample_definition!(
                        "ImplicitTransition/ImplicitTransitionAutomaticallyAnimateChangesScale.txt"
                    ),
                )
                // Scale applies about the element's top-left corner (no CenterPoint).
                .example(
                    slot().child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .w(px(50.0 * scale_x))
                            .h(px(50.0 * scale_y))
                            .bg(accent),
                    ),
                )
                .options(options(
                    [0.5_f32, 1.0, 2.0]
                        .into_iter()
                        .enumerate()
                        .map(|(i, value)| {
                            let label = match i {
                                0 => "Set Scale to (0.5, 0.5, 0.5)",
                                1 => "Set Scale to (1.0, 1.0, 1.0)",
                                _ => "Set Scale to (2.0, 2.0, 2.0)",
                            };
                            button(("scale", i), label, &entity, move |page| {
                                page.scale.set(value)
                            })
                            .into_any_element()
                        })
                        .chain([
                            div().child("Components").into_any_element(),
                        ])
                        .chain(components(
                            "scale-component",
                            self.scale.components,
                            &entity,
                            |page| &mut page.scale,
                        ))
                        .chain([
                            number_box(
                                "ScaleNumberBox",
                                "Scale (0.0 to 5.0)",
                                self.scale_input,
                                (0.0, 5.0),
                                &entity,
                                |page, value| page.scale_input = value,
                            )
                            .into_any_element(),
                            button("ScaleBtn", "Set custom scale", &entity, |page| {
                                let value = number(page.scale_input);
                                page.scale.set(value);
                            })
                            .into_any_element(),
                        ]),
                ))
                .source(source),
            )
            .child(
                ControlExample::new(
                    "translation",
                    sample_definition!(
                        "ImplicitTransition/ImplicitTransitionAutomaticallyAnimateChangesTranslation.txt"
                    ),
                )
                .example(
                    slot().child(
                        div()
                            .absolute()
                            .top(px(translate_y))
                            .left(px(translate_x))
                            .size(px(50.0))
                            .bg(accent),
                    ),
                )
                .options(options(
                    [0.0_f32, 100.0, 200.0]
                        .into_iter()
                        .enumerate()
                        .map(|(i, value)| {
                            let label = match i {
                                0 => "Set Translation to (0, 0, 0)",
                                1 => "Set Translation to (100, 100, 100)",
                                _ => "Set Translation to (200, 200, 200)",
                            };
                            button(("translate", i), label, &entity, move |page| {
                                page.translation.set(value)
                            })
                            .into_any_element()
                        })
                        .chain([
                            div().child("Components").into_any_element(),
                        ])
                        .chain(components(
                            "translate-component",
                            self.translation.components,
                            &entity,
                            |page| &mut page.translation,
                        ))
                        .chain([
                            number_box(
                                "TranslationNumberBox",
                                "Translation (0.0 to 200.0)",
                                self.translation_input,
                                (0.0, 200.0),
                                &entity,
                                |page, value| page.translation_input = value,
                            )
                            .into_any_element(),
                            button("TranslateBtn", "Set custom Translation", &entity, |page| {
                                let value = number(page.translation_input);
                                page.translation.set(value);
                            })
                            .into_any_element(),
                        ]),
                ))
                .source(source),
            )
            .child(
                ControlExample::new(
                    "background",
                    sample_definition!(
                        "ImplicitTransition/ImplicitTransitionImplicitlyAnimateBackgroundChanges.txt"
                    ),
                )
                .example(slot().bg(hsla(background)))
                .options({
                    let entity = entity.clone();
                    Button::new("BgColorBtn")
                        .content("Change Background Color")
                        .on_click(move |_, _, cx| {
                            entity.update(cx, |page, cx| {
                                page.yellow = !page.yellow;
                                page.background.animate(0.0, 1.0, BRUSH_DURATION, Curve::Linear);
                                cx.notify();
                            })
                        })
                })
                .source(source),
            )
            .child(
                ControlExample::new(
                    "grid-theme",
                    sample_definition!(
                        "ImplicitTransition/ImplicitTransitionImplicitlyAnimateGridTheme.txt"
                    ),
                )
                // `RequestedTheme` on ThemeExampleGrid: its controls use the grid's theme.
                .example(ThemeScope::new(theme_grid).requested_theme(if self.grid_dark {
                    RequestedTheme::Dark
                } else {
                    RequestedTheme::Light
                }))
                .options({
                    let entity = entity.clone();
                    Button::new("ChangeThemeBtn")
                        .content("Change Theme")
                        .on_click(move |_, _, cx| {
                            entity.update(cx, |page, cx| {
                                page.grid_dark = !page.grid_dark;
                                page.grid_background
                                    .animate(0.0, 1.0, BRUSH_DURATION, Curve::Linear);
                                cx.notify();
                            })
                        })
                })
                .source(source),
            )
    }
}
