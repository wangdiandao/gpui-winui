//! `DatePicker`.
//!
//! Port of `DefaultDatePickerStyle` and `DefaultDatePickerFlyoutPresenterStyle` in
//! `controls/dev/CommonStyles/DatePicker_themeresources.xaml` (microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`). Behavior follows
//! `dxaml/xcp/dxaml/lib/DatePicker_Partial.cpp` and
//! `dxaml/phone/lib/DatePickerFlyoutPresenter_Partial.cpp`: the face shows the
//! month, day, and year in the `en-US` order of the `day month.full year`
//! formatter, or the `month`/`day`/`year` placeholders without a date; the flyout
//! starts at the selected date or today and commits on accept.

use std::rc::Rc;

use gpui::{App, ElementId, IntoElement, RenderOnce, SharedString, Window};
use gpui_winui_theme::{keys, styles};

use crate::{
    common::style::StateKeys,
    date_time::{
        date::{Date, days_in_month},
        picker::{FaceColumn, MONTH_TEXT_MARGIN, Picker, PickerColumn, PickerKeys},
    },
};

/// `DatePicker_Partial.cpp` `DATEPICKER_MIN_MAX_YEAR_DEAFULT_OFFSET`.
const DEFAULT_YEAR_OFFSET: i32 = 100;
/// The `DayColumn`, `MonthColumn`, and `YearColumn` star widths (`78*`, `132*`, `78*`).
const DAY_WEIGHT: f32 = 78.0;
const MONTH_WEIGHT: f32 = 132.0;
const YEAR_WEIGHT: f32 = 78.0;
/// `TEXT_DATEPICKER_MONTH_PLACEHOLDER`, `TEXT_DATEPICKER_DAY_PLACEHOLDER`, and
/// `TEXT_DATEPICKER_YEAR_PLACEHOLDER` (`en-US` resources).
const MONTH_PLACEHOLDER: &str = "month";
const DAY_PLACEHOLDER: &str = "day";
const YEAR_PLACEHOLDER: &str = "year";

pub(crate) const DATE_PICKER_KEYS: PickerKeys = PickerKeys {
    target_type: "DatePicker",
    background: StateKeys {
        normal: keys::DATE_PICKER_BUTTON_BACKGROUND,
        pointer_over: keys::DATE_PICKER_BUTTON_BACKGROUND_POINTER_OVER,
        pressed: keys::DATE_PICKER_BUTTON_BACKGROUND_PRESSED,
        disabled: keys::DATE_PICKER_BUTTON_BACKGROUND_DISABLED,
    },
    border: StateKeys {
        normal: keys::DATE_PICKER_BUTTON_BORDER_BRUSH,
        pointer_over: keys::DATE_PICKER_BUTTON_BORDER_BRUSH_POINTER_OVER,
        pressed: keys::DATE_PICKER_BUTTON_BORDER_BRUSH_PRESSED,
        disabled: keys::DATE_PICKER_BUTTON_BORDER_BRUSH_DISABLED,
    },
    foreground: StateKeys {
        normal: keys::DATE_PICKER_BUTTON_FOREGROUND,
        pointer_over: keys::DATE_PICKER_BUTTON_FOREGROUND_POINTER_OVER,
        pressed: keys::DATE_PICKER_BUTTON_FOREGROUND_PRESSED,
        disabled: keys::DATE_PICKER_BUTTON_FOREGROUND_DISABLED,
    },
    foreground_default: keys::DATE_PICKER_BUTTON_FOREGROUND_DEFAULT,
    header: keys::DATE_PICKER_HEADER_FOREGROUND,
    header_disabled: keys::DATE_PICKER_HEADER_FOREGROUND_DISABLED,
    top_header_margin: keys::DATE_PICKER_TOP_HEADER_MARGIN,
    spacer: keys::DATE_PICKER_SPACER_FILL,
    spacer_disabled: keys::DATE_PICKER_SPACER_FILL_DISABLED,
    spacer_width: keys::DATE_PICKER_SPACER_THEME_WIDTH,
    border_thickness: keys::DATE_PICKER_BORDER_THEME_THICKNESS,
    min_width: keys::DATE_PICKER_THEME_MIN_WIDTH,
    max_width: keys::DATE_PICKER_THEME_MAX_WIDTH,
    presenter_spacer: keys::DATE_PICKER_FLYOUT_PRESENTER_SPACER_FILL,
    highlight_fill: keys::DATE_PICKER_FLYOUT_PRESENTER_HIGHLIGHT_FILL,
    highlight_foreground: keys::DATE_PICKER_FLYOUT_PRESENTER_HIGHLIGHT_FOREGROUND_COLOR,
    highlight_height: keys::DATE_PICKER_FLYOUT_PRESENTER_HIGHLIGHT_HEIGHT,
    item_height: keys::DATE_PICKER_FLYOUT_PRESENTER_ITEM_HEIGHT,
    accept_dismiss_height: keys::DATE_PICKER_FLYOUT_PRESENTER_ACCEPT_DISMISS_HOST_GRID_HEIGHT,
    accept_margin: keys::DATE_PICKER_FLYOUT_PRESENTER_ACCEPT_MARGIN,
    dismiss_margin: keys::DATE_PICKER_FLYOUT_PRESENTER_DISMISS_MARGIN,
    presenter_type: "DatePickerFlyoutPresenter",
    presenter_style: Some(styles::DEFAULT_DATE_PICKER_FLYOUT_PRESENTER_STYLE),
};

