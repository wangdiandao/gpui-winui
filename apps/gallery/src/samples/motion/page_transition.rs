//! Port of WinUI-Gallery `Samples/PageTransition/PageTransitionPage.xaml`: a
//! `Frame` with a `NavigationThemeTransition` that navigates between `SamplePage1`
//! and `SamplePage2`, playing the default page refresh transition.

use std::time::Duration;

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::Button;

use super::support::{Entrance, PAGE_REFRESH_OFFSET, accent, sample_page_1, sample_page_2, text};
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

struct PageTransitionPage {
    current: SamplePage,
    back_stack: Vec<SamplePage>,
    entrance: Entrance,
}

impl PageTransitionPage {
    fn new(cx: &App) -> Self {
        Self {
            current: SamplePage::One,
            back_stack: Vec::new(),
            entrance: Entrance::start(PAGE_REFRESH_OFFSET, Duration::ZERO, cx),
        }
    }

    /// `ForwardButton1_Click`.
    fn forward(&mut self, cx: &App) {
        let next = if self.back_stack.len() % 2 == 1 {
            SamplePage::One
        } else {
            SamplePage::Two
        };
        self.back_stack.push(self.current);
        self.current = next;
        self.entrance = Entrance::start(PAGE_REFRESH_OFFSET, Duration::ZERO, cx);
    }

    /// `BackwardButton1_Click`.
    fn back(&mut self, cx: &App) {
        if let Some(previous) = self.back_stack.pop() {
            self.current = previous;
            self.entrance = Entrance::start(PAGE_REFRESH_OFFSET, Duration::ZERO, cx);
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
        let frame = div()
            .w_full()
            .min_h(px(600.0))
            .overflow_hidden()
            .child(self.entrance.apply(div().child(content), true, window, cx));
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
