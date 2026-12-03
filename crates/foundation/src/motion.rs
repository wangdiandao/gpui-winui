use std::time::Duration;

use gpui::{App, Bounds, ElementId, Pixels, Window, px};
use gpui_winui_theme::{CubicBezier, EasingCurve, MotionDuration, MotionSpec, SpringSpec};
use web_time::Instant;

const TARGET_EPSILON: f32 = 1e-5;
const DEFAULT_SPRING_EPSILON: f32 = 1e-3;

/// Lifecycle status of a WinUI motion channel.
///
/// Owned by GPUI WinUI so downstream callers do not couple to `gpui-base` types.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MotionStatus {
    /// Channel is already settled at its target with no animation frames requested.
    Idle,
    /// Channel is actively advancing toward its target.
    Running,
    /// Channel reached its target and settled on this sample.
    Finished,
}

impl MotionStatus {
    /// Returns `true` while the animation is actively advancing.
    pub const fn is_running(self) -> bool {
        matches!(self, Self::Running)
    }

    /// Returns `true` when the animation is not advancing (`Idle` or `Finished`).
    pub const fn is_settled(self) -> bool {
        !self.is_running()
    }
}

/// Sample returned by [`animate_with_status`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionSample {
    /// Current interpolated scalar value.
    pub value: f32,
    /// Lifecycle status of the underlying motion channel.
    pub status: MotionStatus,
}

impl MotionSample {
    /// Returns `true` while the animation is actively advancing.
    pub const fn is_running(self) -> bool {
        self.status.is_running()
    }
}

fn is_valid_bezier(easing: CubicBezier) -> bool {
    easing.x1.is_finite()
        && easing.y1.is_finite()
        && easing.x2.is_finite()
        && easing.y2.is_finite()
        && (0.0..=1.0).contains(&easing.x1)
        && (0.0..=1.0).contains(&easing.x2)
}

/// Evaluates any official WinUI 3 [`EasingCurve`] (`FastOutSlowIn`, `SlowOutFastIn`,
/// `PointToPoint`, `Gravity`, or `Linear`) at normalized progress `t` in `0.0..=1.0`.
pub fn sample_easing(curve: EasingCurve, t: f32) -> f32 {
    curve.bezier().sample(t)
}

/// Returns whether `bounds` is visible in `window` and intersects the active content mask.
///
/// Use this before requesting animation frames for continuous loops (`ProgressBar`/`ProgressRing`)
/// so off-screen, clipped, or hidden controls do not burn idle frames.
pub fn is_bounds_visible(bounds: Bounds<Pixels>, window: &Window) -> bool {
    if !window.is_visible() || bounds.size.width <= px(0.0) || bounds.size.height <= px(0.0) {
        return false;
    }
    let clipped = bounds.intersect(&window.content_mask().bounds);
    clipped.size.width > px(0.0) && clipped.size.height > px(0.0)
}

/// Pause/resume clock for continuous loop animations (such as indeterminate `ProgressBar`/`ProgressRing`).
///
/// Preserves elapsed phase across hidden, inactive, or clipped intervals without jumping on resume,
/// and resets to zero when reduced motion is active.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LoopClock {
    epoch: Option<Instant>,
    elapsed: Duration,
}

impl LoopClock {
    /// Advances the clock to `now` while `running`, pauses it when not running, or resets to zero
    /// when `reduced_motion` is `true`, returning the current elapsed duration.
    pub fn advance(&mut self, now: Instant, running: bool, reduced_motion: bool) -> Duration {
        if reduced_motion {
            *self = Self::default();
            return Duration::ZERO;
        }
        if running {
            self.elapsed + now.saturating_duration_since(*self.epoch.get_or_insert(now))
        } else {
            self.pause(now);
            self.elapsed
        }
    }

    /// Commits elapsed time up to `now` and suspends further advancement until resumed.
    pub fn pause(&mut self, now: Instant) {
        if let Some(epoch) = self.epoch.take() {
            self.elapsed += now.saturating_duration_since(epoch);
        }
    }

    /// Resets the clock to zero elapsed time and clears its active epoch.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Returns the accumulated paused elapsed duration.
    pub const fn elapsed(&self) -> Duration {
        self.elapsed
    }
}

