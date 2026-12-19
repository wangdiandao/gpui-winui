//! Port of WinUI-Gallery `Samples/CalendarDatePicker/CalendarDatePickerPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div,
};
use gpui_winui::CalendarDatePicker;

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| CalendarDatePickerPage).into()
}

struct CalendarDatePickerPage;

impl Render for CalendarDatePickerPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_col().child(
            ControlExample::new(
                "Example1",
                sample_definition!(
                    "CalendarDatePicker/CalendardatepickerHeaderPlaceholderText.txt"
                ),
            )
            .example(
                CalendarDatePicker::new("CalendarDatePicker1")
                    .header("Calendar")
                    .placeholder("Pick a date"),
            )
            .source(include_str!("calendar_date_picker.rs")),
        )
    }
}
