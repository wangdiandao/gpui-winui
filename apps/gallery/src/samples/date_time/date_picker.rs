//! Port of WinUI-Gallery `Samples/DatePicker/DatePickerPage.xaml(.cs)`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div,
};
use gpui_winui::{Date, DatePicker};

use crate::{
    control_example::{ControlExample, horizontal_stack},
    sample_definition,
};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    // `OnNavigatedTo`: the date is two months from now.
    let today = Date::today();
    cx.new(|_| DatePickerPage {
        date2: Some(today.add_months(2)),
    })
    .into()
}

struct DatePickerPage {
    date2: Option<Date>,
}

impl Render for DatePickerPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = cx.entity();
        let today = Date::today();
        let control2 = DatePicker::new("Control2")
            .day_format("{day.integer} ({dayofweek.abbreviated})")
            .year_visible(false)
            .selected_date(self.date2)
            // `MinYear` is this year and `MaxYear` five years from now.
            .min_year(today)
            .max_year(today.add_years(5))
            .on_selected_date_changed(move |date, _, cx| {
                page.update(cx, |page, cx| {
                    page.date2 = date;
                    cx.notify();
                })
            });
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "Example1",
                    sample_definition!("DatePicker/SimpleDatepickerHeader.txt"),
                )
                .example(DatePicker::new("DatePicker1").header("Pick a date"))
                .source(include_str!("date_picker.rs")),
            )
            .child(
                ControlExample::new(
                    "Example2",
                    sample_definition!("DatePicker/DatepickerDayFormattedYear.txt"),
                )
                // `Control2Output` (`BodyTextBlockStyle`) is never written to.
                .example(horizontal_stack().child(control2).child(div())),
            )
    }
}
