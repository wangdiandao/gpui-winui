//! Gallery story showcasing WinUI 3 date & time controls:
//! `CalendarView`, `CalendarDatePicker`, `DatePicker`, and `TimePicker` (12h & 24h).

use gpui::{
    AccessibleAction, AnyView, App, AppContext as _, Context, InteractiveElement, IntoElement,
    ParentElement as _, Render, Role, SharedString, StatefulInteractiveElement, Styled, Toggled,
    Window, div, px,
};
use gpui_base::LogicalStyledExt as _;
use gpui_winui::{
    CalendarDatePicker, CalendarSelectionMode, CalendarView, ClockIdentifier, ControlColors, Date,
    DatePicker, IconName, Surface, TextBlock, Time, TimePicker, Weekday, current_winui_theme,
};

use crate::{StoryEntry, StoryMeta};

/// Metadata and constructor for the Date & Time story.
pub const ENTRY: StoryEntry = StoryEntry {
    meta: StoryMeta {
        id: "date-time",
        title: "Date & Time",
        category: "Date & Time",
        icon: IconName::Calendar,
        description: "WinUI 3 CalendarView (Month/Year/Decade zoom & blackout dates), CalendarDatePicker, DatePicker, and 12h/24h TimePicker.",
    },
    build: build_view,
};

fn build_view(_window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| DateTimeStory::new()).into()
}

/// Interactive showcase of all four WinUI 3 date & time controls.
pub struct DateTimeStory {
    calendar_multi: bool,
    calendar_dates: Vec<Date>,
    calendar_picker_date: Option<Date>,
    date_picker_date: Option<Date>,
    time_12h: Option<Time>,
    time_24h: Option<Time>,
}

impl DateTimeStory {
    fn new() -> Self {
        Self {
            calendar_multi: false,
            calendar_dates: vec![Date::constant(2026, 4, 15)],
            calendar_picker_date: Some(Date::constant(2026, 5, 20)),
            date_picker_date: Some(Date::constant(2026, 6, 10)),
            time_12h: Some(Time::constant(14, 30, 0, 0)),
            time_24h: Some(Time::constant(9, 15, 0, 0)),
        }
    }
}

impl Render for DateTimeStory {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let multi = self.calendar_multi;

