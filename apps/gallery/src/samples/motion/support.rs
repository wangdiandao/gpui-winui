//! Helpers shared by the Motion pages: XAML easing functions, a retained tween,
//! element-bounds probes, XAML named colors, and the `SamplePage1`/`SamplePage2`
//! pages of `SampleSupport/SamplePages` (WinUI-Gallery v3.0.4).

use std::{
    cell::Cell,
    f32::consts::{E, PI},
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    App, Bounds, Div, IntoElement, ParentElement, Pixels, SharedString, Styled, Window, canvas,
    div, px,
};
use gpui_base::motion::Easing;
use gpui_winui::{
    active_theme,
    paint::hsla,
    text::{TextSpec, TypeRamp},
    theme::{Color, keys},
};

/// `EasingMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[allow(clippy::enum_variant_names)]
pub enum EasingMode {
    /// `EaseOut` (the default of every `EasingFunctionBase`).
    #[default]
    EaseOut,
    /// `EaseIn`.
    EaseIn,
    /// `EaseInOut`.
    EaseInOut,
}

/// The XAML easing functions, with their default properties
/// (`dxaml/xcp/components/animation/EasingFunctions.cpp`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum XamlEasing {
    /// `BackEase` (`Amplitude="1"`).
    Back,
    /// `BounceEase` (`Bounces="3"`, `Bounciness="2"`).
    Bounce,
    /// `CircleEase`.
    Circle,
    /// `CubicEase`.
    Cubic,
    /// `ElasticEase` (`Oscillations="3"`, `Springiness="3"`).
    Elastic,
    /// `ExponentialEase` with `Exponent`.
    Exponential(f32),
    /// `PowerEase` (`Power="2"`).
    Power,
    /// `QuadraticEase`.
    Quadratic,
    /// `QuarticEase`.
    Quartic,
    /// `QuinticEase`.
    Quintic,
    /// `SineEase`.
    Sine,
}

/// `FLOAT_EPSILON` in `EasingFunctions.cpp`.
const EPSILON: f32 = 0.0001;

impl XamlEasing {
    /// `EaseInCore`.
    fn ease_in(self, t: f32) -> f32 {
        match self {
            Self::Back => {
                let t = t.max(0.0);
                t * t * t - t * (t * PI).sin()
            }
            Self::Bounce => {
                let (bounces, bounciness) = (3.0_f32, 2.0_f32);
                let pow = bounciness.powf(bounces);
                let one_minus = 1.0 - bounciness;
                let sum_of_units = (1.0 - pow) / one_minus + pow / 2.0;
                let unit_at_t = t * sum_of_units;
                let bounce_at_t = (-unit_at_t * one_minus + 1.0).ln() / bounciness.ln();
                let start = bounce_at_t.floor();
                let end = start + 1.0;
                let start_time = (1.0 - bounciness.powf(start)) / (one_minus * sum_of_units);
                let end_time = (1.0 - bounciness.powf(end)) / (one_minus * sum_of_units);
                let mid_time = (start_time + end_time) / 2.0;
                let relative = t - mid_time;
                let radius = mid_time - start_time;
                let amplitude = (1.0 / bounciness).powf(bounces - start);
                (-amplitude / (radius * radius)) * (relative - radius) * (relative + radius)
            }
            Self::Circle => {
                let t = t.clamp(-1.0, 1.0);
                -((1.0 - t * t).sqrt() - 1.0)
            }
            Self::Cubic => t * t * t,
            Self::Elastic => {
                let (oscillations, springiness) = (3.0_f32, 3.0_f32);
                let modifier = (E.powf(springiness * t) - 1.0) / (E.powf(springiness) - 1.0);
                modifier * (t * (2.0 * PI * oscillations + PI / 2.0)).sin()
            }
            Self::Exponential(exponent) => {
                if (-EPSILON..=EPSILON).contains(&exponent) {
                    t
                } else {
                    (E.powf(exponent * t) - 1.0) / (E.powf(exponent) - 1.0)
                }
            }
            Self::Power => t.powf(2.0),
            Self::Quadratic => t * t,
            Self::Quartic => t * t * t * t,
            Self::Quintic => t * t * t * t * t,
            Self::Sine => 1.0 - ((1.0 - t) * (PI / 2.0)).sin(),
        }
    }

