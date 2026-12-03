use std::{rc::Rc, time::Duration};

use gpui::{
    AnyElement, App, Bounds, ElementId, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Window, canvas, div, px,
};
use gpui_base::{StyledExt as _, TestSupportExt as _};
use gpui_winui_foundation::{Instant, WinUiTheme, current_winui_theme, is_bounds_visible};

/// Procedural vector animation source hosted by [`AnimatedVisualPlayer`]
/// (`Microsoft.UI.Xaml.Controls.IAnimatedVisualSource`).
pub trait AnimatedVisualSource: 'static {
    /// Total duration of one full `0.0..=1.0` animation cycle.
    fn duration(&self) -> Duration;

    /// Paints a single frame at normalized `progress` in `0.0..=1.0` inside `bounds`.
    fn render_frame(
        &self,
        progress: f32,
        bounds: Bounds<Pixels>,
        theme: &WinUiTheme,
        window: &mut Window,
        cx: &mut App,
    );

    /// Resting fallback frame progress rendered when `theme.motion.reduced_motion` is active
    /// (defaults to `0.0`).
    fn fallback_progress(&self) -> f32 {
        0.0
    }
}

type FrameRenderFn = Box<dyn Fn(f32, Bounds<Pixels>, &WinUiTheme, &mut Window, &mut App) + 'static>;

/// Closure-backed [`AnimatedVisualSource`] for lightweight procedural GPUI vector animations.
pub struct ClosureAnimatedVisualSource {
    duration: Duration,
    fallback_progress: f32,
    render_frame: FrameRenderFn,
}

impl ClosureAnimatedVisualSource {
    /// Creates a procedural visual source from `duration` and a `render_frame` closure.
    pub fn new(
        duration: Duration,
        render_frame: impl Fn(f32, Bounds<Pixels>, &WinUiTheme, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            duration,
            fallback_progress: 0.0,
            render_frame: Box::new(render_frame),
        }
    }

    /// Sets the resting frame progress (`0.0..=1.0`) rendered when reduced motion is active.
    pub fn fallback_progress(mut self, progress: f32) -> Self {
        self.fallback_progress = sanitize_progress(progress);
        self
    }
}

impl AnimatedVisualSource for ClosureAnimatedVisualSource {
    fn duration(&self) -> Duration {
        self.duration
    }

    fn render_frame(
        &self,
        progress: f32,
        bounds: Bounds<Pixels>,
        theme: &WinUiTheme,
        window: &mut Window,
        cx: &mut App,
    ) {
        (self.render_frame)(progress, bounds, theme, window, cx);
    }

    fn fallback_progress(&self) -> f32 {
        self.fallback_progress
    }
}