#[derive(Clone, Copy)]
struct ActiveTween {
    from: f32,
    reversing_adjusted_start: f32,
    started_at: Instant,
    duration: Duration,
    reversing_factor: f32,
    easing: CubicBezier,
}

fn retarget_active_tween(
    prev: &ActiveTween,
    prev_target: f32,
    target: f32,
    base_duration: Duration,
    now: Instant,
) -> (f32, f32, f32, Duration) {
    let elapsed = now.saturating_duration_since(prev.started_at);
    let raw = if prev.duration.is_zero() {
        1.0
    } else {
        (elapsed.as_secs_f32() / prev.duration.as_secs_f32()).clamp(0.0, 1.0)
    };
    let eased = prev.easing.sample(raw);
    let current = prev.from + (prev_target - prev.from) * eased;
    let reversing = raw < 1.0 && (target - prev.reversing_adjusted_start).abs() <= TARGET_EPSILON;
    if reversing {
        let factor = (eased * prev.reversing_factor + (1.0 - prev.reversing_factor))
            .abs()
            .clamp(0.0, 1.0);
        (
            current,
            prev_target,
            factor,
            base_duration.mul_f64(f64::from(factor)),
        )
    } else {
        (current, current, 1.0, base_duration)
    }
}

/// Entity-owned scalar transition supporting mid-flight interruption, proportional
/// reverse-duration shortening, and immediate reduced-motion settlement.
#[derive(Clone)]
pub struct RetargetTransition {
    value: f32,
    target: f32,
    active: Option<ActiveTween>,
}

impl RetargetTransition {
    /// Creates a settled transition resting at `value` (non-finite values fall back to `0.0`).
    pub fn settled(value: f32) -> Self {
        let value = if value.is_finite() { value } else { 0.0 };
        Self {
            value,
            target: value,
            active: None,
        }
    }

    /// Returns the last sampled scalar value.
    pub fn value(&self) -> f32 {
        self.value
    }

    /// Returns the current target scalar value.
    pub fn target(&self) -> f32 {
        self.target
    }

    /// Returns `true` when an interpolation tween is currently in flight.
    pub fn is_animating(&self) -> bool {
        self.active.is_some()
    }

    /// Immediately settles the transition at `value` and cancels any active tween.
    pub fn snap_to(&mut self, value: f32) {
        if value.is_finite() {
            self.value = value;
            self.target = value;
        } else {
            self.target = self.value;
        }
        self.active = None;
    }

    /// Starts or retargets an eased transition toward `target` using any valid [`CubicBezier`]
    /// (including [`CubicBezier::POINT_TO_POINT`] and [`CubicBezier::GRAVITY`]).
    pub fn animate_to(
        &mut self,
        target: f32,
        duration: Duration,
        easing: CubicBezier,
        now: Instant,
        reduced_motion: bool,
    ) {
        let _ = self.sample(now, reduced_motion);
        if !target.is_finite() {
            self.snap_to(self.value);
            return;
        }
        if !is_valid_bezier(easing) {
            self.snap_to(target);
            return;
        }
        if reduced_motion || duration.is_zero() || (self.value - target).abs() <= TARGET_EPSILON {
            self.snap_to(target);
            return;
        }
        if (self.target - target).abs() <= TARGET_EPSILON && self.active.is_some() {
            return;
        }
        let (current, reversing_adjusted_start, reversing_factor, effective_duration) =
            if let Some(prev) = &self.active {
                retarget_active_tween(prev, self.target, target, duration, now)
            } else {
                (self.value, self.value, 1.0, duration)
            };

        if effective_duration.is_zero() {
            self.snap_to(target);
            return;
        }
        self.value = current;
        self.target = target;
        self.active = Some(ActiveTween {
            from: current,
            reversing_adjusted_start,
            started_at: now,
            duration: effective_duration,
            reversing_factor,
            easing,
        });
    }

    /// Starts or retargets an eased transition using official WinUI [`MotionDuration`] and
    /// [`EasingCurve`] tokens (`FastOutSlowIn`, `SlowOutFastIn`, `PointToPoint`, `Gravity`, `Linear`).
    pub fn animate_curve(
        &mut self,
        target: f32,
        duration: MotionDuration,
        curve: EasingCurve,
        now: Instant,
        reduced_motion: bool,
    ) {
        self.animate_to(
            target,
            duration.duration(),
            curve.bezier(),
            now,
            reduced_motion,
        );
    }

