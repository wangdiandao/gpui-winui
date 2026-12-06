use std::{collections::HashMap, time::Duration};

use gpui::{
    AnyElement, App, Bounds, ElementId, Global, IntoElement, ParentElement, Pixels, Point,
    RenderOnce, SharedString, Size, Styled, Window, WindowId, div, point, px,
};
use gpui_winui_theme::{
    CubicBezier, Direction, EasingCurve, ElevationLevel, MotionDuration, MotionSpec,
    PageTransitionKind, ThemeTransitionKind,
};
use web_time::Instant;

use crate::{
    MotionStatus, RetargetTransition, TooltipPlacement, current_winui_theme, motion::sample_easing,
};

const DEFAULT_ENTRANCE_PAGE_OFFSET: f32 = 40.0;
const DEFAULT_SLIDE_PAGE_OFFSET: f32 = 48.0;
const DEFAULT_DRILL_IN_START_SCALE: f32 = 0.95;

const DEFAULT_ENTRANCE_THEME_OFFSET_Y: f32 = 28.0;
const DEFAULT_CONTENT_THEME_OFFSET_Y: f32 = 20.0;
const DEFAULT_POPUP_THEME_OFFSET_Y: f32 = 16.0;
const DEFAULT_POPUP_START_SCALE: f32 = 0.96;
const DEFAULT_ADD_DELETE_START_SCALE: f32 = 0.92;
const DEFAULT_ADD_OFFSET_Y: f32 = 12.0;
const DEFAULT_DELETE_OFFSET_Y: f32 = -8.0;
const DEFAULT_STAGGER_DELAY_MS: u64 = 33;
const MAX_STAGGER_ITEMS: usize = 10;

const DEFAULT_GRAVITY_ARC_MAX_DIP: f32 = 24.0;
const DEFAULT_CONNECTED_PREPARE_TTL: Duration = Duration::from_secs(5);
/// Layout-preserving vertical depth lift factor (`epx` per `1.0` unit of scale delta).
///
/// GPUI `Div` does not expose a GPU `transform: scale()` matrix on arbitrary subtrees; mutating
/// width/height or padding during transitions would cause text reflow on every frame. Translating
/// by `(1.0 - scale) * DEPTH_SCALE_LIFT_PX` via `relative().top(...)` conveys WinUI 3 `DrillIn` /
/// `Popup` / `AddDelete` entrance depth smoothly with zero layout reflow.
const DEPTH_SCALE_LIFT_PX: f32 = 160.0;

fn scale_depth_offset(scale: f32, offset: Point<Pixels>) -> Pixels {
    if !scale.is_finite()
        || (scale - 1.0).abs() <= f32::EPSILON
        || offset.x != px(0.0)
        || offset.y != px(0.0)
    {
        px(0.0)
    } else {
        px((1.0 - scale) * DEPTH_SCALE_LIFT_PX)
    }
}

fn lerp_f32(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t
}

fn logical_x_sign(direction: Direction) -> f32 {
    match direction {
        Direction::Ltr => 1.0,
        Direction::Rtl => -1.0,
    }
}

fn sanitize_finite(value: f32, fallback: f32) -> f32 {
    if value.is_finite() { value } else { fallback }
}

fn is_reduced_motion(window: &Window, cx: &App) -> bool {
    cx.reduce_motion() || current_winui_theme(window, cx).motion.reduced_motion
}

fn evaluate_spec_progress(elapsed: Duration, spec: MotionSpec) -> (f32, MotionStatus) {
    match spec {
        MotionSpec::Instant => (1.0, MotionStatus::Finished),
        MotionSpec::Tween {
            duration_ms,
            easing,
        } => {
            let duration = Duration::from_millis(u64::from(duration_ms));
            if duration.is_zero() || elapsed >= duration {
                (1.0, MotionStatus::Finished)
            } else {
                let raw = (elapsed.as_secs_f32() / duration.as_secs_f32()).clamp(0.0, 1.0);
                (easing.sample(raw), MotionStatus::Running)
            }
        }
    }
}

fn stagger_offset(enabled: bool, index: usize, delay: Duration) -> Duration {
    if !enabled || index == 0 || delay.is_zero() {
        return Duration::ZERO;
    }
    let clamped = index.min(MAX_STAGGER_ITEMS) as u32;
    delay.saturating_mul(clamped)
}

// ============================================================================
// Page Transitions (`PageTransition`, `PageTransitionFrame`, `PageTransitionContainer`)
// ============================================================================

/// Evaluated visual state for a single frame of a WinUI 3 [`PageTransition`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageTransitionFrame {
    /// Eased transition progress in `0.0..=1.0`.
    pub progress: f32,
    /// Opacity in `0.0..=1.0`.
    pub opacity: f32,
    /// Layout-preserving visual translation offset in logical pixels (`epx`).
    pub offset: Point<Pixels>,
    /// Uniform scale factor (`0.95..=1.0` for `DrillIn`, `1.0` otherwise).
    pub scale: f32,
    /// Lifecycle status of the page transition.
    pub status: MotionStatus,
}

impl PageTransitionFrame {
    /// Returns the fully settled final frame (`progress = 1.0`, `opacity = 1.0`, zero offset, scale `1.0`).
    pub fn settled() -> Self {
        Self {
            progress: 1.0,
            opacity: 1.0,
            offset: point(px(0.0), px(0.0)),
            scale: 1.0,
            status: MotionStatus::Finished,
        }
    }

    /// Returns `true` while the page transition is actively animating.
    pub const fn is_running(self) -> bool {
        self.status.is_running()
    }

    /// Returns `true` when the page transition has finished or is idle.
    pub const fn is_settled(self) -> bool {
        self.status.is_settled()
    }
}

/// Runtime WinUI 3 page navigation transition evaluator (`NavigationTransitionInfo`).
///
/// Models WinUI's four semantic page transition kinds:
/// - [`PageTransitionKind::DrillIn`]: scale `0.95 -> 1.0` + opacity fade `0.0 -> 1.0`.
/// - [`PageTransitionKind::Entrance`]: vertical upward slide `+40 epx -> 0` + opacity fade `0.0 -> 1.0`.
/// - [`PageTransitionKind::Slide`]: RTL-aware horizontal sibling slide (`from_end` enters from
///   the trailing edge: right in LTR, left in RTL) + opacity fade `0.0 -> 1.0`.
/// - [`PageTransitionKind::Suppress`]: settles immediately with zero motion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageTransition {
    /// Semantic WinUI 3 page transition kind.
    pub kind: PageTransitionKind,
    /// For [`PageTransitionKind::Slide`]: `true` enters from the logical trailing edge
    /// (right in LTR, left in RTL); `false` enters from the logical leading edge.
    pub from_end: bool,
    /// Slide or vertical entrance travel distance in logical pixels (`epx`).
    pub distance: f32,
    /// Optional explicit duration override (`Fast` or `Normal`); defaults to `kind.spec(...)`.
    pub duration: Option<MotionDuration>,
}

impl Default for PageTransition {
    fn default() -> Self {
        Self::entrance()
    }
}

impl PageTransition {
    /// Creates a [`PageTransition`] from a [`PageTransitionKind`] using official WinUI 3 defaults.
    pub const fn from_kind(kind: PageTransitionKind) -> Self {
        let distance = match kind {
            PageTransitionKind::Entrance => DEFAULT_ENTRANCE_PAGE_OFFSET,
            PageTransitionKind::Slide => DEFAULT_SLIDE_PAGE_OFFSET,
            PageTransitionKind::DrillIn | PageTransitionKind::Suppress => 0.0,
        };
        Self {
            kind,
            from_end: true,
            distance,
            duration: None,
        }
    }

    /// Creates a hierarchical drill-in page transition (`DrillInNavigationTransitionInfo`).
    pub const fn drill_in() -> Self {
        Self::from_kind(PageTransitionKind::DrillIn)
    }

    /// Creates a vertical upward entrance page transition (`EntranceNavigationTransitionInfo`).
    pub const fn entrance() -> Self {
        Self::from_kind(PageTransitionKind::Entrance)
    }

    /// Creates an RTL-aware horizontal sibling slide page transition (`SlideNavigationTransitionInfo`).
    ///
    /// When `from_end` is `true`, enters from the trailing edge (right in LTR, left in RTL).
    /// When `from_end` is `false`, enters from the leading edge (left in LTR, right in RTL).
    pub const fn slide(from_end: bool) -> Self {
        Self {
            kind: PageTransitionKind::Slide,
            from_end,
            distance: DEFAULT_SLIDE_PAGE_OFFSET,
            duration: None,
        }
    }

