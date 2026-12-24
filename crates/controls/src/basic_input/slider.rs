//! `Slider`.
//!
//! Port of `DefaultSliderStyle` in `controls/dev/CommonStyles/Slider_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`). The horizontal template
//! is a `SliderHorizontalHeight` grid with `SliderPreContentMargin` and
//! `SliderPostContentMargin` rows around the track: `HorizontalTrackRect` spans the
//! width, `HorizontalDecreaseRect` fills up to the thumb, `TopTickBar`/`BottomTickBar`
//! sit 4px outside the track, and `HorizontalThumb` (`SliderThumbStyle`: an outer
//! circle and a scaled inner ellipse) moves along it. The vertical template is the
//! same turned upright. Pointer, keyboard, snapping, and the value tooltip follow
//! `Slider::OnPointerPressed`, `OnKeyDown`, and `IsThumbToolTipEnabled`.

use std::rc::Rc;

use gpui::{
    AccessibleAction, App, Bounds, DispatchPhase, ElementId, Entity, InteractiveElement,
    IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ParentElement, Pixels, Point, RenderOnce, SharedString, StatefulInteractiveElement,
    StyleRefinement, Styled, Window,
    accesskit::{ActionData, Orientation},
    anchored, canvas, deferred, div, point, px, size,
};
use gpui_base::{A11yDisabledExt as _, StyledExt as _, TestSupportExt as _};
use gpui_winui_core::{
    focus::paint_focus_visual,
    paint::{BackgroundSizing, Chrome, hsla},
    text::TextSpec,
    theme,
    visual_state::{CommonState, KeySpline, duration, transition_value},
};
use gpui_winui_theme::{Brush, CornerRadius, Thickness, keys};

use super::accessible_name;
use crate::common::{
    pointer::{keyboard_focused, retained_focus},
    presenter::{Content, chrome_layer_with_focus},
    style::{StateKeys, StyleExt},
};

/// `SliderThumbStyle`: the thumb `Border` has Margin="-2" and BorderThickness="1".
const THUMB_OUTSET: f32 = 2.0;
/// `SliderThumbStyle` BorderThickness="1".
const THUMB_BORDER: f32 = 1.0;
/// `TopTickBar`/`BottomTickBar` Margin: 4px away from the track.
const TICK_GAP: f32 = 4.0;
/// `TickBar` marks are one pixel wide.
const TICK_WIDTH: f32 = 1.0;
/// `RangeBase.LargeChange` default.
const DEFAULT_LARGE_CHANGE: f64 = 10.0;

/// The inner thumb ellipse scale per `CommonStates` state of `SliderThumbStyle`.
fn inner_thumb_scale(state: CommonState) -> f32 {
    match state {
        CommonState::Normal => 0.86,
        CommonState::PointerOver | CommonState::Disabled => 1.167,
        CommonState::Pressed => 0.71,
    }
}

/// `Slider.TickPlacement`. The property defaults to `Inline` (Microsoft Learn,
/// `Slider.TickPlacement`): a slider with a `TickFrequency` draws its marks on the
/// track unless it sets another placement.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TickPlacement {
    /// `None`.
    None,
    /// `TopLeft`.
    TopLeft,
    /// `BottomRight`.
    BottomRight,
    /// `Outside`: both sides.
    Outside,
    /// `Inline` (the default): on the track.
    #[default]
    Inline,
}

/// `Slider.SnapsTo`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SnapsTo {
    /// `StepValues` (the default): multiples of `StepFrequency`.
    #[default]
    StepValues,
    /// `Ticks`: multiples of `TickFrequency`.
    Ticks,
}

/// The value rules of a slider.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Range {
    minimum: f64,
    maximum: f64,
    step_frequency: f64,
    tick_frequency: f64,
    snaps_to: SnapsTo,
}

impl Range {
    /// The range with a finite minimum and a finite maximum that is not below it. XAML
    /// refuses NaN and infinite values (`ERROR_INVALID_DOUBLE_VALUE`) and raises
    /// `Maximum` to `Minimum`; here a limit that is not a number falls back to its default.
    fn coerced(mut self) -> Self {
        if !self.minimum.is_finite() {
            self.minimum = 0.0;
        }
        if !self.maximum.is_finite() {
            self.maximum = 100.0;
        }
        self.maximum = self.maximum.max(self.minimum);
        self
    }