    /// Samples the transition at `now`, returning `(current_value, still_animating)`.
    pub fn sample(&mut self, now: Instant, reduced_motion: bool) -> (f32, bool) {
        let Some(active) = &self.active else {
            return (self.value, false);
        };
        if reduced_motion {
            self.value = self.target;
            self.active = None;
            return (self.value, false);
        }
        let elapsed = now.saturating_duration_since(active.started_at);
        if active.duration.is_zero() || elapsed >= active.duration {
            self.value = self.target;
            self.active = None;
            return (self.value, false);
        }
        let raw = (elapsed.as_secs_f32() / active.duration.as_secs_f32()).clamp(0.0, 1.0);
        let eased = active.easing.sample(raw);
        self.value = active.from + (self.target - active.from) * eased;
        (self.value, true)
    }
}

#[derive(Clone)]
struct ChannelState {
    transition: RetargetTransition,
}

impl ChannelState {
    fn settled(target: f32) -> Self {
        Self {
            transition: RetargetTransition::settled(target),
        }
    }

    fn step(
        &mut self,
        target: f32,
        spec: MotionSpec,
        now: Instant,
        reduced_motion: bool,
    ) -> MotionSample {
        if !target.is_finite() {
            let v = self.transition.value();
            self.transition.snap_to(v);
            return MotionSample {
                value: v,
                status: MotionStatus::Finished,
            };
        }
        if reduced_motion || matches!(spec, MotionSpec::Instant) {
            let was_idle = !self.transition.is_animating()
                && (self.transition.value() - target).abs() <= TARGET_EPSILON;
            self.transition.snap_to(target);
            return MotionSample {
                value: target,
                status: if was_idle {
                    MotionStatus::Idle
                } else {
                    MotionStatus::Finished
                },
            };
        }
        if !self.transition.is_animating() && self.transition.target() == target {
            return MotionSample {
                value: target,
                status: MotionStatus::Idle,
            };
        }

        let MotionSpec::Tween {
            duration_ms,
            easing,
        } = spec
        else {
            unreachable!()
        };

        let was_animating = self.transition.is_animating();
        if (self.transition.target() - target).abs() > TARGET_EPSILON || !was_animating {
            self.transition.animate_to(
                target,
                Duration::from_millis(u64::from(duration_ms)),
                easing,
                now,
                false,
            );
        }
        let (value, running) = self.transition.sample(now, false);
        MotionSample {
            value,
            status: if running {
                MotionStatus::Running
            } else {
                MotionStatus::Finished
            },
        }
    }
}

/// Samples a keyed WinUI motion channel and returns both its scalar value and lifecycle status.
///
/// Honors both `App::reduce_motion()` and `WinUiTheme::motion.reduced_motion`, settles immediately
/// under reduced motion or non-finite targets, and suppresses animation frame requests when hidden.
pub fn animate_with_status(
    id: impl Into<ElementId>,
    target: f32,
    spec: MotionSpec,
    window: &mut Window,
    cx: &mut App,
) -> MotionSample {
    let id = ElementId::NamedChild(id.into().into(), "__winui-motion".into());
    let state = window.use_keyed_state(id, cx, |_, _| ChannelState::settled(target));
    let now = cx.background_executor().now();
    let reduced =
        cx.reduce_motion() || crate::current_winui_theme(window, cx).motion.reduced_motion;

    if !target.is_finite() {
        return state.update(cx, |channel, _| {
            let v = channel.transition.value();
            channel.transition.snap_to(v);
            MotionSample {
                value: v,
                status: MotionStatus::Finished,
            }
        });
    }

    {
        let current = state.read(cx);
        if !current.transition.is_animating() && current.transition.target() == target {
            return MotionSample {
                value: target,
                status: MotionStatus::Idle,
            };
        }
    }

    let sample = state.update(cx, |channel, _| channel.step(target, spec, now, reduced));
    if sample.is_running() && window.is_visible() {
        window.request_animation_frame();
    }
    sample
}

