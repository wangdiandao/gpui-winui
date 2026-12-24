//! `TimePicker`.
//!
//! Port of the `TimePicker` and `TimePickerFlyoutPresenter` styles in
//! `controls/dev/CommonStyles/TimePicker_themeresources.xaml` (microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`). Behavior follows
//! `dxaml/xcp/dxaml/lib/TimePicker_Partial.cpp` and
//! `dxaml/phone/lib/TimePickerFlyoutPresenter_Partial.cpp`: the face shows the
//! hour (`{hour.integer(1)}`), minute (`{minute.integer(2)}`), and, on a 12-hour
//! clock, the period (`{period.abbreviated(2)}`); the flyout starts at the
//! selected time or now, with the minutes coerced down to a multiple of
//! `MinuteIncrement`.

use std::rc::Rc;

use gpui::{App, ElementId, IntoElement, RenderOnce, SharedString, Window};
use gpui_winui_theme::keys;

use crate::{
    common::style::StateKeys,
    date_time::{
        date::{ClockIdentifier, Time},
        picker::{FaceColumn, Picker, PickerColumn, PickerKeys},
    },
};

/// `TimePicker::s_strHourFormat`, `s_strMinuteFormat`, and `s_strPeriodFormat`.
const HOUR_FORMAT: &str = "{hour.integer(1)}";
const MINUTE_FORMAT: &str = "{minute.integer(2)}";
const PERIOD_FORMAT: &str = "{period.abbreviated(2)}";
/// `TEXT_TIMEPICKER_HOUR_PLACEHOLDER`, `TEXT_TIMEPICKER_MINUTE_PLACEHOLDER`, and
/// `TEXT_TIMEPICKER_PERIOD_PLACEHOLDER` (`en-US` resources).
const HOUR_PLACEHOLDER: &str = "hour";
const MINUTE_PLACEHOLDER: &str = "minute";
const PERIOD_PLACEHOLDER: &str = "AM";
/// `ColumnDefinition Width="*"` for every host.
const COLUMN_WEIGHT: f32 = 1.0;

const TIME_PICKER_KEYS: PickerKeys = PickerKeys {
    target_type: "TimePicker",
    // The style's `Background` and `BorderBrush` setters use the `DatePicker`
    // resources; the storyboards use the `TimePicker` ones.
    background: StateKeys {
        normal: keys::DATE_PICKER_BUTTON_BACKGROUND,
        pointer_over: keys::TIME_PICKER_BUTTON_BACKGROUND_POINTER_OVER,
        pressed: keys::TIME_PICKER_BUTTON_BACKGROUND_PRESSED,
        disabled: keys::TIME_PICKER_BUTTON_BACKGROUND_DISABLED,
    },
    border: StateKeys {
        normal: keys::DATE_PICKER_BUTTON_BORDER_BRUSH,
        pointer_over: keys::TIME_PICKER_BUTTON_BORDER_BRUSH_POINTER_OVER,
        pressed: keys::TIME_PICKER_BUTTON_BORDER_BRUSH_PRESSED,
        disabled: keys::TIME_PICKER_BUTTON_BORDER_BRUSH_DISABLED,
    },
    foreground: StateKeys {
        normal: keys::TIME_PICKER_BUTTON_FOREGROUND,
        pointer_over: keys::TIME_PICKER_BUTTON_FOREGROUND_POINTER_OVER,
        pressed: keys::TIME_PICKER_BUTTON_FOREGROUND_PRESSED,
        disabled: keys::TIME_PICKER_BUTTON_FOREGROUND_DISABLED,
    },
    foreground_default: keys::TIME_PICKER_BUTTON_FOREGROUND_DEFAULT,
    header: keys::TIME_PICKER_HEADER_FOREGROUND,
    header_disabled: keys::TIME_PICKER_HEADER_FOREGROUND_DISABLED,
    top_header_margin: keys::TIME_PICKER_TOP_HEADER_MARGIN,
    spacer: keys::TIME_PICKER_SPACER_FILL,
    spacer_disabled: keys::TIME_PICKER_SPACER_FILL_DISABLED,
    spacer_width: keys::TIME_PICKER_SPACER_THEME_WIDTH,
    border_thickness: keys::DATE_PICKER_BORDER_THEME_THICKNESS,
    min_width: keys::TIME_PICKER_THEME_MIN_WIDTH,
    max_width: keys::TIME_PICKER_THEME_MAX_WIDTH,
    presenter_spacer: keys::TIME_PICKER_FLYOUT_PRESENTER_SPACER_FILL,
    highlight_fill: keys::TIME_PICKER_FLYOUT_PRESENTER_HIGHLIGHT_FILL,
    highlight_foreground: keys::TIME_PICKER_FLYOUT_PRESENTER_HIGHLIGHT_FOREGROUND_COLOR,
    highlight_height: keys::TIME_PICKER_FLYOUT_PRESENTER_HIGHLIGHT_HEIGHT,
    item_height: keys::TIME_PICKER_FLYOUT_PRESENTER_ITEM_HEIGHT,
    accept_dismiss_height: keys::TIME_PICKER_FLYOUT_PRESENTER_ACCEPT_DISMISS_HOST_GRID_HEIGHT,
    // Both buttons use `DatePickerFlyoutPresenterDismissMargin` in the template.
    accept_margin: keys::DATE_PICKER_FLYOUT_PRESENTER_DISMISS_MARGIN,
    dismiss_margin: keys::DATE_PICKER_FLYOUT_PRESENTER_DISMISS_MARGIN,
    presenter_type: "TimePickerFlyoutPresenter",
    presenter_style: None,
};

