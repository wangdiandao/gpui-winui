//! `ProgressRing`.
//!
//! Port of the `ProgressRing` style in `controls/dev/ProgressRing/ProgressRing.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`). The template hosts an
//! `AnimatedVisualPlayer`; its sources are the generated Lottie visuals in
//! `controls/dev/ProgressRing/AnimatedVisuals/ProgressRing{Indeterminate,Determinate}.cpp`,
//! whose ellipse geometry, stroke thickness, and key frames are reproduced here.
//! `Inactive` sets the root opacity to 0; the ring keeps its layout size.

use std::time::{Duration, Instant};

use gpui::{
    App, Bounds, ElementId, InteractiveElement, IntoElement, ParentElement, Pixels, RenderOnce,
    SharedString, StatefulInteractiveElement, StyleRefinement, Styled, Window, canvas, div, point,
    px,
};
use gpui_base::{StyledExt as _, TestSupportExt as _, motion::Easing};
use gpui_winui_core::{paint::paint_arc, theme};
use gpui_winui_theme::{Color, keys};

use super::progress_bar::status_name;
use crate::common::style::StyleExt;

/// `ProgressRingIndeterminate`: `c_durationTicks` (2 s).
const INDETERMINATE_DURATION: Duration = Duration::from_secs(2);
/// `ProgressRingIndeterminate`: an 80×80 visual with a radius-7 ellipse scaled ×5
/// and stroked at 1.5 (×5).
const INDETERMINATE_GEOMETRY: Geometry = Geometry {
    size: 80.0,
    radius: 7.0 * 5.0,
    stroke: 1.5 * 5.0,
};
/// `ProgressRingDeterminate`: a 32×32 visual with a radius-8 ellipse scaled ×1.77
/// and stroked at 1.5 (×1.77).
const DETERMINATE_GEOMETRY: Geometry = Geometry {
    size: 32.0,
    radius: 8.0 * 1.77,
    stroke: 1.5 * 1.77,
};
/// `CubicBezierEasingFunction_0` of `ProgressRingIndeterminate`.
const LOTTIE_EASING: (f32, f32, f32, f32) = (0.167, 0.167, 0.833, 0.833);

struct Geometry {
    size: f32,
    radius: f32,
    stroke: f32,
}

/// The arc of the indeterminate animation at `progress` (0..1): rotation in degrees,
/// then trim start and trim end as fractions of the circle.
fn indeterminate_frame(progress: f32) -> (f32, f32, f32) {
    let (x1, y1, x2, y2) = LOTTIE_EASING;
    let ease = Easing::CubicBezier { x1, y1, x2, y2 };
    if progress < 0.5 {
        let t = ease.sample(progress / 0.5);
        // RotationAngleInDegrees 0 → 450, TrimEnd 0 → 0.5, TrimStart holds 0.
        (450.0 * t, 0.0, 0.5 * t)
    } else {
        let t = ease.sample((progress - 0.5) / 0.5);
        // RotationAngleInDegrees 450 → 900, TrimStart 0 → 0.5, TrimEnd holds 0.5.
        (450.0 + 450.0 * t, 0.5 * t, 0.5)
    }
}

/// A WinUI `ProgressRing`: a ring that shows that an operation runs, or how far it is.
#[derive(IntoElement)]
pub struct ProgressRing {
    id: ElementId,
    active: bool,
    indeterminate: bool,
    value: f64,
    minimum: f64,
    maximum: f64,
    background: Option<Color>,
    accessibility_label: Option<SharedString>,
    style: StyleRefinement,
}

impl ProgressRing {
    /// Creates an active, indeterminate ring.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            active: true,
            indeterminate: true,
            value: 0.0,
            minimum: 0.0,
            maximum: 100.0,
            background: None,
            accessibility_label: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets `IsActive`.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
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

    /// Overrides `Background`: the color of the track ring.
    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(color);
        self
    }

    /// Sets the accessible name (`AutomationProperties.Name`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

impl Styled for ProgressRing {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ProgressRing {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.value.is_nan() {
            self.value = self.minimum;
        }
        let theme = theme(cx).clone();
        let style = theme.control_style("ProgressRing", None);
        let foreground = theme.color(keys::PROGRESS_RING_FOREGROUND_THEME_BRUSH);
        let background = self
            .background
            .unwrap_or_else(|| theme.color(keys::PROGRESS_RING_BACKGROUND_THEME_BRUSH));
        let start = *window
            .use_keyed_state((self.id.clone(), "clock"), cx, |_, _| Instant::now())
            .read(cx);
        let animating = self.active && self.indeterminate;
        let progress = if animating {
            window.request_animation_frame();
            (start.elapsed().as_secs_f32() / INDETERMINATE_DURATION.as_secs_f32()).fract()
        } else {
            0.0
        };
        let range = (self.maximum - self.minimum).max(f64::EPSILON);
        let fraction = ((self.value - self.minimum) / range).clamp(0.0, 1.0) as f32;
        let (geometry, rotation, trim_start, trim_end) = if self.indeterminate {
            let (rotation, trim_start, trim_end) = indeterminate_frame(progress);
            (&INDETERMINATE_GEOMETRY, rotation, trim_start, trim_end)
        } else {
            (&DETERMINATE_GEOMETRY, 0.0, 0.0, fraction)
        };
        let (radius, stroke, size) = (geometry.radius, geometry.stroke, geometry.size);
        let active = self.active;
        let length = |name: &str| px(style.number(name).unwrap_or_default() as f32);

        let mut root = div()
            .id(self.id.clone())
            .test_support()
            .role(gpui::Role::ProgressIndicator)
            .flex_none()
            .w(length("Width"))
            .h(length("Height"))
            .min_w(length("MinWidth"))
            .min_h(length("MinHeight"));
        // `ProgressRingAutomationPeer::GetNameCore`.
        let status = animating.then_some("Busy");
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
                    if !active {
                        return;
                    }
                    // `Stretch="Fill"`: the visual scales to the element.
                    let scale = f32::from(bounds.size.width.min(bounds.size.height)) / size;
                    let center = point(
                        bounds.origin.x + bounds.size.width / 2.0,
                        bounds.origin.y + bounds.size.height / 2.0,
                    );
                    let radius = px(radius * scale);
                    let width = px(stroke * scale);
                    paint_arc(center, radius, 0.0, 360.0, width, background, false, window);
                    paint_arc(
                        center,
                        radius,
                        rotation + trim_start * 360.0,
                        (trim_end - trim_start) * 360.0,
                        width,
                        foreground,
                        true,
                        window,
                    );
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
    fn indeterminate_arc_grows_then_shrinks() {
        assert_eq!(indeterminate_frame(0.0), (0.0, 0.0, 0.0));
        let (_, start, end) = indeterminate_frame(0.49);
        assert!(start == 0.0 && end > 0.45);
        let (rotation, start, end) = indeterminate_frame(0.999);
        assert!(rotation > 899.0 && start > 0.49 && end == 0.5);
    }
}