    /// Creates an immediate, non-animated page transition (`SuppressNavigationTransitionInfo`).
    pub const fn suppress() -> Self {
        Self::from_kind(PageTransitionKind::Suppress)
    }

    /// Overrides whether [`PageTransitionKind::Slide`] enters from the logical trailing edge.
    pub const fn with_from_end(mut self, from_end: bool) -> Self {
        self.from_end = from_end;
        self
    }

    /// Overrides the slide or entrance travel distance in logical pixels (`epx`).
    pub fn with_distance(mut self, distance: f32) -> Self {
        self.distance = sanitize_finite(distance, self.distance).abs();
        self
    }

    /// Overrides the transition duration (for example, [`MotionDuration::Fast`] for crisp sibling slides).
    pub const fn with_duration(mut self, duration: MotionDuration) -> Self {
        self.duration = Some(duration);
        self
    }

    /// Resolves the active [`MotionSpec`], collapsing to [`MotionSpec::Instant`] under
    /// `reduced_motion` or [`PageTransitionKind::Suppress`].
    pub const fn spec(&self, reduced_motion: bool) -> MotionSpec {
        if reduced_motion || matches!(self.kind, PageTransitionKind::Suppress) {
            return MotionSpec::Instant;
        }
        match self.duration {
            Some(duration) => MotionSpec::resolve(duration, EasingCurve::FastOutSlowIn, false),
            None => self.kind.spec(false),
        }
    }

    /// Evaluates the page transition at `elapsed` since navigation started.
    pub fn evaluate(
        &self,
        elapsed: Duration,
        direction: Direction,
        reduced_motion: bool,
    ) -> PageTransitionFrame {
        let spec = self.spec(reduced_motion);
        if matches!(spec, MotionSpec::Instant) {
            return PageTransitionFrame::settled();
        }
        let (eased, status) = evaluate_spec_progress(elapsed, spec);
        self.frame_from_eased(eased, status, direction)
    }

    /// Evaluates the page transition at normalized raw progress `raw_progress` in `0.0..=1.0`.
    pub fn evaluate_progress(
        &self,
        raw_progress: f32,
        direction: Direction,
        reduced_motion: bool,
    ) -> PageTransitionFrame {
        let spec = self.spec(reduced_motion);
        if matches!(spec, MotionSpec::Instant) {
            return PageTransitionFrame::settled();
        }
        let raw = sanitize_finite(raw_progress, 1.0).clamp(0.0, 1.0);
        let eased = match spec {
            MotionSpec::Instant => 1.0,
            MotionSpec::Tween { easing, .. } => easing.sample(raw),
        };
        let status = if raw >= 1.0 {
            MotionStatus::Finished
        } else {
            MotionStatus::Running
        };
        self.frame_from_eased(eased, status, direction)
    }

    fn frame_from_eased(
        &self,
        eased: f32,
        status: MotionStatus,
        direction: Direction,
    ) -> PageTransitionFrame {
        let eased = eased.clamp(0.0, 1.0);
        let remaining = 1.0 - eased;
        match self.kind {
            PageTransitionKind::Suppress => PageTransitionFrame::settled(),
            PageTransitionKind::DrillIn => PageTransitionFrame {
                progress: eased,
                opacity: eased,
                offset: point(px(0.0), px(0.0)),
                scale: lerp_f32(DEFAULT_DRILL_IN_START_SCALE, 1.0, eased),
                status,
            },
            PageTransitionKind::Entrance => PageTransitionFrame {
                progress: eased,
                opacity: eased,
                offset: point(px(0.0), px(self.distance * remaining)),
                scale: 1.0,
                status,
            },
            PageTransitionKind::Slide => {
                let edge_sign = if self.from_end { 1.0 } else { -1.0 };
                let start_x = self.distance * logical_x_sign(direction) * edge_sign;
                PageTransitionFrame {
                    progress: eased,
                    opacity: eased,
                    offset: point(px(start_x * remaining), px(0.0)),
                    scale: 1.0,
                    status,
                }
            }
        }
    }
}

#[derive(Clone)]
struct KeyedTimelineState {
    key: SharedString,
    started_at: Instant,
    settled_on_mount: bool,
}

fn sample_keyed_timeline(
    id: ElementId,
    namespace: &'static str,
    key: SharedString,
    animate_on_mount: bool,
    now: Instant,
    window: &mut Window,
    cx: &mut App,
) -> Option<Duration> {
    let state_id = ElementId::NamedChild(id.into(), namespace.into());
    let state = window.use_keyed_state(state_id, cx, |_, _| KeyedTimelineState {
        key: key.clone(),
        started_at: now,
        settled_on_mount: !animate_on_mount,
    });

    let needs_reset = state.read(cx).key != key;
    if needs_reset {
        state.update(cx, |s, _| {
            s.key = key;
            s.started_at = now;
            s.settled_on_mount = false;
        });
    }

    let snapshot = state.read(cx);
    if snapshot.settled_on_mount {
        None
    } else {
        Some(now.saturating_duration_since(snapshot.started_at))
    }
}

/// Samples a keyed [`PageTransition`] for route/content `key` during rendering.
///
/// Restarts automatically whenever `key` changes, respects `App::reduce_motion()`,
/// `WinUiTheme::motion.reduced_motion`, and `WinUiTheme::layout.direction` (RTL-aware `Slide`),
/// and schedules animation frames while running and visible.
pub fn sample_page_transition(
    id: impl Into<ElementId>,
    key: impl Into<SharedString>,
    transition: PageTransition,
    animate_on_mount: bool,
    window: &mut Window,
    cx: &mut App,
) -> PageTransitionFrame {
    let now = cx.background_executor().now();
    let theme = current_winui_theme(window, cx);
    let reduced = cx.reduce_motion() || theme.motion.reduced_motion;
    let direction = theme.layout.direction;

    let elapsed = sample_keyed_timeline(
        id.into(),
        "__winui-page-transition",
        key.into(),
        animate_on_mount,
        now,
        window,
        cx,
    );
    let frame = match elapsed {
        Some(elapsed) => transition.evaluate(elapsed, direction, reduced),
        None => PageTransitionFrame::settled(),
    };
    if frame.is_running() && window.is_visible() {
        window.request_animation_frame();
    }
    frame
}

/// Composable GPUI container applying a WinUI 3 [`PageTransition`] whenever `key` changes.
///
/// Applies native GPUI opacity and layout-preserving translation offset (`relative().left().top()`)
/// while automatically respecting `reduced_motion` and RTL direction.
#[derive(IntoElement)]
pub struct PageTransitionContainer {
    id: ElementId,
    key: SharedString,
    transition: PageTransition,
    animate_on_mount: bool,
    full_width: bool,
    full_height: bool,
    flex_grow: bool,
    child: AnyElement,
}

impl PageTransitionContainer {
    /// Creates a new page transition wrapper keyed by `id` and active route `key`.
    pub fn new(
        id: impl Into<ElementId>,
        key: impl Into<SharedString>,
        transition: PageTransition,
        child: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            key: key.into(),
            transition,
            animate_on_mount: true,
            full_width: false,
            full_height: false,
            flex_grow: false,
            child: child.into_any_element(),
        }
    }

    /// Controls whether the initial mount animates in (`true` by default) or starts settled.
    pub const fn animate_on_mount(mut self, animate: bool) -> Self {
        self.animate_on_mount = animate;
        self
    }

    /// Stretches the wrapper to full available width (`w_full`).
    pub const fn w_full(mut self) -> Self {
        self.full_width = true;
        self
    }

    /// Stretches the wrapper to full available height (`h_full`).
    pub const fn h_full(mut self) -> Self {
        self.full_height = true;
        self
    }

    /// Stretches the wrapper to fill both width and height (`size_full`).
    pub const fn size_full(mut self) -> Self {
        self.full_width = true;
        self.full_height = true;
        self
    }

    /// Makes the wrapper expand inside flex containers (`flex_1().min_h_0()`).
    pub const fn flex_1(mut self) -> Self {
        self.flex_grow = true;
        self
    }
}

