use std::time::Duration;

use crate::generated::*;

/// Official WinUI 3 animation duration tokens.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MotionDuration {
    /// `ControlFasterAnimationDuration` (`83 ms`): press/release state shifts, focus transitions.
    Faster,
    /// `ControlFastAnimationDuration` (`167 ms`): toggle thumb, checkbox mark, flyout entrance, indicator slide.
    Fast,
    /// `ControlNormalAnimationDuration` (`250 ms`): expander reveal, nav pane open/close, dialog, page transitions.
    Normal,
}

impl MotionDuration {
    /// Returns the duration in milliseconds (`83`, `167`, or `250`).
    pub const fn ms(self) -> u16 {
        match self {
            Self::Faster => WINUI_SYS_MOTION_DURATION_FASTER,
            Self::Fast => WINUI_SYS_MOTION_DURATION_FAST,
            Self::Normal => WINUI_SYS_MOTION_DURATION_NORMAL,
        }
    }

    /// Returns the effective duration in milliseconds, collapsing to `0` when `reduced_motion` is `true`.
    pub const fn effective_ms(self, reduced_motion: bool) -> u16 {
        if reduced_motion { 0 } else { self.ms() }
    }

    /// Converts this token to a [`std::time::Duration`].
    pub const fn duration(self) -> Duration {
        Duration::from_millis(self.ms() as u64)
    }
}

/// The two control points of a cubic Bézier easing curve from `(0, 0)` to `(1, 1)`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CubicBezier {
    /// First control point X coordinate in `0.0..=1.0`.
    pub x1: f32,
    /// First control point Y coordinate.
    pub y1: f32,
    /// Second control point X coordinate in `0.0..=1.0`.
    pub x2: f32,
    /// Second control point Y coordinate.
    pub y2: f32,
}

impl CubicBezier {
    /// Fluent entrance / decelerate curve (`cubic-bezier(0.0, 0.0, 0.0, 1.0)`).
    pub const FAST_OUT_SLOW_IN: Self = WINUI_SYS_MOTION_EASING_FAST_OUT_SLOW_IN;

    /// Fluent exit / accelerate curve (`cubic-bezier(1.0, 0.0, 1.0, 1.0)`).
    pub const SLOW_OUT_FAST_IN: Self = WINUI_SYS_MOTION_EASING_SLOW_OUT_FAST_IN;

    /// Constant-rate linear curve (`cubic-bezier(0.0, 0.0, 1.0, 1.0)`).
    pub const LINEAR: Self = WINUI_SYS_MOTION_EASING_LINEAR;

    /// Evaluates the easing curve at normalized progress `t` in `0.0..=1.0`.
    ///
    /// Uses Newton-Raphson with bisection fallback to solve `x(u) = t` then evaluates `y(u)`.
    pub fn sample(self, t: f32) -> f32 {
        if !t.is_finite() || t <= 0.0 {
            return 0.0;
        }
        if t >= 1.0 {
            return 1.0;
        }
        if (self.x1 - self.y1).abs() < f32::EPSILON && (self.x2 - self.y2).abs() < f32::EPSILON {
            return t;
        }

        let t = f64::from(t);
        let x1 = f64::from(self.x1);
        let y1 = f64::from(self.y1);
        let x2 = f64::from(self.x2);
        let y2 = f64::from(self.y2);

        let eval = |p1: f64, p2: f64, u: f64| -> f64 {
            let inv = 1.0 - u;
            3.0 * inv * inv * u * p1 + 3.0 * inv * u * u * p2 + u * u * u
        };
        let deriv = |p1: f64, p2: f64, u: f64| -> f64 {
            let inv = 1.0 - u;
            3.0 * inv * inv * p1 + 6.0 * inv * u * (p2 - p1) + 3.0 * u * u * (1.0 - p2)
        };

        let mut lo = 0.0_f64;
        let mut hi = 1.0_f64;
        let mut u = t;
        for _ in 0..8 {
            let x = eval(x1, x2, u) - t;
            if x.abs() < 1e-6 {
                break;
            }
            if x < 0.0 {
                lo = u;
            } else {
                hi = u;
            }
            let d = deriv(x1, x2, u);
            if d.abs() > 1e-6 {
                let next = u - x / d;
                if next > lo && next < hi {
                    u = next;
                    continue;
                }
            }
            u = 0.5 * (lo + hi);
        }
        eval(y1, y2, u) as f32
    }
}

