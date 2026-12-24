//! The page transitions a XAML `Frame` plays when it navigates
//! (`NavigationThemeTransition` with a `NavigationTransitionInfo`).
//!
//! Offsets, durations, and key splines are those of the `CreateStoryboards` methods in
//! `dxaml/phone/lib/ThemeTransitions.cpp` (microsoft-ui-xaml).

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{AnyElement, App, Div, InteractiveElement, ParentElement, Styled, Window, div, px};
use gpui_base::motion::Easing;

/// `outDuration`: the outgoing page leaves before the incoming page is shown.
const OUT_DURATION: Duration = Duration::from_millis(150);
/// `inDuration`.
const IN_DURATION: Duration = Duration::from_millis(300);
/// `s_NavigatingToOpacityDuration` and `s_BackNavigatingToOpacityDuration` of
/// `DrillInNavigationTransitionInfo`.
const DRILL_IN_DURATION: Duration = Duration::from_millis(333);
/// `translationOffset` of `EntranceNavigationTransitionInfo`.
const ENTRANCE_OFFSET: f32 = 140.0;
/// `translationExitOffset` of `SlideNavigationTransitionInfo`.
const SLIDE_EXIT_OFFSET: f32 = 150.0;
/// `translationEntranceOffset` of `SlideNavigationTransitionInfo`.
const SLIDE_ENTRANCE_OFFSET: f32 = -200.0;

/// The control points of a `KeySpline`.
type Spline = (f32, f32, f32, f32);
const OUT_SPLINE: Spline = (0.7, 0.0, 1.0, 0.5);
const IN_SPLINE: Spline = (0.1, 0.9, 0.2, 1.0);
const DRILL_IN_OPACITY_SPLINE: Spline = (0.17, 0.17, 0.0, 1.0);

/// The eased progress of a key frame that ends at `duration`.
fn sample((x1, y1, x2, y2): Spline, elapsed: Duration, duration: Duration) -> f32 {
    let t = (elapsed.as_secs_f32() / duration.as_secs_f32()).min(1.0);
    Easing::cubic_bezier(x1, y1, x2, y2).map_or(t, |easing| easing.sample(t))
}

/// `SlideNavigationTransitionEffect`, without `FromBottom`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlideEffect {
    FromLeft,
    FromRight,
}

/// A `NavigationTransitionInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NavigationTransition {
    /// `EntranceNavigationTransitionInfo`, which a `Frame` plays by default.
    #[default]
    Entrance,
    /// `DrillInNavigationTransitionInfo`. Only its fade is drawn: GPUI cannot scale an
    /// element tree. The outgoing page is removed at once; its fade is over within a few
    /// frames and would draw both pages in each of them.
    DrillIn,
    /// `SlideNavigationTransitionInfo`.
    Slide(SlideEffect),
    /// `SuppressNavigationTransitionInfo`.
    Suppress,
}

/// Where a page is drawn in one frame of a transition.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pose {
    x: f32,
    y: f32,
    opacity: f32,
}

impl Pose {
    const REST: Self = Self {
        x: 0.0,
        y: 0.0,
        opacity: 1.0,
    };
}

impl NavigationTransition {
    /// The slide to a page at a later (from the right) or an earlier position.
    pub fn slide(from: usize, to: usize) -> Self {
        Self::Slide(if to > from {
            SlideEffect::FromRight
        } else {
            SlideEffect::FromLeft
        })
    }

    fn enter_duration(self) -> Duration {
        match self {
            Self::Entrance | Self::Slide(_) => IN_DURATION,
            Self::DrillIn => DRILL_IN_DURATION,
            Self::Suppress => Duration::ZERO,
        }
    }

    /// The outgoing page (`NavigatingAway`, `BackNavigatingAway`).
    fn leaving(self, back: bool, elapsed: Duration) -> Pose {
        let t = sample(OUT_SPLINE, elapsed, OUT_DURATION);
        match self {
            Self::Entrance if back => Pose {
                y: ENTRANCE_OFFSET * t,
                ..Pose::REST
            },
            Self::Entrance => Pose {
                opacity: 1.0 - t,
                ..Pose::REST
            },
            Self::Slide(effect) => Pose {
                x: slide_offset(effect, !back) * t,
                ..Pose::REST
            },
            Self::DrillIn | Self::Suppress => Pose::REST,
        }
    }