    /// `CEasingFunctionImpl::Ease`.
    pub fn ease(self, mode: EasingMode, t: f32) -> f32 {
        match mode {
            EasingMode::EaseIn => self.ease_in(t),
            EasingMode::EaseOut => 1.0 - self.ease_in(1.0 - t),
            EasingMode::EaseInOut if t < 0.5 => self.ease_in(t * 2.0) / 2.0,
            EasingMode::EaseInOut => (1.0 - self.ease_in(2.0 - t * 2.0)) / 2.0 + 0.5,
        }
    }
}

/// A curve: a XAML easing function or a composition cubic Bézier.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Curve {
    /// No easing.
    Linear,
    /// An easing function in a mode.
    Xaml(XamlEasing, EasingMode),
    /// `CubicBezierEasingFunction(x1, y1, x2, y2)`.
    Bezier(f32, f32, f32, f32),
}

impl Curve {
    /// The eased progress.
    pub fn sample(self, t: f32) -> f32 {
        match self {
            Self::Linear => t,
            Self::Xaml(easing, mode) => easing.ease(mode, t),
            Self::Bezier(x1, y1, x2, y2) => Easing::cubic_bezier(x1, y1, x2, y2)
                .map(|easing| easing.sample(t))
                .unwrap_or(t),
        }
    }
}

/// A value animated from where it is to a new target, as a storyboard or an
/// implicit transition does.
#[derive(Clone, Copy, Debug)]
pub struct Tween {
    from: f32,
    to: f32,
    start: Option<Instant>,
    delay: Duration,
    duration: Duration,
    curve: Curve,
}

impl Tween {
    /// A tween at rest at `value`.
    pub fn new(value: f32) -> Self {
        Self {
            from: value,
            to: value,
            start: None,
            delay: Duration::ZERO,
            duration: Duration::ZERO,
            curve: Curve::Linear,
        }
    }

    /// Animates from `from` to `to`.
    pub fn animate(&mut self, from: f32, to: f32, duration: Duration, curve: Curve) {
        self.animate_after(from, to, Duration::ZERO, duration, curve);
    }

    /// Animates from `from` to `to` after `delay`.
    pub fn animate_after(
        &mut self,
        from: f32,
        to: f32,
        delay: Duration,
        duration: Duration,
        curve: Curve,
    ) {
        *self = Self {
            from,
            to,
            start: Some(Instant::now()),
            delay,
            duration,
            curve,
        };
    }

    /// Animates from the current value to `to` (an implicit transition).
    pub fn animate_to(&mut self, to: f32, duration: Duration, curve: Curve) {
        let from = self.value_at(Instant::now());
        self.animate(from, to, duration, curve);
    }

    /// The linear progress at `now`.
    fn progress(&self, now: Instant) -> f32 {
        match self.start {
            Some(start) => {
                gpui_winui::common::motion::progress(start, self.delay, self.duration, now)
            }
            None => 1.0,
        }
    }

    /// The value now, without scheduling frames.
    pub fn current(&self) -> f32 {
        self.value_at(Instant::now())
    }

    fn value_at(&self, now: Instant) -> f32 {
        let t = self.progress(now);
        self.from + (self.to - self.from) * self.curve.sample(t)
    }

    /// The value for this frame; schedules the next frame while running. With
    /// reduced motion the tween jumps to its target.
    pub fn sample(&self, window: &mut Window, cx: &App) -> f32 {
        if cx.reduce_motion() {
            return self.to;
        }
        let now = Instant::now();
        if self.progress(now) < 1.0 {
            window.request_animation_frame();
        }
        self.value_at(now)
    }
}

/// The window bounds an element had when it was last painted.
#[derive(Clone, Default)]
pub struct BoundsProbe(Rc<Cell<Option<Bounds<Pixels>>>>);

impl BoundsProbe {
    /// A probe that has not seen a frame.
    pub fn new() -> Self {
        Self::default()
    }

    /// The last bounds.
    pub fn get(&self) -> Option<Bounds<Pixels>> {
        self.0.get()
    }

