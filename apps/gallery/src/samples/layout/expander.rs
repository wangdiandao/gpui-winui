//! Port of WinUI-Gallery `Samples/Expander/ExpanderPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use gpui_winui::{ComboBox, ExpandDirection, Expander, HorizontalAlignment, theme::Thickness};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ExpanderPage { up: false }).into()
}

/// `ExpandDirectionComboBox` (`SelectedValue="Down"`): `true` when "Up" is selected.
struct ExpanderPage {
    up: bool,
}

impl Render for ExpanderPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "expander-1",
                    sample_definition!("Expander/ExpanderTextHeaderContent.txt"),
                )
                .example(
                    // ExpandDirectionComboBox_SelectionChanged: Up also sets
                    // VerticalAlignment="Bottom" (Down keeps "Top").
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .when(self.up, |cell| cell.justify_end())
                        .child(
                            Expander::new("Expander1")
                                .expand_direction(if self.up {
                                    ExpandDirection::Up
                                } else {
                                    ExpandDirection::Down
                                })
                                .header("This text is in the header")
                                .content("This is in the content"),
                        ),
                )
                .options(
                    ComboBox::new("ExpandDirectionComboBox")
                        .header("ExpandDirection")
                        .items(["Down", "Up"])
                        .selected_index(Some(usize::from(self.up)))
                        .on_selection_changed(move |index, _, cx| {
                            entity.update(cx, |page, cx| {
                                page.up = index == Some(1);
                                cx.notify();
                            })
                        }),
                )
                .source(include_str!("expander.rs")),
            )
            .child(
                ControlExample::new(
                    "expander-2",
                    sample_definition!("Expander/ModifyingExpandersContentAlignment.txt"),
                )
                .example(
                    Expander::new("Expander2")
                        .w(px(500.0))
                        .padding(Thickness::uniform(0.0))
                        .horizontal_content_alignment(HorizontalAlignment::Left)
                        .header(
                            div()
                                .flex()
                                .justify_center()
                                .child("This text is centered")
                                .into_any_element(),
                        )
                        .content(
                            div()
                                .m(px(4.0))
                                .child("And this text is left aligned")
                                .into_any_element(),
                        ),
                )
                .source(include_str!("expander.rs")),
            )
    }
}
