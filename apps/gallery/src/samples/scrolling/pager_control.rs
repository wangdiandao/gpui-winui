//! Port of WinUI-Gallery `Samples/PagerControl/PagerControlPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window,
    div, px,
};
use gpui_winui::{
    PagerControl, PagerControlButtonVisibility, PagerControlDisplayMode, active_theme,
    text::{TextSpec, TypeRamp},
};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| PagerControlPage {
        selected: [2, 9, 4, 99, 99],
    })
    .into()
}

struct PagerControlPage {
    selected: [usize; 5],
}

fn on_change(
    entity: &Entity<PagerControlPage>,
    slot: usize,
) -> impl Fn(usize, &mut Window, &mut App) + 'static {
    let entity = entity.clone();
    move |index, _, cx| {
        entity.update(cx, |page, cx| {
            page.selected[slot] = index;
            cx.notify();
        })
    }
}

impl Render for PagerControlPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let strong = TextSpec::ramp(active_theme(cx), TypeRamp::BodyStrong);
        let strong_height = strong.line_height(window);
        let heading = |text: &'static str| {
            div()
                .font(strong.font())
                .text_size(strong.size)
                .line_height(strong_height)
                .child(text)
        };
        let s = self.selected;
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "pager-control-1",
                    sample_definition!("PagerControl/PagerControlBasic.txt"),
                )
                .example(
                    PagerControl::new("PagerControlBasic")
                        .accessibility_label("Page selector")
                        .number_of_pages(Some(12))
                        .prefix_text("Page")
                        .selected_page_index(s[0])
                        .suffix_text("of")
                        .on_selected_index_changed(on_change(&entity, 0)),
                )
                .source(include_str!("pager_control.rs")),
            )
            .child(
                ControlExample::new(
                    "pager-control-2",
                    sample_definition!("PagerControl/PagerControlDisplayModes.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(20.0))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(8.0))
                                .child(heading("Number box"))
                                .child(
                                    PagerControl::new("PagerControlNumberBox")
                                        .accessibility_label("Number box page selector")
                                        .display_mode(PagerControlDisplayMode::NumberBox)
                                        .number_of_pages(Some(50))
                                        .prefix_text("Page")
                                        .selected_page_index(s[1])
                                        .suffix_text("of")
                                        .on_selected_index_changed(on_change(&entity, 1)),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(8.0))
                                .child(heading("Button panel"))
                                .child(
                                    PagerControl::new("PagerControlButtonPanel")
                                        .accessibility_label("Button panel page selector")
                                        .display_mode(PagerControlDisplayMode::ButtonPanel)
                                        .first_button_visibility(PagerControlButtonVisibility::Visible)
                                        .last_button_visibility(PagerControlButtonVisibility::Visible)
                                        .next_button_visibility(PagerControlButtonVisibility::Visible)
                                        .number_of_pages(Some(20))
                                        .previous_button_visibility(PagerControlButtonVisibility::Visible)
                                        .selected_page_index(s[2])
                                        .on_selected_index_changed(on_change(&entity, 2)),
                                ),
                        ),
                ),
            )
            .child(
                ControlExample::new(
                    "pager-control-3",
                    sample_definition!("PagerControl/PagerControlUnbounded.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(20.0))
                        .child(div().child("Set NumberOfPages to -1 when the final page is not known. Unbounded pagers omit the total-page count and last-page navigation."))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(8.0))
                                .child(heading("Number box"))
                                .child(
                                    PagerControl::new("PagerControlUnboundedNumberBox")
                                        .accessibility_label("Unbounded number box page selector")
                                        .display_mode(PagerControlDisplayMode::NumberBox)
                                        .number_of_pages(None)
                                        .prefix_text("Page")
                                        .selected_page_index(s[3])
                                        .on_selected_index_changed(on_change(&entity, 3)),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(8.0))
                                .child(heading("Button panel"))
                                .child(
                                    PagerControl::new("PagerControlUnboundedButtonPanel")
                                        .accessibility_label("Unbounded button panel page selector")
                                        .display_mode(PagerControlDisplayMode::ButtonPanel)
                                        .first_button_visibility(PagerControlButtonVisibility::Visible)
                                        .next_button_visibility(PagerControlButtonVisibility::Visible)
                                        .number_of_pages(None)
                                        .previous_button_visibility(PagerControlButtonVisibility::Visible)
                                        .selected_page_index(s[4])
                                        .on_selected_index_changed(on_change(&entity, 4)),
                                ),
                        ),
                ),
            )
    }
}
