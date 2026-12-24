//! `ScrollBar`.
//!
//! Port of `DefaultScrollBarStyle` in `controls/dev/CommonStyles/ScrollBar_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`) and the in-box
//! `ScrollBar_Partial.cpp`. The mouse template is a five-part track: a small decrease
//! `RepeatButton` (an arrow), a large decrease `RepeatButton`, the `Thumb`, a large
//! increase `RepeatButton`, and a small increase arrow, over a rounded `TrackRect`.
//!
//! Two visual state groups drive it:
//! - `ScrollingIndicatorStates`: `MouseIndicator` shows the bar; `NoIndicator` fades
//!   everything out over `ScrollBarOpacityChangeDuration` and collapses it. The host
//!   (`ScrollViewer`/`ScrollView`) picks the state.
//! - `ConsciousStates`: with dynamic scroll bars (Windows' default) the bar is
//!   `Collapsed` (a thin thumb only) and `Expanded` while the pointer is over it: after
//!   `ScrollBarExpandBeginTime` the thumb widens to `ScrollBarSize` over
//!   `ScrollBarExpandDuration` (KeySpline `0,0,0,1`) and the arrows and track fade in
//!   over `ScrollBarOpacityChangeDuration`; leaving contracts it after
//!   `ScrollBarContractBeginTime`.
//!
//! The thumb is a `Rectangle` filled with the thumb brush and stroked with a transparent
//! `ScrollBarThumbStrokeThickness` stroke, so the visible bar is the thumb inset by half
//! the stroke on every side (2 px collapsed, 6 px expanded).

use std::{
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    App, Axis, Bounds, ElementId, Entity, InteractiveElement, IntoElement, MouseButton,
    MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Point, RenderOnce,
    StatefulInteractiveElement, Styled, Task, Window, canvas, div, point, px, size,
};
use gpui_base::{ScrollbarHandle, TestSupportExt, motion::Easing};
use gpui_winui_core::{
    icons::glyphs,
    paint::{Chrome, hsla},
    text::TextSpec,
    theme,
    visual_state::duration,
};
use gpui_winui_theme::{Brush, Color, CornerRadius, Theme, Thickness, keys};

use crate::common::style::StyleExt;

/// `RepeatButton.Delay` default (250 ms) before a held arrow or track starts repeating.
const REPEAT_DELAY: Duration = Duration::from_millis(250);
/// `Interval="50"` on the template's `RepeatButton`s.
const REPEAT_INTERVAL: Duration = Duration::from_millis(50);
/// `Root.Opacity` in the `Disabled` state.
const DISABLED_OPACITY: f32 = 0.5;

/// `ScrollBar.IndicatorMode`, set by the host's `ScrollingIndicatorStates`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ScrollingIndicatorMode {
    /// `None`: the bar is faded out and does not take input.
    #[default]
    None,
    /// `MouseIndicator`: the bar is shown and takes input.
    MouseIndicator,
}

/// Pointer interaction a host needs to know about to keep its indicators showing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct ScrollBarInput {
    /// The pointer is over the bar.
    pub pointer_over: bool,
    /// The thumb is dragged or an arrow or track part is held (`IsScrollingWithMouse`).
    pub scrolling_with_mouse: bool,
}

type InputHandler = Rc<dyn Fn(ScrollBarInput, &mut Window, &mut App)>;

/// The parts of the mouse template, along the bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    SmallDecrease,
    LargeDecrease,
    Thumb,
    LargeIncrease,
    SmallIncrease,
}

/// Values of the XAML `RangeBase` the bar reflects, along its axis.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub(crate) struct Range {
    /// `Value`: the scroll offset.
    pub value: f32,
    /// `Maximum`: the scrollable length.
    pub maximum: f32,
    /// `ViewportSize`.
    pub viewport: f32,
}

impl Range {
    pub(crate) fn of(handle: &dyn ScrollbarHandle, axis: Axis) -> Self {
        let viewport = handle.viewport_bounds().size;
        let content = handle.content_size();
        let offset = handle.offset();
        let (viewport, content, offset) = match axis {
            Axis::Vertical => (viewport.height, content.height, offset.y),
            Axis::Horizontal => (viewport.width, content.width, offset.x),
        };
        let maximum = f32::from(content - viewport).max(0.0);
        Self {
            value: (-f32::from(offset)).clamp(0.0, maximum),
            maximum,
            viewport: f32::from(viewport).max(0.0),
        }
    }
}