    /// `RangeBase::CoerceValue`: `value` inside the range.
    fn coerce(&self, value: f64) -> f64 {
        if value.is_nan() {
            self.minimum
        } else {
            value.clamp(self.minimum, self.maximum)
        }
    }

    /// How many `TickFrequency` steps fit in the range and how many of them to skip
    /// between two marks, so a small frequency never draws marks closer than 1px
    /// (`TickBar`'s `ratioOfLogicalToVisibleTickMarks`).
    fn ticks(&self, track_length: f32) -> (usize, usize) {
        let count = self.span() / self.tick_frequency;
        if !(self.tick_frequency > 0.0 && count.is_finite()) {
            return (0, 1);
        }
        let visible = f64::from(track_length.max(1.0));
        (
            (count + 1e-9) as usize,
            (count / visible).ceil().max(1.0) as usize,
        )
    }

    fn span(&self) -> f64 {
        (self.maximum - self.minimum).max(0.0)
    }

    fn fraction(&self, value: f64) -> f32 {
        if self.span() <= f64::EPSILON {
            return 0.0;
        }
        ((value - self.minimum) / self.span()).clamp(0.0, 1.0) as f32
    }

    /// Snaps `value` as `Slider::SnapValue` does and clamps it to the range.
    fn snap(&self, value: f64) -> f64 {
        let step = match self.snaps_to {
            SnapsTo::StepValues => self.step_frequency,
            SnapsTo::Ticks => self.tick_frequency,
        };
        let snapped = if step > 0.0 {
            self.minimum + ((value - self.minimum) / step).round() * step
        } else {
            value
        };
        snapped.clamp(self.minimum, self.maximum.max(self.minimum))
    }

    /// `Slider::Step`: the value one `change` away, on a multiple of the change. With
    /// `SnapsTo="Ticks"` the arrow keys move by `TickFrequency` and `LargeChange`
    /// rounds to a multiple of it.
    fn step(&self, value: f64, small: f64, large: f64, use_small: bool, forward: bool) -> f64 {
        let tick = self.tick_frequency;
        let delta = match (self.snaps_to, use_small) {
            (SnapsTo::Ticks, true) => tick,
            (SnapsTo::Ticks, false) if tick > 0.0 => (large / tick).round() * tick,
            (SnapsTo::StepValues, true) => small,
            (_, false) => large,
        };
        let maximum = self.maximum.max(self.minimum);
        if delta <= 0.0 || !delta.is_finite() {
            return value;
        }
        let steps = value / delta;
        // Backward from an off-step maximum: the last step before it, so none is skipped.
        if !forward && value == maximum && (steps - steps.round()).abs() > 1e-9 {
            return (steps.floor() * delta).max(self.minimum);
        }
        // `GetClosestStep`.
        let target = if forward {
            value + delta
        } else {
            value - delta
        };
        let steps = target / delta;
        let steps = if (steps - steps.round()).abs() < 1e-9 {
            steps.round()
        } else {
            steps
        };
        let next = (steps.ceil() * delta).min(maximum);
        let previous = (steps.floor() * delta).max(self.minimum);
        if next - target < target - previous {
            next
        } else {
            previous
        }
        .clamp(self.minimum, maximum)
    }

    fn at(&self, fraction: f32) -> f64 {
        self.snap(self.minimum + f64::from(fraction.clamp(0.0, 1.0)) * self.span())
    }
}

#[derive(Default)]
struct SliderState {
    hovered: bool,
    thumb_hovered: bool,
    dragging: bool,
    track: Option<Bounds<Pixels>>,
}

type ChangeHandler = Rc<dyn Fn(f64, &mut Window, &mut App) + 'static>;

/// A WinUI `Slider`: picks a number from a range by dragging a thumb along a track.
///
/// The slider is controlled: pass the current [`value`](Self::value) and store the value
/// that [`on_change`](Self::on_change) receives.
///
/// ```
/// # use gpui::{Context, Window, prelude::*};
/// use gpui_winui_controls::basic_input::Slider;
///
/// struct Volume(f64);
///
/// impl Render for Volume {
///     fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
///         Slider::new("volume")
///             .header("Volume")
///             .range(0.0, 100.0)
///             .step_frequency(5.0)
///             .value(self.0)
///             .on_change(cx.processor(|volume, value, _, cx| {
///                 volume.0 = value;
///                 cx.notify();
///             }))
///     }
/// }
/// ```
#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    value: f64,
    range: Range,
    small_change: f64,
    large_change: f64,
    tick_placement: TickPlacement,
    vertical: bool,
    reversed: bool,
    header: Option<Content>,
    disabled: bool,
    thumb_tool_tip: bool,
    accessibility_label: Option<SharedString>,
    on_change: Option<ChangeHandler>,
    style: StyleRefinement,
}

