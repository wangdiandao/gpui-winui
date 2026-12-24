//! Port of WinUI-Gallery `Samples/PageTransition/PageTransitionPage.xaml`: a
//! `Frame` with a `NavigationThemeTransition` that navigates between `SamplePage1`
//! and `SamplePage2` with the transition chosen under "Transition modes".

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{Button, RadioButtons};

use super::support::{accent, sample_page_1, sample_page_2, text};
use crate::{
    control_example::ControlExample,
    page_frame::{NavigationTransition, PageFrame, SlideEffect},
    sample_definition,
};
use gpui_winui::text::TypeRamp;

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| PageTransitionPage::new()).into()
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

/// `TransitionRadioButton_Checked`. `CommonNavigationTransitionInfo` and
/// `ContinuumNavigationTransitionInfo` rotate the page in 3D, which GPUI cannot draw;
/// they play the default transition.
fn transition(mode: usize) -> NavigationTransition {
    match MODES[mode] {
        "DrillIn" => NavigationTransition::DrillIn,
        "Suppress" => NavigationTransition::Suppress,
        "Slide from Right" => NavigationTransition::Slide(SlideEffect::FromRight),
        "Slide from Left" => NavigationTransition::Slide(SlideEffect::FromLeft),
        _ => NavigationTransition::Entrance,
    }
}

struct PageTransitionPage {
    current: SamplePage,
    /// Each entry keeps the transition the next page was navigated to with, which
    /// `GoBack` reverses.
    back_stack: Vec<(SamplePage, NavigationTransition)>,
    mode: usize,
    /// `ContentFrame`.
    frame: PageFrame<SamplePage>,
}

impl PageTransitionPage {
    fn new() -> Self {
        Self {
            current: SamplePage::One,
            back_stack: Vec::new(),
            mode: 0,
            // The `NavigationThemeTransition` in `Frame.ContentTransitions` also plays
            // for the first page.
            frame: PageFrame::entering(NavigationTransition::Entrance),
        }
    }

    /// `ForwardButton1_Click`.
    fn forward(&mut self, cx: &App) {
        let next = if self.back_stack.len() % 2 == 1 {
            SamplePage::One
        } else {
            SamplePage::Two
        };
        let transition = transition(self.mode);
        self.frame.navigate(self.current, transition, false, cx);
        self.back_stack.push((self.current, transition));
        self.current = next;
    }

    /// `BackwardButton1_Click`.
    fn back(&mut self, cx: &App) {
        if let Some((previous, transition)) = self.back_stack.pop() {
            self.frame.navigate(self.current, transition, true, cx);
            self.current = previous;
        }
    }
}

impl Render for PageTransitionPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let page = self
            .frame
            .render(&self.current, div(), window, cx, |page, window, cx| {
                let tile = div().size_full().bg(accent(cx));
                match page {
                    SamplePage::One => sample_page_1(tile, window, cx).into_any_element(),
                    SamplePage::Two => {
                        sample_page_2(tile, |panel| panel, window, cx).into_any_element()
                    }
                }
            });
        let frame = div()
            .w_full()
            .min_h(px(600.0))
            .overflow_hidden()
            .child(page);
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