impl RenderOnce for PageTransitionContainer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let frame = sample_page_transition(
            self.id,
            self.key,
            self.transition,
            self.animate_on_mount,
            window,
            cx,
        );
        let depth_y = scale_depth_offset(frame.scale, frame.offset);
        let mut container = div()
            .relative()
            .left(frame.offset.x)
            .top(frame.offset.y + depth_y)
            .opacity(frame.opacity);
        if self.full_width {
            container = container.w_full();
        }
        if self.full_height {
            container = container.h_full();
        }
        if self.flex_grow {
            container = container.flex_1().min_h_0();
        }
        container.child(self.child)
    }
}

/// Wraps `child` in a composable [`PageTransitionContainer`] driven by `transition` and `key`.
pub fn with_page_transition(
    id: impl Into<ElementId>,
    key: impl Into<SharedString>,
    transition: PageTransition,
    child: impl IntoElement,
) -> PageTransitionContainer {
    PageTransitionContainer::new(id, key, transition, child)
}

// ============================================================================
// WinUI 3 Theme Transitions (All 5 Official XAML Theme Transitions)
// ============================================================================

/// Evaluated visual state for a single frame of any WinUI 3 theme transition.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeTransitionFrame {
    /// Eased transition progress in `0.0..=1.0`.
    pub progress: f32,
    /// Opacity in `0.0..=1.0`.
    pub opacity: f32,
    /// Layout-preserving visual translation offset in logical pixels (`epx`).
    pub offset: Point<Pixels>,
    /// Uniform scale factor (for example `0.96..=1.0` for `Popup`, `0.92..=1.0` for `AddDelete`).
    pub scale: f32,
    /// Lifecycle status of the transition.
    pub status: MotionStatus,
}

impl ThemeTransitionFrame {
    /// Returns a settled visible frame (`progress = 1.0`, `opacity = 1.0`, zero offset, scale `1.0`).
    pub fn settled() -> Self {
        Self {
            progress: 1.0,
            opacity: 1.0,
            offset: point(px(0.0), px(0.0)),
            scale: 1.0,
            status: MotionStatus::Finished,
        }
    }

    /// Returns a settled hidden frame (`progress = 1.0`, `opacity = 0.0`, zero offset, scale `1.0`).
    pub fn settled_hidden() -> Self {
        Self {
            progress: 1.0,
            opacity: 0.0,
            offset: point(px(0.0), px(0.0)),
            scale: 1.0,
            status: MotionStatus::Finished,
        }
    }

    /// Returns `true` while the transition is actively animating.
    pub const fn is_running(self) -> bool {
        self.status.is_running()
    }

    /// Returns `true` when the transition is settled (`Idle` or `Finished`).
    pub const fn is_settled(self) -> bool {
        self.status.is_settled()
    }
}

fn apply_theme_frame_element(frame: ThemeTransitionFrame, child: AnyElement) -> AnyElement {
    let depth_y = scale_depth_offset(frame.scale, frame.offset);
    div()
        .relative()
        .left(frame.offset.x)
        .top(frame.offset.y + depth_y)
        .opacity(frame.opacity)
        .child(child)
        .into_any_element()
}

// 1. EntranceThemeTransition --------------------------------------------------

/// WinUI 3 `EntranceThemeTransition` for initial page or section element appearance.
///
/// Slides elements into place from `(from_horizontal_offset, from_vertical_offset)` (mirroring
/// horizontal offset in RTL) with an opacity fade over `250 ms` (`MotionDuration::Normal`,
/// `EasingCurve::FastOutSlowIn`) and optional per-item staggering.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EntranceThemeTransition {
    /// Logical horizontal start offset in `epx` (positive = trailing edge; mirrored in RTL).
    pub from_horizontal_offset: f32,
    /// Vertical start offset in `epx` (positive = slides upward from below; defaults to `28.0`).
    pub from_vertical_offset: f32,
    /// Enables staggered entrance delay based on [`Self::stagger_index`].
    pub is_staggering_enabled: bool,
    /// Zero-based stagger order index for sequenced element entrances.
    pub stagger_index: usize,
    /// Delay per stagger step (defaults to `33 ms`).
    pub stagger_delay: Duration,
}

impl Default for EntranceThemeTransition {
    fn default() -> Self {
        Self::new()
    }
}

impl EntranceThemeTransition {
    /// Creates an [`EntranceThemeTransition`] with official WinUI 3 defaults (`y = +28 epx`).
    pub const fn new() -> Self {
        Self {
            from_horizontal_offset: 0.0,
            from_vertical_offset: DEFAULT_ENTRANCE_THEME_OFFSET_Y,
            is_staggering_enabled: true,
            stagger_index: 0,
            stagger_delay: Duration::from_millis(DEFAULT_STAGGER_DELAY_MS),
        }
    }

    /// Sets the logical horizontal and vertical start offsets in `epx`.
    pub fn with_offsets(mut self, horizontal: f32, vertical: f32) -> Self {
        self.from_horizontal_offset = sanitize_finite(horizontal, 0.0);
        self.from_vertical_offset = sanitize_finite(vertical, DEFAULT_ENTRANCE_THEME_OFFSET_Y);
        self
    }

    /// Configures staggering enablement and zero-based item index.
    pub const fn with_stagger(mut self, enabled: bool, index: usize) -> Self {
        self.is_staggering_enabled = enabled;
        self.stagger_index = index;
        self
    }

    /// Configures the per-item stagger delay.
    pub const fn with_stagger_delay(mut self, delay: Duration) -> Self {
        self.stagger_delay = delay;
        self
    }

    /// Resolves the [`MotionSpec`] for [`ThemeTransitionKind::Entrance`].
    pub const fn spec(&self, reduced_motion: bool) -> MotionSpec {
        ThemeTransitionKind::Entrance.spec(reduced_motion)
    }

    /// Evaluates this entrance transition at `elapsed`, honoring `direction` (RTL) and `reduced_motion`.
    pub fn evaluate(
        &self,
        elapsed: Duration,
        direction: Direction,
        reduced_motion: bool,
    ) -> ThemeTransitionFrame {
        let spec = self.spec(reduced_motion);
        if matches!(spec, MotionSpec::Instant) {
            return ThemeTransitionFrame::settled();
        }
        let start_x = self.from_horizontal_offset * logical_x_sign(direction);
        let start_y = self.from_vertical_offset;
        let delay = stagger_offset(
            self.is_staggering_enabled,
            self.stagger_index,
            self.stagger_delay,
        );
        let Some(active_elapsed) = elapsed.checked_sub(delay) else {
            return ThemeTransitionFrame {
                progress: 0.0,
                opacity: 0.0,
                offset: point(px(start_x), px(start_y)),
                scale: 1.0,
                status: MotionStatus::Running,
            };
        };
        let (eased, status) = evaluate_spec_progress(active_elapsed, spec);
        let remaining = 1.0 - eased;
        ThemeTransitionFrame {
            progress: eased,
            opacity: eased,
            offset: point(px(start_x * remaining), px(start_y * remaining)),
            scale: 1.0,
            status,
        }
    }

    /// Samples this entrance transition in GPUI keyed element state.
    pub fn sample(
        &self,
        id: impl Into<ElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> ThemeTransitionFrame {
        let now = cx.background_executor().now();
        let theme = current_winui_theme(window, cx);
        let reduced = cx.reduce_motion() || theme.motion.reduced_motion;
        let direction = theme.layout.direction;
        let elapsed = sample_keyed_timeline(
            id.into(),
            "__winui-entrance-theme",
            SharedString::new_static("mounted"),
            true,
            now,
            window,
            cx,
        )
        .unwrap_or(Duration::ZERO);
        let frame = self.evaluate(elapsed, direction, reduced);
        if frame.is_running() && window.is_visible() {
            window.request_animation_frame();
        }
        frame
    }

    /// Wraps `child` in a composable GPUI element animating with this [`EntranceThemeTransition`].
    pub fn wrap(
        self,
        id: impl Into<ElementId>,
        child: impl IntoElement,
    ) -> EntranceTransitionElement {
        EntranceTransitionElement {
            id: id.into(),
            transition: self,
            child: child.into_any_element(),
        }
    }
}

/// Composable GPUI wrapper for [`EntranceThemeTransition`].
#[derive(IntoElement)]
pub struct EntranceTransitionElement {
    id: ElementId,
    transition: EntranceThemeTransition,
    child: AnyElement,
}

impl RenderOnce for EntranceTransitionElement {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let frame = self.transition.sample(self.id, window, cx);
        apply_theme_frame_element(frame, self.child)
    }
}

/// Wraps `child` with a WinUI 3 [`EntranceThemeTransition`].
pub fn with_entrance_transition(
    id: impl Into<ElementId>,
    transition: EntranceThemeTransition,
    child: impl IntoElement,
) -> EntranceTransitionElement {
    transition.wrap(id, child)
}