/// Official WinUI 3 semantic easing curves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum EasingCurve {
    /// Entrance / decelerate (`cubic-bezier(0.0, 0.0, 0.0, 1.0)`).
    FastOutSlowIn,
    /// Exit / accelerate (`cubic-bezier(1.0, 0.0, 1.0, 1.0)`).
    SlowOutFastIn,
    /// Linear (`cubic-bezier(0.0, 0.0, 1.0, 1.0)`).
    Linear,
}

impl EasingCurve {
    /// Resolves this semantic curve to its [`CubicBezier`] control points.
    pub const fn bezier(self) -> CubicBezier {
        match self {
            Self::FastOutSlowIn => CubicBezier::FAST_OUT_SLOW_IN,
            Self::SlowOutFastIn => CubicBezier::SLOW_OUT_FAST_IN,
            Self::Linear => CubicBezier::LINEAR,
        }
    }
}

/// Resolved animation specification for a WinUI state or layout transition.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MotionSpec {
    /// Complete immediately without interpolation (reduced motion or [`PageTransitionKind::Suppress`]).
    Instant,
    /// Fixed-duration cubic Bézier tween.
    Tween {
        /// Duration in milliseconds.
        duration_ms: u16,
        /// Cubic Bézier easing curve.
        easing: CubicBezier,
    },
}

impl MotionSpec {
    /// Resolves a [`MotionDuration`] and [`EasingCurve`], collapsing to [`Self::Instant`]
    /// when `reduced_motion` is `true`.
    pub const fn resolve(
        duration: MotionDuration,
        easing: EasingCurve,
        reduced_motion: bool,
    ) -> Self {
        if reduced_motion {
            Self::Instant
        } else {
            Self::Tween {
                duration_ms: duration.ms(),
                easing: easing.bezier(),
            }
        }
    }
}

/// The four WinUI 3 semantic page navigation transition kinds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PageTransitionKind {
    /// Hierarchical drill-in scale and fade (`DrillInNavigationTransitionInfo`).
    DrillIn,
    /// Vertical upward entrance (`EntranceNavigationTransitionInfo`, default).
    #[default]
    Entrance,
    /// Horizontal sibling slide (`SlideNavigationTransitionInfo`).
    Slide,
    /// Immediate switch without animation (`SuppressNavigationTransitionInfo`).
    Suppress,
}

impl PageTransitionKind {
    /// Resolves the [`MotionSpec`] for this page transition, respecting `reduced_motion`.
    pub const fn spec(self, reduced_motion: bool) -> MotionSpec {
        if reduced_motion {
            return MotionSpec::Instant;
        }
        match self {
            Self::DrillIn | Self::Entrance | Self::Slide => {
                MotionSpec::resolve(MotionDuration::Normal, EasingCurve::FastOutSlowIn, false)
            }
            Self::Suppress => MotionSpec::Instant,
        }
    }
}

/// Application motion preferences carried by [`crate::WinUiTheme`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MotionPolicy {
    /// When `true`, all state and page animations settle immediately without interpolation.
    pub reduced_motion: bool,
    /// Default page navigation transition kind.
    pub page_transition: PageTransitionKind,
}

impl MotionPolicy {
    /// Resolves a control animation using this policy's `reduced_motion` flag.
    pub const fn resolve(self, duration: MotionDuration, easing: EasingCurve) -> MotionSpec {
        MotionSpec::resolve(duration, easing, self.reduced_motion)
    }

    /// Resolves the active page transition [`MotionSpec`].
    pub const fn page_spec(self) -> MotionSpec {
        self.page_transition.spec(self.reduced_motion)
    }
}