/// Samples a stable keyed WinUI motion channel during rendering.
pub fn animate(
    id: impl Into<ElementId>,
    target: f32,
    spec: MotionSpec,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    animate_with_status(id, target, spec, window, cx).value
}

fn sanitize_spring_spec(spec: SpringSpec) -> SpringSpec {
    SpringSpec::new(spec.stiffness, spec.damping, spec.mass)
}

fn step_harmonic_oscillator(
    displacement: f64,
    velocity: f64,
    dt: f64,
    spec: SpringSpec,
) -> (f64, f64) {
    if dt <= 0.0 || !dt.is_finite() {
        return (displacement, velocity);
    }
    let k = f64::from(spec.stiffness);
    let c = f64::from(spec.damping);
    let m = f64::from(spec.mass);
    let omega0 = (k / m).sqrt();
    let zeta = c / (2.0 * (k * m).sqrt());

    if (zeta - 1.0).abs() < 1e-6 {
        // Critically damped: x(t) = e^(-w0*t) * (x0 + (v0 + w0*x0)*t)
        let exp = (-omega0 * dt).exp();
        let b = velocity + omega0 * displacement;
        let next_x = exp * (displacement + b * dt);
        let next_v = exp * (velocity - omega0 * b * dt);
        (next_x, next_v)
    } else if zeta < 1.0 {
        // Underdamped (includes undamped zeta == 0):
        // x(t) = e^(-a*t) * (A*cos(wd*t) + B*sin(wd*t))
        let alpha = zeta * omega0;
        let omega_d = omega0 * (1.0 - zeta * zeta).sqrt();
        let exp = (-alpha * dt).exp();
        let a = displacement;
        let b = (velocity + alpha * displacement) / omega_d;
        let (sin_t, cos_t) = (omega_d * dt).sin_cos();
        let next_x = exp * (a * cos_t + b * sin_t);
        let next_v = exp * ((b * omega_d - alpha * a) * cos_t - (a * omega_d + alpha * b) * sin_t);
        (next_x, next_v)
    } else {
        // Overdamped: x(t) = A*e^(r1*t) + B*e^(r2*t)
        let root = (zeta * zeta - 1.0).sqrt();
        let r1 = -omega0 * (zeta - root);
        let r2 = -omega0 * (zeta + root);
        let denom = r1 - r2;
        let a = (velocity - r2 * displacement) / denom;
        let b = displacement - a;
        let e1 = (r1 * dt).exp();
        let e2 = (r2 * dt).exp();
        let next_x = a * e1 + b * e2;
        let next_v = a * r1 * e1 + b * r2 * e2;
        (next_x, next_v)
    }
}

/// Analytical damped harmonic oscillator transition driven by [`SpringSpec`].
///
/// Supports live retargeting with preserved velocity across target changes, handles
/// underdamped, critically damped, and overdamped springs stably over arbitrary frame
/// intervals, and snaps immediately to the target when `reduced_motion == true`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpringTransition {
    value: f32,
    velocity: f32,
    target: f32,
    spec: SpringSpec,
    position_epsilon: f32,
    velocity_epsilon: f32,
    last_sampled: Option<Instant>,
    animating: bool,
}

impl SpringTransition {
    /// Creates a settled spring resting at `value` with `spec` (non-finite values fall back to `0.0`).
    pub fn settled(value: f32, spec: SpringSpec) -> Self {
        let value = if value.is_finite() { value } else { 0.0 };
        Self {
            value,
            velocity: 0.0,
            target: value,
            spec: sanitize_spring_spec(spec),
            position_epsilon: DEFAULT_SPRING_EPSILON,
            velocity_epsilon: DEFAULT_SPRING_EPSILON,
            last_sampled: None,
            animating: false,
        }
    }

    /// Configures both position and velocity settling tolerances (defaults to `1e-3`).
    pub fn with_epsilon(mut self, epsilon: f32) -> Self {
        if epsilon.is_finite() && epsilon > 0.0 {
            self.position_epsilon = epsilon;
            self.velocity_epsilon = epsilon;
        }
        self
    }