    /// The incoming page (`NavigatingTo`, `BackNavigatingTo`).
    fn entering(self, back: bool, elapsed: Duration) -> Pose {
        let t = sample(IN_SPLINE, elapsed, IN_DURATION);
        match self {
            Self::Entrance if back => Pose {
                opacity: t,
                ..Pose::REST
            },
            Self::Entrance => Pose {
                y: ENTRANCE_OFFSET * (1.0 - t),
                ..Pose::REST
            },
            Self::Slide(effect) => Pose {
                x: slide_offset(effect, back) * (1.0 - t),
                ..Pose::REST
            },
            Self::DrillIn => Pose {
                opacity: sample(DRILL_IN_OPACITY_SPLINE, elapsed, DRILL_IN_DURATION),
                ..Pose::REST
            },
            Self::Suppress => Pose::REST,
        }
    }
}

/// The horizontal offset of a slide's exit or entrance side, times
/// `reverseTranslationFactor`.
fn slide_offset(effect: SlideEffect, exit: bool) -> f32 {
    let offset = if exit {
        SLIDE_EXIT_OFFSET
    } else {
        SLIDE_ENTRANCE_OFFSET
    };
    match effect {
        SlideEffect::FromLeft => offset,
        SlideEffect::FromRight => -offset,
    }
}

/// A clock that starts once its first frame is drawn, so building a heavy page does
/// not use up its animation.
#[derive(Default)]
struct Clock(Rc<Cell<Option<Instant>>>);

impl Clock {
    fn elapsed(&self, now: Instant) -> Duration {
        self.0
            .get()
            .map_or(Duration::ZERO, |start| now.saturating_duration_since(start))
    }

    fn start_after_draw(&self, window: &Window, cx: &mut App) {
        if self.0.get().is_none() {
            let start = self.0.clone();
            window.defer(cx, move |_, cx| {
                if start.get().is_none() {
                    start.set(Some(cx.background_executor().now()));
                }
            });
        }
    }
}

struct Running<P> {
    transition: NavigationTransition,
    back: bool,
    /// The outgoing page, until it has left.
    leaving: Option<P>,
    /// Time since the outgoing page started to leave, then since the incoming page
    /// started to enter.
    clock: Clock,
}

/// Plays the transitions of a frame whose pages are identified by `P`. The owner keeps
/// the current page; the frame keeps the outgoing one while it leaves.
pub struct PageFrame<P> {
    running: RefCell<Option<Running<P>>>,
}

impl<P: Clone> PageFrame<P> {
    /// A frame at rest: the first page of a frame has no default transition.
    pub fn new() -> Self {
        Self {
            running: RefCell::new(None),
        }
    }

    /// A frame whose first page enters with `transition`, as when it is navigated to
    /// with an explicit `NavigationTransitionInfo`.
    pub fn entering(transition: NavigationTransition) -> Self {
        Self {
            running: RefCell::new(Some(Running {
                transition,
                back: false,
                leaving: None,
                clock: Clock::default(),
            })),
        }
    }

    /// Starts the transition away from `from`. `back` plays the reverse of the
    /// transition `from` was navigated to with (`Frame.GoBack`).
    pub fn navigate(&mut self, from: P, transition: NavigationTransition, back: bool, cx: &App) {
        let running = self.running.get_mut();
        let previous = running.take();
        if cx.reduce_motion() || transition == NavigationTransition::Suppress {
            return;
        }
        let (leaving, clock) = match previous {
            _ if transition == NavigationTransition::DrillIn => (None, Clock::default()),
            // `from` was never shown: the page that is still leaving keeps leaving.
            Some(Running {
                leaving: Some(page),
                clock,
                ..
            }) => (Some(page), clock),
            _ => (Some(from), Clock::default()),
        };
        *running = Some(Running {
            transition,
            back,
            leaving,
            clock,
        });
    }

    /// Whether a transition is playing.
    pub fn is_running(&self) -> bool {
        self.running.borrow().is_some()
    }

