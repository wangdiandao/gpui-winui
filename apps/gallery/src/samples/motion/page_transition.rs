//! Port of WinUI-Gallery `Samples/PageTransition/PageTransitionPage.xaml`: a
//! `Frame` with a `NavigationThemeTransition` that navigates between `SamplePage1`
//! and `SamplePage2` with the transition chosen under "Transition modes".

use std::time::Duration;

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{Button, RadioButtons};

use super::support::{
    BoundsProbe, Entrance, PAGE_REFRESH_OFFSET, accent, sample_page_1, sample_page_2, text,
};
use crate::{control_example::ControlExample, sample_definition};
use gpui_winui::text::TypeRamp;

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| PageTransitionPage::new(cx)).into()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SamplePage {
    One,
    Two,
}

/// The `RadioButton`s under "Transition modes".
const MODES: [&str; 8] = [
    "Default",
    "Entrance",
    "DrillIn",
    "Suppress",
    "Slide from Right",
    "Slide from Left",
    "Common",
    "Continuum",
];

/// How the incoming page enters.
#[derive(Clone, Copy)]
enum Motion {
    /// Page refresh: a slide up and a fade (`EntranceNavigationTransitionInfo`,
    /// also the default, `CommonNavigationTransitionInfo`, and
    /// `ContinuumNavigationTransitionInfo` without continuum elements).
    Refresh,
    /// `DrillInNavigationTransitionInfo`: the page fades in. GPUI cannot scale an
    /// element tree, so the zoom is not drawn.
    DrillIn,
    /// `SuppressNavigationTransitionInfo`.
    Suppress,
    /// `SlideNavigationTransitionInfo`: from the right (1) or the left (-1).
    Slide(f32),
}

struct PageTransitionPage {
    current: SamplePage,
    /// Each entry keeps the transition it was navigated with, which `GoBack` replays.
    back_stack: Vec<(SamplePage, usize)>,
    mode: usize,
    /// The incoming page's transition: the entrance and whether it is vertical.
    entrance: Option<(Entrance, bool)>,
    frame: BoundsProbe,
}

impl PageTransitionPage {
    fn new(cx: &App) -> Self {
        Self {
            current: SamplePage::One,
            back_stack: Vec::new(),
            mode: 0,
            entrance: Some((
                Entrance::start(PAGE_REFRESH_OFFSET, Duration::ZERO, cx),
                true,
            )),
            frame: BoundsProbe::new(),
        }
    }

    fn motion(mode: usize) -> Motion {
        match MODES[mode] {
            "DrillIn" => Motion::DrillIn,
            "Suppress" => Motion::Suppress,
            "Slide from Right" => Motion::Slide(1.0),
            "Slide from Left" => Motion::Slide(-1.0),
            _ => Motion::Refresh,
        }
    }

    /// Plays `mode`'s transition; going back reverses a slide.
    fn transition(&mut self, mode: usize, back: bool, cx: &App) {
        let width = self
            .frame
            .get()
            .map_or(0.0, |bounds| f32::from(bounds.size.width));
        self.entrance = match Self::motion(mode) {
            Motion::Refresh => Some((
                Entrance::start(PAGE_REFRESH_OFFSET, Duration::ZERO, cx),
                true,
            )),
            Motion::DrillIn => Some((Entrance::start(0.0, Duration::ZERO, cx), true)),
            Motion::Suppress => None,
            Motion::Slide(side) => {
                let side = if back { -side } else { side };
                Some((Entrance::start(width * side, Duration::ZERO, cx), false))
            }
        };
    }

    /// `ForwardButton1_Click`.
    fn forward(&mut self, cx: &App) {
        let next = if self.back_stack.len() % 2 == 1 {
            SamplePage::One
        } else {
            SamplePage::Two
        };
        self.back_stack.push((self.current, self.mode));
        self.current = next;
        self.transition(self.mode, false, cx);
    }

    /// `BackwardButton1_Click`.
    fn back(&mut self, cx: &App) {
        if let Some((previous, mode)) = self.back_stack.pop() {
            self.current = previous;
            self.transition(mode, true, cx);
        }
    }
}

impl Render for PageTransitionPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let tile = || div().size_full().bg(accent(cx));
        let content = match self.current {
            SamplePage::One => sample_page_1(tile(), window, cx).into_any_element(),
            SamplePage::Two => sample_page_2(tile(), |panel| panel, window, cx).into_any_element(),
        };
        let page = match &self.entrance {
            Some((entrance, vertical)) => {
                entrance.apply(div().child(content), *vertical, window, cx)
            }
            None => div().child(content),
        };
        let frame = div()
            .relative()
            .w_full()
            .min_h(px(600.0))
            .overflow_hidden()
            .child(page)
            .child(self.frame.layer());
        let modes = {
            let entity = entity.clone();
            RadioButtons::new("transition-modes")
                .header("Transition modes")
                .items(MODES)
                .selected_index(Some(self.mode))
                .on_change(move |index, _, cx| {
                    entity.update(cx, |page, cx| {
                        page.mode = index;
                        cx.notify();
                    })
                })
        };
        let forward = {
            let entity = entity.clone();
            Button::new("forward")
                .content("Navigate Forward")
                .stretch(true)
                .on_click(move |_, _, cx| {
                    entity.update(cx, |page, cx| {
                        page.forward(cx);
                        cx.notify();
                    })
                })
        };
        let backward = Button::new("backward")
            .content("Navigate Backward")
            .stretch(true)
            .on_click(move |_, _, cx| {
                entity.update(cx, |page, cx| {
                    page.back(cx);
                    cx.notify();
                })
            });
        ControlExample::new(
            "Example1",
            sample_definition!("PageTransition/PageTransitions.txt"),
        )
        .example(frame)
        .options(
            div()
                .flex()
                .flex_col()
                .child(modes)
                .child(
                    text(TypeRamp::Body, "Navigate", window, cx)
                        .mt(px(12.0))
                        .mb(px(8.0)),
                )
                .child(div().mb(px(4.0)).child(forward))
                .child(backward),
        )
        .source(include_str!("page_transition.rs"))
    }
}