    /// Configures independent position and velocity settling tolerances.
    pub fn with_tolerances(mut self, position_epsilon: f32, velocity_epsilon: f32) -> Self {
        if position_epsilon.is_finite() && position_epsilon > 0.0 {
            self.position_epsilon = position_epsilon;
        }
        if velocity_epsilon.is_finite() && velocity_epsilon > 0.0 {
            self.velocity_epsilon = velocity_epsilon;
        }
        self
    }

    /// Updates the spring physics specification for subsequent steps.
    pub fn set_spec(&mut self, spec: SpringSpec) {
        self.spec = sanitize_spring_spec(spec);
    }

    /// Returns the active [`SpringSpec`].
    pub const fn spec(&self) -> SpringSpec {
        self.spec
    }

    /// Returns the current scalar position.
    pub const fn value(&self) -> f32 {
        self.value
    }

    /// Returns the current scalar velocity in units per second.
    pub const fn velocity(&self) -> f32 {
        self.velocity
    }

    /// Returns the current target value.
    pub const fn target(&self) -> f32 {
        self.target
    }

    /// Returns `true` while the spring has not yet settled on its target.
    pub const fn is_animating(&self) -> bool {
        self.animating
    }

    /// Immediately settles the spring at `value` with zero velocity.
    pub fn snap_to(&mut self, value: f32) {
        if value.is_finite() {
            self.value = value;
            self.target = value;
        } else {
            self.target = self.value;
        }
        self.velocity = 0.0;
        self.animating = false;
    }

    /// Injects an explicit velocity (units per second), waking the spring if non-zero.
    pub fn set_velocity(&mut self, velocity: f32, now: Instant) {
        if !velocity.is_finite() {
            return;
        }
        self.velocity = velocity;
        self.last_sampled = Some(now);
        self.animating = !self.is_within_tolerance();
    }

    fn is_within_tolerance(&self) -> bool {
        (self.value - self.target).abs() <= self.position_epsilon
            && self.velocity.abs() <= self.velocity_epsilon
    }

    /// Retargets the spring toward `target` at `now`, preserving current position and velocity.
    ///
    /// When `reduced_motion` is `true`, snaps immediately to `target` with zero velocity.
    pub fn animate_to(&mut self, target: f32, now: Instant, reduced_motion: bool) {
        if !target.is_finite() {
            self.snap_to(self.value);
            self.last_sampled = Some(now);
            return;
        }
        if reduced_motion {
            self.snap_to(target);
            self.last_sampled = Some(now);
            return;
        }
        // Advance physics up to `now` under the previous target so velocity is continuous.
        if self.animating {
            let _ = self.sample(now, false);
        } else {
            self.last_sampled = Some(now);
        }
        self.target = target;
        if self.is_within_tolerance() {
            self.value = target;
            self.velocity = 0.0;
            self.animating = false;
        } else {
            self.animating = true;
        }
    }

    /// Retargets the spring toward `target` with an updated [`SpringSpec`], preserving velocity.
    pub fn retarget(&mut self, target: f32, spec: SpringSpec, now: Instant, reduced_motion: bool) {
        self.set_spec(spec);
        self.animate_to(target, now, reduced_motion);
    }

    /// Advances the spring deterministically by `dt`, returning `(value, still_animating)`.
    pub fn step_dt(&mut self, dt: Duration, reduced_motion: bool) -> (f32, bool) {
        if reduced_motion {
            self.snap_to(self.target);
            return (self.value, false);
        }
        if !self.animating {
            return (self.value, false);
        }
        let displacement = f64::from(self.value) - f64::from(self.target);
        let velocity = f64::from(self.velocity);
        let (next_disp, next_vel) =
            step_harmonic_oscillator(displacement, velocity, dt.as_secs_f64(), self.spec);
        let next_value = (f64::from(self.target) + next_disp) as f32;
        let next_velocity = next_vel as f32;

        if !next_value.is_finite() || !next_velocity.is_finite() {
            self.snap_to(self.target);
            return (self.value, false);
        }
        self.value = next_value;
        self.velocity = next_velocity;
        if self.is_within_tolerance() {
            self.value = self.target;
            self.velocity = 0.0;
            self.animating = false;
        }
        (self.value, self.animating)
    }

