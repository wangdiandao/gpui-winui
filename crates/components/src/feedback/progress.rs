use std::{
    f32::consts::{FRAC_PI_2, TAU},
    sync::LazyLock,
    time::Duration,
};

use gpui::{
    App, BorderStyle, Bounds, Corners, Edges, ElementId, Hsla, IntoElement, ParentElement,
    PathBuilder, Pixels, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window,
    canvas, point, px, quad, size, transparent_black,
};
use gpui_base::Progress as BaseProgress;
use gpui_winui_foundation::{
    ColorRole, CubicBezier, Direction, EasingCurve, KeyframeTrack, LoopClock, MotionDuration,
    MotionKeyframe, RetargetTransition, current_winui_theme, is_bounds_visible, resolve_color_role,
};

/// Official WinUI 3 indeterminate `ProgressBar` 2-bar staggered loop period (`2000 ms`).
const PROGRESS_BAR_PERIOD: Duration = Duration::from_millis(2000);

/// Official WinUI 3 indeterminate `ProgressRing` dual-phase chase loop period (`2000 ms`).
const PROGRESS_RING_PERIOD: Duration = Duration::from_millis(2000);

struct ProgressBarIndeterminateTracks {
    bar1_start: KeyframeTrack,
    bar1_end: KeyframeTrack,
    bar2_start: KeyframeTrack,
    bar2_end: KeyframeTrack,
}

static PROGRESS_BAR_TRACKS: LazyLock<ProgressBarIndeterminateTracks> = LazyLock::new(|| {
    let ease_accel_decel = CubicBezier {
        x1: 0.2,
        y1: 0.0,
        x2: 0.8,
        y2: 1.0,
    };
    let ease_stretch = CubicBezier {
        x1: 0.0,
        y1: 0.0,
        x2: 0.2,
        y2: 1.0,
    };
    let ease_chase = CubicBezier {
        x1: 0.4,
        y1: 0.0,
        x2: 0.6,
        y2: 1.0,
    };

    ProgressBarIndeterminateTracks {
        // Primary bar sweeps across 0.00..0.65, stretching as it enters and narrowing on exit.
        bar1_start: KeyframeTrack::new([
            MotionKeyframe::linear(0.0, -0.35),
            MotionKeyframe::new(0.15, -0.10, ease_accel_decel),
            MotionKeyframe::new(0.65, 1.05, ease_chase),
            MotionKeyframe::linear(1.0, 1.05),
        ]),
        bar1_end: KeyframeTrack::new([
            MotionKeyframe::linear(0.0, 0.0),
            MotionKeyframe::new(0.35, 0.72, ease_stretch),
            MotionKeyframe::new(0.65, 1.15, ease_accel_decel),
            MotionKeyframe::linear(1.0, 1.15),
        ]),
        // Secondary staggered bar enters at 0.40 while Bar 1 exits, overlapping across 0.42..0.60.
        bar2_start: KeyframeTrack::new([
            MotionKeyframe::linear(0.0, -0.30),
            MotionKeyframe::linear(0.40, -0.30),
            MotionKeyframe::new(0.65, 0.10, ease_chase),
            MotionKeyframe::new(1.0, 1.05, ease_chase),
        ]),
        bar2_end: KeyframeTrack::new([
            MotionKeyframe::linear(0.0, -0.05),
            MotionKeyframe::linear(0.40, 0.0),
            MotionKeyframe::new(0.78, 0.85, ease_stretch),
            MotionKeyframe::new(1.0, 1.15, ease_accel_decel),
        ]),
    }
});

struct ProgressRingIndeterminateTracks {
    tail_turns: KeyframeTrack,
    head_turns: KeyframeTrack,
}