// 2. ContentThemeTransition ---------------------------------------------------

/// WinUI 3 `ContentThemeTransition` for replacing content inside an existing container.
///
/// Slides incoming content from `(horizontal_offset, vertical_offset)` (RTL-aware) while fading
/// in over `167 ms` (`MotionDuration::Fast`, `EasingCurve::FastOutSlowIn`) whenever the content
/// key changes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContentThemeTransition {
    /// Logical horizontal start offset in `epx` (mirrored in RTL; defaults to `0.0`).
    pub horizontal_offset: f32,
    /// Vertical start offset in `epx` (defaults to `20.0`).
    pub vertical_offset: f32,
}

impl Default for ContentThemeTransition {
    fn default() -> Self {
        Self::new()
    }
}

impl ContentThemeTransition {
    /// Creates a [`ContentThemeTransition`] with official WinUI 3 defaults (`y = +20 epx`).
    pub const fn new() -> Self {
        Self {
            horizontal_offset: 0.0,
            vertical_offset: DEFAULT_CONTENT_THEME_OFFSET_Y,
        }
    }

    /// Sets the logical horizontal and vertical start offsets in `epx`.
    pub fn with_offsets(mut self, horizontal: f32, vertical: f32) -> Self {
        self.horizontal_offset = sanitize_finite(horizontal, 0.0);
        self.vertical_offset = sanitize_finite(vertical, DEFAULT_CONTENT_THEME_OFFSET_Y);
        self
    }

    /// Resolves the [`MotionSpec`] for [`ThemeTransitionKind::Content`].
    pub const fn spec(&self, reduced_motion: bool) -> MotionSpec {
        ThemeTransitionKind::Content.spec(reduced_motion)
    }

    /// Evaluates this content transition at `elapsed`, honoring `direction` (RTL) and `reduced_motion`.
    pub fn evaluate(
        &self,
        elapsed: Duration,
        direction: Direction,
        reduced_motion: bool,
    ) -> ThemeTransitionFrame {
        let spec = self.spec(reduced_motion);
        if matches!(spec, MotionSpec::Instant) {
            return ThemeTransitionFrame::settled();
        }
        let (eased, status) = evaluate_spec_progress(elapsed, spec);
        let remaining = 1.0 - eased;
        let start_x = self.horizontal_offset * logical_x_sign(direction);
        ThemeTransitionFrame {
            progress: eased,
            opacity: eased,
            offset: point(
                px(start_x * remaining),
                px(self.vertical_offset * remaining),
            ),
            scale: 1.0,
            status,
        }
    }

    /// Samples this content transition keyed by `content_key`, replaying whenever `content_key` changes.
    pub fn sample(
        &self,
        id: impl Into<ElementId>,
        content_key: impl Into<SharedString>,
        animate_on_mount: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> ThemeTransitionFrame {
        let now = cx.background_executor().now();
        let theme = current_winui_theme(window, cx);
        let reduced = cx.reduce_motion() || theme.motion.reduced_motion;
        let direction = theme.layout.direction;
        let elapsed = sample_keyed_timeline(
            id.into(),
            "__winui-content-theme",
            content_key.into(),
            animate_on_mount,
            now,
            window,
            cx,
        );
        let frame = match elapsed {
            Some(elapsed) => self.evaluate(elapsed, direction, reduced),
            None => ThemeTransitionFrame::settled(),
        };
        if frame.is_running() && window.is_visible() {
            window.request_animation_frame();
        }
        frame
    }

    /// Wraps `child` in a composable GPUI element animating on `content_key` changes.
    pub fn wrap(
        self,
        id: impl Into<ElementId>,
        content_key: impl Into<SharedString>,
        child: impl IntoElement,
    ) -> ContentTransitionElement {
        ContentTransitionElement {
            id: id.into(),
            content_key: content_key.into(),
            transition: self,
            animate_on_mount: false,
            child: child.into_any_element(),
        }
    }
}

/// Composable GPUI wrapper for [`ContentThemeTransition`].
#[derive(IntoElement)]
pub struct ContentTransitionElement {
    id: ElementId,
    content_key: SharedString,
    transition: ContentThemeTransition,
    animate_on_mount: bool,
    child: AnyElement,
}

impl ContentTransitionElement {
    /// Controls whether initial mount animates (`false` by default; replays on `content_key` change).
    pub const fn animate_on_mount(mut self, animate: bool) -> Self {
        self.animate_on_mount = animate;
        self
    }
}

impl RenderOnce for ContentTransitionElement {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let frame =
            self.transition
                .sample(self.id, self.content_key, self.animate_on_mount, window, cx);
        apply_theme_frame_element(frame, self.child)
    }
}

/// Wraps `child` with a WinUI 3 [`ContentThemeTransition`] keyed by `content_key`.
pub fn with_content_transition(
    id: impl Into<ElementId>,
    content_key: impl Into<SharedString>,
    transition: ContentThemeTransition,
    child: impl IntoElement,
) -> ContentTransitionElement {
    transition.wrap(id, content_key, child)
}

// 3. PopupThemeTransition -----------------------------------------------------

/// WinUI 3 `PopupThemeTransition` for transient overlays (`Flyout`, `MenuFlyout`, `ToolTip`, `TeachingTip`).
///
/// - Entering (`entering == true`): `167 ms` (`MotionDuration::Fast`), `FastOutSlowIn`,
///   slides from `(from_horizontal_offset, from_vertical_offset)` -> `(0, 0)`, opacity `0 -> 1`,
///   scale `0.96 -> 1.0`.
/// - Exiting (`entering == false`): `83 ms` (`MotionDuration::Faster`), `SlowOutFastIn`,
///   slides from `(0, 0)` -> `(from_horizontal_offset, from_vertical_offset)`, opacity `1 -> 0`,
///   scale `1.0 -> 0.96`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PopupThemeTransition {
    /// Logical horizontal start/exit offset in `epx` (mirrored in RTL).
    pub from_horizontal_offset: f32,
    /// Vertical start/exit offset in `epx` (defaults to `16.0`).
    pub from_vertical_offset: f32,
    /// Whether the popup is opening (`true`) or dismissing (`false`).
    pub entering: bool,
}

impl Default for PopupThemeTransition {
    fn default() -> Self {
        Self::new()
    }
}

impl PopupThemeTransition {
    /// Creates an entering [`PopupThemeTransition`] with default vertical slide (`+16 epx`).
    pub const fn new() -> Self {
        Self {
            from_horizontal_offset: 0.0,
            from_vertical_offset: DEFAULT_POPUP_THEME_OFFSET_Y,
            entering: true,
        }
    }

    /// Creates a [`PopupThemeTransition`] whose slide vector emanates from an overlay's [`TooltipPlacement`].
    ///
    /// - `Top`: slides upward from `+12 epx` below.
    /// - `Bottom`: slides downward from `-12 epx` above.
    /// - `Start`: slides toward leading edge from `+12 epx` logical offset (RTL-aware).
    /// - `End`: slides toward trailing edge from `-12 epx` logical offset (RTL-aware).
    pub const fn from_placement(placement: TooltipPlacement) -> Self {
        const PLACEMENT_OFFSET: f32 = 12.0;
        let (h, v) = match placement {
            TooltipPlacement::Top => (0.0, PLACEMENT_OFFSET),
            TooltipPlacement::Bottom => (0.0, -PLACEMENT_OFFSET),
            TooltipPlacement::Start => (PLACEMENT_OFFSET, 0.0),
            TooltipPlacement::End => (-PLACEMENT_OFFSET, 0.0),
        };
        Self {
            from_horizontal_offset: h,
            from_vertical_offset: v,
            entering: true,
        }
    }

    /// Sets logical horizontal and vertical slide offsets in `epx`.
    pub fn with_offsets(mut self, horizontal: f32, vertical: f32) -> Self {
        self.from_horizontal_offset = sanitize_finite(horizontal, 0.0);
        self.from_vertical_offset = sanitize_finite(vertical, DEFAULT_POPUP_THEME_OFFSET_Y);
        self
    }

    /// Sets whether the popup is opening (`true`) or dismissing (`false`).
    pub const fn with_entering(mut self, entering: bool) -> Self {
        self.entering = entering;
        self
    }