/// Lengths along the bar, from `ScrollBar::UpdateTrackLayout`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TrackLayout {
    /// Length of each small `RepeatButton` (`ScrollBarSize`).
    pub button: f32,
    /// Start of the thumb along the bar.
    pub thumb_start: f32,
    /// Thumb length; zero when the thumb is hidden.
    pub thumb_length: f32,
    /// Bar length.
    pub length: f32,
}

impl TrackLayout {
    /// `ConvertViewportSizeToDisplayUnits` and `UpdateIndicatorLengths`: the thumb
    /// spans `viewport / (viewport + range)` of the track between the arrows, at least
    /// the thumb's minimum length, and is hidden when the track is shorter than that.
    pub(crate) fn new(length: f32, button: f32, min_thumb: f32, range: Range) -> Self {
        let track = (length - 2.0 * button).max(0.0);
        let mut thumb =
            (track * range.viewport / (range.viewport + range.maximum).max(1.0)).round();
        if track < min_thumb {
            thumb = 0.0;
        } else {
            thumb = thumb.max(min_thumb).min(track);
        }
        let multiplier = if range.maximum > 0.0 {
            range.value / range.maximum
        } else {
            0.0
        };
        Self {
            button,
            thumb_start: button + (multiplier * (track - thumb)).max(0.0),
            thumb_length: thumb,
            length,
        }
    }

    pub(crate) fn part_at(&self, along: f32) -> Part {
        if along < self.button {
            Part::SmallDecrease
        } else if along >= self.length - self.button {
            Part::SmallIncrease
        } else if self.thumb_length > 0.0 && along < self.thumb_start {
            Part::LargeDecrease
        } else if self.thumb_length > 0.0 && along < self.thumb_start + self.thumb_length {
            Part::Thumb
        } else if self.thumb_length > 0.0 {
            Part::LargeIncrease
        } else if along < self.length / 2.0 {
            Part::LargeDecrease
        } else {
            Part::LargeIncrease
        }
    }

    /// The value for a thumb whose start is at `thumb_start`.
    pub(crate) fn value_for_thumb(&self, thumb_start: f32, range: Range) -> f32 {
        let travel = self.length - 2.0 * self.button - self.thumb_length;
        if travel <= 0.0 {
            return range.value;
        }
        ((thumb_start - self.button) / travel * range.maximum).clamp(0.0, range.maximum)
    }
}

/// The two-state timelines of the template: progress toward "on" for the thumb's size
/// (spline-eased) and for opacity (linear), each starting after a begin time.
#[derive(Clone, Copy, Debug)]
struct Timeline {
    on: bool,
    since: Instant,
    from_size: f32,
    from_opacity: f32,
}

#[derive(Clone, Copy, Debug)]
struct Timing {
    begin_on: Duration,
    begin_off: Duration,
    size: Duration,
    opacity: Duration,
}

impl Timeline {
    fn new(on: bool) -> Self {
        let value = if on { 1.0 } else { 0.0 };
        Self {
            on,
            since: Instant::now(),
            from_size: value,
            from_opacity: value,
        }
    }

    /// Returns `(size progress, opacity progress, settled)`.
    fn sample(&self, now: Instant, timing: Timing) -> (f32, f32, bool) {
        let target = if self.on { 1.0 } else { 0.0 };
        let begin = if self.on {
            timing.begin_on
        } else {
            timing.begin_off
        };
        let elapsed = now.saturating_duration_since(self.since);
        if elapsed < begin {
            return (self.from_size, self.from_opacity, false);
        }
        let local = elapsed - begin;
        let progress = |duration: Duration| {
            if duration.is_zero() {
                1.0
            } else {
                (local.as_secs_f32() / duration.as_secs_f32()).min(1.0)
            }
        };
        let size_t = key_spline().sample(progress(timing.size));
        let opacity_t = progress(timing.opacity);
        let size = self.from_size + (target - self.from_size) * size_t;
        let opacity = self.from_opacity + (target - self.from_opacity) * opacity_t;
        let settled = progress(timing.size) >= 1.0 && opacity_t >= 1.0;
        (size, opacity, settled)
    }

    fn set(&mut self, on: bool, now: Instant, timing: Timing) {
        if self.on == on {
            return;
        }
        let (size, opacity, _) = self.sample(now, timing);
        *self = Self {
            on,
            since: now,
            from_size: size,
            from_opacity: opacity,
        };
    }
}

/// `KeySpline="0,0,0,1"` of the template's `SplineDoubleKeyFrame`s.
fn key_spline() -> Easing {
    Easing::cubic_bezier(0.0, 0.0, 0.0, 1.0).unwrap_or(Easing::EaseOut)
}

struct Drag {
    /// Pointer position minus thumb start, along the bar, at the press.
    grab: f32,
}

