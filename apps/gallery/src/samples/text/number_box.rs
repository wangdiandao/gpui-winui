//! Port of WinUI-Gallery `Samples/NumberBox/NumberBoxPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div,
};
use gpui_winui::{DecimalFormatter, NumberBox, RadioButtons, SpinButtonPlacement};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| NumberBoxPage {
        // SpinButtonPlacementGroup SelectedIndex="0" selects Inline when loaded.
        placement: SpinButtonPlacement::Inline,
    })
    .into()
}

struct NumberBoxPage {
    placement: SpinButtonPlacement,
}

impl Render for NumberBoxPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "NumberBoxExpressions",
                    sample_definition!("NumberBox/NumberboxEvaluatesExpressions.txt"),
                )
                .example(
                    NumberBox::new("expression")
                        .accepts_expression(true)
                        .header("Enter an expression:")
                        .placeholder("1 + 2^2")
                        .value(f64::NAN),
                )
                .source(include_str!("number_box.rs")),
            )
            .child(
                ControlExample::new(
                    "NumberBoxSpinButton",
                    sample_definition!("NumberBox/NumberboxSpinButton.txt"),
                )
                .example(
                    NumberBox::new("NumberBoxSpinButtonPlacementExample")
                        .accessibility_label("NumberBox with spin button")
                        .header("Enter an integer:")
                        .large_change(100.0)
                        .small_change(10.0)
                        .spin_button_placement(self.placement)
                        .value(10.0),
                )
                .options(
                    RadioButtons::new("SpinButtonPlacementGroup")
                        .header("SpinButton placement")
                        .items(["Inline", "Compact"])
                        .selected_index(Some(usize::from(
                            self.placement == SpinButtonPlacement::Compact,
                        )))
                        .on_change(move |index, _, cx| {
                            // SpinButtonPlacementGroup_SelectionChanged.
                            entity.update(cx, |page, cx| {
                                page.placement = if index == 1 {
                                    SpinButtonPlacement::Compact
                                } else {
                                    SpinButtonPlacement::Inline
                                };
                                cx.notify();
                            })
                        }),
                ),
            )
            .child(
                ControlExample::new(
                    "NumberBoxFormatted",
                    sample_definition!("NumberBox/FormattedNumberboxRoundsNearest.txt"),
                )
                .example(
                    NumberBox::new("FormattedNumberBox")
                        .header("Enter a dollar amount:")
                        .placeholder("0.00")
                        // SetNumberBoxNumberFormatter: IntegerDigits 1, FractionDigits 2,
                        // IncrementNumberRounder Increment 0.25, RoundHalfUp.
                        .number_formatter(DecimalFormatter {
                            integer_digits: 1,
                            fraction_digits: 2,
                            increment: Some(0.25),
                        }),
                ),
            )
    }
}