static PROGRESS_RING_TRACKS: LazyLock<ProgressRingIndeterminateTracks> = LazyLock::new(|| {
    let tail_lag = CubicBezier {
        x1: 0.4,
        y1: 0.0,
        x2: 0.8,
        y2: 1.0,
    };
    let tail_catch_up = CubicBezier {
        x1: 0.35,
        y1: 0.0,
        x2: 0.55,
        y2: 1.0,
    };
    let head_smooth = CubicBezier {
        x1: 0.4,
        y1: 0.0,
        x2: 0.6,
        y2: 1.0,
    };

    // Dual-phase growing (0.0..0.5) and shrinking (0.5..1.0) sweep arc advancing
    // exactly 2 full turns per cycle for a seamless loop wrap.
    ProgressRingIndeterminateTracks {
        tail_turns: KeyframeTrack::new([
            MotionKeyframe::linear(0.0, 0.0),
            MotionKeyframe::new(0.5, 0.35, tail_lag),
            MotionKeyframe::new(1.0, 2.0, tail_catch_up),
        ]),
        head_turns: KeyframeTrack::new([
            MotionKeyframe::linear(0.0, 0.08),
            MotionKeyframe::new(0.5, 1.07, head_smooth),
            MotionKeyframe::new(1.0, 2.08, head_smooth),
        ]),
    }
});

struct ProgressMotionState {
    clock: LoopClock,
    value_transition: RetargetTransition,
    initialized: bool,
}

impl ProgressMotionState {
    fn new(initial_value: f32) -> Self {
        Self {
            clock: LoopClock::default(),
            value_transition: RetargetTransition::settled(initial_value),
            initialized: false,
        }
    }
}

/// Operational state of a WinUI 3 [`ProgressBar`] or [`ProgressRing`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ProgressState {
    /// Known completion fraction clamped to `0.0..=1.0`.
    Determinate(f32),
    /// Continuous animated loop when total duration is unknown.
    Indeterminate,
    /// Suspended progress highlighted with `SystemFillCaution`.
    Paused,
    /// Failed progress highlighted with `SystemFillCritical`.
    Error,
}

impl Default for ProgressState {
    fn default() -> Self {
        Self::Determinate(0.0)
    }
}

impl ProgressState {
    fn normalized_value(self) -> f32 {
        match self {
            Self::Determinate(v) if v.is_finite() => v.clamp(0.0, 1.0),
            Self::Determinate(_) => 0.0,
            Self::Indeterminate => 0.0,
            Self::Paused => 0.5,
            Self::Error => 1.0,
        }
    }

    fn is_indeterminate(self) -> bool {
        matches!(self, Self::Indeterminate)
    }
}

/// WinUI 3 horizontal progress bar supporting determinate (`0.0..=1.0`), indeterminate animated
/// loop, `Paused`, and `Error` states.
///
/// Indeterminate animations honor reduced motion and pause automatically via [`LoopClock`] and
/// [`is_bounds_visible`] when off-screen or hidden so zero idle frames are burned.
#[derive(IntoElement)]
pub struct ProgressBar {
    id: ElementId,
    state: ProgressState,
    paused_or_error_value: Option<f32>,
    width: Option<Pixels>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
}

