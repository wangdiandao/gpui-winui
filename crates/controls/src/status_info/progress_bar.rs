//! `ProgressBar`.
//!
//! Port of the `ProgressBar` style in `controls/dev/ProgressBar/ProgressBar.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`) and the template
//! settings `ProgressBar::UpdateWidthBasedTemplateSettings` computes. The template is
//! a `MinHeight`-tall grid with a thin `ProgressBarTrack`, a determinate indicator,
//! and two indeterminate indicators (40% and 60% of the width) that sweep across in
//! a 2 s storyboard. `ShowPaused`/`ShowError` recolor the indicator; when
//! indeterminate they replace the animation with a full-width indicator.

use std::time::{Duration, Instant};

use gpui::{
    App, Bounds, ContentMask, ElementId, InteractiveElement, IntoElement, ParentElement, Pixels,
    RenderOnce, SharedString, StatefulInteractiveElement, StyleRefinement, Styled, Window, canvas,
    div, point, px, quad, size, transparent_black,
};
use gpui_base::{StyledExt as _, TestSupportExt as _, motion::Easing};
use gpui_winui_core::{
    paint::{corners, hsla},
    theme,
    visual_state::transition_color,
};
use gpui_winui_theme::{Color, CornerRadius, keys};

use crate::common::style::StyleExt;

/// The `Indeterminate` storyboard duration (`RepeatBehavior="Forever"`).
const CYCLE: Duration = Duration::from_secs(2);
/// The `ColorAnimation` duration of the `Paused` and `Error` states.
const COLOR_DURATION: Duration = Duration::from_millis(167);
/// The indeterminate key spline `0.4, 0.0, 0.6, 1.0`.
const SPLINE: (f32, f32, f32, f32) = (0.4, 0.0, 0.6, 1.0);

/// The bar's `CommonStates`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Determinate,
    Paused,
    Error,
    Indeterminate,
    IndeterminatePaused,
    IndeterminateError,
}

/// The left edges of the two indeterminate indicators, as fractions of the width,
/// `progress` (0..1) into the cycle.
fn indeterminate_positions(progress: f32) -> (f32, f32) {
    let (x1, y1, x2, y2) = SPLINE;
    let ease = Easing::CubicBezier { x1, y1, x2, y2 };
    let seconds = progress * CYCLE.as_secs_f32();
    // IndeterminateProgressBarIndicator: -100% → 300% of its 40% width by 1.5 s.
    let first = {
        let t = ease.sample((seconds / 1.5).min(1.0));
        0.4 * (-1.0 + 4.0 * t)
    };
    // IndeterminateProgressBarIndicator2: holds -150% of its 60% width until 0.75 s,
    // then → 166% by 2 s.
    let second = {
        let t = ease.sample(((seconds - 0.75) / 1.25).clamp(0.0, 1.0));
        0.6 * (-1.5 + (1.66 + 1.5) * t)
    };
    (first, second)
}

/// A WinUI `ProgressBar`: a line that shows how far an operation is, or that it runs.
#[derive(IntoElement)]
pub struct ProgressBar {
    id: ElementId,
    indeterminate: bool,
    value: f64,
    minimum: f64,
    maximum: f64,
    show_paused: bool,
    show_error: bool,
    accessibility_label: Option<SharedString>,
    style: StyleRefinement,
}

impl ProgressBar {
    /// Creates a determinate bar at 0 of 0..100.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            indeterminate: false,
            value: 0.0,
            minimum: 0.0,
            maximum: 100.0,
            show_paused: false,
            show_error: false,
            accessibility_label: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets `IsIndeterminate`.
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    /// Sets `Value`.
    pub fn value(mut self, value: f64) -> Self {
        self.value = value;
        self
    }

    /// Sets `Minimum` and `Maximum`.
    pub fn range(mut self, minimum: f64, maximum: f64) -> Self {
        self.minimum = minimum;
        self.maximum = maximum;
        self
    }

    /// Sets `ShowPaused`.
    pub fn show_paused(mut self, paused: bool) -> Self {
        self.show_paused = paused;
        self
    }

    /// Sets `ShowError`.
    pub fn show_error(mut self, error: bool) -> Self {
        self.show_error = error;
        self
    }

    /// Sets the accessible name (`AutomationProperties.Name`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    fn state(&self) -> State {
        // ProgressBar::UpdateStates: error wins over paused.
        match (self.indeterminate, self.show_error, self.show_paused) {
            (false, true, _) => State::Error,
            (false, false, true) => State::Paused,
            (false, false, false) => State::Determinate,
            (true, true, _) => State::IndeterminateError,
            (true, false, true) => State::IndeterminatePaused,
            (true, false, false) => State::Indeterminate,
        }
    }
}

impl Styled for ProgressBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn fill(bounds: Bounds<Pixels>, radius: CornerRadius, color: Color, window: &mut Window) {
    window.paint_quad(quad(
        bounds,
        corners(radius),
        hsla(color),
        gpui::Edges::default(),
        transparent_black(),
        Default::default(),
    ));
}

