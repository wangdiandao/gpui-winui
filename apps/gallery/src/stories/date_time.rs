//! Interactive Gallery story showcasing WinUI 3 Date & Time controls wrapped in
//! [`ControlExample`] cards: `CalendarView` (keyboard nav & zoom), `CalendarDatePicker`,
//! `DatePicker`, and `TimePicker` (12h & 24h).

use gpui::{
    AnyView, App, AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString,
    Window, px,
};
use gpui_winui::{
    CalendarDatePicker, CalendarSelectionMode, CalendarView, ClockIdentifier, Date, DatePicker,
    IconName, StackPanel, TextBlock, Time, TimePicker, Weekday, WrapPanel,
};

use crate::{
    ControlExample, StoryEntry, StoryMeta,
    stories::helpers::{
        density_scope, option_checkbox, option_choice_button, option_choice_group, story_examples,
    },
};

/// Metadata and constructor for the Date & Time story.
pub const ENTRY: StoryEntry = StoryEntry {
    meta: StoryMeta {
        id: "date-time",
        title: "Date & Time",
        category: "Date & Time",
        icon: IconName::Calendar,
        description: "WinUI 3 CalendarView (Month/Year/Decade zoom, keyboard nav & blackout dates), CalendarDatePicker, DatePicker, and 12h/24h TimePicker.",
    },
    build: build_view,
};

fn build_view(window: &mut Window, cx: &mut App) -> AnyView {
    build_for_control(None, window, cx)
}

pub(crate) fn build_for_control(
    focus_control: Option<&'static str>,
    _window: &mut Window,
    cx: &mut App,
) -> AnyView {
    cx.new(|_| DateTimeStory::new(focus_control)).into()
}

/// Interactive showcase of all four WinUI 3 date & time controls.
pub struct DateTimeStory {
    focus_control: Option<&'static str>,
    calendar_multi: bool,
    calendar_blackout_weekends: bool,
    calendar_dates: Vec<Date>,
    calendar_picker_date: Option<Date>,
    date_picker_date: Option<Date>,
    date_pickers_disabled: bool,
    date_pickers_compact: bool,
    time_value: Option<Time>,
    time_clock: ClockIdentifier,
    time_increment: u8,
    time_disabled: bool,
}

impl DateTimeStory {
    fn new(focus_control: Option<&'static str>) -> Self {
        Self {
            focus_control,
            calendar_multi: false,
            calendar_blackout_weekends: true,
            calendar_dates: vec![Date::constant(2026, 4, 15)],
            calendar_picker_date: Some(Date::constant(2026, 5, 20)),
            date_picker_date: Some(Date::constant(2026, 6, 10)),
            date_pickers_disabled: false,
            date_pickers_compact: false,
            time_value: Some(Time::constant(14, 30, 0, 0)),
            time_clock: ClockIdentifier::TwelveHour,
            time_increment: 15,
            time_disabled: false,
        }
    }
}

