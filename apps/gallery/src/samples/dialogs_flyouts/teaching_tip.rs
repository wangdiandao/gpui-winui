//! Port of WinUI-Gallery `Samples/TeachingTip/TeachingTipPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div,
    img, px,
};
use gpui_winui::{Button, TeachingTip, TeachingTipPlacementMode, icons::Glyph, theme::Thickness};

use crate::{catalog::GALLERY_ROOT, control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| TeachingTipPage::default()).into()
}

#[derive(Default)]
struct TeachingTipPage {
    open: [bool; 3],
}

impl Render for TeachingTipPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let set = |which: usize, open: bool| {
            let entity = entity.clone();
            move |cx: &mut App| {
                entity.update(cx, |page, cx| {
                    page.open[which] = open;
                    cx.notify();
                })
            }
        };
        let show = |which: usize| {
            let set = set(which, true);
            move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| set(cx)
        };
        let closed = |which: usize| {
            let set = set(which, false);
            move |_, _: &mut Window, cx: &mut App| set(cx)
        };
        // `SymbolIconSource Symbol="Refresh"`.
        let refresh = Glyph::from_name("Refresh").unwrap_or(Glyph::new('\u{E72C}'));

        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "teaching-tip-1",
                    sample_definition!("TeachingTip/ShowTargetedTeachingtipButton.txt"),
                )
                .example(
                    TeachingTip::new("TestButton1TeachingTip")
                        .open(self.open[0])
                        .title("This is the title")
                        .subtitle("And this is the subtitle")
                        .icon(refresh)
                        .target(
                            Button::new("TestButton1")
                                .content("Show TeachingTip")
                                .on_click(show(0)),
                        )
                        .on_closed(closed(0)),
                )
                .source(include_str!("teaching_tip.rs")),
            )
            .child(
                ControlExample::new(
                    "teaching-tip-2",
                    sample_definition!("TeachingTip/ShowNonTargetedTeachingtip.txt"),
                )
                .example(
                    div()
                        .child(
                            Button::new("TestButton2")
                                .content("Show TeachingTip")
                                .on_click(show(1)),
                        )
                        .child(
                            TeachingTip::new("TestButton2TeachingTip")
                                .open(self.open[1])
                                .title("This is the title")
                                .subtitle("And this is the subtitle")
                                .action_button_content("Action button")
                                .close_button_content("Close button")
                                .light_dismiss(true)
                                .placement_margin(Thickness::uniform(20.0))
                                .preferred_placement(TeachingTipPlacementMode::Auto)
                                .on_closed(closed(1)),
                        ),
                ),
            )
            .child(
                ControlExample::new(
                    "teaching-tip-3",
                    sample_definition!("TeachingTip/ShowTargetedTeachingtipHero.txt"),
                )
                .example(
                    TeachingTip::new("TestButton3TeachingTip")
                        .open(self.open[2])
                        .title("This is the title")
                        .subtitle("And this is the subtitle")
                        .preferred_placement(TeachingTipPlacementMode::Bottom)
                        .hero_content(
                            // The image's own aspect ratio (400 x 266). `img` would take
                            // the image's height whatever the tip's width.
                            div().w_full().aspect_ratio(400.0 / 266.0).child(
                                img(std::path::Path::new(GALLERY_ROOT)
                                    .join("Assets/SampleMedia/sunset.jpg"))
                                .size_full(),
                            ),
                        )
                        .content(
                            div()
                                .mt(px(16.0))
                                .whitespace_normal()
                                .child("Description can go here"),
                        )
                        .target(
                            Button::new("TestButton3")
                                .content("Show TeachingTip")
                                .on_click(show(2)),
                        )
                        .on_closed(closed(2)),
                ),
            )
    }
}
