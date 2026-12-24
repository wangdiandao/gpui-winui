//! `ScrollViewHandle`: the scroll position, zoom factor, and programmatic scrolls of a
//! `ScrollViewer` or `ScrollView`.
//!
//! XAML exposes offsets and `ZoomFactor` on the control and moves them with
//! `ChangeView` (`ScrollViewer`) or `ScrollTo`/`ScrollBy`/`ZoomTo`/`AddScrollVelocity`
//! (`ScrollView`). In GPUI the control is rebuilt every frame, so that state lives in
//! a handle the application keeps, wrapping a GPUI [`ScrollHandle`].

use std::{
    cell::RefCell,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{App, Bounds, Pixels, Point, ScrollHandle, Size, Window, point, px};
use gpui_base::{ScrollbarHandle, motion::Easing};

/// `ScrollPresenter::s_offsetsChangeMsPerUnit`, `s_offsetsChangeMinMs`, and
/// `s_offsetsChangeMaxMs`: an animated scroll lasts 5 ms per pixel, clamped to 50..1000 ms.
const OFFSETS_CHANGE_MS_PER_UNIT: f32 = 5.0;
const OFFSETS_CHANGE_MIN_MS: f32 = 50.0;
const OFFSETS_CHANGE_MAX_MS: f32 = 1000.0;
/// `ScrollPresenter::s_defaultMinZoomFactor` / `s_defaultMaxZoomFactor` (also the
/// `ScrollViewer` defaults).
pub(crate) const DEFAULT_MIN_ZOOM: f32 = 0.1;
pub(crate) const DEFAULT_MAX_ZOOM: f32 = 10.0;

/// Whether a programmatic view change animates (`ScrollingAnimationMode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ScrollingAnimationMode {
    /// Jump to the target.
    Disabled,
    /// Animate to the target.
    Enabled,
    /// Animate unless the system turns animations off.
    #[default]
    Auto,
}

/// A custom offset animation, as a `ScrollAnimationStarting` handler would install:
/// a duration and an easing curve. `keyframes` lets the curve overshoot the target
/// (the Gallery's "Accordion" animation); each entry is `(progress, fraction of the
/// distance)` and the curve ends at `(1.0, 1.0)`.
#[derive(Clone, Debug)]
pub struct ScrollAnimation {
    /// Duration of the animation.
    pub duration: Duration,
    /// Easing applied between key frames.
    pub easing: Easing,
    /// Intermediate key frames as `(progress, fraction of the distance)`.
    pub keyframes: Vec<(f32, f32)>,
}

impl ScrollAnimation {
    /// The stock animation: one key frame at the target with the Composition default
    /// cubic Bézier, lasting 5 ms per pixel of distance (50 ms to 1 s).
    pub fn stock(distance: f32) -> Self {
        let ms = (distance * OFFSETS_CHANGE_MS_PER_UNIT)
            .clamp(OFFSETS_CHANGE_MIN_MS, OFFSETS_CHANGE_MAX_MS);
        Self {
            duration: Duration::from_millis(ms.round() as u64),
            easing: composition_default_easing(),
            keyframes: Vec::new(),
        }
    }

    /// Returns a copy with a different duration.
    pub fn with_duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    fn sample(&self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        let mut previous = (0.0, 0.0);
        for &(at, value) in self.keyframes.iter().chain(std::iter::once(&(1.0, 1.0))) {
            if t <= at {
                let span = (at - previous.0).max(f32::EPSILON);
                let local = self.easing.sample((t - previous.0) / span);
                return previous.1 + (value - previous.1) * local;
            }
            previous = (at, value);
        }
        1.0
    }
}

/// The easing Windows.UI.Composition applies to a key frame inserted without one.
fn composition_default_easing() -> Easing {
    Easing::cubic_bezier(0.41, 0.52, 0.0, 0.94).unwrap_or(Easing::Linear)
}

struct OffsetAnimation {
    from: Point<f32>,
    to: Point<f32>,
    start: Instant,
    animation: ScrollAnimation,
}

struct Inner {
    zoom: f32,
    min_zoom: f32,
    max_zoom: f32,
    animation: Option<OffsetAnimation>,
    velocity: Option<(Point<f32>, Instant)>,
    /// Scroll offset seen at the last frame, to detect view changes.
    last_offset: Point<f32>,
    last_zoom: f32,
}

impl Default for Inner {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            min_zoom: DEFAULT_MIN_ZOOM,
            max_zoom: DEFAULT_MAX_ZOOM,
            animation: None,
            velocity: None,
            last_offset: Point::default(),
            last_zoom: 1.0,
        }
    }
}

