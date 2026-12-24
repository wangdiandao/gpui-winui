//! `CalendarDatePicker`.
//!
//! Port of `DefaultCalendarDatePicker` in
//! `controls/dev/CommonStyles/CalendarDatePicker_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`). Behavior follows
//! `dxaml/xcp/dxaml/lib/calendardatepicker_partial.cpp`: a tap, Enter, or Space
//! opens the attached `Flyout` (`Placement="Bottom"`) holding a `CalendarView`,
//! picking a date closes it, and the face shows the date in the `shortdate`
//! format or the `PlaceholderText`.

use std::rc::Rc;

use gpui::{
    App, ElementId, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_winui_core::{
    paint::{BackgroundSizing, Chrome, hsla},
    text::TextSpec,
    visual_state::CommonState,
};
use gpui_winui_icons::glyphs;
use gpui_winui_theme::{Thickness, keys, styles};

use crate::{
    common::{
        overlay::{FlyoutHandle, FlyoutHost, FlyoutPlacementMode, HostPresenter, PresenterChrome},
        pointer::{flyout_actions, keyboard_focused, pointer_state, retained_focus, track_pointer},
        presenter::chrome_layer_with_focus,
        style::{StateKeys, StyleExt},
    },
    date_time::{
        calendar_view::CalendarView,
        date::{Date, DayOfWeek},
    },
};

/// `TEXT_CALENDARDATEPICKER_DEFAULT_PLACEHOLDER_TEXT` (`en-US` resource).
const DEFAULT_PLACEHOLDER: &str = "select a date";
/// `<ColumnDefinition Width="32" MaxWidth="32"/>`: the glyph column.
const GLYPH_COLUMN_WIDTH: f32 = 32.0;
/// `CalendarGlyph` `FontSize="12"`.
const GLYPH_SIZE: f32 = 12.0;
/// `Background` `MinHeight="32"`.
const MIN_HEIGHT: f32 = 32.0;
/// `DateText` `Padding="12, 0, 0, 2"`.
const DATE_TEXT_PADDING: Thickness = Thickness {
    left: 12.0,
    top: 0.0,
    right: 0.0,
    bottom: 2.0,
};

const BACKGROUND: StateKeys = StateKeys {
    normal: keys::CALENDAR_DATE_PICKER_BACKGROUND,
    pointer_over: keys::CALENDAR_DATE_PICKER_BACKGROUND_POINTER_OVER,
    pressed: keys::CALENDAR_DATE_PICKER_BACKGROUND_PRESSED,
    disabled: keys::CALENDAR_DATE_PICKER_BACKGROUND_DISABLED,
};
const BORDER: StateKeys = StateKeys {
    normal: keys::CALENDAR_DATE_PICKER_BORDER_BRUSH,
    pointer_over: keys::CALENDAR_DATE_PICKER_BORDER_BRUSH_POINTER_OVER,
    pressed: keys::CALENDAR_DATE_PICKER_BORDER_BRUSH_PRESSED,
    disabled: keys::CALENDAR_DATE_PICKER_BORDER_BRUSH_DISABLED,
};
const TEXT: StateKeys = StateKeys {
    normal: keys::CALENDAR_DATE_PICKER_TEXT_FOREGROUND,
    pointer_over: keys::CALENDAR_DATE_PICKER_TEXT_FOREGROUND_POINTER_OVER,
    pressed: keys::CALENDAR_DATE_PICKER_TEXT_FOREGROUND_PRESSED,
    disabled: keys::CALENDAR_DATE_PICKER_TEXT_FOREGROUND_DISABLED,
};
const GLYPH: StateKeys = StateKeys {
    normal: keys::CALENDAR_DATE_PICKER_CALENDAR_GLYPH_FOREGROUND,
    pointer_over: keys::CALENDAR_DATE_PICKER_CALENDAR_GLYPH_FOREGROUND_POINTER_OVER,
    pressed: keys::CALENDAR_DATE_PICKER_CALENDAR_GLYPH_FOREGROUND_PRESSED,
    disabled: keys::CALENDAR_DATE_PICKER_CALENDAR_GLYPH_FOREGROUND_DISABLED,
};

type DateHandler = Rc<dyn Fn(Option<Date>, &mut Window, &mut App)>;
type BlackoutFn = Rc<dyn Fn(Date) -> bool>;

/// A WinUI `CalendarDatePicker`: picks one date from a calendar in a flyout.
///
/// ```
/// use gpui_winui_controls::date_time::CalendarDatePicker;
///
/// let arrival = CalendarDatePicker::new("arrival")
///     .header("Arrival")
///     .on_date_changed(|date, _, _| println!("{date:?}"));
/// ```
#[derive(IntoElement)]
pub struct CalendarDatePicker {
    id: ElementId,
    header: Option<SharedString>,
    placeholder: SharedString,
    date: Option<Option<Date>>,
    on_date_changed: Option<DateHandler>,
    date_format: Option<SharedString>,
    min_date: Option<Date>,
    max_date: Option<Date>,
    today_highlighted: bool,
    group_label_visible: bool,
    out_of_scope_enabled: bool,
    first_day_of_week: DayOfWeek,
    blackout: Option<BlackoutFn>,
    disabled: bool,
}

impl CalendarDatePicker {
    /// Creates a calendar date picker.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            header: None,
            placeholder: DEFAULT_PLACEHOLDER.into(),
            date: None,
            on_date_changed: None,
            date_format: None,
            min_date: None,
            max_date: None,
            today_highlighted: true,
            group_label_visible: false,
            out_of_scope_enabled: true,
            first_day_of_week: DayOfWeek::Sunday,
            blackout: None,
            disabled: false,
        }
    }

    /// `Header`.
    pub fn header(mut self, header: impl Into<SharedString>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// `PlaceholderText`.
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }

    /// `Date`. Without it the picker keeps its own date.
    pub fn date(mut self, date: Option<Date>) -> Self {
        self.date = Some(date);
        self
    }

    /// Handles `DateChanged`.
    pub fn on_date_changed(
        mut self,
        handler: impl Fn(Option<Date>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_date_changed = Some(Rc::new(handler));
        self
    }

    /// `DateFormat`, a `DateTimeFormatter` pattern (`shortdate` by default).
    pub fn date_format(mut self, format: impl Into<SharedString>) -> Self {
        self.date_format = Some(format.into());
        self
    }

    /// `MinDate`.
    pub fn min_date(mut self, date: Date) -> Self {
        self.min_date = Some(date);
        self
    }

    /// `MaxDate`.
    pub fn max_date(mut self, date: Date) -> Self {
        self.max_date = Some(date);
        self
    }

    /// `IsTodayHighlighted`.
    pub fn today_highlighted(mut self, highlighted: bool) -> Self {
        self.today_highlighted = highlighted;
        self
    }

    /// `IsGroupLabelVisible`.
    pub fn group_label_visible(mut self, visible: bool) -> Self {
        self.group_label_visible = visible;
        self
    }

    /// `IsOutOfScopeEnabled`.
    pub fn out_of_scope_enabled(mut self, enabled: bool) -> Self {
        self.out_of_scope_enabled = enabled;
        self
    }

    /// `FirstDayOfWeek`.
    pub fn first_day_of_week(mut self, day: DayOfWeek) -> Self {
        self.first_day_of_week = day;
        self
    }

    /// Blackout dates (`CalendarViewDayItemChanging`).
    pub fn blackout(mut self, is_blackout: impl Fn(Date) -> bool + 'static) -> Self {
        self.blackout = Some(Rc::new(is_blackout));
        self
    }

    /// Sets `IsEnabled` to the opposite of `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for CalendarDatePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = gpui_winui_core::theme(cx).clone();
        let style = theme.control_style(
            "CalendarDatePicker",
            Some(styles::DEFAULT_CALENDAR_DATE_PICKER),
        );
        let state = window.use_keyed_state((self.id.clone(), "date"), cx, |_, _| None::<Date>);
        let date = match self.date {
            Some(date) => date,
            None => *state.read(cx),
        };
        let handle = FlyoutHandle::keyed((self.id.clone(), "flyout"), window, cx);
        let pointer = pointer_state((self.id.clone(), "pointer"), window, cx);
        let focus = retained_focus((self.id.clone(), "focus"), window, cx);
        let calendar_focus = retained_focus((self.id.clone(), "calendar-focus"), window, cx);
        let common = pointer.read(cx).common_state(self.disabled);
        let text = TextSpec::control(&theme);
        let line_height = text.line_height(window);

        // `SelectionStates` `Selected` paints the text and glyph in
        // `CalendarDatePickerTextForegroundSelected` unless a `CommonStates`
        // storyboard sets them.
        let (text_color, glyph_color) = match (common, date.is_some()) {
            (CommonState::Normal, true) => {
                let selected = theme.color(keys::CALENDAR_DATE_PICKER_TEXT_FOREGROUND_SELECTED);
                (selected, selected)
            }
            (CommonState::Normal, false) => (
                style.brush("Foreground").map_or_else(
                    || TEXT.color(&theme, common),
                    |brush| brush.representative_color(),
                ),
                GLYPH.color(&theme, common),
            ),
            _ => (TEXT.color(&theme, common), GLYPH.color(&theme, common)),
        };
        let chrome = Chrome {
            background: BACKGROUND.brush(&theme, common),
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: BORDER.brush(&theme, common),
            border_thickness: style.thickness("BorderThickness").unwrap_or_default(),
            corner_radius: style.corner_radius("CornerRadius").unwrap_or_default(),
        };
        let focus_visual = keyboard_focused(&focus, window).then(|| {
            style
                .thickness("FocusVisualMargin")
                .unwrap_or(Thickness::uniform(-3.0))
        });
        let shown: SharedString = match (date, &self.date_format) {
            (Some(date), Some(format)) => date.format(format).into(),
            (Some(date), None) => date.short_date().into(),
            (None, _) => self.placeholder.clone(),
        };
        let glyph = TextSpec::symbol(&theme, GLYPH_SIZE);
        let border = chrome.border_thickness;
        let face_handle = handle.clone();
        let opened_focus = calendar_focus.clone();
        let face = gpui_base::Button::new((self.id.clone(), "face"))
            .track_focus(&focus)
            .disabled(self.disabled)
            .role(Role::ComboBox)
            .accessibility_label(
                self.header
                    .clone()
                    .unwrap_or_else(|| self.placeholder.clone()),
            )
            // `CalendarDatePickerAutomationPeer::Value`.
            .aria_value(shown.clone())
            .aria_expanded(handle.is_open(cx))
            .on_click(move |_, window, cx| {
                if face_handle.is_open(cx) {
                    face_handle.hide(window, cx);
                } else {
                    face_handle.show(window, cx);
                }
            });
        let face = if self.disabled {
            face
        } else {
            flyout_actions(face, handle.clone())
        };
        let face = track_pointer(face, &pointer)
            .relative()
            .flex()
            .flex_row()
            .items_center()
            .min_h(px(MIN_HEIGHT))
            .child(chrome_layer_with_focus(chrome, focus_visual, &theme))
            .child(
                div()
                    .pl(px(border.left + DATE_TEXT_PADDING.left))
                    .pb(px(DATE_TEXT_PADDING.bottom))
                    .whitespace_nowrap()
                    .text_color(hsla(text_color))
                    .child(shown),
            )
            .child(
                div()
                    .flex_none()
                    .w(px(GLYPH_COLUMN_WIDTH))
                    .flex()
                    .justify_center()
                    .font(glyph.font())
                    .text_size(glyph.size)
                    .line_height(glyph.line_height(window))
                    .text_color(hsla(glyph_color))
                    .child(glyphs::CALENDAR.char().to_string()),
            );

        let header = self.header.clone().map(|header| {
            let margin = theme.thickness(keys::CALENDAR_DATE_PICKER_TOP_HEADER_MARGIN);
            div()
                .mt(px(margin.top))
                .mb(px(margin.bottom))
                .text_color(hsla(theme.color(if self.disabled {
                    keys::CALENDAR_DATE_PICKER_HEADER_FOREGROUND_DISABLED
                } else {
                    keys::CALENDAR_DATE_PICKER_HEADER_FOREGROUND
                })))
                .child(header)
        });
        let root = div()
            .flex()
            .flex_col()
            .items_stretch()
            .font(text.font())
            .text_size(text.size)
            .line_height(line_height)
            .children(header)
            .child(face);

        // The flyout's `FlyoutPresenterStyle`: no padding or border,
        // `OverlayCornerRadius`.
        let mut presenter = PresenterChrome::flyout(&theme, None);
        let overlay_radius = theme.corner_radius(keys::OVERLAY_CORNER_RADIUS);
        presenter.padding = Thickness::default();
        presenter.chrome.border_thickness = Thickness::default();
        presenter.chrome.corner_radius = overlay_radius;

        let calendar_id = ElementId::from((self.id.clone(), "calendar"));
        let controlled = self.date.is_some();
        let on_change = self.on_date_changed.clone();
        let calendar_state = state.clone();
        let min_date = self.min_date;
        let max_date = self.max_date;
        let today_highlighted = self.today_highlighted;
        let group_label_visible = self.group_label_visible;
        let out_of_scope_enabled = self.out_of_scope_enabled;
        let first_day_of_week = self.first_day_of_week;
        let blackout = self.blackout.clone();
        let content = move |handle: &FlyoutHandle, _: &mut Window, _: &mut App| {
            let close = handle.clone();
            let mut calendar = CalendarView::new(calendar_id)
                .track_focus(&calendar_focus)
                .corner_radius(overlay_radius)
                .today_highlighted(today_highlighted)
                .group_label_visible(group_label_visible)
                .out_of_scope_enabled(out_of_scope_enabled)
                .first_day_of_week(first_day_of_week)
                .display_date(date.unwrap_or_else(Date::today))
                .selected_dates(date)
                .on_selected_dates_changed(move |dates, window, cx| {
                    // `OnSelectedDatesChanged`: a picked date closes the flyout.
                    let picked = dates.last().copied();
                    if picked.is_some() {
                        close.hide(window, cx);
                    }
                    if !controlled {
                        calendar_state.update(cx, |state, cx| {
                            *state = picked;
                            cx.notify();
                        });
                    }
                    if let Some(on_change) = &on_change {
                        on_change(picked, window, cx);
                    }
                });
            if let Some(min) = min_date {
                calendar = calendar.min_date(min);
            }
            if let Some(max) = max_date {
                calendar = calendar.max_date(max);
            }
            if let Some(blackout) = blackout.clone() {
                calendar = calendar.blackout(move |date| blackout(date));
            }
            calendar
        };
        let host = FlyoutHost::new((self.id.clone(), "flyout"))
            .handle(handle)
            .presenter(HostPresenter::Surface(Box::new(presenter)))
            .placement(FlyoutPlacementMode::Bottom)
            .on_open_change(move |open, window, cx| {
                // Focus moves into the calendar.
                if open {
                    opened_focus.focus(window, cx);
                }
            })
            .target(move |_, _, _| root)
            .content(content);
        // `HorizontalAlignment="Left"`.
        div().flex().flex_col().items_start().child(host)
    }
}