    /// The page to draw, its pose, and whether it is leaving. Requests the next frame
    /// only while a transition is playing.
    fn advance(&self, current: &P, window: &Window, cx: &mut App) -> (P, Pose, bool) {
        let mut running = self.running.borrow_mut();
        if cx.reduce_motion() {
            *running = None;
        }
        if let Some(run) = running.as_mut() {
            let now = cx.background_executor().now();
            if run.leaving.is_some() && run.clock.elapsed(now) >= OUT_DURATION {
                run.leaving = None;
                run.clock = Clock::default();
            }
            let elapsed = run.clock.elapsed(now);
            if run.leaving.is_some() || elapsed < run.transition.enter_duration() {
                run.clock.start_after_draw(window, cx);
                window.request_animation_frame();
                return match &run.leaving {
                    Some(page) => (
                        page.clone(),
                        run.transition.leaving(run.back, elapsed),
                        true,
                    ),
                    None => (
                        current.clone(),
                        run.transition.entering(run.back, elapsed),
                        false,
                    ),
                };
            }
        }
        *running = None;
        (current.clone(), Pose::REST, false)
    }

    /// Draws the frame's page, built by `build`, in `container`.
    pub fn render(
        &self,
        current: &P,
        container: Div,
        window: &mut Window,
        cx: &mut App,
        build: impl FnOnce(&P, &mut Window, &mut App) -> AnyElement,
    ) -> Div {
        let (page, pose, leaving) = self.advance(current, window, cx);
        let container = container.relative().child(build(&page, window, cx));
        if pose == Pose::REST && !leaving {
            return container;
        }
        container
            .left(px(pose.x))
            .top(px(pose.y))
            .opacity(pose.opacity)
            // A page that has been navigated away from takes no input.
            .children(leaving.then(|| div().absolute().inset_0().occlude()))
    }
}