    /// Samples the spring at `now`, returning `(current_value, still_animating)`.
    pub fn sample(&mut self, now: Instant, reduced_motion: bool) -> (f32, bool) {
        let prev = self.last_sampled.replace(now);
        if reduced_motion {
            self.snap_to(self.target);
            return (self.value, false);
        }
        if !self.animating {
            return (self.value, false);
        }
        let dt = prev.map_or(Duration::ZERO, |p| now.saturating_duration_since(p));
        self.step_dt(dt, false)
    }
}

#[derive(Clone, Copy)]
struct SpringChannelState {
    spring: SpringTransition,
}

impl SpringChannelState {
    fn settled(target: f32, spec: SpringSpec) -> Self {
        Self {
            spring: SpringTransition::settled(target, spec),
        }
    }

    fn step(
        &mut self,
        target: f32,
        spec: SpringSpec,
        now: Instant,
        reduced_motion: bool,
    ) -> MotionSample {
        if !target.is_finite() {
            let v = self.spring.value();
            self.spring.snap_to(v);
            return MotionSample {
                value: v,
                status: MotionStatus::Finished,
            };
        }
        if reduced_motion {
            let was_idle = !self.spring.is_animating()
                && (self.spring.value() - target).abs() <= self.spring.position_epsilon;
            self.spring.snap_to(target);
            return MotionSample {
                value: target,
                status: if was_idle {
                    MotionStatus::Idle
                } else {
                    MotionStatus::Finished
                },
            };
        }
        if !self.spring.is_animating() && self.spring.target() == target {
            return MotionSample {
                value: target,
                status: MotionStatus::Idle,
            };
        }
        if (self.spring.target() - target).abs() > TARGET_EPSILON
            || self.spring.spec() != sanitize_spring_spec(spec)
        {
            self.spring.retarget(target, spec, now, false);
        }
        let (value, running) = self.spring.sample(now, false);
        MotionSample {
            value,
            status: if running {
                MotionStatus::Running
            } else {
                MotionStatus::Finished
            },
        }
    }
}

/// Samples a keyed WinUI spring motion channel and returns both its scalar value and lifecycle status.
///
/// Preserves velocity across mid-flight target changes, honors both `App::reduce_motion()` and
/// `WinUiTheme::motion.reduced_motion`, and suppresses animation frame requests when hidden.
pub fn animate_spring_with_status(
    id: impl Into<ElementId>,
    target: f32,
    spec: SpringSpec,
    window: &mut Window,
    cx: &mut App,
) -> MotionSample {
    let id = ElementId::NamedChild(id.into().into(), "__winui-spring".into());
    let state = window.use_keyed_state(id, cx, |_, _| SpringChannelState::settled(target, spec));
    let now = cx.background_executor().now();
    let reduced =
        cx.reduce_motion() || crate::current_winui_theme(window, cx).motion.reduced_motion;

    if !target.is_finite() {
        return state.update(cx, |channel, _| {
            let v = channel.spring.value();
            channel.spring.snap_to(v);
            MotionSample {
                value: v,
                status: MotionStatus::Finished,
            }
        });
    }

    {
        let current = state.read(cx);
        if !current.spring.is_animating() && current.spring.target() == target {
            return MotionSample {
                value: target,
                status: MotionStatus::Idle,
            };
        }
    }

    let sample = state.update(cx, |channel, _| channel.step(target, spec, now, reduced));
    if sample.is_running() && window.is_visible() {
        window.request_animation_frame();
    }
    sample
}

/// Samples a stable keyed WinUI spring motion channel during rendering.
pub fn animate_spring(
    id: impl Into<ElementId>,
    target: f32,
    spec: SpringSpec,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    animate_spring_with_status(id, target, spec, window, cx).value
}

/// Single keyframe stop in a [`KeyframeTrack`].
///
/// `easing` is applied over the segment arriving at this stop (matching WinUI XAML
/// `SplineDoubleKeyFrame::KeySpline`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionKeyframe {
    /// Normalized timeline position in `0.0..=1.0`.
    pub at: f32,
    /// Scalar value at this stop.
    pub value: f32,
    /// Easing curve applied across the segment ending at this stop.
    pub easing: CubicBezier,
}