    /// Whether both probes watch the same element.
    pub fn same(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    /// Forgets the bounds, for an element that is no longer shown.
    pub fn clear(&self) {
        self.0.set(None);
    }

    /// An absolutely positioned child that records its parent's bounds.
    pub fn layer(&self) -> impl IntoElement {
        let cell = self.0.clone();
        canvas(move |bounds, _, _| cell.set(Some(bounds)), |_, _, _, _| {})
            .absolute()
            .inset_0()
            .size_full()
    }
}

/// A XAML named color (`Microsoft.UI.Colors`).
pub fn named(name: &str) -> Color {
    let argb = match name {
        "AliceBlue" => 0xFFF0_F8FF,
        "AntiqueWhite" => 0xFFFA_EBD7,
        "Aqua" | "Cyan" => 0xFF00_FFFF,
        "Aquamarine" => 0xFF7F_FFD4,
        "Azure" => 0xFFF0_FFFF,
        "Beige" => 0xFFF5_F5DC,
        "Bisque" => 0xFFFF_E4C4,
        "Black" => 0xFF00_0000,
        "BlanchedAlmond" => 0xFFFF_EBCD,
        "Blue" => 0xFF00_00FF,
        "BlueViolet" => 0xFF8A_2BE2,
        "Brown" => 0xFFA5_2A2A,
        "BurlyWood" => 0xFFDE_B887,
        "CadetBlue" => 0xFF5F_9EA0,
        "Chartreuse" => 0xFF7F_FF00,
        "Chocolate" => 0xFFD2_691E,
        "Coral" => 0xFFFF_7F50,
        "CornflowerBlue" => 0xFF64_95ED,
        "Cornsilk" => 0xFFFF_F8DC,
        "Crimson" => 0xFFDC_143C,
        "DarkGray" => 0xFFA9_A9A9,
        "DimGray" => 0xFF69_6969,
        "Green" => 0xFF00_8000,
        "LightBlue" => 0xFFAD_D8E6,
        "LightGray" => 0xFFD3_D3D3,
        "Red" => 0xFFFF_0000,
        "White" => 0xFFFF_FFFF,
        "Yellow" => 0xFFFF_FF00,
        _ => 0,
    };
    Color::from_argb(argb)
}

/// A `TextBlock` in a type ramp style.
pub fn text(ramp: TypeRamp, content: impl Into<SharedString>, window: &Window, cx: &App) -> Div {
    let spec = TextSpec::ramp(active_theme(cx), ramp);
    div()
        .font(spec.font())
        .text_size(spec.size)
        .line_height(spec.line_height(window))
        .child(content.into())
}

const LOREM: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum.";

/// `TileHeight` in `SamplePage1.xaml`/`SamplePage2.xaml`.
const TILE_HEIGHT: f32 = 150.0;

/// `SamplePage1`: an accent `SourceElement` beside four gray tiles, over a paragraph.
/// `source` is drawn in place of `SourceElement` (it receives the element's size).
pub fn sample_page_1(source: impl IntoElement, window: &Window, cx: &App) -> impl IntoElement {
    let tile = |color: &str| {
        div()
            .flex_1()
            .min_h(px(TILE_HEIGHT))
            .m(px(6.0))
            .bg(hsla(named(color)))
    };
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                // SourceElement: Grid.RowSpan="2", MinWidth="250", Margin="5".
                .child(
                    div()
                        .relative()
                        .flex_none()
                        .min_w(px(250.0))
                        .m(px(5.0))
                        .child(source),
                )
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .flex()
                                .child(tile("DarkGray"))
                                .child(tile("LightGray")),
                        )
                        .child(
                            div()
                                .flex()
                                .child(tile("LightGray"))
                                .child(tile("DarkGray")),
                        ),
                ),
        )
        .child(
            text(TypeRamp::Body, LOREM, window, cx)
                .mx(px(6.0))
                .my(px(12.0)),
        )
}

/// `SamplePage2`: a 150 × 200 accent `DestinationElement` beside a title and a
/// paragraph (`ContentPanel`). `destination` is drawn in place of the element;
/// `content` wraps `ContentPanel` (for its entrance transition).
pub fn sample_page_2(
    destination: impl IntoElement,
    content: impl FnOnce(Div) -> Div,
    window: &Window,
    cx: &App,
) -> impl IntoElement {
    let panel = div()
        .flex_1()
        .min_w_0()
        .min_h(px(200.0))
        .m(px(12.0))
        .flex()
        .flex_col()
        .child(text(
            TypeRamp::Title,
            "Lorem ipsum dolor sit amet, consectetur adipiscing elit",
            window,
            cx,
        ))
        .child(text(TypeRamp::Body, LOREM, window, cx).mt(px(12.0)));
    div()
        .flex()
        .items_start()
        .child(
            div()
                .relative()
                .flex_none()
                .w(px(150.0))
                .h(px(200.0))
                .m(px(12.0))
                .child(destination),
        )
        .child(content(panel))
}

