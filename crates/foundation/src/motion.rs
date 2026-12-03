use std::time::Duration;

use gpui::{App, Bounds, ElementId, Pixels, Window, px};
use gpui_base::motion::Easing;
use gpui_winui_theme::{CubicBezier, MotionSpec};
use web_time::Instant;

const TARGET_EPSILON: f32 = 1e-5;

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

fn bezier_to_easing(easing: CubicBezier) -> Option<Easing> {
    if easing == CubicBezier::LINEAR {
        return Some(Easing::Linear);
    }
    Easing::cubic_bezier(easing.x1, easing.y1, easing.x2, easing.y2).ok()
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

#[derive(Clone)]
struct ActiveTween {
    from: f32,
    reversing_adjusted_start: f32,
    started_at: Instant,
    duration: Duration,
    reversing_factor: f32,
    easing: Easing,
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

    /// Starts or retargets an eased transition toward `target`.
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
        let Some(curve) = bezier_to_easing(easing) else {
            self.snap_to(target);
            return;
        };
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
            easing: curve,
        });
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