impl ProgressBar {
    /// Creates a [`ProgressBar`] with a stable [`ElementId`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            state: ProgressState::Determinate(0.0),
            paused_or_error_value: None,
            width: None,
            accessibility_label: None,
            accessibility_id: None,
        }
    }

    /// Sets the [`ProgressState`] (`Determinate`, `Indeterminate`, `Paused`, or `Error`).
    pub fn state(mut self, state: ProgressState) -> Self {
        self.state = state;
        self
    }

    /// Sets determinate progress in `0.0..=1.0` (also retained as display ratio for `Paused`/`Error`).
    pub fn value(mut self, value: f32) -> Self {
        let clamped = if value.is_finite() {
            value.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.paused_or_error_value = Some(clamped);
        if matches!(self.state, ProgressState::Determinate(_)) {
            self.state = ProgressState::Determinate(clamped);
        }
        self
    }

    /// Convenience toggle for [`ProgressState::Indeterminate`].
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        if indeterminate {
            self.state = ProgressState::Indeterminate;
        } else if matches!(self.state, ProgressState::Indeterminate) {
            self.state = ProgressState::Determinate(self.paused_or_error_value.unwrap_or(0.0));
        }
        self
    }

    /// Sets an explicit width (defaults to `w_full()`).
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Sets the accessible name exposed to Windows UIA / AccessKit (`Role::ProgressIndicator`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` exposed via AccessKit `author_id`.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Evaluates the WinUI 3 indeterminate 2-bar staggered chase segments as normalized
    /// `(start, end)` intervals clamped to `0.0..=1.0` at `elapsed`.
    ///
    /// Under `reduced_motion`, returns a single centered static bar `[(0.32, 0.68), (0.0, 0.0)]`.
    pub fn indeterminate_segments(elapsed: Duration, reduced_motion: bool) -> [(f32, f32); 2] {
        if reduced_motion {
            return [(0.32, 0.68), (0.0, 0.0)];
        }
        let tracks = &*PROGRESS_BAR_TRACKS;
        let clamp_seg = |s: f32, e: f32| {
            let start = s.clamp(0.0, 1.0);
            let end = e.clamp(start, 1.0);
            (start, end)
        };
        let bar1 = clamp_seg(
            tracks.bar1_start.sample_loop(elapsed, PROGRESS_BAR_PERIOD),
            tracks.bar1_end.sample_loop(elapsed, PROGRESS_BAR_PERIOD),
        );
        let bar2 = clamp_seg(
            tracks.bar2_start.sample_loop(elapsed, PROGRESS_BAR_PERIOD),
            tracks.bar2_end.sample_loop(elapsed, PROGRESS_BAR_PERIOD),
        );
        [bar1, bar2]
    }
}

impl RenderOnce for ProgressBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let reduced_motion = cx.reduce_motion() || theme.motion.reduced_motion;
        let direction = theme.layout.direction;
        let state = self.state;
        let fraction = match state {
            ProgressState::Determinate(_) => state.normalized_value(),
            ProgressState::Paused | ProgressState::Error => self
                .paused_or_error_value
                .unwrap_or_else(|| state.normalized_value()),
            ProgressState::Indeterminate => 0.0,
        };

        let rail_color = resolve_color_role(ColorRole::ControlStrongStrokeDefault, &theme);
        let indicator_color = resolve_color_role(
            match state {
                ProgressState::Determinate(_) | ProgressState::Indeterminate => {
                    ColorRole::AccentFillDefault
                }
                ProgressState::Paused => ColorRole::SystemFillCaution,
                ProgressState::Error => ColorRole::SystemFillCritical,
            },
            &theme,
        );

        let motion = window.use_keyed_state(
            (self.id.clone(), "winui-progress-bar-motion"),
            cx,
            |_, _| ProgressMotionState::new(fraction),
        );

        let now = cx.background_executor().now();
        let (displayed_fraction, value_animating) = motion.update(cx, |m, _| {
            if !m.initialized {
                m.initialized = true;
                m.value_transition.snap_to(fraction);
                return (fraction, false);
            }
            match state {
                ProgressState::Determinate(_) => {
                    if (m.value_transition.target() - fraction).abs() > 1e-4 {
                        m.value_transition.animate_curve(
                            fraction,
                            MotionDuration::Normal,
                            EasingCurve::FastOutSlowIn,
                            now,
                            reduced_motion,
                        );
                    }
                    m.value_transition.sample(now, reduced_motion)
                }
                ProgressState::Paused | ProgressState::Error => {
                    m.value_transition.snap_to(fraction);
                    (fraction, false)
                }
                ProgressState::Indeterminate => {
                    m.value_transition.snap_to(0.0);
                    (0.0, false)
                }
            }
        });
        if value_animating && window.is_visible() {
            window.request_animation_frame();
        }

        let bar_canvas = canvas(
            |bounds, _, _| bounds,
            move |bounds, _, window, cx| {
                if bounds.size.width <= px(0.0) || bounds.size.height <= px(0.0) {
                    return;
                }
                // Center 1 epx WinUI resting rail.
                let rail_y = bounds.origin.y + (bounds.size.height - px(1.0)) * 0.5;
                window.paint_quad(quad(
                    Bounds::new(
                        point(bounds.origin.x, rail_y),
                        size(bounds.size.width, px(1.0)),
                    ),
                    Corners::all(px(0.5)),
                    rail_color,
                    Edges::all(px(0.0)),
                    transparent_black(),
                    BorderStyle::Solid,
                ));

                let bar_h = px(3.0).min(bounds.size.height);
                let bar_y = bounds.origin.y + (bounds.size.height - bar_h) * 0.5;
                let radius = Corners::all(bar_h * 0.5);

                if state.is_indeterminate() {
                    let visible = is_bounds_visible(bounds, window);
                    let now = cx.background_executor().now();
                    let elapsed =
                        motion.update(cx, |m, _| m.clock.advance(now, visible, reduced_motion));
                    if visible && !reduced_motion {
                        window.request_animation_frame();
                    }

                    for (seg_start, seg_end) in
                        ProgressBar::indeterminate_segments(elapsed, reduced_motion)
                    {
                        let start_px = bounds.size.width * seg_start;
                        let end_px = bounds.size.width * seg_end;
                        let width_px = (end_px - start_px).max(px(0.0));
                        if width_px > px(0.5) {
                            let x = match direction {
                                Direction::Ltr => bounds.origin.x + start_px,
                                Direction::Rtl => bounds.origin.x + (bounds.size.width - end_px),
                            };
                            window.paint_quad(quad(
                                Bounds::new(point(x, bar_y), size(width_px, bar_h)),
                                radius,
                                indicator_color,
                                Edges::all(px(0.0)),
                                transparent_black(),
                                BorderStyle::Solid,
                            ));
                        }
                    }
                } else {
                    let fill_w = bounds.size.width * displayed_fraction.clamp(0.0, 1.0);
                    if fill_w > px(0.0) {
                        let x = match direction {
                            Direction::Ltr => bounds.origin.x,
                            Direction::Rtl => bounds.origin.x + bounds.size.width - fill_w,
                        };
                        window.paint_quad(quad(
                            Bounds::new(point(x, bar_y), size(fill_w, bar_h)),
                            radius,
                            indicator_color,
                            Edges::all(px(0.0)),
                            transparent_black(),
                            BorderStyle::Solid,
                        ));
                    }
                }
            },
        )
        .w_full()
        .h(px(4.0));

        let mut progress = BaseProgress::new(self.id)
            .indeterminate(state.is_indeterminate())
            .value(fraction * 100.0)
            .h(px(4.0))
            .flex()
            .items_center()
            .child(bar_canvas);

        if let Some(width) = self.width {
            progress = progress.w(width);
        } else {
            progress = progress.w_full();
        }
        if let Some(label) = self.accessibility_label {
            progress = progress.accessibility_label(label);
        }
        if let Some(a11y_id) = self.accessibility_id {
            progress = progress.accessibility_id(a11y_id);
        }
        progress
    }
}

/// WinUI 3 circular progress ring supporting determinate (`0.0..=1.0`), indeterminate animated
/// loop, `Paused`, and `Error` states.
///
/// Indeterminate rotation pauses automatically via [`LoopClock`] and [`is_bounds_visible`] when
/// off-screen, hidden, or under reduced motion.
#[derive(IntoElement)]
pub struct ProgressRing {
    id: ElementId,
    state: ProgressState,
    paused_or_error_value: Option<f32>,
    size: Pixels,
    stroke_width: Option<Pixels>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
}

impl ProgressRing {
    /// Creates a [`ProgressRing`] with a stable [`ElementId`] and default `32 epx` diameter.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            state: ProgressState::Indeterminate,
            paused_or_error_value: None,
            size: px(32.0),
            stroke_width: None,
            accessibility_label: None,
            accessibility_id: None,
        }
    }

    /// Sets the [`ProgressState`] (`Determinate`, `Indeterminate`, `Paused`, or `Error`).
    pub fn state(mut self, state: ProgressState) -> Self {
        self.state = state;
        self
    }

    /// Sets determinate progress in `0.0..=1.0`.
    pub fn value(mut self, value: f32) -> Self {
        let clamped = if value.is_finite() {
            value.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.paused_or_error_value = Some(clamped);
        self.state = ProgressState::Determinate(clamped);
        self
    }

    /// Convenience toggle for [`ProgressState::Indeterminate`].
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        if indeterminate {
            self.state = ProgressState::Indeterminate;
        } else if matches!(self.state, ProgressState::Indeterminate) {
            self.state = ProgressState::Determinate(self.paused_or_error_value.unwrap_or(0.0));
        }
        self
    }

    /// Sets the square diameter of the ring (clamped to `16..=96 epx`, defaults to `32 epx`).
    pub fn size(mut self, diameter: impl Into<Pixels>) -> Self {
        let clamped = f32::from(diameter.into()).clamp(16.0, 96.0);
        self.size = px(clamped);
        self
    }

    /// Overrides the ring stroke thickness (defaults proportionally to diameter).
    pub fn stroke_width(mut self, width: impl Into<Pixels>) -> Self {
        self.stroke_width = Some(width.into());
        self
    }

    /// Sets the accessible name exposed to Windows UIA / AccessKit (`Role::ProgressIndicator`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` exposed via AccessKit `author_id`.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Evaluates the WinUI 3 indeterminate dual-phase growing/shrinking sweep arc
    /// as `(start_angle_radians, sweep_angle_radians)` at `elapsed`.
    ///
    /// Under `reduced_motion`, returns a static `35%` sweep starting at 12 o'clock (`-PI / 2`).
    pub fn indeterminate_arc(elapsed: Duration, reduced_motion: bool) -> (f32, f32) {
        if reduced_motion {
            return (-FRAC_PI_2, TAU * 0.35);
        }
        let tracks = &*PROGRESS_RING_TRACKS;
        let tail = tracks.tail_turns.sample_loop(elapsed, PROGRESS_RING_PERIOD);
        let head = tracks.head_turns.sample_loop(elapsed, PROGRESS_RING_PERIOD);
        let start_angle = -FRAC_PI_2 + (tail % 1.0) * TAU;
        let sweep_angle = (head - tail).clamp(0.05, 0.92) * TAU;
        (start_angle, sweep_angle)
    }
}