/// Scroll state shared between a `ScrollViewer`/`ScrollView` and the application.
///
/// Offsets are positive distances from the top-left of the content (XAML's
/// `HorizontalOffset`/`VerticalOffset`), unlike GPUI's negative scroll offsets.
#[derive(Clone, Default)]
pub struct ScrollViewHandle {
    scroll: ScrollHandle,
    inner: Rc<RefCell<Inner>>,
}

impl From<ScrollHandle> for ScrollViewHandle {
    fn from(scroll: ScrollHandle) -> Self {
        Self {
            scroll,
            inner: Rc::default(),
        }
    }
}

impl ScrollViewHandle {
    /// Creates a handle at offset zero and zoom factor 1.
    pub fn new() -> Self {
        Self::default()
    }

    /// The underlying GPUI scroll handle.
    pub fn scroll_handle(&self) -> &ScrollHandle {
        &self.scroll
    }

    /// `HorizontalOffset` and `VerticalOffset`.
    pub fn offset(&self) -> Point<f32> {
        let offset = self.scroll.offset();
        point(-f32::from(offset.x), -f32::from(offset.y))
    }

    /// `HorizontalOffset`.
    pub fn horizontal_offset(&self) -> f32 {
        self.offset().x
    }

    /// `VerticalOffset`.
    pub fn vertical_offset(&self) -> f32 {
        self.offset().y
    }

    /// `ScrollableWidth` and `ScrollableHeight`, as of the last layout.
    pub fn scrollable_size(&self) -> Size<f32> {
        let max = self.scroll.max_offset();
        Size {
            width: f32::from(max.x).max(0.0),
            height: f32::from(max.y).max(0.0),
        }
    }

    /// `ScrollableHeight`.
    pub fn scrollable_height(&self) -> f32 {
        self.scrollable_size().height
    }

    /// `ScrollableWidth`.
    pub fn scrollable_width(&self) -> f32 {
        self.scrollable_size().width
    }

    /// `ViewportWidth` and `ViewportHeight`, as of the last layout.
    pub fn viewport_size(&self) -> Size<f32> {
        let size = self.scroll.bounds().size;
        Size {
            width: f32::from(size.width),
            height: f32::from(size.height),
        }
    }

    /// `ZoomFactor`.
    pub fn zoom_factor(&self) -> f32 {
        self.inner.borrow().zoom
    }

    /// Sets `ZoomFactor` before the first layout, as `ZoomToFactor` in a constructor
    /// does. Use [`Self::zoom_to`] afterwards.
    pub fn set_zoom_factor(&self, factor: f32) {
        if factor.is_nan() {
            return;
        }
        let mut inner = self.inner.borrow_mut();
        inner.zoom = factor.clamp(inner.min_zoom, inner.max_zoom);
        inner.last_zoom = inner.zoom;
    }

    /// Sets the offsets without animation or a redraw, for initial state; clamping
    /// happens at the next layout.
    pub fn set_offset(&self, offset: Point<f32>) {
        self.set_offset_raw(point(offset.x.max(0.0), offset.y.max(0.0)));
    }

    /// `MinZoomFactor` and `MaxZoomFactor`.
    pub fn zoom_range(&self) -> (f32, f32) {
        let inner = self.inner.borrow();
        (inner.min_zoom, inner.max_zoom)
    }

    /// Sets `MinZoomFactor` and `MaxZoomFactor`, clamping the current zoom factor. A
    /// limit that is NaN counts as its default.
    pub fn set_zoom_range(&self, min: f32, max: f32) {
        let min = if min.is_nan() { DEFAULT_MIN_ZOOM } else { min };
        let max = if max.is_nan() { DEFAULT_MAX_ZOOM } else { max };
        let mut inner = self.inner.borrow_mut();
        inner.min_zoom = min;
        inner.max_zoom = max.max(min);
        inner.zoom = inner.zoom.clamp(inner.min_zoom, inner.max_zoom);
    }

    /// Whether a programmatic scroll or a constant velocity is in progress.
    pub fn is_animating(&self) -> bool {
        let inner = self.inner.borrow();
        inner.animation.is_some() || inner.velocity.is_some()
    }