type DateHandler = Rc<dyn Fn(Option<Date>, &mut Window, &mut App)>;

/// A WinUI `DatePicker`: picks a month, day, and year in a flyout.
///
/// ```
/// use gpui_winui_controls::date_time::{Date, DatePicker};
///
/// let birthday = DatePicker::new("birthday")
///     .header("Birthday")
///     .selected_date(Date::new(1990, 5, 17))
///     .on_selected_date_changed(|date, _, _| println!("{date:?}"));
/// ```
#[derive(IntoElement)]
pub struct DatePicker {
    id: ElementId,
    header: Option<SharedString>,
    selected_date: Option<Option<Date>>,
    on_selected_date_changed: Option<DateHandler>,
    day_visible: bool,
    month_visible: bool,
    year_visible: bool,
    day_format: SharedString,
    month_format: SharedString,
    year_format: SharedString,
    min_year: Option<Date>,
    max_year: Option<Date>,
    disabled: bool,
}

impl DatePicker {
    /// Creates a date picker.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            header: None,
            selected_date: None,
            on_selected_date_changed: None,
            day_visible: true,
            month_visible: true,
            year_visible: true,
            day_format: "{day.integer}".into(),
            month_format: "{month.full}".into(),
            year_format: "{year.full}".into(),
            min_year: None,
            max_year: None,
            disabled: false,
        }
    }

    /// `Header`.
    pub fn header(mut self, header: impl Into<SharedString>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// `SelectedDate`. Without it the picker keeps its own date.
    pub fn selected_date(mut self, date: Option<Date>) -> Self {
        self.selected_date = Some(date);
        self
    }

    /// Handles `SelectedDateChanged`.
    pub fn on_selected_date_changed(
        mut self,
        handler: impl Fn(Option<Date>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selected_date_changed = Some(Rc::new(handler));
        self
    }

    /// `DayVisible`.
    pub fn day_visible(mut self, visible: bool) -> Self {
        self.day_visible = visible;
        self
    }

    /// `MonthVisible`.
    pub fn month_visible(mut self, visible: bool) -> Self {
        self.month_visible = visible;
        self
    }

    /// `YearVisible`.
    pub fn year_visible(mut self, visible: bool) -> Self {
        self.year_visible = visible;
        self
    }

    /// `DayFormat`, a `DateTimeFormatter` pattern (`{day.integer}` by default).
    pub fn day_format(mut self, format: impl Into<SharedString>) -> Self {
        self.day_format = format.into();
        self
    }

    /// `MonthFormat` (`{month.full}` by default).
    pub fn month_format(mut self, format: impl Into<SharedString>) -> Self {
        self.month_format = format.into();
        self
    }

    /// `YearFormat` (`{year.full}` by default).
    pub fn year_format(mut self, format: impl Into<SharedString>) -> Self {
        self.year_format = format.into();
        self
    }

    /// `MinYear` (100 years before today by default); only its year is used.
    pub fn min_year(mut self, date: Date) -> Self {
        self.min_year = Some(date);
        self
    }

    /// `MaxYear` (100 years after today by default); only its year is used.
    pub fn max_year(mut self, date: Date) -> Self {
        self.max_year = Some(date);
        self
    }

    /// Sets `IsEnabled` to the opposite of `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

#[derive(Default)]
struct DatePickerState {
    /// The date when the app does not control it.
    value: Option<Date>,
    /// The date the open flyout shows.
    session: Option<Date>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    Month,
    Day,
    Year,
}

impl RenderOnce for DatePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = gpui_winui_core::theme(cx).clone();
        let state = window.use_keyed_state((self.id.clone(), "state"), cx, |_, _| {
            DatePickerState::default()
        });
        let value = match self.selected_date {
            Some(value) => value,
            None => state.read(cx).value,
        };
        let today = Date::today();
        let min_year = self
            .min_year
            .map_or(today.year() - DEFAULT_YEAR_OFFSET, Date::year);
        let max_year = self
            .max_year
            .map_or(today.year() + DEFAULT_YEAR_OFFSET, Date::year)
            .max(min_year);
        let coerce = move |date: Date| {
            Date::clamped(
                date.year().clamp(min_year, max_year),
                date.month(),
                date.day(),
            )
        };

        // The `en-US` order of the `day month.full year` pattern.
        let fields: Vec<Field> = [
            (Field::Month, self.month_visible),
            (Field::Day, self.day_visible),
            (Field::Year, self.year_visible),
        ]
        .into_iter()
        .filter_map(|(field, visible)| visible.then_some(field))
        .collect();
        let host_padding = theme.thickness(keys::DATE_PICKER_HOST_PADDING);
        let month_padding = theme.thickness(keys::DATE_PICKER_HOST_MONTH_PADDING);
        let face = fields
            .iter()
            .map(|field| match field {
                Field::Month => FaceColumn {
                    text: value.map_or(MONTH_PLACEHOLDER.into(), |date| {
                        date.format(&self.month_format).into()
                    }),
                    weight: MONTH_WEIGHT,
                    align_left: true,
                    padding: month_padding,
                    margin_left: MONTH_TEXT_MARGIN,
                },
                Field::Day => FaceColumn {
                    text: value.map_or(DAY_PLACEHOLDER.into(), |date| {
                        date.format(&self.day_format).into()
                    }),
                    weight: DAY_WEIGHT,
                    align_left: false,
                    padding: host_padding,
                    margin_left: 0.0,
                },
                Field::Year => FaceColumn {
                    text: value.map_or(YEAR_PLACEHOLDER.into(), |date| {
                        date.format(&self.year_format).into()
                    }),
                    weight: YEAR_WEIGHT,
                    align_left: false,
                    padding: host_padding,
                    margin_left: 0.0,
                },
            })
            .collect();

        let open_state = state.clone();
        let on_open = Rc::new(move |_: &mut Window, cx: &mut App| {
            let start = coerce(value.unwrap_or_else(Date::today));
            open_state.update(cx, |state, _| state.session = Some(start));
        });

        let item_padding = theme.thickness(keys::DATE_PICKER_FLYOUT_PRESENTER_ITEM_PADDING);
        let month_item_padding = theme.thickness(keys::DATE_PICKER_FLYOUT_PRESENTER_MONTH_PADDING);
        let column_state = state.clone();
        let column_fields = fields.clone();
        let (day_format, month_format, year_format) = (
            self.day_format.clone(),
            self.month_format.clone(),
            self.year_format.clone(),
        );
        let columns = Rc::new(move |cx: &App| {
            let session = column_state
                .read(cx)
                .session
                .unwrap_or_else(|| coerce(Date::today()));
            column_fields
                .iter()
                .map(|field| match field {
                    Field::Month => PickerColumn {
                        name: "MonthLoopingSelector",
                        items: (1..=12)
                            .map(|month| {
                                Date::clamped(session.year(), month, 1)
                                    .format(&month_format)
                                    .into()
                            })
                            .collect(),
                        selected: session.month() as usize - 1,
                        looping: true,
                        align_left: true,
                        padding: month_item_padding,
                        weight: MONTH_WEIGHT,
                    },
                    Field::Day => PickerColumn {
                        name: "DayLoopingSelector",
                        items: (1..=days_in_month(session.year(), session.month()))
                            .map(|day| {
                                Date::clamped(session.year(), session.month(), day)
                                    .format(&day_format)
                                    .into()
                            })
                            .collect(),
                        selected: session.day() as usize - 1,
                        looping: true,
                        align_left: false,
                        padding: item_padding,
                        weight: DAY_WEIGHT,
                    },
                    Field::Year => PickerColumn {
                        name: "YearLoopingSelector",
                        items: (min_year..=max_year)
                            .map(|year| {
                                Date::clamped(year, session.month(), 1)
                                    .format(&year_format)
                                    .into()
                            })
                            .collect(),
                        selected: (session.year() - min_year) as usize,
                        // `spYearPicker->put_ShouldLoop(false)`.
                        looping: false,
                        align_left: false,
                        padding: item_padding,
                        weight: YEAR_WEIGHT,
                    },
                })
                .collect()
        });

        let select_state = state.clone();
        let select_fields = fields.clone();
        let on_select = Rc::new(
            move |column: usize, index: usize, _: &mut Window, cx: &mut App| {
                select_state.update(cx, |state, cx| {
                    let session = state.session.unwrap_or_else(|| coerce(Date::today()));
                    let index = index as u32;
                    state.session = Some(match select_fields[column] {
                        Field::Month => Date::clamped(session.year(), index + 1, session.day()),
                        Field::Day => Date::clamped(session.year(), session.month(), index + 1),
                        Field::Year => {
                            Date::clamped(min_year + index as i32, session.month(), session.day())
                        }
                    });
                    cx.notify();
                });
            },
        );

        let accept_state = state.clone();
        let controlled = self.selected_date.is_some();
        let on_change = self.on_selected_date_changed.clone();
        let on_accept = Rc::new(move |window: &mut Window, cx: &mut App| {
            let Some(date) = accept_state.read(cx).session else {
                return;
            };
            if !controlled {
                accept_state.update(cx, |state, cx| {
                    state.value = Some(date);
                    cx.notify();
                });
            }
            if value != Some(date)
                && let Some(on_change) = &on_change
            {
                on_change(Some(date), window, cx);
            }
        });

        Picker {
            id: self.id,
            keys: DATE_PICKER_KEYS,
            accessibility_label: self.header.clone().unwrap_or_else(|| "DatePicker".into()),
            value_text: value.map(|date| {
                date.format("{month.full} {day.integer}, {year.full}")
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