impl Slider {
    /// Creates a horizontal slider over 0..100.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: 0.0,
            range: Range {
                minimum: 0.0,
                maximum: 100.0,
                step_frequency: 1.0,
                tick_frequency: 0.0,
                snaps_to: SnapsTo::StepValues,
            },
            small_change: 1.0,
            large_change: DEFAULT_LARGE_CHANGE,
            tick_placement: TickPlacement::Inline,
            vertical: false,
            reversed: false,
            header: None,
            disabled: false,
            thumb_tool_tip: true,
            accessibility_label: None,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets `Value`. A value outside the range shows as the nearest limit.
    pub fn value(mut self, value: f64) -> Self {
        self.value = value;
        self
    }

    /// Sets `Minimum` and `Maximum`. A maximum below the minimum counts as the minimum.
    pub fn range(mut self, minimum: f64, maximum: f64) -> Self {
        self.range.minimum = minimum;
        self.range.maximum = maximum;
        self
    }

    /// Sets `StepFrequency`.
    pub fn step_frequency(mut self, step: f64) -> Self {
        self.range.step_frequency = step;
        self
    }

    /// Sets `SmallChange` (arrow keys).
    pub fn small_change(mut self, change: f64) -> Self {
        self.small_change = change;
        self
    }

    /// Sets `LargeChange` (Page Up/Down).
    pub fn large_change(mut self, change: f64) -> Self {
        self.large_change = change;
        self
    }

    /// Sets `TickFrequency`.
    pub fn tick_frequency(mut self, frequency: f64) -> Self {
        self.range.tick_frequency = frequency;
        self
    }

    /// Sets `TickPlacement`.
    pub fn tick_placement(mut self, placement: TickPlacement) -> Self {
        self.tick_placement = placement;
        self
    }

    /// Sets `SnapsTo`.
    pub fn snaps_to(mut self, snaps_to: SnapsTo) -> Self {
        self.range.snaps_to = snaps_to;
        self
    }

    /// Sets `Orientation="Vertical"`.
    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    /// Sets `IsDirectionReversed`: the minimum is at the top (vertical) or the right
    /// (horizontal), and the arrow keys step the other way.
    pub fn direction_reversed(mut self, reversed: bool) -> Self {
        self.reversed = reversed;
        self
    }

