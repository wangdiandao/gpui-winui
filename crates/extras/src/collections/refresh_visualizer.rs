//! WinUI 3 `RefreshVisualizer` circular pull-progress ring indicator supporting
//! [`PullDirection`] and [`RefreshVisualizerState`], used standalone or integrated
//! into [`super::RefreshContainer`].

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use gpui::{
    App, Bounds, ElementId, InteractiveElement, IntoElement, ParentElement, PathBuilder, Pixels,
    RenderOnce, Role, SharedString, Styled, Transformation, Window, canvas, div, point, px,
    radians,
};
use gpui_base::TestSupportExt as _;
use gpui_winui_foundation::{
    ColorRole, LoopClock, current_winui_strings, current_winui_theme, is_bounds_visible,
    resolve_color_role,
};
use gpui_winui_icons::IconName;

use crate::support::apply_a11y;

/// Pull gesture direction for [`RefreshVisualizer`] and [`super::RefreshContainer`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PullDirection {
    /// Pull downward from the top edge (default WinUI 3 vertical list direction).
    #[default]
    TopToBottom,
    /// Pull upward from the bottom edge.
    BottomToTop,
    /// Pull rightward from the left edge.
    LeftToRight,
    /// Pull leftward from the right edge.
    RightToLeft,
}

impl PullDirection {
    /// Returns the starting angle (in radians) for the circular pull arc.
    const fn start_angle(self) -> f32 {
        match self {
            Self::TopToBottom => -FRAC_PI_2,
            Self::BottomToTop => FRAC_PI_2,
            Self::LeftToRight => PI,
            Self::RightToLeft => 0.0,
        }
    }
}

/// Visual interaction state of a WinUI 3 [`RefreshVisualizer`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RefreshVisualizerState {
    /// Resting state when no pull or refresh is active.
    #[default]
    Idle,
    /// User has begun pulling slightly past the scroll edge (peeking into view).
    Peeking,
    /// User is actively pulling toward the refresh threshold (`pull_progress` in `0.0..1.0`).
    Interacting,
    /// Pull has crossed the refresh threshold and releasing will start a refresh.
    Pending,
    /// Refresh operation is actively running (indeterminate spinning ring).
    Refreshing,
}

/// WinUI 3 `RefreshVisualizer` circular pull-progress ring indicator.
///
/// Renders a Fluent circular track, directional pull-progress arc (`AccentFillDefault`),
/// and rotating refresh glyph that transitions through [`RefreshVisualizerState`] and
/// respects both `WinUiTheme::motion.reduced_motion` and `App::reduce_motion()`.
#[derive(IntoElement)]
pub struct RefreshVisualizer {
    id: ElementId,
    state: RefreshVisualizerState,
    pull_direction: PullDirection,
    pull_progress: f32,
    size: Pixels,
    stroke_width: Option<Pixels>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
}