fn build_arc_path(
    bounds: Bounds<Pixels>,
    stroke_width: Pixels,
    start_angle: f32,
    sweep_angle: f32,
) -> Option<gpui::Path> {
    if sweep_angle <= 0.001 {
        return None;
    }
    let min_side = f32::from(bounds.size.width.min(bounds.size.height));
    let stroke = f32::from(stroke_width);
    let radius = (min_side - stroke) * 0.5;
    if radius <= 0.5 {
        return None;
    }
    let cx = f32::from(bounds.origin.x) + f32::from(bounds.size.width) * 0.5;
    let cy = f32::from(bounds.origin.y) + f32::from(bounds.size.height) * 0.5;
    let segments = ((sweep_angle / TAU) * 48.0).ceil().clamp(6.0, 64.0) as usize;

    let mut builder = PathBuilder::stroke(stroke_width);
    for i in 0..=segments {
        let t = i as f32 / segments as f32;
        let angle = start_angle + sweep_angle * t;
        let pt = point(px(cx + radius * angle.cos()), px(cy + radius * angle.sin()));
        if i == 0 {
            builder.move_to(pt);
        } else {
            builder.line_to(pt);
        }
    }
    if sweep_angle >= TAU - 0.01 {
        builder.close();
    }
    builder.build().ok()
}