pub(crate) struct ScrollBarState {
    bounds: Bounds<Pixels>,
    hovered: bool,
    hovered_part: Option<Part>,
    pressed: Option<Part>,
    drag: Option<Drag>,
    repeat: Option<Task<()>>,
    wake: Option<Task<()>>,
    conscious: Timeline,
    indicator: Timeline,
    reported: ScrollBarInput,
}

impl ScrollBarState {
    fn new() -> Self {
        Self {
            bounds: Bounds::default(),
            hovered: false,
            hovered_part: None,
            pressed: None,
            drag: None,
            repeat: None,
            wake: None,
            conscious: Timeline::new(false),
            indicator: Timeline::new(false),
            reported: ScrollBarInput::default(),
        }
    }
}

/// Resource-derived metrics of the template.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Metrics {
    /// `ScrollBarSize`.
    pub size: f32,
    /// `ScrollBar{Vertical,Horizontal}ThumbMinHeight/Width` along the bar.
    pub min_thumb: f32,
    /// The collapsed thumb breadth (`ScrollBarVerticalThumbMinWidth`).
    pub collapsed_breadth: f32,
    /// `ScrollBarThumbOffset`.
    pub thumb_offset: f32,
    /// `ScrollBarThumbStrokeThickness`.
    pub stroke: f32,
    conscious: Timing,
    indicator: Timing,
    corner_radius: f32,
}

impl Metrics {
    pub(crate) fn new(theme: &Theme, axis: Axis) -> Self {
        let style = theme.control_style("ScrollBar", None);
        let (min_thumb, collapsed) = match axis {
            Axis::Vertical => (
                keys::SCROLL_BAR_VERTICAL_THUMB_MIN_HEIGHT,
                keys::SCROLL_BAR_VERTICAL_THUMB_MIN_WIDTH,
            ),
            Axis::Horizontal => (
                keys::SCROLL_BAR_HORIZONTAL_THUMB_MIN_WIDTH,
                keys::SCROLL_BAR_HORIZONTAL_THUMB_MIN_HEIGHT,
            ),
        };
        let opacity = duration(theme, keys::SCROLL_BAR_OPACITY_CHANGE_DURATION);
        Self {
            size: theme.double(keys::SCROLL_BAR_SIZE) as f32,
            min_thumb: theme.double(min_thumb) as f32,
            collapsed_breadth: theme.double(collapsed) as f32,
            thumb_offset: theme.double(keys::SCROLL_BAR_THUMB_OFFSET) as f32,
            stroke: theme.double(keys::SCROLL_BAR_THUMB_STROKE_THICKNESS) as f32,
            conscious: Timing {
                begin_on: duration(theme, keys::SCROLL_BAR_EXPAND_BEGIN_TIME),
                begin_off: duration(theme, keys::SCROLL_BAR_CONTRACT_BEGIN_TIME),
                size: duration(theme, keys::SCROLL_BAR_EXPAND_DURATION),
                opacity,
            },
            // MouseIndicator applies its setters at once; NoIndicator fades out over
            // ScrollBarOpacityChangeDuration and contracts over ScrollBarContractDuration.
            indicator: Timing {
                begin_on: Duration::ZERO,
                begin_off: Duration::ZERO,
                size: duration(theme, keys::SCROLL_BAR_CONTRACT_DURATION),
                opacity,
            },
            corner_radius: style
                .corner_radius("CornerRadius")
                .map_or(0.0, |r| r.top_left),
        }
    }

    pub(crate) fn layout(&self, length: f32, range: Range) -> TrackLayout {
        TrackLayout::new(length, self.size, self.min_thumb, range)
    }
}

/// A WinUI `ScrollBar` that scrolls a GPUI scroll handle.
///
/// Hosts place it over their viewport; it reads the handle's offset, viewport, and
/// content size each frame and writes the offset back for arrow, track, and thumb input.
#[derive(IntoElement)]
pub struct ScrollBar {
    id: ElementId,
    axis: Axis,
    handle: Rc<dyn ScrollbarHandle>,
    indicator: ScrollingIndicatorMode,
    conscious: bool,
    disabled: bool,
    small_change: f32,
    large_change: Option<f32>,
    on_input: Option<InputHandler>,
}

impl ScrollBar {
    /// A bar for `axis` over `handle`.
    pub fn new<H: ScrollbarHandle + Clone>(
        id: impl Into<ElementId>,
        axis: Axis,
        handle: &H,
    ) -> Self {
        Self {
            id: id.into(),
            axis,
            handle: Rc::new(handle.clone()),
            indicator: ScrollingIndicatorMode::MouseIndicator,
            conscious: true,
            disabled: false,
            small_change: 0.0,
            large_change: None,
            on_input: None,
        }
    }

