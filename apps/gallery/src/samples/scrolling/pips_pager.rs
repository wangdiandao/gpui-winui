//! Port of WinUI-Gallery `Samples/PipsPager/PipsPagerPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Axis, Context, Entity, IntoElement, ObjectFit, ParentElement, Render,
    SharedString, Styled, StyledImage, Window, div, img, px,
};
use gpui_winui::{ComboBox, FlipView, PipsPager, PipsPagerButtonVisibility, PipsPagerWrapMode};

use crate::{
    control_example::ControlExample, sample_definition, samples::collections::data::media,
};

/// `Pictures` in `PipsPagerPage.xaml.cs`.
const PICTURES: [&str; 8] = [
    "LandscapeImage1.jpg",
    "LandscapeImage2.jpg",
    "LandscapeImage3.jpg",
    "LandscapeImage4.jpg",
    "LandscapeImage5.jpg",
    "LandscapeImage6.jpg",
    "LandscapeImage7.jpg",
    "LandscapeImage8.jpg",
];
const ORIENTATIONS: [&str; 2] = ["Horizontal", "Vertical"];
const BUTTON_VISIBILITIES: [&str; 3] = ["Visible", "VisibleOnPointerOver", "Collapsed"];
const WRAP_MODES: [&str; 2] = ["None", "Wrap"];

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| PipsPagerPage::default()).into()
}

/// The options hold `ComboBox` indexes; their `SelectedValue`s are the first items
/// (`Horizontal`, `Visible`, `Visible`, `None`).
#[derive(Default)]
struct PipsPagerPage {
    flip_view_index: usize,
    test_index: usize,
    orientation: usize,
    previous: usize,
    next: usize,
    wrap: usize,
}

fn button_visibility(index: usize) -> PipsPagerButtonVisibility {
    [
        PipsPagerButtonVisibility::Visible,
        PipsPagerButtonVisibility::VisibleOnPointerOver,
        PipsPagerButtonVisibility::Collapsed,
    ][index]
}

/// An options `ComboBox` with a `Header`, storing its selection with `set`.
fn option(
    page: &Entity<PipsPagerPage>,
    id: &'static str,
    header: &'static str,
    items: &'static [&'static str],
    selected: usize,
    set: fn(&mut PipsPagerPage, usize),
) -> ComboBox {
    let page = page.clone();
    ComboBox::new(id)
        .header(header)
        .items(items.iter().copied())
        .selected_index(Some(selected))
        .on_selection_changed(move |index, _, cx| {
            if let Some(index) = index {
                page.update(cx, |page, cx| {
                    set(page, index);
                    cx.notify();
                })
            }
        })
}

impl Render for PipsPagerPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let flip = entity.clone();
        let pips = entity.clone();
        let test = entity.clone();
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "pips-pager-1",
                    sample_definition!("PipsPager/PipspagerIntegratedFlipview.txt"),
                )
                .example(
                    // The StackPanel is as wide as the FlipView (MaxWidth="400").
                    div()
                        .w(px(400.0))
                        .flex()
                        .flex_col()
                        .child(
                            // FlipView x:Name="Gallery" Height="270" MaxWidth="400".
                            FlipView::new("Gallery", PICTURES.len(), |ix, _, _| {
                                img(media(PICTURES[ix]))
                                    .size_full()
                                    .object_fit(ObjectFit::Contain)
                                    .into_any_element()
                            })
                            .item_label(|ix| SharedString::from(PICTURES[ix]))
                            .selected_index(self.flip_view_index)
                            .on_selection_changed(move |ix, _, cx| {
                                flip.update(cx, |page, cx| {
                                    page.flip_view_index = ix;
                                    cx.notify();
                                })
                            })
                            .h(px(270.0))
                            .max_w(px(400.0))
                            .w_full()
                            .accessibility_label("list"),
                        )
                        .child(
                            div().mt(px(12.0)).flex().justify_center().child(
                                // SelectedPageIndex="{x:Bind Gallery.SelectedIndex, Mode=TwoWay}".
                                PipsPager::new("FlipViewPipsPager")
                                    .number_of_pages(Some(PICTURES.len()))
                                    .selected_page_index(self.flip_view_index)
                                    .on_selected_index_changed(move |index, _, cx| {
                                        pips.update(cx, |page, cx| {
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
                        .orientation(if self.orientation == 1 {
                            Axis::Vertical
                        } else {
                            Axis::Horizontal
                        })
                        .previous_button_visibility(button_visibility(self.previous))
                        .next_button_visibility(button_visibility(self.next))
                        .wrap_mode(if self.wrap == 1 {
                            PipsPagerWrapMode::Wrap
                        } else {
                            PipsPagerWrapMode::None
                        })
                        .on_selected_index_changed(move |index, _, cx| {
                            test.update(cx, |page, cx| {
                                page.test_index = index;
                                cx.notify();
                            })
                        }),
                )
                .options(
                    div()
                        .flex()
                        .flex_col()
                        .child(option(
                            &entity,
                            "OrientationComboBox",
                            "Orientation",
                            &ORIENTATIONS,
                            self.orientation,
                            |page, index| page.orientation = index,
                        ))
                        .child(option(
                            &entity,
                            "PrevButtonComboBox",
                            "Previous Button Visibility",
                            &BUTTON_VISIBILITIES,
                            self.previous,
                            |page, index| page.previous = index,
                        ))
                        .child(option(
                            &entity,
                            "NextButtonComboBox",
                            "Next Button Visibility",
                            &BUTTON_VISIBILITIES,
                            self.next,
                            |page, index| page.next = index,
                        ))
                        .child(option(
                            &entity,
                            "WrapModeComboBox",
                            "Wrap Mode",
                            &WRAP_MODES,
                            self.wrap,
                            |page, index| page.wrap = index,
                        )),
                ),
            )
    }
}