    /// Resolves the [`MotionSpec`] for this popup transition (`Fast`/`FastOutSlowIn` on enter,
    /// `Faster`/`SlowOutFastIn` on exit, `Instant` under reduced motion).
    pub const fn spec(&self, reduced_motion: bool) -> MotionSpec {
        if reduced_motion {
            return MotionSpec::Instant;
        }
        if self.entering {
            ThemeTransitionKind::Popup.spec(false)
        } else {
            MotionSpec::resolve(MotionDuration::Faster, EasingCurve::SlowOutFastIn, false)
        }
    }

    /// Evaluates this popup transition at `elapsed`, honoring `direction` (RTL) and `reduced_motion`.
    pub fn evaluate(
        &self,
        elapsed: Duration,
        direction: Direction,
        reduced_motion: bool,
    ) -> ThemeTransitionFrame {
        let spec = self.spec(reduced_motion);
        if matches!(spec, MotionSpec::Instant) {
            return if self.entering {
                ThemeTransitionFrame::settled()
            } else {
                ThemeTransitionFrame::settled_hidden()
            };
        }
        let (eased, status) = evaluate_spec_progress(elapsed, spec);
        let start_x = self.from_horizontal_offset * logical_x_sign(direction);
        let start_y = self.from_vertical_offset;

        if self.entering {
            let remaining = 1.0 - eased;
            ThemeTransitionFrame {
                progress: eased,
                opacity: eased,
                offset: point(px(start_x * remaining), px(start_y * remaining)),
                scale: lerp_f32(DEFAULT_POPUP_START_SCALE, 1.0, eased),
                status,
            }
        } else {
            ThemeTransitionFrame {
                progress: eased,
                opacity: (1.0 - eased).clamp(0.0, 1.0),
                offset: point(px(start_x * eased), px(start_y * eased)),
                scale: lerp_f32(1.0, DEFAULT_POPUP_START_SCALE, eased),
                status,
            }
        }
    }

    /// Samples this popup transition in GPUI keyed state, replaying when `entering` flips.
    pub fn sample(
        &self,
        id: impl Into<ElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> ThemeTransitionFrame {
        let now = cx.background_executor().now();
        let theme = current_winui_theme(window, cx);
        let reduced = cx.reduce_motion() || theme.motion.reduced_motion;
        let direction = theme.layout.direction;
        let phase_key = if self.entering {
            SharedString::new_static("enter")
        } else {
            SharedString::new_static("exit")
        };
        let elapsed = sample_keyed_timeline(
            id.into(),
            "__winui-popup-theme",
            phase_key,
            true,
            now,
            window,
            cx,
        )
        .unwrap_or(Duration::ZERO);
        let frame = self.evaluate(elapsed, direction, reduced);
        if frame.is_running() && window.is_visible() {
            window.request_animation_frame();
        }
        frame
    }

    /// Wraps `child` in a composable GPUI element animating with this [`PopupThemeTransition`].
    pub fn wrap(self, id: impl Into<ElementId>, child: impl IntoElement) -> PopupTransitionElement {
        PopupTransitionElement {
            id: id.into(),
            transition: self,
            child: child.into_any_element(),
        }
    }
}

/// Composable GPUI wrapper for [`PopupThemeTransition`].
#[derive(IntoElement)]
pub struct PopupTransitionElement {
    id: ElementId,
    transition: PopupThemeTransition,
    child: AnyElement,
}

impl RenderOnce for PopupTransitionElement {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let frame = self.transition.sample(self.id, window, cx);
        apply_theme_frame_element(frame, self.child)
    }
}

/// Wraps `child` with a WinUI 3 [`PopupThemeTransition`].
pub fn with_popup_transition(
    id: impl Into<ElementId>,
    transition: PopupThemeTransition,
    child: impl IntoElement,
) -> PopupTransitionElement {
    transition.wrap(id, child)
}

// 4. RepositionThemeTransition ------------------------------------------------

/// WinUI 3 `RepositionThemeTransition` for smoothly reflowing elements to new layout positions.
///
/// Decays an initial visual delta `(from - to)` smoothly to `(0, 0)` over `250 ms`
/// (`MotionDuration::Normal`) using WinUI's [`EasingCurve::PointToPoint`] curve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RepositionThemeTransition {
    /// Initial visual offset `(previous_origin - target_origin)` decaying to `(0, 0)`.
    pub delta: Point<Pixels>,
    /// Enables staggered reposition delay based on [`Self::stagger_index`].
    pub is_staggering_enabled: bool,
    /// Zero-based stagger index.
    pub stagger_index: usize,
    /// Delay per stagger step (defaults to `33 ms`).
    pub stagger_delay: Duration,
}

impl Default for RepositionThemeTransition {
    fn default() -> Self {
        Self::new(point(px(0.0), px(0.0)))
    }
}

impl RepositionThemeTransition {
    /// Creates a [`RepositionThemeTransition`] from an explicit starting visual `delta`.
    pub const fn new(delta: Point<Pixels>) -> Self {
        Self {
            delta,
            is_staggering_enabled: false,
            stagger_index: 0,
            stagger_delay: Duration::from_millis(DEFAULT_STAGGER_DELAY_MS),
        }
    }

    /// Creates a [`RepositionThemeTransition`] moving from `from` to `to` (`delta = from - to`).
    pub fn between(from: Point<Pixels>, to: Point<Pixels>) -> Self {
        Self::new(point(from.x - to.x, from.y - to.y))
    }

    /// Configures staggering for multi-item list or grid reflows.
    pub const fn with_stagger(mut self, enabled: bool, index: usize) -> Self {
        self.is_staggering_enabled = enabled;
        self.stagger_index = index;
        self
    }

    /// Configures the per-item stagger delay.
    pub const fn with_stagger_delay(mut self, delay: Duration) -> Self {
        self.stagger_delay = delay;
        self
    }

    /// Resolves the [`MotionSpec`] for [`ThemeTransitionKind::Reposition`] (`250 ms`, `PointToPoint`).
    pub const fn spec(&self, reduced_motion: bool) -> MotionSpec {
        ThemeTransitionKind::Reposition.spec(reduced_motion)
    }

    /// Evaluates this reposition transition at `elapsed`, honoring `reduced_motion`.
    pub fn evaluate(&self, elapsed: Duration, reduced_motion: bool) -> ThemeTransitionFrame {
        let spec = self.spec(reduced_motion);
        if matches!(spec, MotionSpec::Instant)
            || (f32::from(self.delta.x).abs() <= 1e-4 && f32::from(self.delta.y).abs() <= 1e-4)
        {
            return ThemeTransitionFrame::settled();
        }
        let delay = stagger_offset(
            self.is_staggering_enabled,
            self.stagger_index,
            self.stagger_delay,
        );
        let Some(active_elapsed) = elapsed.checked_sub(delay) else {
            return ThemeTransitionFrame {
                progress: 0.0,
                opacity: 1.0,
                offset: self.delta,
                scale: 1.0,
                status: MotionStatus::Running,
            };
        };
        let (eased, status) = evaluate_spec_progress(active_elapsed, spec);
        let remaining = 1.0 - eased;
        ThemeTransitionFrame {
            progress: eased,
            opacity: 1.0,
            offset: point(
                px(f32::from(self.delta.x) * remaining),
                px(f32::from(self.delta.y) * remaining),
            ),
            scale: 1.0,
            status,
        }
    }
}

/// Stateful retargetable tracker for live [`RepositionThemeTransition`] layout changes.
///
/// Tracks an element's target `Point<Pixels>` across frames and smoothly animates its
/// visual offset from the previous position to `(0, 0)` with [`EasingCurve::PointToPoint`].
#[derive(Clone)]
pub struct RepositionTransitionState {
    last_position: Point<Pixels>,
    x: RetargetTransition,
    y: RetargetTransition,
}

impl RepositionTransitionState {
    /// Creates a settled reposition tracker anchored at `initial_position`.
    pub fn settled(initial_position: Point<Pixels>) -> Self {
        Self {
            last_position: initial_position,
            x: RetargetTransition::settled(f32::from(initial_position.x)),
            y: RetargetTransition::settled(f32::from(initial_position.y)),
        }
    }