    /// Sets `Header`.
    pub fn header(mut self, header: impl Into<Content>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// Sets `IsEnabled` to the opposite of `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets `IsThumbToolTipEnabled`.
    pub fn thumb_tool_tip(mut self, enabled: bool) -> Self {
        self.thumb_tool_tip = enabled;
        self
    }

    /// Sets the accessible name (`AutomationProperties.Name`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Handles `ValueChanged`: receives the requested value, already snapped.
    pub fn on_change(mut self, handler: impl Fn(f64, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for Slider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The fraction of the track under `position`.
fn fraction_at(track: Bounds<Pixels>, position: Point<Pixels>, vertical: bool) -> f32 {
    if vertical {
        let height = f32::from(track.size.height);
        if height <= 0.0 {
            return 0.0;
        }
        1.0 - f32::from(position.y - track.origin.y) / height
    } else {
        let width = f32::from(track.size.width);
        if width <= 0.0 {
            return 0.0;
        }
        f32::from(position.x - track.origin.x) / width
    }
}

fn fill(bounds: Bounds<Pixels>, brush: Brush, radius: f32, window: &mut Window) {
    Chrome {
        background: brush,
        background_sizing: BackgroundSizing::OuterBorderEdge,
        border_brush: Brush::Solid(Default::default()),
        border_thickness: Thickness::default(),
        corner_radius: CornerRadius::uniform(radius),
    }
    .paint(bounds, window);
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let style = theme.control_style("Slider", None);
        let state: Entity<SliderState> =
            window.use_keyed_state((self.id.clone(), "state"), cx, |_, _| {
                SliderState::default()
            });
        let focus = retained_focus((self.id.clone(), "focus"), window, cx);
        if self.disabled && state.read(cx).dragging {
            // `Slider::OnIsEnabledChanged` ends the drag.
            state.update(cx, |state, _| state.dragging = false);
        }
        let (hovered, thumb_hovered, dragging) = {
            let state = state.read(cx);
            (state.hovered, state.thumb_hovered, state.dragging)
        };
        let common = CommonState::from_flags(self.disabled, dragging, hovered);
        let thumb_state = CommonState::from_flags(self.disabled, dragging, thumb_hovered);
        let named = |name: &str| StateKeys::named(name).brush(&theme, common);
        let track_fill = named("SliderTrackFill");
        let value_fill = named("SliderTrackValueFill");
        let thumb_fill = named("SliderThumbBackground");
        let tick_fill = theme.brush(if self.disabled {
            keys::SLIDER_TICK_BAR_FILL_DISABLED
        } else {
            keys::SLIDER_TICK_BAR_FILL
        });
        let inline_tick_fill = theme.brush(keys::SLIDER_INLINE_TICK_BAR_FILL);
        let outer_thumb = theme.brush(keys::SLIDER_OUTER_THUMB_BACKGROUND);
        let thumb_border = theme.brush(keys::SLIDER_THUMB_BORDER_BRUSH);
        let thumb_radius = theme
            .corner_radius(keys::SLIDER_THUMB_CORNER_RADIUS)
            .top_left;
        let track_radius = style
            .corner_radius("CornerRadius")
            .unwrap_or_default()
            .top_left;
        let track_thickness = theme.double(keys::SLIDER_TRACK_THEME_HEIGHT) as f32;
        let pre = theme.double(keys::SLIDER_PRE_CONTENT_MARGIN) as f32;
        let tick_length = theme.double(keys::SLIDER_OUTSIDE_TICK_BAR_THEME_HEIGHT) as f32;
        let (thumb_w, thumb_h) = if self.vertical {
            (
                theme.double(keys::SLIDER_VERTICAL_THUMB_WIDTH) as f32,
                theme.double(keys::SLIDER_VERTICAL_THUMB_HEIGHT) as f32,
            )
        } else {
            (
                theme.double(keys::SLIDER_HORIZONTAL_THUMB_WIDTH) as f32,
                theme.double(keys::SLIDER_HORIZONTAL_THUMB_HEIGHT) as f32,
            )
        };
        let inner_size = theme.double(keys::SLIDER_INNER_THUMB_WIDTH) as f32;
        let spline = KeySpline::resource(&theme, keys::CONTROL_FAST_OUT_SLOW_IN_KEY_SPLINE);
        let scale_duration = duration(
            &theme,
            match thumb_state {
                CommonState::Normal | CommonState::Disabled => {
                    keys::CONTROL_FAST_ANIMATION_DURATION
                }
                _ => keys::CONTROL_NORMAL_ANIMATION_DURATION,
            },
        );
        let inner_scale = transition_value(
            (self.id.clone(), "inner-thumb"),
            inner_thumb_scale(thumb_state),
            scale_duration,
            spline,
            window,
            cx,
        );

        let range = self.range.coerced();
        let value = range.coerce(self.value);
        let reversed = self.reversed;
        // The thumb position along the track, 0 at the bottom (vertical) or left.
        let along = move |fraction: f32| if reversed { 1.0 - fraction } else { fraction };
        let fraction = along(range.fraction(value));
        let vertical = self.vertical;
        let tick_placement = self.tick_placement;
        let focus_visual = keyboard_focused(&focus, window).then(|| {
            style
                .thickness("FocusVisualMargin")
                .unwrap_or(Thickness::uniform(-3.0))
        });
        let focus_radius = theme.corner_radius(keys::CONTROL_CORNER_RADIUS);
        let disabled = self.disabled;
        let on_change = self.on_change.clone();
        let paint_state = state.clone();
        let paint_theme = theme.clone();

        let body = canvas(
            |bounds, _, _| bounds,
            move |bounds: Bounds<Pixels>, _, window, cx| {
                // The thumb travels the track inset by half its length.
                let track = if vertical {
                    Bounds {
                        origin: point(bounds.origin.x, bounds.origin.y + px(thumb_h / 2.0)),
                        size: size(bounds.size.width, bounds.size.height - px(thumb_h)),
                    }
                } else {
                    Bounds {
                        origin: point(bounds.origin.x + px(thumb_w / 2.0), bounds.origin.y),
                        size: size(bounds.size.width - px(thumb_w), bounds.size.height),
                    }
                };
                paint_state.update(cx, |state, _| state.track = Some(track));
                if let Some(margin) = focus_visual {
                    paint_focus_visual(bounds, focus_radius, margin, &paint_theme, window);
                }
                let thickness = px(track_thickness);
                let (track_rect, decrease_rect, thumb_center) = if vertical {
                    let x = bounds.origin.x + px(pre);
                    let center_y = track.origin.y + track.size.height * (1.0 - fraction);
                    (
                        Bounds {
                            origin: point(x, bounds.origin.y),
                            size: size(thickness, bounds.size.height),
                        },
                        if reversed {
                            Bounds {
                                origin: point(x, bounds.origin.y),
                                size: size(
                                    thickness,
                                    (center_y - bounds.origin.y - px(thumb_h / 2.0)).max(px(0.0)),
                                ),
                            }
                        } else {
                            Bounds {
                                origin: point(x, center_y + px(thumb_h / 2.0)),
                                size: size(
                                    thickness,
                                    (bounds.origin.y + bounds.size.height
                                        - center_y
                                        - px(thumb_h / 2.0))
                                    .max(px(0.0)),
                                ),
                            }
                        },
                        point(x + thickness / 2.0, center_y),
                    )
                } else {
                    let y = bounds.origin.y + px(pre);
                    let center_x = track.origin.x + track.size.width * fraction;
                    (
                        Bounds {
                            origin: point(bounds.origin.x, y),
                            size: size(bounds.size.width, thickness),
                        },
                        if reversed {
                            let start = center_x + px(thumb_w / 2.0);
                            Bounds {
                                origin: point(start, y),
                                size: size(
                                    (bounds.origin.x + bounds.size.width - start).max(px(0.0)),
                                    thickness,
                                ),
                            }
                        } else {
                            Bounds {
                                origin: point(bounds.origin.x, y),
                                size: size(
                                    (center_x - bounds.origin.x - px(thumb_w / 2.0)).max(px(0.0)),
                                    thickness,
                                ),
                            }
                        },
                        point(center_x, y + thickness / 2.0),
                    )
                };
                fill(track_rect, track_fill.clone(), track_radius, window);
                fill(decrease_rect, value_fill.clone(), track_radius, window);

                // TickBars: one 1px mark per TickFrequency, centered on each value.
                if range.tick_frequency > 0.0 && tick_placement != TickPlacement::None {
                    let length = if vertical {
                        track.size.height
                    } else {
                        track.size.width
                    };
                    let (count, stride) = range.ticks(f32::from(length));
                    let mut marks = Vec::with_capacity(count / stride + 1);
                    for index in (0..=count).step_by(stride) {
                        let value = range.minimum + index as f64 * range.tick_frequency;
                        marks.push(along(range.fraction(value)));
                    }
                    let mut bars: Vec<(f32, f32, Brush)> = Vec::new();
                    let before = pre - TICK_GAP - tick_length;
                    let after = pre + track_thickness + TICK_GAP;
                    if matches!(
                        tick_placement,
                        TickPlacement::TopLeft | TickPlacement::Outside
                    ) {
                        bars.push((before, tick_length, tick_fill.clone()));
                    }
                    if matches!(
                        tick_placement,
                        TickPlacement::BottomRight | TickPlacement::Outside
                    ) {
                        bars.push((after, tick_length, tick_fill.clone()));
                    }
                    if tick_placement == TickPlacement::Inline {
                        bars.push((pre, track_thickness, inline_tick_fill.clone()));
                    }
                    for (offset, length, brush) in bars {
                        for &mark in &marks {
                            let rect = if vertical {
                                let y = track.origin.y + track.size.height * (1.0 - mark);
                                Bounds {
                                    origin: point(
                                        bounds.origin.x + px(offset),
                                        y - px(TICK_WIDTH / 2.0),
                                    ),
                                    size: size(px(length), px(TICK_WIDTH)),
                                }
                            } else {
                                let x = track.origin.x + track.size.width * mark;
                                Bounds {
                                    origin: point(
                                        x - px(TICK_WIDTH / 2.0),
                                        bounds.origin.y + px(offset),
                                    ),
                                    size: size(px(TICK_WIDTH), px(length)),
                                }
                            };
                            fill(rect, brush.clone(), 0.0, window);
                        }
                    }
                }

                // Thumb: the outer Border (Margin="-2") and the scaled SliderInnerThumb.
                let outer = size(
                    px(thumb_w + 2.0 * THUMB_OUTSET),
                    px(thumb_h + 2.0 * THUMB_OUTSET),
                );
                Chrome {
                    background: outer_thumb.clone(),
                    background_sizing: BackgroundSizing::InnerBorderEdge,
                    border_brush: thumb_border.clone(),
                    border_thickness: Thickness::uniform(THUMB_BORDER),
                    corner_radius: CornerRadius::uniform(thumb_radius),
                }
                .paint(
                    Bounds {
                        origin: point(
                            thumb_center.x - outer.width / 2.0,
                            thumb_center.y - outer.height / 2.0,
                        ),
                        size: outer,
                    },
                    window,
                );
                let inner = px(inner_size * inner_scale);
                fill(
                    Bounds {
                        origin: point(thumb_center.x - inner / 2.0, thumb_center.y - inner / 2.0),
                        size: size(inner, inner),
                    },
                    thumb_fill.clone(),
                    f32::from(inner) / 2.0,
                    window,
                );

                // Pointer capture while dragging: follow the pointer anywhere.
                if !paint_state.read(cx).dragging || disabled {
                    return;
                }
                if let Some(moved) = on_change.clone() {
                    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                        if phase == DispatchPhase::Bubble
                            && event.pressed_button == Some(MouseButton::Left)
                        {
                            let next =
                                range.at(along(fraction_at(track, event.position, vertical)));
                            if next != value {
                                moved(next, window, cx);
                            }
                        }
                    });
                }
                let released = paint_state.clone();
                window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Bubble && event.button == MouseButton::Left {
                        released.update(cx, |state, cx| {
                            state.dragging = false;
                            cx.notify();
                        });
                    }
                });
            },
        )
        .absolute()
        .inset_0()
        .size_full();

