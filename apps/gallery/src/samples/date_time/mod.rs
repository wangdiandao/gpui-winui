//! "Date & time" sample pages.

use super::PageFn;

mod calendar_date_picker;
mod calendar_view;
mod date_picker;
mod time_picker;

/// Pages in this group.
pub const PAGES: &[(&str, PageFn)] = &[
    ("CalendarDatePicker", calendar_date_picker::page),
    ("CalendarView", calendar_view::page),
    ("DatePicker", date_picker::page),
    ("TimePicker", time_picker::page),
];