    /// A vertical bar.
    pub fn vertical<H: ScrollbarHandle + Clone>(id: impl Into<ElementId>, handle: &H) -> Self {
        Self::new(id, Axis::Vertical, handle)
    }

    /// A horizontal bar.
    pub fn horizontal<H: ScrollbarHandle + Clone>(id: impl Into<ElementId>, handle: &H) -> Self {
        Self::new(id, Axis::Horizontal, handle)
    }

    /// Sets `IndicatorMode`.
    pub fn indicator_mode(mut self, mode: ScrollingIndicatorMode) -> Self {
        self.indicator = mode;
        self
    }

    /// Whether the bar collapses to a thin indicator until hovered (Windows' dynamic
    /// scroll bars). When `false`, the bar is always expanded.
    pub fn conscious(mut self, conscious: bool) -> Self {
        self.conscious = conscious;
        self
    }

    /// Sets `IsEnabled` to the opposite of `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets `SmallChange` in pixels: the arrow step.
    pub fn small_change(mut self, change: f32) -> Self {
        self.small_change = change;
        self
    }

    /// Sets `LargeChange` in pixels: the track step. Defaults to the viewport length.
    pub fn large_change(mut self, change: f32) -> Self {
        self.large_change = Some(change);
        self
    }

    /// Reports pointer-over and scrolling-with-mouse changes.
    pub fn on_input(
        mut self,
        handler: impl Fn(ScrollBarInput, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_input = Some(Rc::new(handler));
        self
    }
}

/// The colors of one frame.
#[derive(Clone)]
struct Paint {
    track_fill: Brush,
    track_stroke: Brush,
    track_stroke_thickness: f32,
    background: Brush,
    thumb: Color,
}

struct Shared {
    axis: Axis,
    handle: Rc<dyn ScrollbarHandle>,
    state: Entity<ScrollBarState>,
    metrics: Metrics,
    small_change: f32,
    large_change: Option<f32>,
    on_input: Option<InputHandler>,
}

impl Shared {
    fn along(&self, position: Point<Pixels>, bounds: Bounds<Pixels>) -> f32 {
        match self.axis {
            Axis::Vertical => f32::from(position.y - bounds.origin.y),
            Axis::Horizontal => f32::from(position.x - bounds.origin.x),
        }
    }

    fn length(&self, bounds: Bounds<Pixels>) -> f32 {
        f32::from(bounds.size.along(self.axis))
    }

    fn range(&self) -> Range {
        Range::of(self.handle.as_ref(), self.axis)
    }

    fn set_value(&self, value: f32, window: &mut Window) {
        let range = self.range();
        let value = value.clamp(0.0, range.maximum);
        let mut offset = self.handle.offset();
        match self.axis {
            Axis::Vertical => offset.y = px(-value),
            Axis::Horizontal => offset.x = px(-value),
        }
        self.handle.set_offset(offset);
        window.refresh();
    }

    /// Applies one step of `part`. Returns `false` when a held large part reached the
    /// pointer, which ends the repeat.
    fn step(
        &self,
        part: Part,
        pointer: Option<f32>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
    ) -> bool {
        let range = self.range();
        let large = self.large_change.unwrap_or(range.viewport);
        if let Some(pointer) = pointer {
            let layout = self.metrics.layout(self.length(bounds), range);
            if layout.part_at(pointer) != part {
                return false;
            }
        }
        let delta = match part {
            Part::SmallDecrease => -self.small_change,
            Part::SmallIncrease => self.small_change,
            Part::LargeDecrease => -large,
            Part::LargeIncrease => large,
            Part::Thumb => 0.0,
        };
        self.set_value(range.value + delta, window);
        true
    }