    /// Updates the tracker to `target_position` at `now` and returns the visual offset frame.
    pub fn sample(
        &mut self,
        target_position: Point<Pixels>,
        now: Instant,
        reduced_motion: bool,
    ) -> ThemeTransitionFrame {
        let target_x = f32::from(target_position.x);
        let target_y = f32::from(target_position.y);
        if (target_x - f32::from(self.last_position.x)).abs() > 1e-4
            || (target_y - f32::from(self.last_position.y)).abs() > 1e-4
        {
            self.last_position = target_position;
            let duration = MotionDuration::Normal.duration();
            let easing = EasingCurve::PointToPoint.bezier();
            self.x
                .animate_to(target_x, duration, easing, now, reduced_motion);
            self.y
                .animate_to(target_y, duration, easing, now, reduced_motion);
        }
        let (cur_x, run_x) = self.x.sample(now, reduced_motion);
        let (cur_y, run_y) = self.y.sample(now, reduced_motion);
        let running = run_x || run_y;
        let dx = cur_x - target_x;
        let dy = cur_y - target_y;
        ThemeTransitionFrame {
            progress: if running { 0.5 } else { 1.0 },
            opacity: 1.0,
            offset: point(px(dx), px(dy)),
            scale: 1.0,
            status: if running {
                MotionStatus::Running
            } else {
                MotionStatus::Finished
            },
        }
    }
}

/// Samples a keyed [`RepositionThemeTransition`] tracking `target_position` across renders.
///
/// Whenever `target_position` changes, smoothly animates the element's visual offset from its
/// previous position to `(0, 0)` over `250 ms` (`PointToPoint`), snapping immediately under
/// `reduced_motion`.
pub fn sample_reposition_transition(
    id: impl Into<ElementId>,
    target_position: Point<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> ThemeTransitionFrame {
    let state_id = ElementId::NamedChild(id.into().into(), "__winui-reposition-theme".into());
    let state = window.use_keyed_state(state_id, cx, |_, _| {
        RepositionTransitionState::settled(target_position)
    });
    let now = cx.background_executor().now();
    let reduced = is_reduced_motion(window, cx);
    let frame = state.update(cx, |s, _| s.sample(target_position, now, reduced));
    if frame.is_running() && window.is_visible() {
        window.request_animation_frame();
    }
    frame
}

/// Composable GPUI wrapper for [`RepositionThemeTransition`].
#[derive(IntoElement)]
pub struct RepositionTransitionElement {
    id: ElementId,
    position: Point<Pixels>,
    child: AnyElement,
}

impl RenderOnce for RepositionTransitionElement {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let frame = sample_reposition_transition(self.id, self.position, window, cx);
        apply_theme_frame_element(frame, self.child)
    }
}

/// Wraps `child` with a live WinUI 3 [`RepositionThemeTransition`] tracking `position`.
pub fn with_reposition_transition(
    id: impl Into<ElementId>,
    position: Point<Pixels>,
    child: impl IntoElement,
) -> RepositionTransitionElement {
    RepositionTransitionElement {
        id: id.into(),
        position,
        child: child.into_any_element(),
    }
}

// 5. AddDeleteThemeTransition -------------------------------------------------

/// Direction of an [`AddDeleteThemeTransition`] (item insertion vs. removal).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AddDeleteKind {
    /// Item is entering a collection (`opacity: 0 -> 1`, `scale: 0.92 -> 1.0`, `PointToPoint`).
    #[default]
    Add,
    /// Item is exiting a collection (`opacity: 1 -> 0`, `scale: 1.0 -> 0.92`, `SlowOutFastIn`).
    Delete,
}

/// WinUI 3 `AddDeleteThemeTransition` for inserting or removing items in lists and collections.
///
/// - [`AddDeleteKind::Add`]: `167 ms` (`MotionDuration::Fast`), `PointToPoint`, fades `0 -> 1`,
///   scales `0.92 -> 1.0`, and settles from `(from_horizontal_offset, +12 epx)` to `(0, 0)`.
/// - [`AddDeleteKind::Delete`]: `167 ms` (`MotionDuration::Fast`), `SlowOutFastIn`, fades `1 -> 0`,
///   scales `1.0 -> 0.92`, and exits toward `(from_horizontal_offset, -8 epx)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AddDeleteThemeTransition {
    /// Whether the item is being added or deleted.
    pub kind: AddDeleteKind,
    /// Optional logical inline slide offset in `epx` (mirrored in RTL; defaults to `0.0`).
    pub from_horizontal_offset: f32,
}

impl Default for AddDeleteThemeTransition {
    fn default() -> Self {
        Self::add()
    }
}

impl AddDeleteThemeTransition {
    /// Creates an item-insertion [`AddDeleteThemeTransition`].
    pub const fn add() -> Self {
        Self {
            kind: AddDeleteKind::Add,
            from_horizontal_offset: 0.0,
        }
    }

    /// Creates an item-removal [`AddDeleteThemeTransition`].
    pub const fn delete() -> Self {
        Self {
            kind: AddDeleteKind::Delete,
            from_horizontal_offset: 0.0,
        }
    }

    /// Sets an optional logical horizontal offset in `epx` (mirrored in RTL).
    pub fn with_horizontal_offset(mut self, offset: f32) -> Self {
        self.from_horizontal_offset = sanitize_finite(offset, 0.0);
        self
    }

    /// Resolves the [`MotionSpec`] for this add/delete transition.
    pub const fn spec(&self, reduced_motion: bool) -> MotionSpec {
        if reduced_motion {
            return MotionSpec::Instant;
        }
        match self.kind {
            AddDeleteKind::Add => ThemeTransitionKind::AddDelete.spec(false),
            AddDeleteKind::Delete => {
                MotionSpec::resolve(MotionDuration::Fast, EasingCurve::SlowOutFastIn, false)
            }
        }
    }

    /// Evaluates this add/delete transition at `elapsed`, honoring `direction` (RTL) and `reduced_motion`.
    pub fn evaluate(
        &self,
        elapsed: Duration,
        direction: Direction,
        reduced_motion: bool,
    ) -> ThemeTransitionFrame {
        let spec = self.spec(reduced_motion);
        if matches!(spec, MotionSpec::Instant) {
            return match self.kind {
                AddDeleteKind::Add => ThemeTransitionFrame::settled(),
                AddDeleteKind::Delete => ThemeTransitionFrame::settled_hidden(),
            };
        }
        let (eased, status) = evaluate_spec_progress(elapsed, spec);
        let hx = self.from_horizontal_offset * logical_x_sign(direction);
        match self.kind {
            AddDeleteKind::Add => {
                let remaining = 1.0 - eased;
                ThemeTransitionFrame {
                    progress: eased,
                    opacity: eased,
                    offset: point(px(hx * remaining), px(DEFAULT_ADD_OFFSET_Y * remaining)),
                    scale: lerp_f32(DEFAULT_ADD_DELETE_START_SCALE, 1.0, eased),
                    status,
                }
            }
            AddDeleteKind::Delete => ThemeTransitionFrame {
                progress: eased,
                opacity: (1.0 - eased).clamp(0.0, 1.0),
                offset: point(px(hx * eased), px(DEFAULT_DELETE_OFFSET_Y * eased)),
                scale: lerp_f32(1.0, DEFAULT_ADD_DELETE_START_SCALE, eased),
                status,
            },
        }
    }

    /// Samples this add/delete transition in GPUI keyed state.
    pub fn sample(
        &self,
        id: impl Into<ElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> ThemeTransitionFrame {
        let now = cx.background_executor().now();
        let theme = current_winui_theme(window, cx);
        let reduced = cx.reduce_motion() || theme.motion.reduced_motion;
        let direction = theme.layout.direction;
        let key = match self.kind {
            AddDeleteKind::Add => SharedString::new_static("add"),
            AddDeleteKind::Delete => SharedString::new_static("delete"),
        };
        let elapsed = sample_keyed_timeline(
            id.into(),
            "__winui-add-delete-theme",
            key,
            true,
            now,
            window,
            cx,
        )
        .unwrap_or(Duration::ZERO);
        let frame = self.evaluate(elapsed, direction, reduced);
        if frame.is_running() && window.is_visible() {
            window.request_animation_frame();
        }
        frame
    }

    /// Wraps `child` in a composable GPUI element animating with this [`AddDeleteThemeTransition`].
    pub fn wrap(
        self,
        id: impl Into<ElementId>,
        child: impl IntoElement,
    ) -> AddDeleteTransitionElement {
        AddDeleteTransitionElement {
            id: id.into(),
            transition: self,
            child: child.into_any_element(),
        }
    }
}

/// Composable GPUI wrapper for [`AddDeleteThemeTransition`].
#[derive(IntoElement)]
pub struct AddDeleteTransitionElement {
    id: ElementId,
    transition: AddDeleteThemeTransition,
    child: AnyElement,
}

impl RenderOnce for AddDeleteTransitionElement {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let frame = self.transition.sample(self.id, window, cx);
        apply_theme_frame_element(frame, self.child)
    }
}

