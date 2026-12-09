//! Visual states and the transitions between them.

use std::time::{Duration, Instant};

use gpui::{App, ElementId, Window};
use gpui_winui_theme::Color;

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

#[cfg(test)]
mod tests {
    use super::*;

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