fn paint_arc_round_caps(
    bounds: Bounds<Pixels>,
    stroke_width: Pixels,
    start_angle: f32,
    sweep_angle: f32,
    color: Hsla,
    window: &mut Window,
) {
    if sweep_angle <= 0.001 || sweep_angle >= TAU - 0.01 {
        return;
    }
    let min_side = f32::from(bounds.size.width.min(bounds.size.height));
    let stroke = f32::from(stroke_width);
    let radius = (min_side - stroke) * 0.5;
    if radius <= 0.5 || stroke <= 0.0 {
        return;
    }
    let cx = f32::from(bounds.origin.x) + f32::from(bounds.size.width) * 0.5;
    let cy = f32::from(bounds.origin.y) + f32::from(bounds.size.height) * 0.5;
    let half = stroke * 0.5;
    for angle in [start_angle, start_angle + sweep_angle] {
        let px_x = cx + radius * angle.cos() - half;
        let px_y = cy + radius * angle.sin() - half;
        window.paint_quad(quad(
            Bounds::new(point(px(px_x), px(px_y)), size(stroke_width, stroke_width)),
            Corners::all(stroke_width * 0.5),
            color,
            Edges::all(px(0.0)),
            transparent_black(),
            BorderStyle::Solid,
        ));
    }
}