        // Thumb tooltip while dragging (IsThumbToolTipEnabled), above or left of the thumb.
        let tooltip = (dragging && self.thumb_tool_tip)
            .then(|| state.read(cx).track)
            .flatten()
            .map(|track| {
                let tool_tip_style = theme.control_style("ToolTip", None);
                let text = TextSpec::control(&theme)
                    .with_size(theme.double(keys::TOOL_TIP_CONTENT_THEME_FONT_SIZE) as f32);
                let padding = tool_tip_style.thickness("Padding").unwrap_or_default();
                let border = tool_tip_style
                    .thickness("BorderThickness")
                    .unwrap_or_default();
                let (position, anchor) = if vertical {
                    let y = track.origin.y + track.size.height * (1.0 - fraction);
                    (
                        point(track.origin.x - px(thumb_w), y),
                        gpui::Anchor::TopRight,
                    )
                } else {
                    let x = track.origin.x + track.size.width * fraction;
                    (
                        point(x, track.origin.y - px(thumb_h / 2.0)),
                        gpui::Anchor::BottomCenter,
                    )
                };
                deferred(
                    anchored().position(position).anchor(anchor).child(
                        div()
                            .relative()
                            .pl(px(padding.left + border.left))
                            .pt(px(padding.top + border.top))
                            .pr(px(padding.right + border.right))
                            .pb(px(padding.bottom + border.bottom))
                            .font(text.font())
                            .text_size(text.size)
                            .line_height(text.line_height(window))
                            .text_color(hsla(theme.color(keys::TOOL_TIP_FOREGROUND_BRUSH)))
                            .child(chrome_layer_with_focus(
                                Chrome {
                                    background: theme.brush(keys::TOOL_TIP_BACKGROUND_BRUSH),
                                    background_sizing: BackgroundSizing::InnerBorderEdge,
                                    border_brush: theme.brush(keys::TOOL_TIP_BORDER_BRUSH),
                                    border_thickness: border,
                                    corner_radius: tool_tip_style
                                        .corner_radius("CornerRadius")
                                        .unwrap_or_default(),
                                },
                                None,
                                &theme,
                            ))
                            .child(format!("{value}")),
                    ),
                )
                .with_priority(200)
            });