    /// `ScrollViewer.ChangeView`: scrolls and zooms. `None` keeps the current value.
    pub fn change_view(
        &self,
        horizontal: Option<f32>,
        vertical: Option<f32>,
        zoom: Option<f32>,
        disable_animation: bool,
        window: &mut Window,
        cx: &App,
    ) {
        if let Some(zoom) = zoom {
            self.zoom_to(zoom, None, window);
        }
        let current = self.offset();
        let target = point(
            horizontal.unwrap_or(current.x),
            vertical.unwrap_or(current.y),
        );
        let mode = if disable_animation {
            ScrollingAnimationMode::Disabled
        } else {
            ScrollingAnimationMode::Auto
        };
        self.scroll_to(target.x, target.y, mode, window, cx);
    }

    /// `ScrollView.ScrollTo` with the stock animation.
    pub fn scroll_to(
        &self,
        horizontal: f32,
        vertical: f32,
        mode: ScrollingAnimationMode,
        window: &mut Window,
        cx: &App,
    ) {
        let from = self.offset();
        let distance = ((horizontal - from.x).powi(2) + (vertical - from.y).powi(2)).sqrt();
        self.scroll_to_with(
            horizontal,
            vertical,
            mode,
            ScrollAnimation::stock(distance),
            window,
            cx,
        );
    }

    /// `ScrollView.ScrollTo` with a custom animation, as a `ScrollAnimationStarting`
    /// handler would set.
    pub fn scroll_to_with(
        &self,
        horizontal: f32,
        vertical: f32,
        mode: ScrollingAnimationMode,
        animation: ScrollAnimation,
        window: &mut Window,
        cx: &App,
    ) {
        let target = self.clamp(point(horizontal, vertical));
        let mut inner = self.inner.borrow_mut();
        inner.velocity = None;
        let animate = match mode {
            ScrollingAnimationMode::Disabled => false,
            ScrollingAnimationMode::Enabled => true,
            ScrollingAnimationMode::Auto => !cx.reduce_motion(),
        };
        if animate && !animation.duration.is_zero() {
            inner.animation = Some(OffsetAnimation {
                from: self.offset(),
                to: target,
                start: Instant::now(),
                animation,
            });
        } else {
            inner.animation = None;
            drop(inner);
            self.set_offset_raw(target);
        }
        window.refresh();
    }

    /// `ScrollView.ScrollBy`.
    pub fn scroll_by(
        &self,
        horizontal_delta: f32,
        vertical_delta: f32,
        mode: ScrollingAnimationMode,
        window: &mut Window,
        cx: &App,
    ) {
        let target = self.pending_target().unwrap_or_else(|| self.offset());
        self.scroll_to(
            target.x + horizontal_delta,
            target.y + vertical_delta,
            mode,
            window,
            cx,
        );
    }

    /// `ScrollView.AddScrollVelocity` with an empty inertia decay rate: scrolls at a
    /// constant velocity, in pixels per second, until an edge or another view change.
    pub fn add_scroll_velocity(&self, velocity: Point<f32>, window: &mut Window) {
        let mut inner = self.inner.borrow_mut();
        inner.animation = None;
        let current = inner.velocity.map(|(v, _)| v).unwrap_or_default();
        inner.velocity = Some((
            point(current.x + velocity.x, current.y + velocity.y),
            Instant::now(),
        ));
        window.refresh();
    }

    /// `ScrollView.ZoomTo` / `ScrollViewer.ZoomToFactor`: sets the zoom factor, keeping
    /// `center` (in viewport coordinates; the viewport center when `None`) in place.
    pub fn zoom_to(&self, factor: f32, center: Option<Point<f32>>, window: &mut Window) {
        let (old, new) = {
            let mut inner = self.inner.borrow_mut();
            let old = inner.zoom;
            if !factor.is_nan() {
                inner.zoom = factor.clamp(inner.min_zoom, inner.max_zoom);
            }
            (old, inner.zoom)
        };
        if old > 0.0 && old != new {
            let viewport = self.viewport_size();
            let center = center.unwrap_or(point(viewport.width / 2.0, viewport.height / 2.0));
            let offset = self.offset();
            let ratio = new / old;
            let target = point(
                ((offset.x + center.x) * ratio - center.x).max(0.0),
                ((offset.y + center.y) * ratio - center.y).max(0.0),
            );
            // The content grows on the next layout; clamp then.
            self.set_offset_raw(target);
        }
        window.refresh();
    }

    fn pending_target(&self) -> Option<Point<f32>> {
        self.inner.borrow().animation.as_ref().map(|a| a.to)
    }

    fn clamp(&self, offset: Point<f32>) -> Point<f32> {
        let max = self.scrollable_size();
        point(
            offset.x.clamp(0.0, max.width),
            offset.y.clamp(0.0, max.height),
        )
    }

