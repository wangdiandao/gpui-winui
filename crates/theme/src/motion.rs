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
    /// `ControlSlowAnimationDuration` (`367 ms`): connected animations and longer point-to-point motion.
    Slow,
    /// `ThemeTransitionSlowDuration` (`500 ms`): expressive hero or full-view emphasis transitions.
    Slower,
}

impl MotionDuration {
    /// Returns the duration in milliseconds (`83`, `167`, `250`, `367`, or `500`).
    pub const fn ms(self) -> u16 {
        match self {
            Self::Faster => WINUI_SYS_MOTION_DURATION_FASTER,
            Self::Fast => WINUI_SYS_MOTION_DURATION_FAST,
            Self::Normal => WINUI_SYS_MOTION_DURATION_NORMAL,
            Self::Slow => WINUI_SYS_MOTION_DURATION_SLOW,
            Self::Slower => WINUI_SYS_MOTION_DURATION_SLOWER,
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

    /// Fluent decelerate alias for [`Self::FAST_OUT_SLOW_IN`].
    pub const DECELERATE: Self = Self::FAST_OUT_SLOW_IN;

    /// Fluent exit / accelerate curve (`cubic-bezier(1.0, 0.0, 1.0, 1.0)`).
    pub const SLOW_OUT_FAST_IN: Self = WINUI_SYS_MOTION_EASING_SLOW_OUT_FAST_IN;

    /// Fluent accelerate alias for [`Self::SLOW_OUT_FAST_IN`].
    pub const ACCELERATE: Self = Self::SLOW_OUT_FAST_IN;

    /// Fluent point-to-point relocation curve (`cubic-bezier(0.55, 0.55, 0.0, 1.0)`).
    pub const POINT_TO_POINT: Self = WINUI_SYS_MOTION_EASING_POINT_TO_POINT;

    /// Fluent gravity connected-animation curve (`cubic-bezier(0.5, 0.0, 1.0, 1.0)`).
    pub const GRAVITY: Self = WINUI_SYS_MOTION_EASING_GRAVITY;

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
    /// Existing elements moving point to point (`cubic-bezier(0.55, 0.55, 0.0, 1.0)`).
    PointToPoint,
    /// Gravity connected-animation departure (`cubic-bezier(0.5, 0.0, 1.0, 1.0)`).
    Gravity,
    /// Linear (`cubic-bezier(0.0, 0.0, 1.0, 1.0)`).
    Linear,
}

impl EasingCurve {
    /// Fluent decelerate (entrance) curve alias for [`Self::FastOutSlowIn`].
    pub const DECELERATE: Self = Self::FastOutSlowIn;

    /// Fluent accelerate (exit) curve alias for [`Self::SlowOutFastIn`].
    pub const ACCELERATE: Self = Self::SlowOutFastIn;

    /// Returns the Fluent decelerate (entrance) curve ([`Self::FastOutSlowIn`]).
    pub const fn decelerate() -> Self {
        Self::FastOutSlowIn
    }

    /// Returns the Fluent accelerate (exit) curve ([`Self::SlowOutFastIn`]).
    pub const fn accelerate() -> Self {
        Self::SlowOutFastIn
    }

    /// Resolves this semantic curve to its [`CubicBezier`] control points.
    pub const fn bezier(self) -> CubicBezier {
        match self {
            Self::FastOutSlowIn => CubicBezier::FAST_OUT_SLOW_IN,
            Self::SlowOutFastIn => CubicBezier::SLOW_OUT_FAST_IN,
            Self::PointToPoint => CubicBezier::POINT_TO_POINT,
            Self::Gravity => CubicBezier::GRAVITY,
            Self::Linear => CubicBezier::LINEAR,
        }
    }
}

/// Pure-value damped harmonic spring specification for Fluent motion.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SpringSpec {
    /// Spring stiffness constant (`k > 0`).
    pub stiffness: f32,
    /// Damping coefficient (`c >= 0`).
    pub damping: f32,
    /// Animated mass (`m > 0`).
    pub mass: f32,
}

impl SpringSpec {
    /// Fast, responsive spring for micro-interactions (thumbs, dots, toggles).
    pub const SNAPPY: Self = Self {
        stiffness: 420.0,
        damping: 32.0,
        mass: 1.0,
    };

    /// Balanced Fluent spring for indicator slides and control transitions.
    pub const DEFAULT: Self = Self {
        stiffness: 300.0,
        damping: 28.0,
        mass: 1.0,
    };

    /// Gentle spring for larger panes and surface settling.
    pub const GENTLE: Self = Self {
        stiffness: 180.0,
        damping: 24.0,
        mass: 1.0,
    };

