//! Port of WinUI-Gallery `Samples/VariableSizedWrapGrid/VariableSizedWrapGridPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{Shape, VariableSizedWrapGrid, WrapGridItem};

use crate::{control_example::ControlExample, resources::named, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| VariableSizedWrapGridPage).into()
}

struct VariableSizedWrapGridPage;

impl Render for VariableSizedWrapGridPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_col().child(
            ControlExample::new(
                "variablesizedwrapgrid-1",
                sample_definition!("VariableSizedWrapGrid/VariablesizedwrapgridControl.txt"),
            )
            .example(
                VariableSizedWrapGrid::new(44.0, 44.0)
                    .w(px(400.0))
                    .maximum_rows_or_columns(3)
                    // A Rectangle without a size fills its cell.
                    .item(WrapGridItem::new(
                        Shape::rectangle().size_full().fill(named("Red")),
                    ))
                    .item(
                        WrapGridItem::new(
                            Shape::rectangle().w_full().h(px(80.0)).fill(named("Blue")),
                        )
                        .row_span(2),
                    )
                    .item(
                        WrapGridItem::new(
                            Shape::rectangle().w(px(80.0)).h_full().fill(named("Green")),
                        )
                        .column_span(2),
                    )
                    .item(
                        WrapGridItem::new(
                            Shape::rectangle()
                                .w(px(80.0))
                                .h(px(80.0))
                                .fill(named("Yellow")),
                        )
                        .column_span(2)
                        .row_span(2),
                    ),
            )
            .source(include_str!("variable_sized_wrap_grid.rs")),
        )
    }
}