/// Wraps `child` with a WinUI 3 [`AddDeleteThemeTransition`].
pub fn with_add_delete_transition(
    id: impl Into<ElementId>,
    transition: AddDeleteThemeTransition,
    child: impl IntoElement,
) -> AddDeleteTransitionElement {
    transition.wrap(id, child)
}

// ============================================================================
// ConnectedAnimationService (`Gravity`, `Direct`, `Basic`)
// ============================================================================

/// WinUI 3 connected animation configuration (`ConnectedAnimationConfiguration`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ConnectedAnimationConfig {
    /// Default WinUI 3 hero transition: curved gravity arc with optional flight shadow
    /// (`GravityConnectedAnimationConfiguration`, `367 ms` `Slow`, `PointToPoint` + `Gravity`).
    Gravity {
        /// Whether an elevated shadow (`ElevationLevel::Card`) renders during flight.
        is_shadow_enabled: bool,
    },
    /// Fast direct transition for back-navigation or short relocations
    /// (`DirectConnectedAnimationConfiguration`, `167 ms` `Fast`, `PointToPoint`).
    Direct,
    /// Standard linear-path interpolation without gravity arc
    /// (`BasicConnectedAnimationConfiguration`, `250 ms` `Normal`, `PointToPoint`).
    Basic,
}

impl Default for ConnectedAnimationConfig {
    fn default() -> Self {
        Self::gravity()
    }
}

impl ConnectedAnimationConfig {
    /// Default WinUI 3 `Gravity` configuration with flight shadow enabled.
    pub const fn gravity() -> Self {
        Self::Gravity {
            is_shadow_enabled: true,
        }
    }

    /// `Gravity` configuration with flight shadow disabled.
    pub const fn gravity_without_shadow() -> Self {
        Self::Gravity {
            is_shadow_enabled: false,
        }
    }

    /// Fast `Direct` configuration (`167 ms`).
    pub const fn direct() -> Self {
        Self::Direct
    }

    /// Standard `Basic` configuration (`250 ms`).
    pub const fn basic() -> Self {
        Self::Basic
    }

    /// Default WinUI 3 [`MotionDuration`] for this configuration.
    pub const fn duration(self) -> MotionDuration {
        match self {
            Self::Gravity { .. } => MotionDuration::Slow,
            Self::Direct => MotionDuration::Fast,
            Self::Basic => MotionDuration::Normal,
        }
    }

    /// Primary WinUI 3 [`EasingCurve`] for this configuration.
    pub const fn easing(self) -> EasingCurve {
        match self {
            Self::Gravity { .. } | Self::Direct | Self::Basic => EasingCurve::PointToPoint,
        }
    }
}

/// Evaluated frame of a running or completed connected animation between source and destination bounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConnectedAnimationFrame {
    /// Eased interpolation progress in `0.0..=1.0`.
    pub progress: f32,
    /// Interpolated element bounds (position and size) in window coordinates.
    pub bounds: Bounds<Pixels>,
    /// Source element crossfade opacity (`1.0 -> 0.0`).
    pub source_opacity: f32,
    /// Destination element crossfade opacity (`0.0 -> 1.0`).
    pub destination_opacity: f32,
    /// Active flight elevation level (`Some(ElevationLevel::Card)` during `Gravity` with shadow).
    pub elevation: Option<ElevationLevel>,
    /// Lifecycle status (`Running` or `Finished`).
    pub status: MotionStatus,
}

impl ConnectedAnimationFrame {
    /// Returns a completed frame settled on `dest_bounds`.
    pub fn completed(dest_bounds: Bounds<Pixels>) -> Self {
        Self {
            progress: 1.0,
            bounds: dest_bounds,
            source_opacity: 0.0,
            destination_opacity: 1.0,
            elevation: None,
            status: MotionStatus::Finished,
        }
    }

    /// Returns `true` while the connected animation is still in flight.
    pub const fn is_running(self) -> bool {
        self.status.is_running()
    }

    /// Returns `true` once the connected animation has completed.
    pub const fn is_settled(self) -> bool {
        self.status.is_settled()
    }
}

#[derive(Clone, Copy, Debug)]
struct PreparedConnectedAnimation {
    source_bounds: Bounds<Pixels>,
    config: ConnectedAnimationConfig,
    prepared_at: Instant,
}

#[derive(Clone, Copy, Debug)]
struct ActiveConnectedAnimation {
    source_bounds: Bounds<Pixels>,
    dest_bounds: Bounds<Pixels>,
    config: ConnectedAnimationConfig,
    started_at: Instant,
    duration: Duration,
}

impl ActiveConnectedAnimation {
    fn evaluate(&self, now: Instant, reduced_motion: bool) -> ConnectedAnimationFrame {
        if reduced_motion || self.duration.is_zero() {
            return ConnectedAnimationFrame::completed(self.dest_bounds);
        }
        let elapsed = now.saturating_duration_since(self.started_at);
        if elapsed >= self.duration {
            return ConnectedAnimationFrame::completed(self.dest_bounds);
        }

        let raw = (elapsed.as_secs_f32() / self.duration.as_secs_f32()).clamp(0.0, 1.0);
        let p2p = sample_easing(EasingCurve::PointToPoint, raw);

        let src_x = f32::from(self.source_bounds.origin.x);
        let src_y = f32::from(self.source_bounds.origin.y);
        let dst_x = f32::from(self.dest_bounds.origin.x);
        let dst_y = f32::from(self.dest_bounds.origin.y);

        let src_w = f32::from(self.source_bounds.size.width);
        let src_h = f32::from(self.source_bounds.size.height);
        let dst_w = f32::from(self.dest_bounds.size.width);
        let dst_h = f32::from(self.dest_bounds.size.height);

        let x = lerp_f32(src_x, dst_x, p2p);
        let (y, elevation) = match self.config {
            ConnectedAnimationConfig::Gravity { is_shadow_enabled } => {
                // Blend PointToPoint vertical travel with WinUI's Gravity departure curve
                // plus a gentle parabolic dip proportional to horizontal displacement.
                let gravity_t = sample_easing(EasingCurve::Gravity, raw);
                let y_t = lerp_f32(p2p, gravity_t, 0.35);
                let horiz_dist = (dst_x - src_x).abs();
                let dip = (horiz_dist * 0.08).clamp(8.0, DEFAULT_GRAVITY_ARC_MAX_DIP);
                let arc = dip * 4.0 * raw * (1.0 - raw);
                let y = lerp_f32(src_y, dst_y, y_t) + arc;
                let elev = is_shadow_enabled.then_some(ElevationLevel::Card);
                (y, elev)
            }
            ConnectedAnimationConfig::Direct | ConnectedAnimationConfig::Basic => {
                (lerp_f32(src_y, dst_y, p2p), None)
            }
        };

        let w = lerp_f32(src_w, dst_w, p2p).max(0.0);
        let h = lerp_f32(src_h, dst_h, p2p).max(0.0);

        // Smooth crossfade centered across the flight timeline.
        let crossfade = CubicBezier::LINEAR.sample(raw);
        ConnectedAnimationFrame {
            progress: p2p,
            bounds: Bounds::new(point(px(x), px(y)), Size::new(px(w), px(h))),
            source_opacity: (1.0 - crossfade).clamp(0.0, 1.0),
            destination_opacity: crossfade.clamp(0.0, 1.0),
            elevation,
            status: MotionStatus::Running,
        }
    }
}

/// WinUI 3 `ConnectedAnimationService` coordinating smooth hero transitions across views.
///
/// Tracks prepared source element bounds keyed by string identifier, starts flight toward
/// destination bounds via [`Self::try_start`], smoothly interpolates position, size, and
/// crossfade opacity using WinUI [`EasingCurve::PointToPoint`] / [`EasingCurve::Gravity`]
/// curves, and settles immediately under `reduced_motion`.
///
/// Can be used directly as a standalone state object or via window-scoped GPUI global helpers
/// ([`Self::prepare_for_window`], [`Self::try_start_for_window`], [`Self::sample_for_window`],
/// [`Self::cancel_for_window`]).
#[derive(Clone, Debug, Default)]
pub struct ConnectedAnimationService {
    default_duration: Option<Duration>,
    prepared: HashMap<SharedString, PreparedConnectedAnimation>,
    active: HashMap<SharedString, ActiveConnectedAnimation>,
}

