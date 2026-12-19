//! Port of WinUI-Gallery `Samples/TimePicker/TimePickerPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{ClockIdentifier, Time, TimePicker};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    // `SelectedTime="{x:Bind sys:DateTime.Now.TimeOfDay}"`.
    let now = Time::now();
    cx.new(|_| TimePickerPage {
        twelve: Some(now),
        twenty_four: Some(now),
    })
    .into()
}

struct TimePickerPage {
    twelve: Option<Time>,
    twenty_four: Option<Time>,
}

impl Render for TimePickerPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let twelve = cx.entity();
        let twenty_four = cx.entity();
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "Example1",
                    sample_definition!("TimePicker/SimpleTimepicker.txt"),
                )
                .example(TimePicker::new("TimePicker1"))
                .source(include_str!("time_picker.rs")),
            )
            .child(
                ControlExample::new(
                    "Example2",
                    sample_definition!("TimePicker/TimepickerHeaderMinuteIncrements.txt"),
                )
                .example(
                    TimePicker::new("TimePicker2")
                        .header("Arrival time")
                        .minute_increment(15),
                ),
            )
            .child(
                ControlExample::new(
                    "Example3",
                    sample_definition!("TimePicker/TimepickerClockIdentifiers.txt"),
                )
                // `StackPanel Spacing="8"`.
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .child(
                            TimePicker::new("TimePicker12")
                                .clock_identifier(ClockIdentifier::TwelveHour)
                                .header("12-hour clock")
                                .selected_time(self.twelve)
                                .on_selected_time_changed(move |time, _, cx| {
                                    twelve.update(cx, |page, cx| {
                                        page.twelve = time;
                                        cx.notify();
                                    })
                                }),
                        )
                        .child(
                            TimePicker::new("TimePicker24")
                                .clock_identifier(ClockIdentifier::TwentyFourHour)
                                .header("24-hour clock")
                                .selected_time(self.twenty_four)
                                .on_selected_time_changed(move |time, _, cx| {
                                    twenty_four.update(cx, |page, cx| {
                                        page.twenty_four = time;
                                        cx.notify();
                                    })
                                }),
                        ),
                ),
            )
    }
}
