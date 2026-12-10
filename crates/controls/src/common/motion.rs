//! Key splines read from resources, and open/close progress for overlays.
//!
//! Templates name their durations and key splines by resource
//! (`ControlNormalAnimationDuration`, `ControlFastOutSlowInKeySpline`); those are
//! `x:String` resources holding a `TimeSpan` (read with
//! `gpui_winui_core::visual_state::duration`) or four control points.

use std::time::{Duration, Instant};

use gpui_base::motion::Easing;
use gpui_winui_theme::{ResourceKey, ResourceValue, Theme};

/// Parses a `KeySpline` such as `0,0,0,1` into a cubic Bézier easing.
pub fn parse_key_spline(text: &str) -> Option<Easing> {
    let values: Vec<f32> = text
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|part| !part.is_empty())
        .map(|part| part.parse().ok())
        .collect::<Option<_>>()?;
    match values.as_slice() {
        [x1, y1, x2, y2] => Easing::cubic_bezier(*x1, *y1, *x2, *y2).ok(),
        _ => None,
    }
}

fn string(theme: &Theme, key: ResourceKey) -> Option<&'static str> {
    match theme.resolve(key) {
        ResourceValue::String(text) => Some(text),
        _ => None,
    }
}

/// A key spline resource such as `ControlFastOutSlowInKeySpline`.
pub fn key_spline(theme: &Theme, key: ResourceKey) -> Easing {
    string(theme, key)
        .and_then(parse_key_spline)
        .unwrap_or(Easing::Linear)
}

/// The control points of a key spline resource, for code that needs them as numbers.
pub fn key_spline_points(theme: &Theme, key: ResourceKey) -> (f32, f32, f32, f32) {
    match key_spline(theme, key) {
        Easing::CubicBezier { x1, y1, x2, y2 } => (x1, y1, x2, y2),
        _ => (0.0, 0.0, 1.0, 1.0),
    }
}

/// Linear progress, from 0 to 1, of an animation that started at `start`.
pub fn progress(start: Instant, delay: Duration, duration: Duration, now: Instant) -> f32 {
    let elapsed = now.saturating_duration_since(start);
    if elapsed <= delay {
        return if duration.is_zero() && elapsed >= delay {
            1.0
        } else {
            0.0
        };
    }
    let elapsed = elapsed - delay;
    if duration.is_zero() || elapsed >= duration {
        1.0
    } else {
        elapsed.as_secs_f32() / duration.as_secs_f32()
    }
}

#[cfg(test)]
mod tests {
    use gpui_winui_theme::{ThemeVariant, keys};

    use super::*;

    #[test]
    fn reads_animation_resources() {
        let theme = Theme::new(ThemeVariant::Light);
        let spline = key_spline(&theme, keys::CONTROL_FAST_OUT_SLOW_IN_KEY_SPLINE);
        assert!(spline.sample(0.5) > 0.5);
    }

    #[test]
    fn progress_honours_delay() {
        let start = Instant::now();
        let ms = Duration::from_millis;
        assert_eq!(progress(start, ms(83), ms(83), start + ms(40)), 0.0);
        assert!((progress(start, ms(83), ms(83), start + ms(124)) - 0.494).abs() < 0.01);
        assert_eq!(progress(start, ms(0), ms(83), start + ms(200)), 1.0);
    }
}