        let mode_colors = if multi {
            ControlColors::accent(&theme, false, false, false)
        } else {
            ControlColors::standard(&theme, false, false, false)
        };
        let mode_hover = if multi {
            ControlColors::accent(&theme, true, false, false)
        } else {
            ControlColors::standard(&theme, true, false, false)
        };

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
                "CalendarDatePicker value: {:04}-{:02}-{:02}",
                d.year(),
                d.month(),
                d.day()
            ),
            None => "CalendarDatePicker value: (none)".to_owned(),
        };

        let dp_summary = match self.date_picker_date {
            Some(d) => format!(
                "DatePicker value: {:04}-{:02}-{:02}",
                d.year(),
                d.month(),
                d.day()
            ),
            None => "DatePicker value: (none)".to_owned(),
        };

        let t12_summary = match self.time_12h {
            Some(t) => format!("12-Hour TimePicker: {:02}:{:02}", t.hour(), t.minute()),
            None => "12-Hour TimePicker: (none)".to_owned(),
        };

        let t24_summary = match self.time_24h {
            Some(t) => format!("24-Hour TimePicker: {:02}:{:02}", t.hour(), t.minute()),
            None => "24-Hour TimePicker: (none)".to_owned(),
        };

        let is_weekend = |d: Date| matches!(d.weekday(), Weekday::Saturday | Weekday::Sunday);

        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .w_full()
            .child(
                Surface::card()
                    .padding(px(16.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .flex_row_dir(cx)
                                    .items_center()
                                    .justify_between()
                                    .gap(px(12.0))
                                    .child(TextBlock::subtitle("CalendarView"))
                                    .child(
                                        div()
                                            .id("dt-multi-toggle")
                                            .role(Role::Button)
                                            .aria_label("Toggle Multiple Date Selection")
                                            .accessibility_id("gallery.date-time.calendar-multi-toggle")
                                            .aria_toggled(if multi {
                                                Toggled::True
                                            } else {
                                                Toggled::False
                                            })
                                            .focusable()
                                            .cursor_pointer()
                                            .h(px(theme.layout.metrics().control_height))
                                            .px(px(12.0))
                                            .rounded(px(4.0))
                                            .bg(mode_colors.background)
                                            .text_color(mode_colors.foreground)
                                            .border(mode_colors.border.stroke_width)
                                            .border_color(mode_colors.border.top)
                                            .hover(move |s| s.bg(mode_hover.background))
                                            .flex()
                                            .items_center()
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.calendar_multi = !this.calendar_multi;
                                                if !this.calendar_multi
                                                    && this.calendar_dates.len() > 1
                                                {
                                                    this.calendar_dates.truncate(1);
                                                }
                                                cx.notify();
                                                window.refresh();
                                            }))
                                            .on_a11y_action(AccessibleAction::Click, {
                                                let entity = cx.entity().downgrade();
                                                move |_, window, cx| {
                                                    let _ = entity.update(cx, |this, cx| {
                                                        this.calendar_multi = !this.calendar_multi;
                                                        if !this.calendar_multi
                                                            && this.calendar_dates.len() > 1
                                                        {
                                                            this.calendar_dates.truncate(1);
                                                        }
                                                        cx.notify();
                                                    });
                                                    window.refresh();
                                                }
                                            })
                                            .child(if multi {
                                                "Selection: Multiple"
                                            } else {
                                                "Selection: Single"
                                            }),
                                    ),
                            )
                            .child(TextBlock::caption(
                                "Click the month header to zoom out to Year / Decade views. Weekends are blacked out.",
                            ))
                            .child(
                                div()
                                    .flex_row_dir(cx)
                                    .flex_wrap()
                                    .items_start()
                                    .gap(px(20.0))
                                    .child(
                                        CalendarView::new("dt-calendar-view")
                                            .selection_mode(if multi {
                                                CalendarSelectionMode::Multiple
                                            } else {
                                                CalendarSelectionMode::Single
                                            })
                                            .selected_dates(self.calendar_dates.clone())
                                            .display_date(Date::constant(2026, 4, 15))
                                            .today(Date::constant(2026, 4, 10))
                                            .is_date_blackout(is_weekend)
                                            .accessibility_label("Showcase CalendarView")
                                            .accessibility_id("gallery.date-time.calendar-view")
                                            .on_selected_dates_change(cx.listener(
                                                |this, dates: &[Date], _, cx| {
                                                    this.calendar_dates = dates.to_vec();
                                                    cx.notify();
                                                },
                                            )),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(px(6.0))
                                            .child(TextBlock::body_strong("Live Selection"))
                                            .child(TextBlock::body(cal_summary)),
                                    ),
                            ),
                    ),
            )
            .child(
                Surface::card()
                    .padding(px(16.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child(TextBlock::subtitle("CalendarDatePicker & DatePicker"))
                            .child(
                                div()
                                    .flex_row_dir(cx)
                                    .flex_wrap()
                                    .items_start()
                                    .gap(px(24.0))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(px(6.0))
                                            .child(
                                                CalendarDatePicker::new("dt-calendar-date-picker")
                                                    .header("Arrival date")
                                                    .placeholder("Pick an arrival date")
                                                    .date(self.calendar_picker_date)
                                                    .today(Date::constant(2026, 5, 1))
                                                    .accessibility_label("Arrival Calendar Date Picker")
                                                    .accessibility_id(
                                                        "gallery.date-time.calendar-date-picker",
                                                    )
                                                    .on_change(cx.listener(|this, date: &Date, _, cx| {
                                                        this.calendar_picker_date = Some(*date);
                                                        cx.notify();
                                                    })),
                                            )
                                            .child(TextBlock::caption(cdp_summary)),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(px(6.0))
                                            .child(
                                                DatePicker::new("dt-date-picker")
                                                    .header("Release date")
                                                    .date(self.date_picker_date)
                                                    .min_year(2020)
                                                    .max_year(2035)
                                                    .accessibility_label("Release Date Picker")
                                                    .accessibility_id(
                                                        "gallery.date-time.date-picker",
                                                    )
                                                    .on_change(cx.listener(|this, date: &Date, _, cx| {
                                                        this.date_picker_date = Some(*date);
                                                        cx.notify();
                                                    })),
                                            )
                                            .child(TextBlock::caption(dp_summary)),
                                    ),
                            ),
                    ),
            )
            .child(
                Surface::card()
                    .padding(px(16.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child(TextBlock::subtitle("TimePicker (12-Hour & 24-Hour)"))
                            .child(
                                div()
                                    .flex_row_dir(cx)
                                    .flex_wrap()
                                    .items_start()
                                    .gap(px(24.0))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(px(6.0))
                                            .child(
                                                TimePicker::new("dt-time-12h")
                                                    .header("Meeting time (12h, 15m step)")
                                                    .clock_identifier(ClockIdentifier::TwelveHour)
                                                    .minute_increment(15)
                                                    .time(self.time_12h)
                                                    .accessibility_label("12-Hour Time Picker")
                                                    .accessibility_id(
                                                        "gallery.date-time.time-picker-12h",
                                                    )
                                                    .on_change(cx.listener(|this, time: &Time, _, cx| {
                                                        this.time_12h = Some(*time);
                                                        cx.notify();
                                                    })),
                                            )
                                            .child(TextBlock::caption(t12_summary)),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(px(6.0))
                                            .child(
                                                TimePicker::new("dt-time-24h")
                                                    .header("Deployment window (24h, 5m step)")
                                                    .clock_identifier(
                                                        ClockIdentifier::TwentyFourHour,
                                                    )
                                                    .minute_increment(5)
                                                    .time(self.time_24h)
                                                    .accessibility_label("24-Hour Time Picker")
                                                    .accessibility_id(
                                                        "gallery.date-time.time-picker-24h",
                                                    )
                                                    .on_change(cx.listener(|this, time: &Time, _, cx| {
                                                        this.time_24h = Some(*time);
                                                        cx.notify();
                                                    })),
                                            )
                                            .child(TextBlock::caption(t24_summary)),
                                    ),
                            ),
                    ),
            )
    }
}