impl ConnectedAnimationService {
    /// Creates an empty [`ConnectedAnimationService`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the optional custom default duration override applied to started animations.
    pub const fn default_duration(&self) -> Option<Duration> {
        self.default_duration
    }

    /// Sets an optional default duration override for animations started by this service.
    pub fn set_default_duration(&mut self, duration: Option<Duration>) {
        self.default_duration = duration;
    }

    /// Prepares a connected animation for `key` from `source_bounds` using default
    /// [`ConnectedAnimationConfig::Gravity`] (`is_shadow_enabled: true`).
    pub fn prepare_to_animate(
        &mut self,
        key: impl Into<SharedString>,
        source_bounds: Bounds<Pixels>,
        now: Instant,
    ) {
        self.prepare_with_config(key, source_bounds, ConnectedAnimationConfig::default(), now);
    }

    /// Prepares a connected animation for `key` from `source_bounds` with an explicit
    /// [`ConnectedAnimationConfig`] (`Gravity`, `Direct`, or `Basic`).
    pub fn prepare_with_config(
        &mut self,
        key: impl Into<SharedString>,
        source_bounds: Bounds<Pixels>,
        config: ConnectedAnimationConfig,
        now: Instant,
    ) {
        let key = key.into();
        self.active.remove(&key);
        self.prepared.insert(
            key,
            PreparedConnectedAnimation {
                source_bounds,
                config,
                prepared_at: now,
            },
        );
    }

    /// Attempts to start a previously prepared connected animation for `key` toward `dest_bounds`.
    ///
    /// Returns `None` if no prepared animation exists for `key`. When `reduced_motion` is `true`,
    /// immediately returns a completed frame at `dest_bounds` without retaining active state.
    pub fn try_start(
        &mut self,
        key: &str,
        dest_bounds: Bounds<Pixels>,
        now: Instant,
        reduced_motion: bool,
    ) -> Option<ConnectedAnimationFrame> {
        let prepared = self.prepared.remove(key)?;
        if reduced_motion {
            self.active.remove(key);
            return Some(ConnectedAnimationFrame::completed(dest_bounds));
        }
        let duration = self
            .default_duration
            .unwrap_or_else(|| prepared.config.duration().duration());
        let active = ActiveConnectedAnimation {
            source_bounds: prepared.source_bounds,
            dest_bounds,
            config: prepared.config,
            started_at: now,
            duration,
        };
        let frame = active.evaluate(now, false);
        if frame.is_running() {
            self.active
                .insert(SharedString::from(key.to_owned()), active);
        }
        Some(frame)
    }

    /// Samples an active connected animation for `key` at `now`.
    ///
    /// Returns `None` if no animation is active for `key`. Once the animation completes (or
    /// settles under `reduced_motion`), removes the active entry and returns the final
    /// [`MotionStatus::Finished`] frame.
    pub fn sample(
        &mut self,
        key: &str,
        now: Instant,
        reduced_motion: bool,
    ) -> Option<ConnectedAnimationFrame> {
        let active = self.active.get(key).copied()?;
        let frame = active.evaluate(now, reduced_motion);
        if frame.is_settled() {
            self.active.remove(key);
        }
        Some(frame)
    }

    /// Cancels any prepared or active connected animation for `key`.
    ///
    /// Returns `true` if a prepared or active animation was removed.
    pub fn cancel(&mut self, key: &str) -> bool {
        let removed_prepared = self.prepared.remove(key).is_some();
        let removed_active = self.active.remove(key).is_some();
        removed_prepared || removed_active
    }

    /// Returns `true` if `key` has a prepared connected animation waiting for [`Self::try_start`].
    pub fn has_prepared(&self, key: &str) -> bool {
        self.prepared.contains_key(key)
    }

    /// Returns `true` if `key` has an in-flight connected animation.
    pub fn is_animating(&self, key: &str) -> bool {
        self.active.contains_key(key)
    }

    /// Drops prepared animations older than `max_age` at `now`.
    pub fn expire_stale(&mut self, now: Instant, max_age: Duration) {
        self.prepared
            .retain(|_, entry| now.saturating_duration_since(entry.prepared_at) <= max_age);
    }

    /// Clears all prepared and active connected animations.
    pub fn clear(&mut self) {
        self.prepared.clear();
        self.active.clear();
    }
}

#[derive(Default)]
struct WindowConnectedAnimationServices {
    windows: HashMap<WindowId, ConnectedAnimationService>,
}

impl Global for WindowConnectedAnimationServices {}

fn ensure_window_services(cx: &mut App) {
    if !cx.has_global::<WindowConnectedAnimationServices>() {
        cx.set_global(WindowConnectedAnimationServices::default());
        cx.on_window_closed(|cx, id| {
            if cx.has_global::<WindowConnectedAnimationServices>() {
                cx.global_mut::<WindowConnectedAnimationServices>()
                    .windows
                    .remove(&id);
            }
        })
        .detach();
    }
}

impl ConnectedAnimationService {
    /// Prepares a window-scoped connected animation for `key` from `source_bounds`.
    pub fn prepare_for_window(
        key: impl Into<SharedString>,
        source_bounds: Bounds<Pixels>,
        config: ConnectedAnimationConfig,
        window: &Window,
        cx: &mut App,
    ) {
        ensure_window_services(cx);
        let now = cx.background_executor().now();
        let window_id = window.window_handle().window_id();
        let service = cx
            .global_mut::<WindowConnectedAnimationServices>()
            .windows
            .entry(window_id)
            .or_default();
        service.expire_stale(now, DEFAULT_CONNECTED_PREPARE_TTL);
        service.prepare_with_config(key, source_bounds, config, now);
    }

    /// Starts a previously prepared window-scoped connected animation toward `dest_bounds`.
    ///
    /// Automatically honors `App::reduce_motion()` / `WinUiTheme::motion.reduced_motion` and
    /// schedules an animation frame when running and visible.
    pub fn try_start_for_window(
        key: &str,
        dest_bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<ConnectedAnimationFrame> {
        if !cx.has_global::<WindowConnectedAnimationServices>() {
            return None;
        }
        let now = cx.background_executor().now();
        let reduced = is_reduced_motion(window, cx);
        let window_id = window.window_handle().window_id();
        let frame = cx
            .global_mut::<WindowConnectedAnimationServices>()
            .windows
            .get_mut(&window_id)
            .and_then(|service| service.try_start(key, dest_bounds, now, reduced));
        if frame.is_some_and(ConnectedAnimationFrame::is_running) && window.is_visible() {
            window.on_next_frame(|window, _| window.refresh());
        }
        frame
    }

    /// Samples an active window-scoped connected animation for `key`, requesting the next frame
    /// while in flight and cleaning up automatically upon completion.
    pub fn sample_for_window(
        key: &str,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<ConnectedAnimationFrame> {
        if !cx.has_global::<WindowConnectedAnimationServices>() {
            return None;
        }
        let now = cx.background_executor().now();
        let reduced = is_reduced_motion(window, cx);
        let window_id = window.window_handle().window_id();
        let frame = cx
            .global_mut::<WindowConnectedAnimationServices>()
            .windows
            .get_mut(&window_id)
            .and_then(|service| service.sample(key, now, reduced));
        if frame.is_some_and(ConnectedAnimationFrame::is_running) && window.is_visible() {
            window.on_next_frame(|window, _| window.refresh());
        }
        frame
    }

    /// Cancels any prepared or active window-scoped connected animation for `key`.
    pub fn cancel_for_window(key: &str, window: &Window, cx: &mut App) -> bool {
        if !cx.has_global::<WindowConnectedAnimationServices>() {
            return false;
        }
        let window_id = window.window_handle().window_id();
        cx.global_mut::<WindowConnectedAnimationServices>()
            .windows
            .get_mut(&window_id)
            .is_some_and(|service| service.cancel(key))
    }

    /// Returns `true` if `window` has a prepared connected animation for `key`.
    pub fn has_prepared_for_window(key: &str, window: &Window, cx: &App) -> bool {
        cx.try_global::<WindowConnectedAnimationServices>()
            .and_then(|map| map.windows.get(&window.window_handle().window_id()))
            .is_some_and(|service| service.has_prepared(key))
    }

    /// Returns `true` if `window` has an active connected animation for `key`.
    pub fn is_animating_for_window(key: &str, window: &Window, cx: &App) -> bool {
        cx.try_global::<WindowConnectedAnimationServices>()
            .and_then(|map| map.windows.get(&window.window_handle().window_id()))
            .is_some_and(|service| service.is_animating(key))
    }
}