/// The accessible name with the status before it.
pub(super) fn status_name(
    status: Option<&'static str>,
    name: Option<SharedString>,
) -> Option<SharedString> {
    match (status, name) {
        (Some(status), Some(name)) => Some(format!("{status} {name}").into()),
        (Some(status), None) => Some(status.into()),
        (None, name) => name,
    }
}

impl RenderOnce for ProgressBar {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.value.is_nan() {
            self.value = self.minimum;
        }
        let theme = theme(cx).clone();
        let style = theme.control_style("ProgressBar", None);
        let state = self.state();
        let indicator_target = match state {
            State::Paused | State::IndeterminatePaused => {
                theme.color(keys::PROGRESS_BAR_PAUSED_FOREGROUND_COLOR)
            }
            State::Error | State::IndeterminateError => {
                theme.color(keys::PROGRESS_BAR_ERROR_FOREGROUND_COLOR)
            }
            State::Determinate | State::Indeterminate => theme.color(keys::PROGRESS_BAR_FOREGROUND),
        };
        let indicator = transition_color(
            (self.id.clone(), "indicator"),
            indicator_target,
            COLOR_DURATION,
            window,
            cx,
        );
        let track = theme.color(keys::PROGRESS_BAR_BACKGROUND);
        let track_height = theme.double(keys::PROGRESS_BAR_TRACK_HEIGHT) as f32;
        let track_radius = theme.corner_radius(keys::PROGRESS_BAR_TRACK_CORNER_RADIUS);
        let radius = style.corner_radius("CornerRadius").unwrap_or_default();
        let min_height = style.number("MinHeight").unwrap_or_default() as f32;

        let start = *window
            .use_keyed_state((self.id.clone(), "clock"), cx, |_, _| Instant::now())
            .read(cx);
        let progress = if state == State::Indeterminate {
            window.request_animation_frame();
            (start.elapsed().as_secs_f32() / CYCLE.as_secs_f32()).fract()
        } else {
            0.0
        };
        let range = self.maximum - self.minimum;
        let fraction = if range.abs() > f64::EPSILON {
            ((self.value - self.minimum) / range).clamp(0.0, 1.0) as f32
        } else {
            0.0
        };

        let mut root = div()
            .id(self.id.clone())
            .test_support()
            .role(gpui::Role::ProgressIndicator)
            .flex_none()
            .h(px(min_height))
            .min_h(px(min_height));
        // `ProgressBarAutomationPeer::GetNameCore`.
        let status = if self.show_error {
            Some("Error")
        } else if self.show_paused {
            Some("Paused")
        } else {
            self.indeterminate.then_some("Busy")
        };
        if let Some(name) = status_name(status, self.accessibility_label) {
            root = root.aria_label(name);
        }
        if !self.indeterminate {
            root = root
                .aria_numeric_value(self.value)
                .aria_min_numeric_value(self.minimum)
                .aria_max_numeric_value(self.maximum);
        }
        root.child(
            canvas(
                |bounds, _, _| bounds,
                move |bounds: Bounds<Pixels>, _, window, _| {
                    let width = bounds.size.width;
                    let height = bounds.size.height;
                    let at = |x: f32, w: f32| Bounds {
                        origin: point(bounds.origin.x + width * x, bounds.origin.y),
                        size: size(width * w, height),
                    };
                    match state {
                        State::Determinate | State::Paused | State::Error => {
                            // ProgressBarTrack: centered, ProgressBarTrackHeight tall.
                            let track_bounds = Bounds {
                                origin: point(
                                    bounds.origin.x,
                                    bounds.origin.y + (height - px(track_height)) / 2.0,
                                ),
                                size: size(width, px(track_height)),
                            };
                            fill(track_bounds, track_radius, track, window);
                            fill(at(0.0, fraction), radius, indicator, window);
                        }
                        State::Indeterminate => {
                            let (first, second) = indeterminate_positions(progress);
                            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                                fill(at(first, 0.4), radius, indicator, window);
                                fill(at(second, 0.6), radius, indicator, window);
                            });
                        }
                        State::IndeterminatePaused | State::IndeterminateError => {
                            // Indicator2 settles at ContainerAnimationMidPosition (0) at
                            // full width.
                            fill(at(0.0, 1.0), radius, indicator, window);
                        }
                    }
                },
            )
            .absolute()
            .inset_0()
            .size_full(),
        )
        .refine_style(&self.style)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indicators_sweep_across() {
        let (first, second) = indeterminate_positions(0.0);
        assert!((first + 0.4).abs() < 1e-4 && (second + 0.9).abs() < 1e-4);
        let (first, second) = indeterminate_positions(0.999);
        assert!((first - 1.2).abs() < 1e-3 && (second - 0.996).abs() < 1e-2);
    }
}
