//! Gregorian dates and times of day, and the `DateTimeFormatter` patterns the
//! date and time controls use.
//!
//! WinUI computes dates with `Windows.Globalization.Calendar` and formats them with
//! `Windows.Globalization.DateTimeFormatting.DateTimeFormatter`. These types cover
//! the `GregorianCalendar` and the patterns that `CalendarView`, `CalendarDatePicker`,
//! `DatePicker`, and `TimePicker` pass to the formatter, with the strings the
//! formatter produces for the `en-US` language.

use std::fmt;

/// `{month.full}`.
const MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// `{dayofweek.full}`, Sunday first.
const DAY_NAMES: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

/// A day of the week.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DayOfWeek {
    /// Sunday (the `en-US` first day of the week).
    #[default]
    Sunday,
    /// Monday.
    Monday,
    /// Tuesday.
    Tuesday,
    /// Wednesday.
    Wednesday,
    /// Thursday.
    Thursday,
    /// Friday.
    Friday,
    /// Saturday.
    Saturday,
}

impl DayOfWeek {
    const ALL: [Self; 7] = [
        Self::Sunday,
        Self::Monday,
        Self::Tuesday,
        Self::Wednesday,
        Self::Thursday,
        Self::Friday,
        Self::Saturday,
    ];

    /// The day `index` days after Sunday (modulo 7).
    pub fn from_index(index: i64) -> Self {
        Self::ALL[index.rem_euclid(7) as usize]
    }

    /// Days after Sunday, 0 to 6.
    pub fn index(self) -> usize {
        self as usize
    }

    /// `{dayofweek.full}`.
    pub fn full_name(self) -> &'static str {
        DAY_NAMES[self.index()]
    }

    /// `{dayofweek.abbreviated}`: "Sun".
    pub fn abbreviated_name(self) -> &'static str {
        &DAY_NAMES[self.index()][..3]
    }

    /// `Calendar.DayOfWeekAsString(1)`, the shortest name `CalendarView` shows
    /// above its columns: "Su".
    pub fn shortest_name(self) -> &'static str {
        &DAY_NAMES[self.index()][..2]
    }
}

/// The days from 1970-01-01 to the limits of [`Date`], a little short of the years an
/// `i32` holds.
const MAX_DAYS: i64 = 784_000_000_000;

/// A date in the Gregorian calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: i32,
    month: u32,
    day: u32,
}