impl<P: Clone> Default for PageFrame<P> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use gpui::{AppContext, Context, IntoElement, Render, TestAppContext, VisualTestContext};
    use gpui_base::Root;

    use super::*;

    const HALF: Duration = Duration::from_millis(75);

    /// Advances the clock, delivers the requested frames, and draws. Returns how many
    /// frame callbacks were waiting.
    pub(crate) fn next_frame(ms: u64, cx: &mut VisualTestContext) -> usize {
        cx.executor().advance_clock(Duration::from_millis(ms));
        cx.update(|window, cx| {
            let callbacks = window.simulate_next_frame(cx);
            window.draw(cx).clear(cx);
            callbacks
        })
    }

    struct Host {
        page: usize,
        frame: PageFrame<usize>,
    }

    impl Host {
        fn go(&mut self, page: usize, transition: NavigationTransition, cx: &mut Context<Self>) {
            self.frame.navigate(self.page, transition, false, cx);
            self.page = page;
            cx.notify();
        }
    }

    impl Render for Host {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(self.frame.render(
                &self.page,
                div().size_full(),
                window,
                cx,
                |page, _, _| {
                    let name = ["page-0", "page-1", "page-2"][*page];
                    div()
                        .size_full()
                        .debug_selector(|| name.into())
                        .into_any_element()
                },
            ))
        }
    }

    fn open(cx: &mut TestAppContext) -> (gpui::Entity<Host>, &mut VisualTestContext) {
        cx.update(gpui_winui::init);
        let slot = Rc::new(RefCell::new(None));
        let inner = slot.clone();
        let (_, cx) = cx.add_window_view(move |window, cx| {
            let host = cx.new(|_| Host {
                page: 0,
                frame: PageFrame::new(),
            });
            *inner.borrow_mut() = Some(host.clone());
            Root::new(host, window, cx)
        });
        next_frame(0, cx);
        let host = slot.borrow_mut().take().expect("host created");
        (host, cx)
    }

    fn top(name: &'static str, cx: &mut VisualTestContext) -> Option<f32> {
        cx.debug_bounds(name)
            .map(|bounds| f32::from(bounds.origin.y))
    }

    #[gpui::test]
    fn entrance_ends_at_rest_and_stops_requesting_frames(cx: &mut TestAppContext) {
        let (host, cx) = open(cx);
        assert_eq!(top("page-0", cx), Some(0.0));
        assert!(host.read_with(cx, |host, _| !host.frame.is_running()));

        host.update(cx, |host, cx| {
            host.go(1, NavigationTransition::Entrance, cx)
        });
        next_frame(0, cx);
        // The outgoing page leaves first.
        assert_eq!(top("page-0", cx), Some(0.0));
        assert_eq!(top("page-1", cx), None);
        next_frame(150, cx);
        assert_eq!(top("page-0", cx), None);
        assert_eq!(top("page-1", cx), Some(140.0));
        next_frame(100, cx);
        let middle = top("page-1", cx).expect("incoming page");
        assert!(middle > 0.0 && middle < 140.0, "{middle}");

        // Drawing again without navigating neither restarts nor moves it.
        host.update(cx, |_, cx| cx.notify());
        next_frame(0, cx);
        assert_eq!(top("page-1", cx), Some(middle));

        next_frame(200, cx);
        assert_eq!(top("page-1", cx), Some(0.0));
        assert!(host.read_with(cx, |host, _| !host.frame.is_running()));
        assert_eq!(next_frame(16, cx), 0);
        host.update(cx, |_, cx| cx.notify());
        assert_eq!(next_frame(16, cx), 0);
        assert_eq!(top("page-1", cx), Some(0.0));
    }

    #[gpui::test]
    fn rapid_navigation_settles_on_the_last_page(cx: &mut TestAppContext) {
        let (host, cx) = open(cx);
        host.update(cx, |host, cx| {
            host.go(1, NavigationTransition::Entrance, cx)
        });
        next_frame(0, cx);
        next_frame(100, cx);
        // Page 1 was never shown: page 0 goes on leaving, on the same clock.
        host.update(cx, |host, cx| {
            host.go(2, NavigationTransition::Entrance, cx)
        });
        next_frame(0, cx);
        assert_eq!(top("page-0", cx), Some(0.0));
        next_frame(50, cx);
        assert_eq!(top("page-1", cx), None);
        assert_eq!(top("page-2", cx), Some(140.0));
        // Navigating while page 2 enters.
        next_frame(100, cx);
        host.update(cx, |host, cx| host.go(1, NavigationTransition::DrillIn, cx));
        next_frame(0, cx);
        assert_eq!(top("page-1", cx), Some(0.0));
        next_frame(333, cx);
        assert!(host.read_with(cx, |host, _| !host.frame.is_running()));
        assert_eq!(top("page-1", cx), Some(0.0));
        assert_eq!(top("page-2", cx), None);
    }

    #[gpui::test]
    fn reduced_motion_shows_the_page_at_once(cx: &mut TestAppContext) {
        let (host, cx) = open(cx);
        cx.update(|_, cx| {
            gpui_base::set_reduce_motion_preference(gpui_base::ReduceMotionPreference::Reduce, cx)
        });
        host.update(cx, |host, cx| {
            host.go(1, NavigationTransition::Entrance, cx)
        });
        next_frame(0, cx);
        assert_eq!(top("page-0", cx), None);
        assert_eq!(top("page-1", cx), Some(0.0));
    }

    #[test]
    fn poses_run_from_the_offset_to_rest() {
        let transitions = [
            NavigationTransition::Entrance,
            NavigationTransition::DrillIn,
            NavigationTransition::Slide(SlideEffect::FromLeft),
            NavigationTransition::Slide(SlideEffect::FromRight),
        ];
        for transition in transitions {
            for back in [false, true] {
                let start = transition.leaving(back, Duration::ZERO);
                assert!(start.x.abs() < 0.01 && start.y.abs() < 0.01 && start.opacity > 0.999);
                assert_ne!(transition.entering(back, Duration::ZERO), Pose::REST);
                let end = transition.entering(back, transition.enter_duration());
                assert!(end.x.abs() < 0.01 && end.y.abs() < 0.01 && end.opacity > 0.999);
            }
        }
    }

    #[test]
    fn entrance_slides_up_forward_and_fades_in_backward() {
        let entrance = NavigationTransition::Entrance;
        assert_eq!(entrance.entering(false, Duration::ZERO).y, 140.0);
        assert_eq!(entrance.entering(false, HALF).opacity, 1.0);
        assert_eq!(entrance.entering(true, Duration::ZERO).opacity, 0.0);
        assert_eq!(entrance.entering(true, HALF).y, 0.0);
    }

    #[test]
    fn slides_reverse_when_going_back() {
        let slide = NavigationTransition::slide(0, 1);
        assert_eq!(slide.entering(false, Duration::ZERO).x, 200.0);
        assert!(slide.leaving(false, HALF).x < 0.0);
        assert_eq!(slide.entering(true, Duration::ZERO).x, -150.0);
        assert!(slide.leaving(true, HALF).x > 0.0);
        assert_eq!(
            NavigationTransition::slide(1, 0)
                .entering(false, Duration::ZERO)
                .x,
            -200.0
        );
    }
}
