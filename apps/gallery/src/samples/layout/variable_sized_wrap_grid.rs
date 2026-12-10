//! Port of WinUI-Gallery `Samples/VariableSizedWrapGrid/VariableSizedWrapGridPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{Orientation, RadioButtons, Shape, VariableSizedWrapGrid, WrapGridItem};

use crate::{control_example::ControlExample, resources::named, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    // OrientationGroup: "Vertical" is checked.
    cx.new(|_| VariableSizedWrapGridPage { horizontal: false })
        .into()
}

struct VariableSizedWrapGridPage {
    horizontal: bool,
}

impl Render for VariableSizedWrapGridPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        div().flex().flex_col().child(
            ControlExample::new(
                "variablesizedwrapgrid-1",
                sample_definition!("VariableSizedWrapGrid/VariablesizedwrapgridControl.txt"),
            )
            .example(
                VariableSizedWrapGrid::new(44.0, 44.0)
                    .w(px(400.0))
                    .maximum_rows_or_columns(3)
                    // OrientationGroup_SelectionChanged.
                    .orientation(if self.horizontal {
                        Orientation::Horizontal
                    } else {
                        Orientation::Vertical
                    })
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
            .options(
                RadioButtons::new("OrientationGroup")
                    .header("Orientation")
                    .items(["Horizontal", "Vertical"])
                    .selected_index(Some(usize::from(!self.horizontal)))
                    .on_change(move |index, _, cx| {
                        entity.update(cx, |page, cx| {
                            page.horizontal = index == 0;
                            cx.notify();
                        })
                    }),
            )
            .source(include_str!("variable_sized_wrap_grid.rs")),
        )
    }
}