    /// Creates a sanitized [`SpringSpec`], clamping non-positive `stiffness`/`mass` and
    /// negative/non-finite `damping` to safe defaults.
    pub fn new(stiffness: f32, damping: f32, mass: f32) -> Self {
        Self {
            stiffness: if stiffness.is_finite() && stiffness > 0.0 {
                stiffness
            } else {
                Self::DEFAULT.stiffness
            },
            damping: if damping.is_finite() && damping >= 0.0 {
                damping
            } else {
                Self::DEFAULT.damping
            },
            mass: if mass.is_finite() && mass > 0.0 {
                mass
            } else {
                Self::DEFAULT.mass
            },
        }
    }

    /// Computes the dimensionless damping ratio `zeta = c / (2 * sqrt(k * m))`.
    pub fn damping_ratio(self) -> f32 {
        let k = f64::from(self.stiffness.max(f32::EPSILON));
        let m = f64::from(self.mass.max(f32::EPSILON));
        let c = f64::from(self.damping.max(0.0));
        (c / (2.0 * (k * m).sqrt())) as f32
    }

    /// Evaluates the closed-form spring response from `0.0` toward `1.0` at `elapsed_secs`.
    ///
    /// Non-finite or non-positive `elapsed_secs` evaluates to `0.0`.
    pub fn sample(self, elapsed_secs: f32) -> f32 {
        if !elapsed_secs.is_finite() || elapsed_secs <= 0.0 {
            return 0.0;
        }
        let t = f64::from(elapsed_secs);
        let k = f64::from(if self.stiffness.is_finite() && self.stiffness > 0.0 {
            self.stiffness
        } else {
            Self::DEFAULT.stiffness
        });
        let m = f64::from(if self.mass.is_finite() && self.mass > 0.0 {
            self.mass
        } else {
            Self::DEFAULT.mass
        });
        let c = f64::from(if self.damping.is_finite() && self.damping >= 0.0 {
            self.damping
        } else {
            Self::DEFAULT.damping
        });

        let omega0 = (k / m).sqrt();
        let zeta = c / (2.0 * (k * m).sqrt());
        let displacement = if (zeta - 1.0).abs() < 1e-6 {
            // Critically damped
            (1.0 + omega0 * t) * (-omega0 * t).exp()
        } else if zeta < 1.0 {
            // Underdamped
            let omega_d = omega0 * (1.0 - zeta * zeta).sqrt();
            let env = (-zeta * omega0 * t).exp();
            env * ((omega_d * t).cos() + (zeta * omega0 / omega_d) * (omega_d * t).sin())
        } else {
            // Overdamped
            let root = (zeta * zeta - 1.0).sqrt();
            let r1 = -omega0 * (zeta - root);
            let r2 = -omega0 * (zeta + root);
            let a = r2 / (r2 - r1);
            let b = -r1 / (r2 - r1);
            a * (r1 * t).exp() + b * (r2 * t).exp()
        };
        (1.0 - displacement) as f32
    }
}

impl Default for SpringSpec {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The five official WinUI 3 XAML theme transition kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ThemeTransitionKind {
    /// Initial page or section element appearance (`EntranceThemeTransition`).
    Entrance,
    /// Replacing content inside an existing container (`ContentThemeTransition`).
    Content,
    /// Transient overlays such as `Flyout`, `MenuFlyout`, `ToolTip` (`PopupThemeTransition`).
    Popup,
    /// Smoothly reflowing elements to new layout positions (`RepositionThemeTransition`).
    Reposition,
    /// Adding or removing items from a list or collection (`AddDeleteThemeTransition`).
    AddDelete,
}

impl ThemeTransitionKind {
    /// All five WinUI 3 theme transition kinds.
    pub const ALL: [Self; 5] = [
        Self::Entrance,
        Self::Content,
        Self::Popup,
        Self::Reposition,
        Self::AddDelete,
    ];

    /// Resolves the [`MotionSpec`] for this theme transition, respecting `reduced_motion`.
    pub const fn spec(self, reduced_motion: bool) -> MotionSpec {
        if reduced_motion {
            return MotionSpec::Instant;
        }
        match self {
            Self::Entrance => {
                MotionSpec::resolve(MotionDuration::Normal, EasingCurve::FastOutSlowIn, false)
            }
            Self::Content | Self::Popup => {
                MotionSpec::resolve(MotionDuration::Fast, EasingCurve::FastOutSlowIn, false)
            }
            Self::Reposition => {
                MotionSpec::resolve(MotionDuration::Normal, EasingCurve::PointToPoint, false)
            }
            Self::AddDelete => {
                MotionSpec::resolve(MotionDuration::Fast, EasingCurve::PointToPoint, false)
            }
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

    /// Resolves a [`ThemeTransitionKind`] respecting this policy's `reduced_motion` flag.
    pub const fn theme_transition_spec(self, kind: ThemeTransitionKind) -> MotionSpec {
        kind.spec(self.reduced_motion)
    }
}
