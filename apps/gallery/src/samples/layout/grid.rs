//! Port of WinUI-Gallery `Samples/Grid/GridPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{Grid, GridItem, GridLength, Shape};

use crate::{control_example::ControlExample, resources::named, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| GridPage).into()
}

struct GridPage;

fn rectangle(color: &str) -> Shape {
    Shape::rectangle()
        .w(px(50.0))
        .h(px(50.0))
        .fill(named(color))
}

impl Render for GridPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_col().child(
            ControlExample::new("grid-1", sample_definition!("Grid/3x3GridControl.txt"))
                .example(
                    Grid::new("Control1")
                        .w(px(240.0))
                        .h(px(160.0))
                        .background(named("Gray"))
                        .columns(GridLength::parse_list("50, 50, 50"))
                        .rows(GridLength::parse_list("50, 50, 50"))
                        // ColumnSpacing/RowSpacing bound to sliders whose value is 8.
                        .column_spacing(8.0)
                        .row_spacing(8.0)
                        .item(rectangle("Red"))
                        .item(GridItem::new(rectangle("Blue")).row(1))
                        .item(GridItem::new(rectangle("Green")).column(1))
                        .item(GridItem::new(rectangle("Yellow")).row(1).column(1)),
                )
                .source(include_str!("grid.rs")),
        )
    }
}
