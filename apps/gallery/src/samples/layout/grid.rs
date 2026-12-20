//! Port of WinUI-Gallery `Samples/Grid/GridPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window,
    div, px,
};
use gpui_winui::{Grid, GridItem, GridLength, Shape, Slider, SnapsTo};

use crate::{control_example::ControlExample, resources::named, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    // ColumnSpacingSlider and RowSpacingSlider Value="8"; ColumnSlider and RowSlider 0.
    cx.new(|_| GridPage {
        column_spacing: 8.0,
        row_spacing: 8.0,
        column: 0.0,
        row: 0.0,
    })
    .into()
}

struct GridPage {
    column_spacing: f64,
    row_spacing: f64,
    column: f64,
    row: f64,
}

fn rectangle(color: &str) -> Shape {
    Shape::rectangle()
        .w(px(50.0))
        .h(px(50.0))
        .fill(named(color))
}

/// A `SnapsTo="Ticks"` slider with `StepFrequency` and `TickFrequency` 1.
fn slider(
    page: &Entity<GridPage>,
    id: &'static str,
    maximum: f64,
    value: f64,
    set: fn(&mut GridPage, f64),
) -> Slider {
    let page = page.clone();
    Slider::new(id)
        .range(0.0, maximum)
        .snaps_to(SnapsTo::Ticks)
        .step_frequency(1.0)
        .tick_frequency(1.0)
        .value(value)
        .on_change(move |value, _, cx| {
            page.update(cx, |page, cx| {
                set(page, value);
                cx.notify();
            })
        })
}

/// `Height="100"` `VerticalAlignment="Top"` `IsDirectionReversed="True"` vertical
/// slider with a header `TextBlock Margin="0,0,0,10"`.
fn vertical(slider: Slider, header: &'static str) -> Slider {
    slider
        .vertical(true)
        .direction_reversed(true)
        .h(px(100.0))
        .header(div().mb(px(10.0)).child(header).into_any_element())
}

impl Render for GridPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let options = Grid::new("GridOptions")
            .columns(GridLength::parse_list("Auto,Auto"))
            .rows(GridLength::parse_list("Auto,Auto,Auto,Auto"))
            .column_spacing(12.0)
            .row_spacing(12.0)
            .item(GridItem::new(div().child("Grid")))
            .item(
                GridItem::new(
                    div().ml(px(16.0)).child(
                        slider(
                            &entity,
                            "ColumnSpacingSlider",
                            16.0,
                            self.column_spacing,
                            |page, value| page.column_spacing = value,
                        )
                        .header("ColumnSpacing"),
                    ),
                )
                .row(1),
            )
            .item(
                GridItem::new(vertical(
                    slider(
                        &entity,
                        "RowSpacingSlider",
                        16.0,
                        self.row_spacing,
                        |page, value| page.row_spacing = value,
                    ),
                    "RowSpacing",
                ))
                .row(1)
                .column(1),
            )
            .item(GridItem::new(div().child("Red block")).row(2))
            .item(
                GridItem::new(
                    div().ml(px(16.0)).child(
                        slider(&entity, "ColumnSlider", 2.0, self.column, |page, value| {
                            page.column = value
                        })
                        .header("Grid.Column"),
                    ),
                )
                .row(3),
            )
            .item(
                GridItem::new(vertical(
                    slider(&entity, "RowSlider", 2.0, self.row, |page, value| {
                        page.row = value
                    }),
                    "Grid.Row",
                ))
                .row(3)
                .column(1),
            );
        div().flex().flex_col().child(
            ControlExample::new("grid-1", sample_definition!("Grid/3x3GridControl.txt"))
                .example(
                    // `Control1` keeps the default `VerticalAlignment="Stretch"`, so its
                    // fixed `Height="160"` is centered in the taller example area.
                    div().flex_1().flex().flex_col().justify_center().child(
                        Grid::new("Control1")
                            .w(px(240.0))
                            .h(px(160.0))
                            .background(named("Gray"))
                            .columns(GridLength::parse_list("50, 50, 50"))
                            .rows(GridLength::parse_list("50, 50, 50"))
                            // ColumnSpacing/RowSpacing are bound to (x:Int32) slider values.
                            .column_spacing(self.column_spacing as i32 as f32)
                            .row_spacing(self.row_spacing as i32 as f32)
                            .item(
                                GridItem::new(rectangle("Red"))
                                    .row(self.row as usize)
                                    .column(self.column as usize),
                            )
                            .item(GridItem::new(rectangle("Blue")).row(1))
                            .item(GridItem::new(rectangle("Green")).column(1))
                            .item(GridItem::new(rectangle("Yellow")).row(1).column(1)),
                    ),
                )
                .options(options)
                .source(include_str!("grid.rs")),
        )
    }
}