    fn report(&self, window: &mut Window, cx: &mut App) {
        let (input, changed) = self.state.update(cx, |state, _| {
            let input = ScrollBarInput {
                pointer_over: state.hovered,
                scrolling_with_mouse: state.pressed.is_some(),
            };
            let changed = input != state.reported;
            state.reported = input;
            (input, changed)
        });
        if changed && let Some(on_input) = &self.on_input {
            on_input(input, window, cx);
        }
    }
}

trait AlongAxis {
    fn along(&self, axis: Axis) -> Pixels;
}

impl AlongAxis for gpui::Size<Pixels> {
    fn along(&self, axis: Axis) -> Pixels {
        match axis {
            Axis::Vertical => self.height,
            Axis::Horizontal => self.width,
        }
    }
}

fn press(shared: &Rc<Shared>, position: Point<Pixels>, window: &mut Window, cx: &mut App) {
    let bounds = shared.state.read(cx).bounds;
    let range = shared.range();
    let layout = shared.metrics.layout(shared.length(bounds), range);
    let along = shared.along(position, bounds);
    let part = layout.part_at(along);
    shared.state.update(cx, |state, cx| {
        state.pressed = Some(part);
        state.drag = (part == Part::Thumb).then_some(Drag {
            grab: along - layout.thumb_start,
        });
        cx.notify();
    });
    if part != Part::Thumb {
        let pointer = matches!(part, Part::LargeDecrease | Part::LargeIncrease).then_some(along);
        shared.step(part, pointer, bounds, window);
        let repeat_shared = shared.clone();
        let task = window.spawn(cx, async move |cx| {
            let mut wait = REPEAT_DELAY;
            loop {
                cx.background_executor().timer(wait).await;
                wait = REPEAT_INTERVAL;
                let keep_going = cx
                    .update(|window, cx| {
                        let state = repeat_shared.state.read(cx);
                        if state.pressed != Some(part) {
                            return false;
                        }
                        let bounds = state.bounds;
                        let pointer = matches!(part, Part::LargeDecrease | Part::LargeIncrease)
                            .then(|| repeat_shared.along(window.mouse_position(), bounds));
                        repeat_shared.step(part, pointer, bounds, window)
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        });
        shared
            .state
            .update(cx, |state, _| state.repeat = Some(task));
    }
    shared.report(window, cx);
}

fn release(shared: &Rc<Shared>, window: &mut Window, cx: &mut App) {
    shared.state.update(cx, |state, cx| {
        state.pressed = None;
        state.drag = None;
        state.repeat = None;
        cx.notify();
    });
    shared.report(window, cx);
}

impl RenderOnce for ScrollBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let metrics = Metrics::new(&theme, self.axis);
        let state = window.use_keyed_state((self.id.clone(), "scroll-bar"), cx, |_, _| {
            ScrollBarState::new()
        });
        let reduce_motion = cx.reduce_motion();
        let now = Instant::now();

        // ConsciousStates: Expanded while the pointer is over the enabled bar.
        let expanded_target = !self.conscious || (!self.disabled && state.read(cx).hovered);
        let indicator_on =
            !self.conscious || self.indicator == ScrollingIndicatorMode::MouseIndicator;
        let mut conscious_timing = metrics.conscious;
        let mut indicator_timing = metrics.indicator;
        if reduce_motion {
            // ExpandedWithoutAnimation / CollapsedWithoutAnimation keep their begin times.
            conscious_timing.size = Duration::ZERO;
            conscious_timing.opacity = Duration::ZERO;
            indicator_timing.size = Duration::ZERO;
            indicator_timing.opacity = Duration::ZERO;
        }
        if !self.conscious {
            conscious_timing.begin_on = Duration::ZERO;
        }
        let (expansion, conscious_opacity, indicator_size, indicator_opacity, settled) = state
            .update(cx, |state, _| {
                state.conscious.set(expanded_target, now, conscious_timing);
                state.indicator.set(indicator_on, now, indicator_timing);
                let (size, opacity, settled_a) = state.conscious.sample(now, conscious_timing);
                let (isize, iopacity, settled_b) = state.indicator.sample(now, indicator_timing);
                (size, opacity, isize, iopacity, settled_a && settled_b)
            });
        if !settled && state.read(cx).wake.is_none() {
            // Wait out begin times without drawing every frame.
            let entity = state.clone();
            let wake = window.spawn(cx, async move |cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(16))
                    .await;
                let _ = cx.update(|_, cx| {
                    entity.update(cx, |state, cx| {
                        state.wake = None;
                        cx.notify();
                    })
                });
            });
            state.update(cx, |state, _| state.wake = Some(wake));
        }
        // NoIndicator collapses the root once its fade-out ends.
        let visible = indicator_on || indicator_opacity > 0.0;
        let expansion = expansion.min(if indicator_on { 1.0 } else { indicator_size });
        let interactive = indicator_on && !self.disabled;

        let disabled = self.disabled;
        let paint = Paint {
            track_fill: theme.brush(if disabled {
                keys::SCROLL_BAR_TRACK_FILL_DISABLED
            } else if expanded_target {
                keys::SCROLL_BAR_TRACK_FILL_POINTER_OVER
            } else {
                keys::SCROLL_BAR_TRACK_FILL
            }),
            track_stroke: theme.brush(if disabled {
                keys::SCROLL_BAR_TRACK_STROKE_DISABLED
            } else if expanded_target {
                keys::SCROLL_BAR_TRACK_STROKE_POINTER_OVER
            } else {
                keys::SCROLL_BAR_TRACK_STROKE
            }),
            track_stroke_thickness: theme.double(keys::SCROLL_BAR_TRACK_BORDER_THEME_THICKNESS)
                as f32,
            background: theme.brush(if disabled {
                keys::SCROLL_BAR_BACKGROUND_DISABLED
            } else if expanded_target {
                keys::SCROLL_BAR_BACKGROUND_POINTER_OVER
            } else {
                keys::SCROLL_BAR_BACKGROUND
            }),
            thumb: theme.color(if disabled {
                keys::SCROLL_BAR_THUMB_FILL_DISABLED
            } else if expanded_target {
                keys::SCROLL_BAR_THUMB_BACKGROUND
            } else {
                keys::SCROLL_BAR_PANNING_THUMB_BACKGROUND
            }),
        };
        // The thumb's Disabled state fades it to 0; Root.Opacity is 0.5.
        let thumb_opacity = if disabled { 0.0 } else { indicator_opacity };
        let root_opacity = if disabled { DISABLED_OPACITY } else { 1.0 };
        let parts_opacity = conscious_opacity.min(indicator_opacity);

        let shared = Rc::new(Shared {
            axis: self.axis,
            handle: self.handle.clone(),
            state: state.clone(),
            metrics,
            small_change: self.small_change,
            large_change: self.large_change,
            on_input: self.on_input.clone(),
        });

        let (hovered_part, pressed_part) = {
            let s = state.read(cx);
            (s.hovered_part, s.pressed)
        };
        let arrow = |part: Part| {
            let key = if disabled {
                keys::SCROLL_BAR_BUTTON_ARROW_FOREGROUND_DISABLED
            } else if pressed_part == Some(part) && hovered_part == Some(part) {
                keys::SCROLL_BAR_BUTTON_ARROW_FOREGROUND_PRESSED
            } else if hovered_part == Some(part) {
                keys::SCROLL_BAR_BUTTON_ARROW_FOREGROUND_POINTER_OVER
            } else {
                keys::SCROLL_BAR_BUTTON_ARROW_FOREGROUND
            };
            let scale = if pressed_part == Some(part) && hovered_part == Some(part) {
                theme.double(keys::SCROLL_BAR_BUTTON_ARROW_SCALE_PRESSED) as f32
            } else {
                1.0
            };
            (theme.color(key), scale)
        };
        let (decrease_glyph, increase_glyph, decrease_margin, increase_margin) = match self.axis {
            Axis::Vertical => (
                glyphs::CARET_UP_SOLID8,
                glyphs::CARET_DOWN_SOLID8,
                theme.thickness(keys::SCROLL_BAR_VERTICAL_DECREASE_MARGIN),
                theme.thickness(keys::SCROLL_BAR_VERTICAL_INCREASE_MARGIN),
            ),
            Axis::Horizontal => (
                glyphs::CARET_LEFT_SOLID8,
                glyphs::CARET_RIGHT_SOLID8,
                theme.thickness(keys::SCROLL_BAR_HORIZONTAL_DECREASE_MARGIN),
                theme.thickness(keys::SCROLL_BAR_HORIZONTAL_INCREASE_MARGIN),
            ),
        };
        let font_size = theme.double(keys::SCROLL_BAR_BUTTON_ARROW_ICON_FONT_SIZE) as f32;
        let button_background = theme.color(keys::SCROLL_BAR_BUTTON_BACKGROUND);
        let arrow_button = |part: Part, glyph: gpui_winui_core::icons::Glyph, margin: Thickness| {
            let (color, scale) = arrow(part);
            let symbol = TextSpec::symbol(&theme, font_size * scale);
            let mut button = div()
                .absolute()
                .size(px(metrics.size))
                .flex()
                .items_center()
                .justify_center()
                .bg(hsla(button_background))
                .pl(px(margin.left))
                .pt(px(margin.top))
                .pr(px(margin.right))
                .pb(px(margin.bottom))
                .opacity(parts_opacity)
                .font(symbol.font())
                .text_size(symbol.size)
                .line_height(symbol.size)
                .text_color(hsla(color))
                .child(glyph.char().to_string());
            let end = matches!(part, Part::SmallIncrease);
            button = match (self.axis, end) {
                (Axis::Vertical, false) => button.top_0().left_0(),
                (Axis::Vertical, true) => button.bottom_0().left_0(),
                (Axis::Horizontal, false) => button.left_0().top_0(),
                (Axis::Horizontal, true) => button.right_0().top_0(),
            };
            button
        };

        let axis = self.axis;
        let paint_state = state.clone();
        let paint_shared = shared.clone();
        let radius = metrics.corner_radius;
        let layer = canvas(
            move |bounds, _, cx| {
                paint_state.update(cx, |state, _| state.bounds = bounds);
                bounds
            },
            move |bounds, _, window, cx| {
                let metrics = paint_shared.metrics;
                let length = f32::from(bounds.size.along(axis));
                let breadth = metrics.size;
                // Root.Background / BorderBrush.
                Chrome {
                    background: paint.background.clone(),
                    background_sizing: Default::default(),
                    border_brush: Brush::Solid(Color::TRANSPARENT),
                    border_thickness: Thickness::default(),
                    corner_radius: CornerRadius::uniform(radius),
                }
                .paint(bounds, window);
                // TrackRect: RadiusX/Y are twice the CornerRadius.
                if parts_opacity > 0.0 {
                    let fill = with_opacity(&paint.track_fill, parts_opacity);
                    let stroke = with_opacity(&paint.track_stroke, parts_opacity);
                    Chrome {
                        background: fill,
                        background_sizing: Default::default(),
                        border_brush: stroke,
                        border_thickness: Thickness::uniform(paint.track_stroke_thickness),
                        corner_radius: CornerRadius::uniform(radius * 2.0),
                    }
                    .paint(bounds, window);
                }
                // Thumb.
                let range = paint_shared.range();
                let layout = metrics.layout(length, range);
                if layout.thumb_length > 0.0 && thumb_opacity > 0.0 {
                    let thumb_breadth = metrics.collapsed_breadth
                        + (breadth - metrics.collapsed_breadth) * expansion;
                    let translate = metrics.thumb_offset * (1.0 - expansion);
                    let cross = (breadth - thumb_breadth) / 2.0 + translate;
                    let inset = metrics.stroke / 2.0;
                    let visible_breadth = (thumb_breadth - 2.0 * inset).max(0.0);
                    let visible_length = (layout.thumb_length - 2.0 * inset).max(0.0);
                    let (origin, size) = match axis {
                        Axis::Vertical => (
                            point(
                                bounds.origin.x + px(cross + inset),
                                bounds.origin.y + px(layout.thumb_start + inset),
                            ),
                            size(px(visible_breadth), px(visible_length)),
                        ),
                        Axis::Horizontal => (
                            point(
                                bounds.origin.x + px(layout.thumb_start + inset),
                                bounds.origin.y + px(cross + inset),
                            ),
                            size(px(visible_length), px(visible_breadth)),
                        ),
                    };
                    let thumb_radius = radius.min(visible_breadth / 2.0);
                    Chrome {
                        background: Brush::Solid(paint.thumb.with_opacity(thumb_opacity)),
                        background_sizing: Default::default(),
                        border_brush: Brush::Solid(Color::TRANSPARENT),
                        border_thickness: Thickness::default(),
                        corner_radius: CornerRadius::uniform(thumb_radius),
                    }
                    .paint(Bounds { origin, size }, window);
                }
                // Pointer capture while a part is held.
                if paint_shared.state.read(cx).pressed.is_some() {
                    let drag_shared = paint_shared.clone();
                    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                        if !phase.bubble() {
                            return;
                        }
                        let state = drag_shared.state.read(cx);
                        let Some(grab) = state.drag.as_ref().map(|d| d.grab) else {
                            return;
                        };
                        let bounds = state.bounds;
                        let range = drag_shared.range();
                        let layout = drag_shared
                            .metrics
                            .layout(drag_shared.length(bounds), range);
                        let start = drag_shared.along(event.position, bounds) - grab;
                        let value = layout.value_for_thumb(start, range);
                        drag_shared.set_value(value, window);
                    });
                    let up_shared = paint_shared.clone();
                    window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                        if phase.bubble() && event.button == MouseButton::Left {
                            release(&up_shared, window, cx);
                        }
                    });
                }
            },
        )
        .absolute()
        .inset_0()
        .size_full();

        let hover_shared = shared.clone();
        let move_shared = shared.clone();
        let down_shared = shared.clone();
        // ScrollBarAutomationPeer: the ScrollBar control type, its orientation, and the
        // RangeBase value.
        let range = shared.range();
        let mut root = div()
            .id(self.id.clone())
            .role(gpui::Role::ScrollBar)
            .aria_orientation(match self.axis {
                Axis::Vertical => gpui::accesskit::Orientation::Vertical,
                Axis::Horizontal => gpui::accesskit::Orientation::Horizontal,
            })
            .aria_numeric_value(f64::from(range.value))
            .aria_min_numeric_value(0.0)
            .aria_max_numeric_value(f64::from(range.maximum))
            .test_support()
            .relative()
            .flex_none()
            .opacity(root_opacity)
            .child(layer);
        root = match self.axis {
            Axis::Vertical => root.w(px(metrics.size)).h_full(),
            Axis::Horizontal => root.h(px(metrics.size)).w_full(),
        };
        if !visible {
            return root.invisible();
        }
        root = root
            .child(arrow_button(
                Part::SmallDecrease,
                decrease_glyph,
                decrease_margin,
            ))
            .child(arrow_button(
                Part::SmallIncrease,
                increase_glyph,
                increase_margin,
            ))
            .on_hover(move |hovered, window, cx| {
                hover_shared.state.update(cx, |state, cx| {
                    state.hovered = *hovered;
                    if !*hovered {
                        state.hovered_part = None;
                    }
                    cx.notify();
                });
                hover_shared.report(window, cx);
            })
            .on_mouse_move(move |event, _, cx| {
                let bounds = move_shared.state.read(cx).bounds;
                let range = move_shared.range();
                let layout = move_shared
                    .metrics
                    .layout(move_shared.length(bounds), range);
                let part = bounds
                    .contains(&event.position)
                    .then(|| layout.part_at(move_shared.along(event.position, bounds)));
                move_shared.state.update(cx, |state, cx| {
                    if state.hovered_part != part {
                        state.hovered_part = part;
                        cx.notify();
                    }
                });
            });
        if interactive {
            root = root.block_mouse_except_scroll().on_mouse_down(
                MouseButton::Left,
                move |event, window, cx| {
                    cx.stop_propagation();
                    press(&down_shared, event.position, window, cx);
                },
            );
        }
        root
    }
}