fn sanitize_progress(progress: f32) -> f32 {
    if progress.is_finite() {
        progress.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Entity-owned playback controller for [`AnimatedVisualPlayer`].
///
/// Mirrors WinUI 3 `AnimatedVisualPlayer` imperative playback methods (`play`, `pause`,
/// `resume`, `stop`, `set_progress`, `set_playback_rate`, `auto_play`) while staying
/// visibility-gated and honoring `theme.motion.reduced_motion`.
#[derive(Clone, Debug)]
pub struct AnimatedVisualPlayerState {
    is_playing: bool,
    is_paused: bool,
    looped: bool,
    from_progress: f32,
    to_progress: f32,
    progress: f32,
    playback_rate: f32,
    auto_play: bool,
    auto_play_triggered: bool,
    last_tick: Option<Instant>,
}

impl Default for AnimatedVisualPlayerState {
    fn default() -> Self {
        Self::new()
    }
}

impl AnimatedVisualPlayerState {
    /// Creates a new playback state with `auto_play = true` and `playback_rate = 1.0`.
    #[must_use]
    pub fn new() -> Self {
        Self {
            is_playing: false,
            is_paused: false,
            looped: true,
            from_progress: 0.0,
            to_progress: 1.0,
            progress: 0.0,
            playback_rate: 1.0,
            auto_play: true,
            auto_play_triggered: false,
            last_tick: None,
        }
    }

    /// Configures whether playback starts automatically on first visible render (defaults to `true`).
    #[must_use]
    pub fn with_auto_play(mut self, auto_play: bool) -> Self {
        self.auto_play = auto_play;
        self
    }

    /// Sets the initial playback speed multiplier (`1.0` = normal, negative = reverse).
    #[must_use]
    pub fn with_playback_rate(mut self, rate: f32) -> Self {
        self.set_playback_rate(rate);
        self
    }

    /// Starts playback from `from_progress` to `to_progress` (both clamped to `0.0..=1.0`).
    pub fn play(&mut self, from_progress: f32, to_progress: f32, looped: bool) {
        let from = sanitize_progress(from_progress);
        let to = sanitize_progress(to_progress);
        self.from_progress = from;
        self.to_progress = to;
        self.looped = looped;
        self.progress = from;
        self.is_playing = true;
        self.is_paused = false;
        self.auto_play_triggered = true;
        self.last_tick = None;
    }

    /// Pauses active playback at the current [`Self::progress`].
    pub fn pause(&mut self) {
        if self.is_playing {
            self.is_paused = true;
            self.last_tick = None;
        }
    }

    /// Resumes paused playback from the current [`Self::progress`].
    pub fn resume(&mut self) {
        if self.is_playing && self.is_paused {
            self.is_paused = false;
            self.last_tick = None;
        }
    }

    /// Stops playback and resets [`Self::progress`] to `0.0`.
    pub fn stop(&mut self) {
        self.is_playing = false;
        self.is_paused = false;
        self.progress = 0.0;
        self.auto_play_triggered = true;
        self.last_tick = None;
    }

    /// Sets the normalized playback progress directly (clamped to `0.0..=1.0`) and pauses playback.
    pub fn set_progress(&mut self, progress: f32) {
        self.progress = sanitize_progress(progress);
        self.is_playing = false;
        self.is_paused = false;
        self.auto_play_triggered = true;
        self.last_tick = None;
    }

    /// Sets the playback speed multiplier (`1.0` normal, `2.0` double speed, `-1.0` reverse).
    pub fn set_playback_rate(&mut self, rate: f32) {
        if rate.is_finite() {
            self.playback_rate = rate;
        }
    }

    /// Controls `auto_play` behavior before playback has started.
    pub fn set_auto_play(&mut self, auto_play: bool) {
        self.auto_play = auto_play;
    }

    /// Returns `true` when playback is active (even if currently paused).
    #[must_use]
    pub const fn is_playing(&self) -> bool {
        self.is_playing
    }

    /// Returns `true` when playback is paused.
    #[must_use]
    pub const fn is_paused(&self) -> bool {
        self.is_paused
    }

    /// Returns the current normalized playback progress in `0.0..=1.0`.
    #[must_use]
    pub const fn progress(&self) -> f32 {
        self.progress
    }

    /// Returns the current playback speed multiplier.
    #[must_use]
    pub const fn playback_rate(&self) -> f32 {
        self.playback_rate
    }

    /// Returns whether `auto_play` is enabled.
    #[must_use]
    pub const fn auto_play(&self) -> bool {
        self.auto_play
    }

    /// Advances playback to `now` for an animation of `duration`, returning `(rendered_progress, needs_next_frame)`.
    ///
    /// When `reduced_motion` is `true`, halts wall-clock advancement and returns
    /// `(fallback_progress, false)` so a static resting frame is painted with zero idle frames.
    pub fn advance(
        &mut self,
        now: Instant,
        duration: Duration,
        fallback_progress: f32,
        visible: bool,
        reduced_motion: bool,
    ) -> (f32, bool) {
        if reduced_motion {
            self.last_tick = None;
            return (sanitize_progress(fallback_progress), false);
        }

        if self.auto_play && !self.auto_play_triggered && !self.is_playing {
            self.play(0.0, 1.0, true);
        }

        if !self.is_playing || self.is_paused || !visible {
            self.last_tick = None;
            return (self.progress, false);
        }

        let total_secs = duration.as_secs_f32();
        if !total_secs.is_finite() || total_secs <= 0.0 || self.playback_rate == 0.0 {
            self.last_tick = Some(now);
            return (self.progress, false);
        }

        let Some(prev) = self.last_tick else {
            self.last_tick = Some(now);
            return (self.progress, true);
        };
        let dt = now.saturating_duration_since(prev).as_secs_f32();
        self.last_tick = Some(now);

        let direction = if self.to_progress >= self.from_progress {
            1.0_f32
        } else {
            -1.0_f32
        };
        let signed_delta = (dt / total_secs) * self.playback_rate * direction;
        let lo = self.from_progress.min(self.to_progress);
        let hi = self.from_progress.max(self.to_progress);
        let span = hi - lo;

        if span <= f32::EPSILON {
            self.progress = self.to_progress;
            if !self.looped {
                self.is_playing = false;
                return (self.progress, false);
            }
            return (self.progress, true);
        }

        let next = self.progress + signed_delta;
        if self.looped {
            let wrapped = lo + (next - lo).rem_euclid(span);
            self.progress = wrapped.clamp(0.0, 1.0);
            (self.progress, true)
        } else if (signed_delta >= 0.0 && next >= hi) || (signed_delta < 0.0 && next <= lo) {
            self.progress = if signed_delta >= 0.0 { hi } else { lo };
            self.is_playing = false;
            self.is_paused = false;
            self.last_tick = None;
            (self.progress, false)
        } else {
            self.progress = next.clamp(lo, hi);
            (self.progress, true)
        }
    }
}

/// WinUI 3 [`AnimatedVisualPlayer`] (`Microsoft.UI.Xaml.Controls.AnimatedVisualPlayer`).
///
/// Hosts procedural GPUI vector animations implementing [`AnimatedVisualSource`], supporting
/// `play(from, to, looped)`, `pause`, `resume`, `stop`, `set_progress`, `playback_rate`, and
/// `auto_play` via [`AnimatedVisualPlayerState`]. Honors `theme.motion.reduced_motion` and
/// `App::reduce_motion()` by painting the resting fallback frame without requesting frames.
#[derive(IntoElement)]
pub struct AnimatedVisualPlayer {
    id: ElementId,
    source: Rc<dyn AnimatedVisualSource>,
    state: Option<Entity<AnimatedVisualPlayerState>>,
    auto_play: Option<bool>,
    playback_rate: Option<f32>,
    fallback_content: Option<AnyElement>,
    style: StyleRefinement,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
}

impl AnimatedVisualPlayer {
    /// Creates an [`AnimatedVisualPlayer`] hosting `source`.
    pub fn new(id: impl Into<ElementId>, source: impl AnimatedVisualSource) -> Self {
        Self {
            id: id.into(),
            source: Rc::new(source),
            state: None,
            auto_play: None,
            playback_rate: None,
            fallback_content: None,
            style: StyleRefinement::default(),
            accessibility_label: None,
            accessibility_id: None,
        }
    }

    /// Creates an [`AnimatedVisualPlayer`] directly from a duration and frame painting closure.
    pub fn from_fn(
        id: impl Into<ElementId>,
        duration: Duration,
        render_frame: impl Fn(f32, Bounds<Pixels>, &WinUiTheme, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self::new(id, ClosureAnimatedVisualSource::new(duration, render_frame))
    }

    /// Binds a caller-owned [`AnimatedVisualPlayerState`] entity for imperative playback control.
    pub fn state(mut self, state: &Entity<AnimatedVisualPlayerState>) -> Self {
        self.state = Some(state.clone());
        self
    }

    /// Sets `auto_play` when using internal keyed state (defaults to `true`).
    pub fn auto_play(mut self, auto_play: bool) -> Self {
        self.auto_play = Some(auto_play);
        self
    }

    /// Sets `playback_rate` when using internal keyed state (defaults to `1.0`).
    pub fn playback_rate(mut self, rate: f32) -> Self {
        if rate.is_finite() {
            self.playback_rate = Some(rate);
        }
        self
    }

    /// Sets an optional fallback element rendered when reduced motion is enabled instead of
    /// painting `source.fallback_progress()`.
    pub fn fallback_content(mut self, element: impl IntoElement) -> Self {
        self.fallback_content = Some(element.into_any_element());
        self
    }

    /// Sets the accessible label exposed to Windows UIA (`Role::Image`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` exposed via AccessKit `author_id`.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

impl Styled for AnimatedVisualPlayer {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for AnimatedVisualPlayer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let reduced_motion = cx.reduce_motion() || theme.motion.reduced_motion;

        let auto_play = self.auto_play;
        let playback_rate = self.playback_rate;
        let state = self.state.unwrap_or_else(|| {
            window.use_keyed_state((self.id.clone(), "winui-avp-state"), cx, |_, _| {
                let mut s = AnimatedVisualPlayerState::new();
                if let Some(ap) = auto_play {
                    s.set_auto_play(ap);
                }
                if let Some(rate) = playback_rate {
                    s.set_playback_rate(rate);
                }
                s
            })
        });

        let content: AnyElement = if reduced_motion && let Some(fallback) = self.fallback_content {
            div()
                .id((self.id.clone(), "fallback"))
                .test_support()
                .size_full()
                .child(fallback)
                .into_any_element()
        } else {
            let source = self.source;
            let theme_for_paint = theme.clone();
            canvas(
                |bounds, _, _| bounds,
                move |bounds, _, window, cx| {
                    if bounds.size.width <= px(0.0) || bounds.size.height <= px(0.0) {
                        return;
                    }
                    let visible = is_bounds_visible(bounds, window);
                    let now = cx.background_executor().now();
                    let duration = source.duration();
                    let fallback_progress = source.fallback_progress();
                    let (progress, request_frame) = state.update(cx, |s, _| {
                        s.advance(now, duration, fallback_progress, visible, reduced_motion)
                    });
                    if request_frame && visible && !reduced_motion {
                        window.request_animation_frame();
                    }
                    source.render_frame(progress, bounds, &theme_for_paint, window, cx);
                },
            )
            .size_full()
            .into_any_element()
        };

        let mut host = div()
            .id(self.id)
            .test_support()
            .relative()
            .overflow_hidden()
            .refine_style(&self.style)
            .child(content);

        if let Some(label) = self.accessibility_label {
            host = host.role(Role::Image).aria_label(label);
        }
        if let Some(a11y_id) = self.accessibility_id {
            host = host.accessibility_id(a11y_id);
        }
        host
    }
}