/// Whether `year` is a Gregorian leap year.
pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// The number of days in `month` (1 to 12) of `year`.
pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        2 if is_leap_year(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Date {
    /// The date `year`-`month`-`day`, or `None` when it does not exist.
    pub fn new(year: i32, month: u32, day: u32) -> Option<Self> {
        ((1..=12).contains(&month) && (1..=days_in_month(year, month)).contains(&day))
            .then_some(Self { year, month, day })
    }

    /// The date `year`-`month`-`day`, with the month and day clamped into range.
    pub fn clamped(year: i32, month: u32, day: u32) -> Self {
        let month = month.clamp(1, 12);
        Self {
            year,
            month,
            day: day.clamp(1, days_in_month(year, month)),
        }
    }

    /// Today in the local time zone (`Calendar.SetToNow`).
    pub fn today() -> Self {
        let now = gpui_winui_core::local_time();
        Self::clamped(now.year, now.month, now.day)
    }

    /// The year.
    pub fn year(self) -> i32 {
        self.year
    }

    /// The month, 1 to 12.
    pub fn month(self) -> u32 {
        self.month
    }

    /// The day of the month, from 1.
    pub fn day(self) -> u32 {
        self.day
    }

    /// Days since 1970-01-01 (Howard Hinnant's `days_from_civil`).
    pub fn to_days(self) -> i64 {
        let year = i64::from(self.year) - i64::from(self.month <= 2);
        let era = year.div_euclid(400);
        let yoe = year.rem_euclid(400);
        let month = i64::from(self.month);
        let mp = if month > 2 { month - 3 } else { month + 9 };
        let doy = (153 * mp + 2) / 5 + i64::from(self.day) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// The date `days` after 1970-01-01 (`civil_from_days`), within the years an `i32`
    /// holds.
    pub fn from_days(days: i64) -> Self {
        let z = days.clamp(-MAX_DAYS, MAX_DAYS) + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        let year = (yoe + era * 400 + i64::from(month <= 2)) as i32;
        Self { year, month, day }
    }

    /// The day of the week.
    pub fn day_of_week(self) -> DayOfWeek {
        // 1970-01-01 was a Thursday.
        DayOfWeek::from_index(self.to_days() + 4)
    }

    /// `Calendar.AddDays`.
    pub fn add_days(self, days: i64) -> Self {
        Self::from_days(self.to_days().saturating_add(days))
    }

    /// `Calendar.AddMonths`: the day is clamped to the length of the new month.
    pub fn add_months(self, months: i64) -> Self {
        let index = self.month_index().saturating_add(months);
        let year = index
            .div_euclid(12)
            .clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
        let month = index.rem_euclid(12) as u32 + 1;
        Self::clamped(year, month, self.day)
    }

    /// `Calendar.AddYears`: February 29 becomes February 28 in a common year.
    pub fn add_years(self, years: i32) -> Self {
        Self::clamped(self.year.saturating_add(years), self.month, self.day)
    }

    /// The first day of the month.
    pub fn first_of_month(self) -> Self {
        Self { day: 1, ..self }
    }

    /// The last day of the month.
    pub fn last_of_month(self) -> Self {
        Self {
            day: days_in_month(self.year, self.month),
            ..self
        }
    }

    /// Months since January of year 0, for comparing months.
    pub(crate) fn month_index(self) -> i64 {
        i64::from(self.year) * 12 + i64::from(self.month) - 1
    }

    /// `{month.full}`.
    pub fn month_name(self) -> &'static str {
        MONTH_NAMES[self.month as usize - 1]
    }

    /// `{month.abbreviated}`: "Dec".
    pub fn month_abbreviation(self) -> &'static str {
        &MONTH_NAMES[self.month as usize - 1][..3]
    }

    /// The `shortdate` pattern: `{month.integer}/{day.integer}/{year.full}`.
    pub fn short_date(self) -> String {
        format!("{}/{}/{}", self.month, self.day, self.year)
    }

    /// Formats the date with a `DateTimeFormatter` pattern such as
    /// `{day.integer} ({dayofweek.abbreviated})`. Unknown fields are copied as written.
    pub fn format(self, pattern: &str) -> String {
        format_pattern(pattern, |field| match field {
            "day.integer" | "day.integer(1)" => Some(self.day.to_string()),
            "day.integer(2)" => Some(format!("{:02}", self.day)),
            "dayofweek.full" => Some(self.day_of_week().full_name().into()),
            "dayofweek.abbreviated" | "dayofweek.abbreviated(3)" => {
                Some(self.day_of_week().abbreviated_name().into())
            }
            "month.full" => Some(self.month_name().into()),
            "month.abbreviated" | "month.abbreviated(3)" => Some(self.month_abbreviation().into()),
            "month.integer" | "month.integer(1)" => Some(self.month.to_string()),
            "month.integer(2)" => Some(format!("{:02}", self.month)),
            "year.full" => Some(self.year.to_string()),
            "year.abbreviated" | "year.abbreviated(2)" => {
                Some(format!("{:02}", self.year.rem_euclid(100)))
            }
            _ => None,
        })
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// A time of day, to the minute (`TimeSpan` in `TimePicker.SelectedTime`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Time {
    hour: u32,
    minute: u32,
}

impl Time {
    /// `hour`:`minute`, or `None` when out of range.
    pub fn new(hour: u32, minute: u32) -> Option<Self> {
        (hour < 24 && minute < 60).then_some(Self { hour, minute })
    }

    /// The current local time (`DateTime.Now.TimeOfDay`).
    pub fn now() -> Self {
        let now = gpui_winui_core::local_time();
        Self {
            hour: now.hour.min(23),
            minute: now.minute.min(59),
        }
    }

    /// The hour, 0 to 23.
    pub fn hour(self) -> u32 {
        self.hour
    }

    /// The minute, 0 to 59.
    pub fn minute(self) -> u32 {
        self.minute
    }

    /// Formats the time with a `DateTimeFormatter` pattern under `clock`.
    pub fn format(self, pattern: &str, clock: ClockIdentifier) -> String {
        let hour = match clock {
            ClockIdentifier::TwelveHour => match self.hour % 12 {
                0 => 12,
                hour => hour,
            },
            ClockIdentifier::TwentyFourHour => self.hour,
        };
        format_pattern(pattern, |field| match field {
            "hour.integer" | "hour.integer(1)" => Some(hour.to_string()),
            "hour.integer(2)" => Some(format!("{hour:02}")),
            "minute.integer" | "minute.integer(1)" => Some(self.minute.to_string()),
            "minute.integer(2)" => Some(format!("{:02}", self.minute)),
            "period.abbreviated" | "period.abbreviated(2)" => {
                Some(if self.hour < 12 { "AM" } else { "PM" }.into())
            }
            _ => None,
        })
    }
}

/// `ClockIdentifier`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ClockIdentifier {
    /// `12HourClock`, the `en-US` clock: hours 1 to 12 and a period.
    #[default]
    TwelveHour,
    /// `24HourClock`: hours 0 to 23.
    TwentyFourHour,
}