impl Render for DateTimeStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity().clone();
        let blackout_weekends = self.calendar_blackout_weekends;

        let cal_summary: SharedString = if self.calendar_dates.is_empty() {
            SharedString::new_static("Selected: (none)")
        } else {
            let formatted: Vec<String> = self
                .calendar_dates
                .iter()
                .map(|d| format!("{:04}-{:02}-{:02}", d.year(), d.month(), d.day()))
                .collect();
            SharedString::from(format!("Selected: {}", formatted.join(", ")))
        };

        let cdp_summary = match self.calendar_picker_date {
            Some(d) => format!(
                "Arrival date: {:04}-{:02}-{:02}",
                d.year(),
                d.month(),
                d.day()
            ),
            None => "Arrival date: (none)".to_owned(),
        };
        let dp_summary = match self.date_picker_date {
            Some(d) => format!(
                "Release date: {:04}-{:02}-{:02}",
                d.year(),
                d.month(),
                d.day()
            ),
            None => "Release date: (none)".to_owned(),
        };
        let time_summary = match self.time_value {
            Some(t) => format!(
                "Selected time ({:?}, {}m step): {:02}:{:02}",
                self.time_clock,
                self.time_increment,
                t.hour(),
                t.minute()
            ),
            None => "Selected time: (none)".to_owned(),
        };

        // 1. CalendarView
        let calendar_example = ControlExample::new("ex-calendar-view", "CalendarView (Keyboard Nav & Zoom)")
            .description("Month/Year/Decade interactive calendar grid with arrow-key/Home/End/PageUp/PageDown navigation and blackout dates.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/calendar-view")
            .source_code(
                "CalendarView::new(\"cal\")\n\
                 \x20   .selection_mode(CalendarSelectionMode::Single)\n\
                 \x20   .selected_dates(dates)\n\
                 \x20   .is_date_blackout(|d| matches!(d.weekday(), Weekday::Saturday | Weekday::Sunday));",
            )
            .preview(
                StackPanel::vertical()
                    .spacing(px(10.0))
                    .child(
                        CalendarView::new("dt-calendar-view")
                            .selection_mode(if self.calendar_multi {
                                CalendarSelectionMode::Multiple
                            } else {
                                CalendarSelectionMode::Single
                            })
                            .selected_dates(self.calendar_dates.clone())
                            .display_date(Date::constant(2026, 4, 15))
                            .today(Date::constant(2026, 4, 10))
                            .is_date_blackout(move |d| {
                                blackout_weekends
                                    && matches!(d.weekday(), Weekday::Saturday | Weekday::Sunday)
                            })
                            .accessibility_label("Showcase CalendarView")
                            .accessibility_id("gallery.date-time.calendar-view")
                            .on_selected_dates_change(cx.listener(|this, dates: &[Date], _, cx| {
                                this.calendar_dates = dates.to_vec();
                                cx.notify();
                            })),
                    )
                    .child(TextBlock::caption(cal_summary)),
            )
            .option(option_checkbox(
                "opt-cal-multi",
                "gallery.date-time.opt.multi",
                "Multiple selection",
                self.calendar_multi,
                {
                    let entity = entity.clone();
                    move |checked, _, cx| {
                        entity.update(cx, |this, cx| {
                            this.calendar_multi = checked;
                            if !checked && this.calendar_dates.len() > 1 {
                                this.calendar_dates.truncate(1);
                            }
                            cx.notify();
                        });
                    }
                },
            ))
            .option(option_checkbox(
                "opt-cal-blackout",
                "gallery.date-time.opt.blackout",
                "Blackout weekends",
                self.calendar_blackout_weekends,
                {
                    let entity = entity.clone();
                    move |checked, _, cx| {
                        entity.update(cx, |this, cx| {
                            this.calendar_blackout_weekends = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        // 2. CalendarDatePicker & DatePicker
        let date_pickers_example = ControlExample::new(
            "ex-date-pickers",
            "CalendarDatePicker & DatePicker",
        )
        .description("Compact anchored CalendarView flyout picker paired with a 3-part Month/Day/Year DatePicker.")
        .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/date-picker")
        .source_code(
            "CalendarDatePicker::new(\"arrival\")\n\
             \x20   .header(\"Arrival date\")\n\
             \x20   .date(date);\n\n\
             DatePicker::new(\"release\")\n\
             \x20   .header(\"Release date\")\n\
             \x20   .min_year(2020).max_year(2035);",
        )
        .preview(density_scope(
            self.date_pickers_compact,
            StackPanel::vertical()
                .spacing(px(12.0))
                .child(
                    WrapPanel::new()
                        .horizontal_spacing(px(20.0))
                        .vertical_spacing(px(12.0))
                        .child(
                            CalendarDatePicker::new("dt-calendar-date-picker")
                                .header("Arrival date")
                                .placeholder("Pick an arrival date")
                                .date(self.calendar_picker_date)
                                .today(Date::constant(2026, 5, 1))
                                .disabled(self.date_pickers_disabled)
                                .accessibility_label("Arrival Calendar Date Picker")
                                .accessibility_id("gallery.date-time.calendar-date-picker")
                                .on_change(cx.listener(|this, date: &Date, _, cx| {
                                    this.calendar_picker_date = Some(*date);
                                    cx.notify();
                                })),
                        )
                        .child(
                            DatePicker::new("dt-date-picker")
                                .header("Release date")
                                .date(self.date_picker_date)
                                .min_year(2020)
                                .max_year(2035)
                                .disabled(self.date_pickers_disabled)
                                .accessibility_label("Release Date Picker")
                                .accessibility_id("gallery.date-time.date-picker")
                                .on_change(cx.listener(|this, date: &Date, _, cx| {
                                    this.date_picker_date = Some(*date);
                                    cx.notify();
                                })),
                        ),
                )
                .child(TextBlock::caption(format!("{cdp_summary} · {dp_summary}"))),
        ))
        .option(option_checkbox(
            "opt-dp-disabled",
            "gallery.date-time.opt.dp-disabled",
            "Disable pickers",
            self.date_pickers_disabled,
            {
                let entity = entity.clone();
                move |checked, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.date_pickers_disabled = checked;
                        cx.notify();
                    });
                }
            },
        ))
        .option(option_checkbox(
            "opt-dp-compact",
            "gallery.date-time.opt.dp-compact",
            "Compact density",
            self.date_pickers_compact,
            {
                let entity = entity.clone();
                move |checked, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.date_pickers_compact = checked;
                        cx.notify();
                    });
                }
            },
        ));

        // 3. TimePicker
        let time_example = ControlExample::new("ex-time-picker", "TimePicker (12-Hour & 24-Hour)")
            .description("Clock selector switching live between 12-hour AM/PM and 24-hour formats with configurable minute increments.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/time-picker")
            .source_code(
                "TimePicker::new(\"meeting\")\n\
                 \x20   .header(\"Meeting time\")\n\
                 \x20   .clock_identifier(ClockIdentifier::TwelveHour)\n\
                 \x20   .minute_increment(15)\n\
                 \x20   .time(time);",
            )
            .preview(
                StackPanel::vertical()
                    .spacing(px(10.0))
                    .child(
                        TimePicker::new("dt-time-picker")
                            .header("Meeting time")
                            .clock_identifier(self.time_clock)
                            .minute_increment(self.time_increment)
                            .time(self.time_value)
                            .disabled(self.time_disabled)
                            .accessibility_label("Showcase Time Picker")
                            .accessibility_id("gallery.date-time.time-picker")
                            .on_change(cx.listener(|this, time: &Time, _, cx| {
                                this.time_value = Some(*time);
                                cx.notify();
                            })),
                    )
                    .child(TextBlock::caption(time_summary)),
            )
            .option(option_choice_group(
                "ClockIdentifier",
                [
                    ("12-Hour", ClockIdentifier::TwelveHour, "12h"),
                    ("24-Hour", ClockIdentifier::TwentyFourHour, "24h"),
                ]
                .into_iter()
                .map(|(label, clock, slug)| {
                    let entity = entity.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-time-clock-{slug}")),
                        format!("gallery.date-time.opt.clock-{slug}"),
                        label,
                        self.time_clock == clock,
                        move |_, cx| {
                            entity.update(cx, |this, cx| {
                                this.time_clock = clock;
                                cx.notify();
                            });
                        },
                    )
                }),
            ))
            .option(option_choice_group(
                "MinuteIncrement",
                [1u8, 5, 15, 30].into_iter().map(|step| {
                    let entity = entity.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-time-step-{step}")),
                        format!("gallery.date-time.opt.step-{step}"),
                        format!("{step}m"),
                        self.time_increment == step,
                        move |_, cx| {
                            entity.update(cx, |this, cx| {
                                this.time_increment = step;
                                cx.notify();
                            });
                        },
                    )
                }),
            ))
            .option(option_checkbox(
                "opt-time-disabled",
                "gallery.date-time.opt.time-disabled",
                "Disable TimePicker",
                self.time_disabled,
                {
                    let entity = entity.clone();
                    move |checked, _, cx| {
                        entity.update(cx, |this, cx| {
                            this.time_disabled = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        story_examples(
            self.focus_control,
            vec![
                (&["calendar-view"], calendar_example),
                (
                    &["calendar-date-picker", "date-picker"],
                    date_pickers_example,
                ),
                (&["time-picker"], time_example),
            ],
        )
    }
}