    pub(crate) fn set_offset_raw(&self, offset: Point<f32>) {
        let current = self.offset();
        // A NaN would stick: keep the current offset.
        let offset = point(
            if offset.x.is_nan() {
                current.x
            } else {
                offset.x
            },
            if offset.y.is_nan() {
                current.y
            } else {
                offset.y
            },
        );
        self.scroll.set_offset(point(px(-offset.x), px(-offset.y)));
    }

    /// Advances programmatic scrolls; called by the owning control every frame.
    /// Returns whether another frame is needed.
    pub(crate) fn tick(&self, now: Instant) -> bool {
        let mut inner = self.inner.borrow_mut();
        if let Some(animation) = &inner.animation {
            let elapsed = now.saturating_duration_since(animation.start).as_secs_f32();
            let total = animation.animation.duration.as_secs_f32().max(f32::EPSILON);
            let t = elapsed / total;
            let f = animation.animation.sample(t);
            let position = point(
                animation.from.x + (animation.to.x - animation.from.x) * f,
                animation.from.y + (animation.to.y - animation.from.y) * f,
            );
            let done = t >= 1.0;
            if done {
                inner.animation = None;
            }
            drop(inner);
            self.set_offset_raw(position);
            return !done;
        }
        if let Some((velocity, last)) = inner.velocity {
            let dt = now.saturating_duration_since(last).as_secs_f32();
            let offset = self.offset();
            let max = self.scrollable_size();
            let next = point(
                (offset.x + velocity.x * dt).clamp(0.0, max.width),
                (offset.y + velocity.y * dt).clamp(0.0, max.height),
            );
            let stalled = (velocity.x == 0.0 || next.x == offset.x)
                && (velocity.y == 0.0 || next.y == offset.y)
                && dt > 0.0;
            inner.velocity = if stalled { None } else { Some((velocity, now)) };
            drop(inner);
            self.set_offset_raw(next);
            return !stalled;
        }
        false
    }

    /// Whether the offsets or zoom changed since the last call (`ViewChanged`).
    pub(crate) fn take_view_changed(&self) -> bool {
        let offset = self.offset();
        let mut inner = self.inner.borrow_mut();
        let changed = offset != inner.last_offset || inner.zoom != inner.last_zoom;
        inner.last_offset = offset;
        inner.last_zoom = inner.zoom;
        changed
    }
}

impl ScrollbarHandle for ScrollViewHandle {
    fn viewport_bounds(&self) -> Bounds<Pixels> {
        self.scroll.bounds()
    }

    fn offset(&self) -> Point<Pixels> {
        self.scroll.offset()
    }

    fn set_offset(&self, offset: Point<Pixels>) {
        self.inner.borrow_mut().animation = None;
        self.inner.borrow_mut().velocity = None;
        self.scroll.set_offset(offset);
    }

    fn content_size(&self) -> Size<Pixels> {
        (self.scroll.max_offset() + self.scroll.bounds().size.into()).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stock_duration_follows_distance() {
        assert_eq!(
            ScrollAnimation::stock(4.0).duration,
            Duration::from_millis(50)
        );
        assert_eq!(
            ScrollAnimation::stock(100.0).duration,
            Duration::from_millis(500)
        );
        assert_eq!(
            ScrollAnimation::stock(10_000.0).duration,
            Duration::from_millis(1000)
        );
    }

    #[test]
    fn nan_leaves_the_view_alone() {
        let handle = ScrollViewHandle::new();
        handle.set_zoom_range(f32::NAN, f32::NAN);
        assert_eq!(handle.zoom_range(), (DEFAULT_MIN_ZOOM, DEFAULT_MAX_ZOOM));
        handle.set_zoom_factor(2.0);
        handle.set_zoom_factor(f32::NAN);
        assert_eq!(handle.zoom_factor(), 2.0);
        handle.set_offset_raw(point(3.0, f32::NAN));
        assert_eq!(handle.offset(), point(3.0, 0.0));
    }

    #[test]
    fn keyframes_overshoot_and_settle() {
        let animation = ScrollAnimation {
            duration: Duration::from_secs(1),
            easing: Easing::Linear,
            keyframes: vec![(0.5, 1.2)],
        };
        assert!((animation.sample(0.5) - 1.2).abs() < 1e-4);
        assert!((animation.sample(1.0) - 1.0).abs() < 1e-4);
        assert!((animation.sample(0.25) - 0.6).abs() < 1e-4);
    }
}