type TimeHandler = Rc<dyn Fn(Option<Time>, &mut Window, &mut App)>;

/// A WinUI `TimePicker`: picks a time of day in a flyout.
///
/// ```
/// use gpui_winui_controls::date_time::{Time, TimePicker};
///
/// let alarm = TimePicker::new("alarm")
///     .header("Alarm")
///     .selected_time(Time::new(7, 30))
///     .minute_increment(15)
///     .on_selected_time_changed(|time, _, _| println!("{time:?}"));
/// ```
#[derive(IntoElement)]
pub struct TimePicker {
    id: ElementId,
    header: Option<SharedString>,
    selected_time: Option<Option<Time>>,
    on_selected_time_changed: Option<TimeHandler>,
    clock: ClockIdentifier,
    minute_increment: u32,
    disabled: bool,
}

impl TimePicker {
    /// Creates a time picker.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            header: None,
            selected_time: None,
            on_selected_time_changed: None,
            clock: ClockIdentifier::TwelveHour,
            minute_increment: 1,
            disabled: false,
        }
    }

    /// `Header`.
    pub fn header(mut self, header: impl Into<SharedString>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// `SelectedTime`. Without it the picker keeps its own time.
    pub fn selected_time(mut self, time: Option<Time>) -> Self {
        self.selected_time = Some(time);
        self
    }

    /// Handles `SelectedTimeChanged`.
    pub fn on_selected_time_changed(
        mut self,
        handler: impl Fn(Option<Time>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selected_time_changed = Some(Rc::new(handler));
        self
    }

    /// `ClockIdentifier` (the `en-US` 12-hour clock by default).
    pub fn clock_identifier(mut self, clock: ClockIdentifier) -> Self {
        self.clock = clock;
        self
    }

    /// `MinuteIncrement`, 1 to 59 (1 by default).
    pub fn minute_increment(mut self, increment: u32) -> Self {
        self.minute_increment = increment;
        self
    }

    /// Sets `IsEnabled` to the opposite of `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

#[derive(Default)]
struct TimePickerState {
    value: Option<Time>,
    session: Option<Time>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    Hour,
    Minute,
    Period,
}

/// `GetAdjustedMinuteIncrement`: values outside 1 to 59 count as 1.
fn adjusted_increment(increment: u32) -> u32 {
    if (1..=59).contains(&increment) {
        increment
    } else {
        1
    }
}

/// Coerces the minutes down to a multiple of the increment.
fn coerce(time: Time, increment: u32) -> Time {
    Time::new(time.hour(), time.minute() - time.minute() % increment).unwrap_or(time)
}

impl RenderOnce for TimePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = gpui_winui_core::theme(cx).clone();
        let state = window.use_keyed_state((self.id.clone(), "state"), cx, |_, _| {
            TimePickerState::default()
        });
        let value = match self.selected_time {
            Some(value) => value,
            None => state.read(cx).value,
        };
        let clock = self.clock;
        let increment = adjusted_increment(self.minute_increment);
        let fields: Vec<Field> = match clock {
            ClockIdentifier::TwelveHour => vec![Field::Hour, Field::Minute, Field::Period],
            ClockIdentifier::TwentyFourHour => vec![Field::Hour, Field::Minute],
        };
        let padding = theme.thickness(keys::TIME_PICKER_HOST_PADDING);
        let face = fields
            .iter()
            .map(|field| {
                let (format, placeholder) = match field {
                    Field::Hour => (HOUR_FORMAT, HOUR_PLACEHOLDER),
                    Field::Minute => (MINUTE_FORMAT, MINUTE_PLACEHOLDER),
                    Field::Period => (PERIOD_FORMAT, PERIOD_PLACEHOLDER),
                };
                FaceColumn {
                    text: value
                        .map_or(placeholder.into(), |time| time.format(format, clock).into()),
                    weight: COLUMN_WEIGHT,
                    align_left: false,
                    padding,
                    margin_left: 0.0,
                }
            })
            .collect();

        let open_state = state.clone();
        let on_open = Rc::new(move |_: &mut Window, cx: &mut App| {
            let start = coerce(value.unwrap_or_else(Time::now), increment);
            open_state.update(cx, |state, _| state.session = Some(start));
        });

        let item_padding = theme.thickness(keys::TIME_PICKER_FLYOUT_PRESENTER_ITEM_PADDING);
        let column_state = state.clone();
        let column_fields = fields.clone();
        let columns = Rc::new(move |cx: &App| {
            let session = column_state
                .read(cx)
                .session
                .unwrap_or_else(|| coerce(Time::now(), increment));
            column_fields
                .iter()
                .map(|field| match field {
                    Field::Hour => {
                        let (count, selected) = match clock {
                            ClockIdentifier::TwelveHour => (12, session.hour() % 12),
                            ClockIdentifier::TwentyFourHour => (24, session.hour()),
                        };
                        PickerColumn {
                            name: "HourLoopingSelector",
                            items: (0..count)
                                .map(|hour| {
                                    Time::new(hour, 0)
                                        .unwrap_or(session)
                                        .format(HOUR_FORMAT, clock)
                                        .into()
                                })
                                .collect(),
                            selected: selected as usize,
                            looping: true,
                            align_left: false,
                            padding: item_padding,
                            weight: COLUMN_WEIGHT,
                        }
                    }
                    Field::Minute => PickerColumn {
                        name: "MinuteLoopingSelector",
                        items: (0..60 / increment + u32::from(60 % increment != 0))
                            .map(|index| {
                                Time::new(0, index * increment)
                                    .unwrap_or(session)
                                    .format(MINUTE_FORMAT, clock)
                                    .into()
                            })
                            .collect(),
                        selected: (session.minute() / increment) as usize,
                        looping: true,
                        align_left: false,
                        padding: item_padding,
                        weight: COLUMN_WEIGHT,
                    },
                    Field::Period => PickerColumn {
                        name: "PeriodLoopingSelector",
                        items: [0, 12]
                            .into_iter()
                            .map(|hour| {
                                Time::new(hour, 0)
                                    .unwrap_or(session)
                                    .format(PERIOD_FORMAT, clock)
                                    .into()
                            })
                            .collect(),
                        selected: (session.hour() / 12) as usize,
                        // `spPeriodPicker->put_ShouldLoop(false)`.
                        looping: false,
                        align_left: false,
                        padding: item_padding,
                        weight: COLUMN_WEIGHT,
                    },
                })
                .collect()
        });

        let select_state = state.clone();
        let select_fields = fields.clone();
        let on_select = Rc::new(
            move |column: usize, index: usize, _: &mut Window, cx: &mut App| {
                select_state.update(cx, |state, cx| {
                    let session = state
                        .session
                        .unwrap_or_else(|| coerce(Time::now(), increment));
                    let index = index as u32;
                    let (hour, minute) = match select_fields[column] {
                        Field::Hour => match clock {
                            ClockIdentifier::TwelveHour => {
                                (index + session.hour() / 12 * 12, session.minute())
                            }
                            ClockIdentifier::TwentyFourHour => (index, session.minute()),
                        },
                        Field::Minute => (session.hour(), index * increment),
                        Field::Period => (session.hour() % 12 + index * 12, session.minute()),
                    };
                    state.session = Time::new(hour, minute).or(Some(session));
                    cx.notify();
                });
            },
        );

        let accept_state = state.clone();
        let controlled = self.selected_time.is_some();
        let on_change = self.on_selected_time_changed.clone();
        let on_accept = Rc::new(move |window: &mut Window, cx: &mut App| {
            let Some(time) = accept_state.read(cx).session else {
                return;
            };
            if !controlled {
                accept_state.update(cx, |state, cx| {
                    state.value = Some(time);
                    cx.notify();
                });
            }
            if value != Some(time)
                && let Some(on_change) = &on_change
            {
                on_change(Some(time), window, cx);
            }
        });

        Picker {
            id: self.id,
            keys: TIME_PICKER_KEYS,
            accessibility_label: self.header.clone().unwrap_or_else(|| "TimePicker".into()),
            value_text: value.map(|time| {
                let period = match clock {
                    ClockIdentifier::TwelveHour => format!(" {PERIOD_FORMAT}"),
                    ClockIdentifier::TwentyFourHour => String::new(),
                };
                time.format(&format!("{HOUR_FORMAT}:{MINUTE_FORMAT}{period}"), clock)
                    .into()
            }),
            header: self.header,
            disabled: self.disabled,
            has_value: value.is_some(),
            face,
            on_open,
            columns,
            on_select,
            on_accept,
        }
        .render(window, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minutes_coerce_down_to_the_increment() {
        let time = Time::new(9, 44).unwrap();
        assert_eq!(coerce(time, 15), Time::new(9, 30).unwrap());
        assert_eq!(adjusted_increment(0), 1);
        assert_eq!(adjusted_increment(60), 1);
    }
}
