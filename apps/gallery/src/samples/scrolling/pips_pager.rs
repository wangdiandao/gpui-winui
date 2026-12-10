//! Port of WinUI-Gallery `Samples/PipsPager/PipsPagerPage.xaml`.
//!
//! Pending: the `FlipView` of the first example needs the `FlipView` port, and the
//! second example's `ComboBox` options need the `ComboBox` port; their initial
//! selections (horizontal, visible buttons, no wrapping) are applied.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{PipsPager, PipsPagerButtonVisibility};

use crate::{control_example::ControlExample, sample_definition};

/// `Pictures.Count`.
const PICTURES: usize = 8;

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| PipsPagerPage::default()).into()
}

#[derive(Default)]
struct PipsPagerPage {
    flip_view_index: usize,
    test_index: usize,
}

impl Render for PipsPagerPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let flip = entity.clone();
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "pips-pager-1",
                    sample_definition!("PipsPager/PipspagerIntegratedFlipview.txt"),
                )
                .example(
                    div().flex().flex_col().child(
                        div().mt(px(12.0)).flex().justify_center().child(
                            PipsPager::new("FlipViewPipsPager")
                                .number_of_pages(Some(PICTURES))
                                .selected_page_index(self.flip_view_index)
                                .on_selected_index_changed(move |index, _, cx| {
                                    flip.update(cx, |page, cx| {
                                        page.flip_view_index = index;
                                        cx.notify();
                                    })
                                }),
                        ),
                    ),
                )
                .source(include_str!("pips_pager.rs")),
            )
            .child(
                ControlExample::new(
                    "pips-pager-2",
                    sample_definition!("PipsPager/PipspagerOptionsChangeOrientation.txt"),
                )
                .example(
                    PipsPager::new("TestPipsPager2")
                        .number_of_pages(Some(10))
                        .selected_page_index(self.test_index)
                        .previous_button_visibility(PipsPagerButtonVisibility::Visible)
                        .next_button_visibility(PipsPagerButtonVisibility::Visible)
                        .on_selected_index_changed(move |index, _, cx| {
                            entity.update(cx, |page, cx| {
                                page.test_index = index;
                                cx.notify();
                            })
                        }),
                ),
            )
    }
}