impl RenderOnce for ProgressRing {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let reduced_motion = cx.reduce_motion() || theme.motion.reduced_motion;
        let state = self.state;
        let fraction = match state {
            ProgressState::Determinate(_) => state.normalized_value(),
            ProgressState::Paused | ProgressState::Error => self
                .paused_or_error_value
                .unwrap_or_else(|| state.normalized_value()),
            ProgressState::Indeterminate => 0.0,
        };

        let track_color = resolve_color_role(ColorRole::ControlStrokeDefault, &theme);
        let indicator_color = resolve_color_role(
            match state {
                ProgressState::Determinate(_) | ProgressState::Indeterminate => {
                    ColorRole::AccentFillDefault
                }
                ProgressState::Paused => ColorRole::SystemFillCaution,
                ProgressState::Error => ColorRole::SystemFillCritical,
            },
            &theme,
        );

        let stroke_width = self
            .stroke_width
            .unwrap_or_else(|| px((f32::from(self.size) * 0.1).clamp(2.0, 6.0)));

        let motion = window.use_keyed_state(
            (self.id.clone(), "winui-progress-ring-motion"),
            cx,
            |_, _| ProgressMotionState::new(fraction),
        );

        let now = cx.background_executor().now();
        let (displayed_fraction, value_animating) = motion.update(cx, |m, _| {
            if !m.initialized {
                m.initialized = true;
                m.value_transition.snap_to(fraction);
                return (fraction, false);
            }
            match state {
                ProgressState::Determinate(_) => {
                    if (m.value_transition.target() - fraction).abs() > 1e-4 {
                        m.value_transition.animate_curve(
                            fraction,
                            MotionDuration::Normal,
                            EasingCurve::FastOutSlowIn,
                            now,
                            reduced_motion,
                        );
                    }
                    m.value_transition.sample(now, reduced_motion)
                }
                ProgressState::Paused | ProgressState::Error => {
                    m.value_transition.snap_to(fraction);
                    (fraction, false)
                }
                ProgressState::Indeterminate => {
                    m.value_transition.snap_to(0.0);
                    (0.0, false)
                }
            }
        });
        if value_animating && window.is_visible() {
            window.request_animation_frame();
        }

        let ring_canvas = canvas(
            |bounds, _, _| bounds,
            move |bounds, _, window, cx| {
                // Background ring track.
                if let Some(track) = build_arc_path(bounds, stroke_width, 0.0, TAU) {
                    window.paint_path(track, track_color);
                }

                let (start_angle, sweep_angle) = if state.is_indeterminate() {
                    let visible = is_bounds_visible(bounds, window);
                    let now = cx.background_executor().now();
                    let elapsed =
                        motion.update(cx, |m, _| m.clock.advance(now, visible, reduced_motion));
                    if visible && !reduced_motion {
                        window.request_animation_frame();
                    }
                    ProgressRing::indeterminate_arc(elapsed, reduced_motion)
                } else {
                    (-FRAC_PI_2, TAU * displayed_fraction.clamp(0.0, 1.0))
                };

                if let Some(arc) = build_arc_path(bounds, stroke_width, start_angle, sweep_angle) {
                    window.paint_path(arc, indicator_color);
                    paint_arc_round_caps(
                        bounds,
                        stroke_width,
                        start_angle,
                        sweep_angle,
                        indicator_color,
                        window,
                    );
                }
            },
        )
        .size(self.size);

        let mut progress = BaseProgress::new(self.id)
            .indeterminate(state.is_indeterminate())
            .value(fraction * 100.0)
            .size(self.size)
            .flex()
            .items_center()
            .justify_center()
            .child(ring_canvas);

        if let Some(label) = self.accessibility_label {
            progress = progress.accessibility_label(label);
        }
        if let Some(a11y_id) = self.accessibility_id {
            progress = progress.accessibility_id(a11y_id);
        }
        progress
    }
}