fn with_opacity(brush: &Brush, opacity: f32) -> Brush {
    match brush {
        Brush::Solid(color) => Brush::Solid(color.with_opacity(opacity)),
        Brush::Acrylic(acrylic) => Brush::Solid(acrylic.fallback.with_opacity(opacity)),
        other => {
            let color = other.representative_color();
            Brush::Solid(color.with_opacity(opacity))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range(value: f32, maximum: f32, viewport: f32) -> Range {
        Range {
            value,
            maximum,
            viewport,
        }
    }

    #[test]
    fn thumb_spans_the_viewport_fraction_between_the_arrows() {
        // 200 px bar, 12 px arrows: 176 px track; viewport 100 of 400 → 44 px thumb.
        let layout = TrackLayout::new(200.0, 12.0, 30.0, range(0.0, 300.0, 100.0));
        assert_eq!(layout.thumb_length, 44.0);
        assert_eq!(layout.thumb_start, 12.0);
        let end = TrackLayout::new(200.0, 12.0, 30.0, range(300.0, 300.0, 100.0));
        assert_eq!(end.thumb_start + end.thumb_length, 188.0);
    }

    #[test]
    fn thumb_has_a_minimum_length() {
        let layout = TrackLayout::new(200.0, 12.0, 30.0, range(0.0, 100_000.0, 100.0));
        assert_eq!(layout.thumb_length, 30.0);
        let hidden = TrackLayout::new(40.0, 12.0, 30.0, range(0.0, 1000.0, 100.0));
        assert_eq!(hidden.thumb_length, 0.0);
    }

    #[test]
    fn parts_are_hit_in_template_order() {
        let layout = TrackLayout::new(200.0, 12.0, 30.0, range(150.0, 300.0, 100.0));
        assert_eq!(layout.part_at(5.0), Part::SmallDecrease);
        assert_eq!(layout.part_at(195.0), Part::SmallIncrease);
        assert_eq!(
            layout.part_at(layout.thumb_start - 1.0),
            Part::LargeDecrease
        );
        assert_eq!(layout.part_at(layout.thumb_start + 1.0), Part::Thumb);
        assert_eq!(
            layout.part_at(layout.thumb_start + layout.thumb_length + 1.0),
            Part::LargeIncrease
        );
    }

    #[test]
    fn dragging_maps_thumb_travel_to_the_range() {
        let r = range(0.0, 300.0, 100.0);
        let layout = TrackLayout::new(200.0, 12.0, 30.0, r);
        let travel = 176.0 - layout.thumb_length;
        assert_eq!(layout.value_for_thumb(12.0 + travel / 2.0, r), 150.0);
        assert_eq!(layout.value_for_thumb(1000.0, r), 300.0);
    }
}