/// `SystemAccentColor` as a fill.
pub fn accent(cx: &App) -> gpui::Hsla {
    hsla(active_theme(cx).color(keys::SYSTEM_ACCENT_COLOR))
}

/// The PVL (Windows animation library) timing the XAML theme transitions play
/// translations with. The library is part of Windows, not microsoft-ui-xaml; these
/// are the values `common::overlay` uses for `PopupThemeTransition` (`showPopup`).
pub const PVL_TRANSLATE_DURATION: Duration = Duration::from_millis(367);
/// The PVL translation curve.
pub const PVL_TRANSLATE_CURVE: Curve = Curve::Bezier(0.1, 0.9, 0.2, 1.0);
/// The delay the PVL stagger function adds per item (`PVLStaggerFunction`).
pub const PVL_STAGGER_DELAY: Duration = Duration::from_millis(33);
/// `EntranceThemeTransition.FromHorizontalOffset` and
/// `ContentThemeTransition.HorizontalOffset` defaults.
pub const ENTRANCE_OFFSET: f32 = 40.0;

/// The PVL fade that accompanies theme transitions: `ControlFasterAnimationDuration`,
/// the opacity duration `common::overlay` uses for popups.
pub fn pvl_fade_duration(cx: &App) -> Duration {
    gpui_winui::common::motion::key_time(active_theme(cx), keys::CONTROL_FASTER_ANIMATION_DURATION)
}

/// An entrance: a slide from an offset and a fade in, optionally delayed.
#[derive(Clone, Copy, Debug)]
pub struct Entrance {
    /// Remaining offset, from the start offset to 0.
    pub offset: Tween,
    /// Opacity, from 0 to 1.
    pub opacity: Tween,
}

impl Entrance {
    /// Starts an entrance from `offset` after `delay`.
    pub fn start(offset: f32, delay: Duration, cx: &App) -> Self {
        let mut slide = Tween::new(0.0);
        slide.animate_after(
            offset,
            0.0,
            delay,
            PVL_TRANSLATE_DURATION,
            PVL_TRANSLATE_CURVE,
        );
        let mut opacity = Tween::new(1.0);
        opacity.animate_after(0.0, 1.0, delay, pvl_fade_duration(cx), Curve::Linear);
        Self {
            offset: slide,
            opacity,
        }
    }

    /// Applies the frame's offset (horizontal or vertical) and opacity.
    pub fn apply(&self, element: Div, vertical: bool, window: &mut Window, cx: &App) -> Div {
        let offset = self.offset.sample(window, cx);
        let opacity = self.opacity.sample(window, cx);
        let element = element.relative().opacity(opacity);
        if vertical {
            element.top(px(offset))
        } else {
            element.left(px(offset))
        }
    }
}

/// How far a page slides up with the page refresh transition
/// (`EntranceNavigationTransitionInfo`, the `NavigationThemeTransition` default).
pub const PAGE_REFRESH_OFFSET: f32 = 140.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easing_functions_run_from_zero_to_one() {
        let easings = [
            XamlEasing::Back,
            XamlEasing::Bounce,
            XamlEasing::Circle,
            XamlEasing::Cubic,
            XamlEasing::Elastic,
            XamlEasing::Exponential(4.5),
            XamlEasing::Power,
            XamlEasing::Quadratic,
            XamlEasing::Quartic,
            XamlEasing::Quintic,
            XamlEasing::Sine,
        ];
        for easing in easings {
            for mode in [
                EasingMode::EaseIn,
                EasingMode::EaseOut,
                EasingMode::EaseInOut,
            ] {
                assert!(easing.ease(mode, 0.0).abs() < 1e-3, "{easing:?} {mode:?}");
                assert!(
                    (easing.ease(mode, 1.0) - 1.0).abs() < 1e-3,
                    "{easing:?} {mode:?}"
                );
            }
        }
        // EaseOut mirrors EaseIn: a decelerating curve is ahead at the midpoint.
        let cubic = XamlEasing::Cubic;
        assert!((cubic.ease(EasingMode::EaseIn, 0.5) - 0.125).abs() < 1e-6);
        assert!((cubic.ease(EasingMode::EaseOut, 0.5) - 0.875).abs() < 1e-6);
    }
}