impl RefreshVisualizer {
    /// Creates a new [`RefreshVisualizer`] in [`RefreshVisualizerState::Idle`] with
    /// [`PullDirection::TopToBottom`] and a `28 epx` default diameter.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            state: RefreshVisualizerState::Idle,
            pull_direction: PullDirection::TopToBottom,
            pull_progress: 0.0,
            size: px(28.0),
            stroke_width: None,
            accessibility_label: None,
            accessibility_id: None,
        }
    }

    /// Sets the active [`RefreshVisualizerState`].
    pub fn state(mut self, state: RefreshVisualizerState) -> Self {
        self.state = state;
        self
    }

    /// Sets the [`PullDirection`] governing arc start orientation.
    pub fn pull_direction(mut self, direction: PullDirection) -> Self {
        self.pull_direction = direction;
        self
    }

    /// Sets the normalized pull progress (`0.0..=1.0`) toward the refresh threshold.
    pub fn pull_progress(mut self, progress: f32) -> Self {
        self.pull_progress = if progress.is_finite() {
            progress.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self
    }

    /// Sets the circular visualizer diameter (clamped to `18..=64 epx`, defaults to `28 epx`).
    pub fn size(mut self, diameter: impl Into<Pixels>) -> Self {
        let clamped = f32::from(diameter.into()).clamp(18.0, 64.0);
        self.size = px(clamped);
        self
    }

    /// Overrides the ring stroke thickness (defaults proportionally to `size`).
    pub fn stroke_width(mut self, width: impl Into<Pixels>) -> Self {
        self.stroke_width = Some(width.into());
        self
    }

    /// Overrides the accessible name exposed to Windows UIA (`Role::ProgressIndicator`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for this visualizer.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

fn build_ring_arc(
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
    let segments = ((sweep_angle / TAU) * 40.0).ceil().clamp(6.0, 48.0) as usize;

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

impl RenderOnce for RefreshVisualizer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let strings = current_winui_strings(window, cx);
        let reduced_motion = cx.reduce_motion() || theme.motion.reduced_motion;
        let state = self.state;
        let pull_direction = self.pull_direction;
        let pull_progress = self.pull_progress;

        let track_color = resolve_color_role(ColorRole::ControlStrokeDefault, &theme);
        let accent_color = resolve_color_role(ColorRole::AccentFillDefault, &theme);
        let secondary_fg = resolve_color_role(ColorRole::TextFillSecondary, &theme);
        let tertiary_fg = resolve_color_role(ColorRole::TextFillTertiary, &theme);
        let icon_color = match state {
            RefreshVisualizerState::Idle => tertiary_fg,
            RefreshVisualizerState::Peeking => secondary_fg,
            RefreshVisualizerState::Interacting
            | RefreshVisualizerState::Pending
            | RefreshVisualizerState::Refreshing => accent_color,
        };

        let stroke_width = self
            .stroke_width
            .unwrap_or_else(|| px((f32::from(self.size) * 0.1).clamp(2.0, 4.0)));
        let icon_size = px((f32::from(self.size) * 0.46).clamp(10.0, 24.0));

        let clock = window.use_keyed_state(
            ElementId::Name(format!("{}-rv-clock", self.id).into()),
            cx,
            |_, _| LoopClock::default(),
        );

        let now = cx.background_executor().now();
        let current_elapsed = if state == RefreshVisualizerState::Refreshing && !reduced_motion {
            clock.read(cx).elapsed()
        } else {
            std::time::Duration::ZERO
        };

        let icon_angle = match state {
            RefreshVisualizerState::Idle => 0.0,
            RefreshVisualizerState::Peeking => pull_progress * FRAC_PI_2,
            RefreshVisualizerState::Interacting => pull_progress * TAU,
            RefreshVisualizerState::Pending => TAU,
            RefreshVisualizerState::Refreshing => {
                if reduced_motion {
                    0.0
                } else {
                    (current_elapsed.as_secs_f32() * 3.0) % TAU
                }
            }
        };

        let container_opacity = match state {
            RefreshVisualizerState::Idle => 0.45,
            RefreshVisualizerState::Peeking => 0.6 + 0.4 * pull_progress,
            RefreshVisualizerState::Interacting
            | RefreshVisualizerState::Pending
            | RefreshVisualizerState::Refreshing => 1.0,
        };

        let ring_canvas = canvas(
            |bounds, _, _| bounds,
            move |bounds, _, window, cx| {
                if let Some(track) = build_ring_arc(bounds, stroke_width, 0.0, TAU) {
                    window.paint_path(track, track_color);
                }

                let base_start = pull_direction.start_angle();
                let (start_angle, sweep_angle, arc_color) = match state {
                    RefreshVisualizerState::Idle => (base_start, 0.0, secondary_fg),
                    RefreshVisualizerState::Peeking => (
                        base_start,
                        TAU * (pull_progress * 0.35).clamp(0.08, 0.35),
                        secondary_fg,
                    ),
                    RefreshVisualizerState::Interacting => (
                        base_start,
                        TAU * pull_progress.clamp(0.05, 1.0),
                        accent_color,
                    ),
                    RefreshVisualizerState::Pending => (base_start, TAU, accent_color),
                    RefreshVisualizerState::Refreshing => {
                        let visible = is_bounds_visible(bounds, window);
                        let now_paint = cx.background_executor().now();
                        let elapsed = clock
                            .update(cx, |clk, _| clk.advance(now_paint, visible, reduced_motion));
                        if visible && !reduced_motion {
                            window.request_animation_frame();
                        }
                        if reduced_motion {
                            (base_start, TAU * 0.65, accent_color)
                        } else {
                            let t = elapsed.as_secs_f32();
                            let rot = base_start + (t * 2.6) % TAU;
                            let sweep = TAU * (0.22 + 0.48 * (t * 1.6).sin().abs());
                            (rot, sweep, accent_color)
                        }
                    }
                };
                let _ = now;

                if let Some(arc) = build_ring_arc(bounds, stroke_width, start_angle, sweep_angle) {
                    window.paint_path(arc, arc_color);
                }
            },
        )
        .absolute()
        .inset_0();

        let label = self.accessibility_label.unwrap_or_else(|| {
            SharedString::from(match state {
                RefreshVisualizerState::Idle => format!("{} idle", strings.refresh),
                RefreshVisualizerState::Peeking => format!("{} peeking", strings.refresh),
                RefreshVisualizerState::Interacting => format!("{} pulling", strings.refresh),
                RefreshVisualizerState::Pending => format!("{} pending", strings.refresh),
                RefreshVisualizerState::Refreshing => format!("{} in progress", strings.refresh),
            })
        });

        apply_a11y(
            div().id(self.id).test_support(),
            Role::ProgressIndicator,
            Some(label),
            None,
            self.accessibility_id,
        )
        .relative()
        .size(self.size)
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .opacity(container_opacity)
        .child(ring_canvas)
        .child(
            gpui::svg()
                .data(IconName::Refresh.svg_bytes(false))
                .size(icon_size)
                .text_color(icon_color)
                .with_transformation(Transformation::rotate(radians(icon_angle))),
        )
    }
}