/// Replaces each `{field}` of `pattern` with `field(...)`, keeping unknown fields.
fn format_pattern(pattern: &str, field: impl Fn(&str) -> Option<String>) -> String {
    let mut out = String::new();
    let mut rest = pattern;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let tail = &rest[start..];
        match tail.find('}') {
            Some(end) => {
                let name = &tail[1..end];
                match field(name) {
                    Some(value) => out.push_str(&value),
                    None => out.push_str(&tail[..=end]),
                }
                rest = &tail[end + 1..];
            }
            None => {
                out.push_str(tail);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_numbers_round_trip() {
        for days in -800_000..800_000 {
            if days % 997 == 0 {
                assert_eq!(Date::from_days(days).to_days(), days);
            }
        }
        assert_eq!(Date::new(1970, 1, 1).unwrap().to_days(), 0);
        assert_eq!(Date::new(2000, 3, 1).unwrap().to_days(), 11_017);
    }

    #[test]
    fn weekdays_and_month_lengths() {
        assert_eq!(
            Date::new(2026, 12, 10).unwrap().day_of_week(),
            DayOfWeek::Thursday
        );
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(1900, 2), 28);
        assert_eq!(days_in_month(2000, 2), 29);
        assert!(Date::new(2023, 2, 29).is_none());
    }

    #[test]
    fn arithmetic_clamps_days() {
        let date = Date::new(2024, 1, 31).unwrap();
        assert_eq!(date.add_months(1), Date::new(2024, 2, 29).unwrap());
        assert_eq!(date.add_months(-2), Date::new(2023, 11, 30).unwrap());
        let leap = Date::new(2024, 2, 29).unwrap();
        assert_eq!(leap.add_years(1), Date::new(2025, 2, 28).unwrap());
        assert_eq!(date.add_days(1), Date::new(2024, 2, 1).unwrap());
        // Far steps stop at the limits.
        assert_eq!(date.add_years(i32::MAX).year(), i32::MAX);
        assert_eq!(date.add_months(i64::MIN).year(), i32::MIN);
        assert!(date.add_days(i64::MAX) > date && date.add_days(i64::MIN) < date);
    }

    #[test]
    fn formats_the_upstream_patterns() {
        let date = Date::new(2027, 2, 10).unwrap();
        assert_eq!(
            date.format("{day.integer} ({dayofweek.abbreviated})"),
            "10 (Wed)"
        );
        assert_eq!(date.format("{month.full}"), "February");
        assert_eq!(date.format("{year.full}"), "2027");
        assert_eq!(date.short_date(), "2/10/2027");
        let time = Time::new(18, 8).unwrap();
        assert_eq!(
            time.format("{hour.integer(1)}", ClockIdentifier::TwelveHour),
            "6"
        );
        assert_eq!(
            time.format("{hour.integer(1)}", ClockIdentifier::TwentyFourHour),
            "18"
        );
        assert_eq!(
            time.format("{minute.integer(2)}", ClockIdentifier::TwelveHour),
            "08"
        );
        assert_eq!(
            time.format("{period.abbreviated(2)}", ClockIdentifier::TwelveHour),
            "PM"
        );
        assert_eq!(
            Time::new(0, 5)
                .unwrap()
                .format("{hour.integer(1)}", ClockIdentifier::TwelveHour),
            "12"
        );
    }
}