impl MotionKeyframe {
    /// Creates a keyframe stop with an explicit [`CubicBezier`] arriving curve.
    pub fn new(at: f32, value: f32, easing: CubicBezier) -> Self {
        Self {
            at: if at.is_finite() {
                at.clamp(0.0, 1.0)
            } else {
                0.0
            },
            value: if value.is_finite() { value } else { 0.0 },
            easing: if is_valid_bezier(easing) {
                easing
            } else {
                CubicBezier::LINEAR
            },
        }
    }

    /// Creates a keyframe stop with linear interpolation from the preceding stop.
    pub fn linear(at: f32, value: f32) -> Self {
        Self::new(at, value, CubicBezier::LINEAR)
    }

    /// Creates a keyframe stop using a semantic WinUI [`EasingCurve`].
    pub fn with_curve(at: f32, value: f32, curve: EasingCurve) -> Self {
        Self::new(at, value, curve.bezier())
    }
}

/// Multi-stop scalar keyframe track for WinUI animations (such as 2-bar indeterminate
/// `ProgressBar` and dual-chase `ProgressRing`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyframeTrack {
    frames: Vec<MotionKeyframe>,
}

impl KeyframeTrack {
    /// Builds a normalized [`KeyframeTrack`], clamping `at` to `0.0..=1.0` and stably
    /// sorting stops in ascending timeline order.
    pub fn new(frames: impl IntoIterator<Item = MotionKeyframe>) -> Self {
        let mut frames: Vec<MotionKeyframe> = frames
            .into_iter()
            .map(|f| MotionKeyframe::new(f.at, f.value, f.easing))
            .collect();
        frames.sort_by(|a, b| a.at.total_cmp(&b.at));
        Self { frames }
    }

    /// Returns `true` when the track has no keyframes.
    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }

    /// Returns the number of keyframes in the track.
    pub fn len(&self) -> usize {
        self.frames.len()
    }

    /// Returns the sorted keyframe slice.
    pub fn frames(&self) -> &[MotionKeyframe] {
        &self.frames
    }

    /// Evaluates the track at normalized progress `t` in `0.0..=1.0`.
    ///
    /// Empty tracks evaluate to `0.0`. Values before the first stop or after the last stop
    /// clamp to the boundary stop values. Duplicate `at` stops represent instantaneous step
    /// discontinuities (commonly used for looping indeterminate progress bar resets).
    pub fn sample(&self, t: f32) -> f32 {
        let Some(first) = self.frames.first() else {
            return 0.0;
        };
        let last = self.frames.last().expect("non-empty frames");
        if !t.is_finite() || t <= first.at {
            return first.value;
        }
        if t >= last.at {
            return last.value;
        }

        for pair in self.frames.windows(2) {
            let prev = pair[0];
            let next = pair[1];
            if t < prev.at {
                return prev.value;
            }
            if t <= next.at {
                let span = next.at - prev.at;
                if span <= f32::EPSILON {
                    return next.value;
                }
                let local_t = ((t - prev.at) / span).clamp(0.0, 1.0);
                let eased = next.easing.sample(local_t);
                return prev.value + (next.value - prev.value) * eased;
            }
        }
        last.value
    }

    /// Evaluates a looping track at `elapsed` over `period` (ideal for [`LoopClock`]).
    pub fn sample_loop(&self, elapsed: Duration, period: Duration) -> f32 {
        if period.is_zero() {
            return self.sample(0.0);
        }
        let period_secs = period.as_secs_f64();
        let phase = (elapsed.as_secs_f64().rem_euclid(period_secs) / period_secs) as f32;
        self.sample(phase)
    }

    /// Evaluates a one-shot track at `elapsed` over `duration`, settling to `sample(1.0)`
    /// immediately when `reduced_motion` is `true` or `elapsed >= duration`.
    pub fn sample_at(&self, elapsed: Duration, duration: Duration, reduced_motion: bool) -> f32 {
        if reduced_motion || duration.is_zero() || elapsed >= duration {
            return self.sample(1.0);
        }
        let t = (elapsed.as_secs_f64() / duration.as_secs_f64()).clamp(0.0, 1.0) as f32;
        self.sample(t)
    }
}