        let length = if vertical {
            theme.double(keys::SLIDER_VERTICAL_WIDTH)
        } else {
            theme.double(keys::SLIDER_HORIZONTAL_HEIGHT)
        } as f32;
        let hover = state.clone();
        let thumb_hover = state.clone();
        let down = state.clone();
        let key_change = self.on_change.clone();
        let down_change = self.on_change.clone();
        let small = self.small_change;
        let large = self.large_change;
        let thumb_size = (thumb_w, thumb_h);
        let mut container = div()
            .id((self.id.clone(), "container"))
            .relative()
            .flex_1()
            .on_hover(move |hovered, _, cx| {
                hover.update(cx, |state, cx| {
                    state.hovered = *hovered;
                    cx.notify();
                })
            })
            .on_mouse_move(move |event: &MouseMoveEvent, _, cx| {
                thumb_hover.update(cx, |state, cx| {
                    let over = state.track.is_some_and(|track| {
                        let center = if vertical {
                            point(
                                track.center().x,
                                track.origin.y + track.size.height * (1.0 - fraction),
                            )
                        } else {
                            point(
                                track.origin.x + track.size.width * fraction,
                                track.center().y,
                            )
                        };
                        (event.position.x - center.x).abs() <= px(thumb_size.0 / 2.0 + THUMB_OUTSET)
                            && (event.position.y - center.y).abs()
                                <= px(thumb_size.1 / 2.0 + THUMB_OUTSET)
                    });
                    if over != state.thumb_hovered {
                        state.thumb_hovered = over;
                        cx.notify();
                    }
                })
            })
            .child(body);
        container = if vertical {
            container.min_w(px(length)).w(px(length))
        } else {
            container.min_h(px(length)).h(px(length))
        };
        if !self.disabled {
            let focus_on_down = focus.clone();
            container = container.on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, cx| {
                    focus_on_down.focus(window, cx);
                    let track = down.update(cx, |state, cx| {
                        state.dragging = true;
                        cx.notify();
                        state.track
                    });
                    if let (Some(track), Some(on_change)) = (track, down_change.as_ref()) {
                        let next = range.at(along(fraction_at(track, event.position, vertical)));
                        if next != value {
                            on_change(next, window, cx);
                        }
                    }
                },
            );
        }

        let header_margin = theme.thickness(keys::SLIDER_TOP_HEADER_MARGIN);
        let header_color = theme.color(if self.disabled {
            keys::SLIDER_HEADER_FOREGROUND_DISABLED
        } else {
            keys::SLIDER_HEADER_FOREGROUND
        });
        let text = TextSpec::control(&theme);
        let mut root = div()
            .id(self.id.clone())
            .role(gpui::Role::Slider)
            .test_support()
            .aria_numeric_value(value)
            .aria_min_numeric_value(range.minimum)
            .aria_max_numeric_value(range.maximum)
            .aria_numeric_value_step(small)
            .aria_orientation(if vertical {
                Orientation::Vertical
            } else {
                Orientation::Horizontal
            })
            .track_focus(&focus.tab_stop(!self.disabled))
            .flex()
            .flex_col()
            .flex_none()
            .font(text.font())
            .text_size(text.size)
            .line_height(text.line_height(window));
        if let Some(label) = accessible_name(self.accessibility_label, self.header.as_ref()) {
            root = root.aria_label(label);
        }
        if let (Some(on_change), false) = (self.on_change, self.disabled) {
            // `RangeBaseAutomationPeer::SetValue`, and the steps of the arrow keys.
            let request = Rc::new(move |next: f64, window: &mut Window, cx: &mut App| {
                if next != value {
                    on_change(next, window, cx);
                }
            });
            let (up, down) = (request.clone(), request.clone());
            root = root
                .on_a11y_action(AccessibleAction::Increment, move |_, window, cx| {
                    up(range.step(value, small, large, true, true), window, cx)
                })
                .on_a11y_action(AccessibleAction::Decrement, move |_, window, cx| {
                    down(range.step(value, small, large, true, false), window, cx)
                })
                .on_a11y_action(AccessibleAction::SetValue, move |data, window, cx| {
                    if let Some(ActionData::NumericValue(next)) = data {
                        request(range.coerce(*next), window, cx);
                    }
                });
        }
        if !self.disabled {
            root = root.on_key_down(move |event: &KeyDownEvent, window, cx| {
                let Some(on_change) = key_change.as_ref() else {
                    return;
                };
                // Slider::OnKeyDown: arrows step SmallChange (the other way when
                // IsDirectionReversed), Page keys LargeChange.
                let step = |use_small, forward| range.step(value, small, large, use_small, forward);
                let next = match event.keystroke.key.as_str() {
                    "left" | "down" => step(true, reversed),
                    "right" | "up" => step(true, !reversed),
                    "pagedown" => step(false, false),
                    "pageup" => step(false, true),
                    "home" => range.minimum,
                    "end" => range.maximum,
                    _ => return,
                };
                cx.stop_propagation();
                if next != value {
                    on_change(next, window, cx);
                }
            });
        }
        root.children(self.header.map(|header| {
            div()
                .mt(px(header_margin.top))
                .mb(px(header_margin.bottom))
                .text_color(hsla(header_color))
                .child(header.into_any())
        }))
        .child(container)
        .children(tooltip)
        .refine_style(&self.style)
        .a11y_disabled(disabled)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snaps_to_steps_and_ticks() {
        let mut range = Range {
            minimum: 0.0,
            maximum: 100.0,
            step_frequency: 10.0,
            tick_frequency: 20.0,
            snaps_to: SnapsTo::StepValues,
        };
        assert_eq!(range.snap(14.0), 10.0);
        assert_eq!(range.at(0.56), 60.0);
        range.snaps_to = SnapsTo::Ticks;
        assert_eq!(range.snap(14.0), 20.0);
        assert_eq!(range.snap(140.0), 100.0);
    }

    #[test]
    fn odd_ranges_neither_panic_nor_draw_endless_ticks() {
        let range = |minimum, maximum, tick_frequency| {
            Range {
                minimum,
                maximum,
                step_frequency: 1.0,
                tick_frequency,
                snaps_to: SnapsTo::StepValues,
            }
            .coerced()
        };
        for (minimum, maximum) in [
            (f64::NAN, f64::NAN),
            (f64::NEG_INFINITY, f64::INFINITY),
            (10.0, 5.0),
        ] {
            let range = range(minimum, maximum, 1.0);
            assert!(range.at(0.5).is_finite());
            assert!(range.coerce(f64::NAN).is_finite());
            assert_eq!(range.fraction(range.coerce(f64::NAN)), 0.0);
        }
        assert_eq!(range(0.0, 100.0, 1.0).coerce(140.0), 100.0);
        // One mark per value while they fit, then one mark per pixel at most.
        assert_eq!(range(0.0, 100.0, 10.0).ticks(200.0), (10, 1));
        let (count, stride) = range(0.0, 1.0e9, 1.0e-3).ticks(200.0);
        assert!(count / stride <= 200);
        assert_eq!(
            range(0.0, 1.0, f64::MIN_POSITIVE / 1.0e10).ticks(200.0).0,
            0
        );
    }

    #[test]
    fn keys_step_as_slider_step_does() {
        let mut range = Range {
            minimum: 0.0,
            maximum: 100.0,
            step_frequency: 10.0,
            tick_frequency: 20.0,
            snaps_to: SnapsTo::Ticks,
        };
        // Ticks: SmallChange is ignored and LargeChange rounds to a multiple of the ticks.
        assert_eq!(range.step(0.0, 1.0, 10.0, true, true), 20.0);
        assert_eq!(range.step(40.0, 1.0, 10.0, true, false), 20.0);
        assert_eq!(range.step(40.0, 1.0, 50.0, false, true), 100.0);
        // The last tick before an off-tick maximum is not skipped.
        range.maximum = 90.0;
        assert_eq!(range.step(90.0, 1.0, 10.0, true, false), 80.0);
        // StepValues: keys move by SmallChange, not by StepFrequency.
        range.snaps_to = SnapsTo::StepValues;
        assert_eq!(range.step(0.0, 1.0, 10.0, true, true), 1.0);
        assert_eq!(range.step(0.0, 1.0, 10.0, true, false), 0.0);
        assert_eq!(range.step(0.3, 0.1, 10.0, true, false).round(), 0.0);
    }
}
