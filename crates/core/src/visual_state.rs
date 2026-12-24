//! Visual states and the transitions between them.

use std::time::{Duration, Instant};

use gpui::{App, ElementId, Window};
use gpui_base::motion::{Easing, Transition, transition};
use gpui_winui_theme::{Color, ResourceKey, ResourceValue, Theme};

/// The `CommonStates` visual state group used by most control templates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum CommonState {
    /// `Normal`.
    #[default]
    Normal,
    /// `PointerOver`.
    PointerOver,
    /// `Pressed`.
    Pressed,
    /// `Disabled`.
    Disabled,
}

impl CommonState {
    /// The state for the given interaction flags, with the precedence templates use.
    pub fn from_flags(disabled: bool, pressed: bool, hovered: bool) -> Self {
        if disabled {
            Self::Disabled
        } else if pressed {
            Self::Pressed
        } else if hovered {
            Self::PointerOver
        } else {
            Self::Normal
        }
    }
}

struct ColorTransition {
    from: Color,
    to: Color,
    start: Instant,
}

/// Animates a color toward `target` the way a XAML `BrushTransition` does: a linear
/// interpolation over `duration` from the currently displayed color. Returns the
/// color to draw this frame and schedules the next frame while animating.
pub fn transition_color(
    id: impl Into<ElementId>,
    target: Color,
    duration: Duration,
    window: &mut Window,
    cx: &mut App,
) -> Color {
    let state = window.use_keyed_state(id, cx, |_, _| ColorTransition {
        from: target,
        to: target,
        start: Instant::now(),
    });
    let now = Instant::now();
    let reduce_motion = cx.reduce_motion();
    let color = state.update(cx, |state, _| {
        if state.to != target {
            state.from = current(state, duration, now);
            state.to = target;
            state.start = now;
        }
        if reduce_motion {
            state.from = state.to;
        }
        current(state, duration, now)
    });
    if color != target {
        window.request_animation_frame();
    }
    color
}

fn current(state: &ColorTransition, duration: Duration, now: Instant) -> Color {
    let elapsed = now.saturating_duration_since(state.start);
    if duration.is_zero() || elapsed >= duration {
        return state.to;
    }
    let t = elapsed.as_secs_f32() / duration.as_secs_f32();
    lerp(state.from, state.to, t)
}

/// Linear interpolation between two colors, per channel.
pub fn lerp(from: Color, to: Color, t: f32) -> Color {
    let mix = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * t).round() as u8;
    Color {
        a: mix(from.a, to.a),
        r: mix(from.r, to.r),
        g: mix(from.g, to.g),
        b: mix(from.b, to.b),
    }
}

/// A XAML `KeySpline`: the two control points of a cubic Bézier easing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeySpline {
    /// First control point.
    pub p1: (f32, f32),
    /// Second control point.
    pub p2: (f32, f32),
}

impl KeySpline {
    /// A linear spline (`0,0,1,1`).
    pub const LINEAR: Self = Self {
        p1: (0.0, 0.0),
        p2: (1.0, 1.0),
    };

    /// Parses `x1,y1,x2,y2`.
    pub fn parse(text: &str) -> Option<Self> {
        let values: Vec<f32> = text
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter(|part| !part.is_empty())
            .map(|part| part.parse().ok())
            .collect::<Option<_>>()?;
        match values[..] {
            [x1, y1, x2, y2] => Some(Self {
                p1: (x1, y1),
                p2: (x2, y2),
            }),
            _ => None,
        }
    }

    /// The `x:String` key spline resource `key`, such as `ControlFastOutSlowInKeySpline`.
    pub fn resource(theme: &Theme, key: ResourceKey) -> Self {
        match theme.resolve(key) {
            ResourceValue::String(text) => Self::parse(text).unwrap_or(Self::LINEAR),
            _ => Self::LINEAR,
        }
    }

    /// The equivalent easing.
    pub fn easing(self) -> Easing {
        Easing::CubicBezier {
            x1: self.p1.0,
            y1: self.p1.1,
            x2: self.p2.0,
            y2: self.p2.1,
        }
    }
}

/// Parses a XAML `TimeSpan` such as `00:00:00.250` or `0:0:0.083`. Returns `None`
/// for text that is not a time, or a time a [`Duration`] cannot hold.
pub fn parse_time_span(text: &str) -> Option<Duration> {
    let mut seconds = 0.0f64;
    for part in text.trim().split(':') {
        seconds = seconds * 60.0 + part.trim().parse::<f64>().ok()?;
    }
    // Rejects negative, infinite, and overflowing values.
    Duration::try_from_secs_f64(seconds).ok()
}

/// The `x:String` duration resource `key`, such as `ControlFastAnimationDuration`.
pub fn duration(theme: &Theme, key: ResourceKey) -> Duration {
    match theme.resolve(key) {
        ResourceValue::String(text) => parse_time_span(text).unwrap_or_default(),
        _ => Duration::ZERO,
    }
}

/// Animates a number toward `target` the way a `SplineDoubleKeyFrame` storyboard
/// does when a visual state changes: from the displayed value, over `duration`,
/// eased by `spline`. Respects reduced motion.
pub fn transition_value(
    id: impl Into<ElementId>,
    target: f32,
    duration: Duration,
    spline: KeySpline,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let id: ElementId = id.into();
    transition(
        id,
        target,
        Transition::new(duration).easing(spline.easing()),
        window,
        cx,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_time_spans_and_splines() {
        assert_eq!(
            parse_time_span("00:00:00.250"),
            Some(Duration::from_millis(250))
        );
        assert_eq!(
            parse_time_span("0:0:1.5"),
            Some(Duration::from_millis(1500))
        );
        for invalid in ["", "-1", "inf", "nan", "1e300", "soon"] {
            assert_eq!(parse_time_span(invalid), None, "{invalid}");
        }
        assert_eq!(
            KeySpline::parse("0,0,0,1"),
            Some(KeySpline {
                p1: (0.0, 0.0),
                p2: (0.0, 1.0)
            })
        );
        let theme = Theme::new(gpui_winui_theme::ThemeVariant::Light);
        assert_eq!(
            duration(
                &theme,
                gpui_winui_theme::keys::CONTROL_FAST_ANIMATION_DURATION
            ),
            Duration::from_millis(167)
        );
    }

    #[test]
    fn state_precedence_matches_templates() {
        assert_eq!(
            CommonState::from_flags(true, true, true),
            CommonState::Disabled
        );
        assert_eq!(
            CommonState::from_flags(false, true, true),
            CommonState::Pressed
        );
        assert_eq!(
            CommonState::from_flags(false, false, true),
            CommonState::PointerOver
        );
        assert_eq!(
            CommonState::from_flags(false, false, false),
            CommonState::Normal
        );
    }

    #[test]
    fn lerp_interpolates_channels() {
        let from = Color::from_argb(0x0000_0000);
        let to = Color::from_argb(0xFF64_C8FF);
        assert_eq!(lerp(from, to, 0.5).to_argb(), 0x8032_6480);
        assert_eq!(lerp(from, to, 1.0), to);
    }
}
