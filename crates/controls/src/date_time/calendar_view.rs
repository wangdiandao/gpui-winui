//! `CalendarView`.
//!
//! Port of `DefaultCalendarViewStyle` and the `CalendarViewDayItem` style in
//! `controls/dev/CommonStyles/CalendarView_themeresources.xaml` (microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`). Behavior follows
//! `dxaml/xcp/dxaml/lib/CalendarView_Partial*.cpp` and the month, year, and decade
//! generator hosts. Items are drawn the way `CCalendarViewBaseItemChrome`
//! (`dxaml/xcp/core/core/elements/CalendarViewBaseItemChrome.cpp`) draws them when
//! `CalendarViewBaseItemRoundedChromeEnabled` is set: a circular outer border, an inner
//! border for a selected today, and a strikethrough for blackout dates.

use std::{
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, Bounds, ElementId, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, PathBuilder, Pixels, RenderOnce, Role, ScrollDelta, ScrollEvent, SharedString,
    StatefulInteractiveElement, Styled, Window, canvas, div, point, prelude::FluentBuilder, px,
};
use gpui_winui_core::{
    focus::paint_focus_visual,
    paint::{BackgroundSizing, Chrome, hsla},
    text::{TextSpec, TypeRamp},
    theme,
    visual_state::{CommonState, KeySpline},
};
use gpui_winui_icons::glyphs;
use gpui_winui_theme::{Brush, Color, CornerRadius, Style, Theme, Thickness, keys, styles};

use crate::{
    common::{
        pointer::{keyboard_focused, pointer_state, retained_focus, track_pointer},
        style::StyleExt,
    },
    date_time::date::{Date, DayOfWeek},
};

/// `CalendarView::s_defaultNumberOfWeeks`: rows in the month view.
const WEEKS_IN_VIEW: i64 = 6;
/// `CalendarView::s_numberOfDaysInWeek`.
const DAYS_IN_WEEK: i64 = 7;
/// `m_colsInYearDecadeView` and `m_rowsInYearDecadeView` (default 4 by 4).
const YEAR_DECADE_DIMENSION: i64 = 4;
/// The year span of a decade scope (`CalendarViewGeneratorDecadeViewHost::s_decade`).
const DECADE: i32 = 10;
/// The default `MinDate`/`MaxDate`: 100 years before and after today.
const DEFAULT_YEAR_RANGE: i32 = 100;
/// `WeekDayNames` `Margin="2,2,2,0"` and the view `ScrollViewer`s' `Margin="2"`.
const VIEW_MARGIN: f32 = 2.0;
/// `s_strikethroughFontSizeMultiplier` and `s_strikethroughThickness`.
const STRIKETHROUGH_FONT_SIZE_MULTIPLIER: f32 = 1.25;
const STRIKETHROUGH_THICKNESS: f32 = 1.0;
/// `s_innerBorderThickness`: the inner border of a selected today.
const INNER_BORDER_THICKNESS: f32 = 1.0;
/// `HeaderButtonStates` `ViewChanging`: the header fades in over 0:0:0.167.
const HEADER_FADE: Duration = Duration::from_millis(167);
/// `DisplayModeStates` transitions: the incoming view stays hidden until 0:0:0.150
/// and fades in on `ControlFastOutSlowInKeySpline` until 0:0:0.500.
const VIEW_FADE_DELAY: Duration = Duration::from_millis(150);
const VIEW_FADE_END: Duration = Duration::from_millis(500);

/// `CalendarViewDisplayMode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CalendarViewDisplayMode {
    /// Days of one month.
    #[default]
    Month,
    /// Months of one year.
    Year,
    /// Years of one decade.
    Decade,
}

/// `CalendarViewSelectionMode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CalendarViewSelectionMode {
    /// Dates cannot be selected.
    None,
    /// One date at a time.
    #[default]
    Single,
    /// Any number of dates.
    Multiple,
}

/// The item panel of one display mode, as `CalendarPanel` lays it out: items
/// from `MinDate` to `MaxDate` in rows of `cols`, the month view starting at
/// the column of `MinDate`'s day of the week.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Panel {
    pub mode: CalendarViewDisplayMode,
    pub min: Date,
    pub max: Date,
    pub first_day_of_week: DayOfWeek,
}

impl Panel {
    pub fn cols(&self) -> i64 {
        match self.mode {
            CalendarViewDisplayMode::Month => DAYS_IN_WEEK,
            _ => YEAR_DECADE_DIMENSION,
        }
    }

    pub fn rows(&self) -> i64 {
        match self.mode {
            CalendarViewDisplayMode::Month => WEEKS_IN_VIEW,
            _ => YEAR_DECADE_DIMENSION,
        }
    }

    /// The number of items.
    pub fn count(&self) -> i64 {
        self.index_of(self.max) + 1
    }

    /// `m_monthViewStartIndex`: empty cells before the first item.
    fn start(&self) -> i64 {
        match self.mode {
            CalendarViewDisplayMode::Month => (self.min.day_of_week().index() as i64
                - self.first_day_of_week.index() as i64)
                .rem_euclid(DAYS_IN_WEEK),
            _ => 0,
        }
    }

    /// `CalculateOffsetFromMinDate`.
    pub fn index_of(&self, date: Date) -> i64 {
        match self.mode {
            CalendarViewDisplayMode::Month => date.to_days() - self.min.to_days(),
            CalendarViewDisplayMode::Year => date.month_index() - self.min.month_index(),
            CalendarViewDisplayMode::Decade => i64::from(date.year() - self.min.year()),
        }
    }

    /// `GetDateAt`: the item's date (the first of its month or year).
    pub fn date_at(&self, index: i64) -> Date {
        match self.mode {
            CalendarViewDisplayMode::Month => self.min.add_days(index),
            CalendarViewDisplayMode::Year => self.min.first_of_month().add_months(index),
            CalendarViewDisplayMode::Decade => Date::clamped(self.min.year() + index as i32, 1, 1),
        }
    }

    /// `CoerceDate`.
    pub fn coerce(&self, date: Date) -> Date {
        date.clamp(self.min, self.max)
    }

    /// `GetMinDateOfCurrentScope` for the scope holding `date`.
    pub fn scope_first(&self, date: Date) -> Date {
        let first = match self.mode {
            CalendarViewDisplayMode::Month => date.first_of_month(),
            CalendarViewDisplayMode::Year => Date::clamped(date.year(), 1, 1),
            CalendarViewDisplayMode::Decade => {
                Date::clamped(date.year() - date.year().rem_euclid(DECADE), 1, 1)
            }
        };
        self.coerce(first)
    }

    /// `GetMaxDateOfCurrentScope` for the scope holding `date`.
    pub fn scope_last(&self, date: Date) -> Date {
        let last = match self.mode {
            CalendarViewDisplayMode::Month => date.last_of_month(),
            CalendarViewDisplayMode::Year => Date::clamped(date.year(), 12, 31),
            CalendarViewDisplayMode::Decade => Date::clamped(
                date.year() - date.year().rem_euclid(DECADE) + DECADE - 1,
                12,
                31,
            ),
        };
        self.coerce(last)
    }

    /// Whether `date` is in the scope that holds `scope`.
    pub fn in_scope(&self, date: Date, scope: Date) -> bool {
        let index = self.index_of(date);
        index >= self.index_of(self.scope_first(scope))
            && index <= self.index_of(self.scope_last(scope))
    }

    /// `AddScopes`: `None` past `MinDate` or `MaxDate`.
    pub fn add_scopes(&self, date: Date, scopes: i64) -> Option<Date> {
        let moved = match self.mode {
            CalendarViewDisplayMode::Month => date.add_months(scopes),
            CalendarViewDisplayMode::Year => date.add_years(scopes as i32),
            CalendarViewDisplayMode::Decade => date.add_years(scopes as i32 * DECADE),
        };
        (self.index_of(moved) >= 0 && self.index_of(moved) < self.count()).then_some(moved)
    }

    /// The first date of the scope `scopes` away from the one holding `scope`, stopping at
    /// `MinDate` and `MaxDate` (`OnNavigationButtonClicked`).
    pub fn scroll_scope(&self, scope: Date, scopes: i64) -> Date {
        let limit = if scopes < 0 { self.min } else { self.max };
        self.scope_first(self.add_scopes(scope, scopes).unwrap_or(limit))
    }

    /// The first visible row when the scope holding `scope` is scrolled to the
    /// top, as `CalendarView` snaps a scope's first item to the viewport.
    pub fn first_row(&self, scope: Date) -> i64 {
        let total_rows = (self.start() + self.count() + self.cols() - 1) / self.cols();
        let row = (self.start() + self.index_of(self.scope_first(scope))) / self.cols();
        row.min(total_rows - self.rows()).max(0)
    }

    /// The item index in the cell at `row`, `col`, if there is one.
    pub fn index_at(&self, row: i64, col: i64) -> Option<i64> {
        let index = row * self.cols() + col - self.start();
        (index >= 0 && index < self.count()).then_some(index)
    }

    /// `CopyDate`: moves the fields that `mode` shows from `from` into `into`.
    pub fn copy_date(&self, from: Date, into: Date) -> Date {
        let date = match self.mode {
            CalendarViewDisplayMode::Month => from,
            CalendarViewDisplayMode::Year => Date::clamped(from.year(), from.month(), into.day()),
            CalendarViewDisplayMode::Decade => Date::clamped(from.year(), into.month(), into.day()),
        };
        self.coerce(date)
    }

    /// `OnKeyboardNavigation`: the item a navigation key moves focus to from
    /// `focused`, with `scope` the displayed scope.
    pub fn navigate(&self, key: &str, focused: Date, scope: Date) -> Option<Date> {
        let index = self.index_of(focused);
        let target = match key {
            "home" => self.index_of(self.scope_first(scope)),
            "end" => self.index_of(self.scope_last(scope)),
            "pageup" | "pagedown" => {
                let scopes = if key == "pageup" { -1 } else { 1 };
                match self.add_scopes(focused, scopes) {
                    Some(date) => self.index_of(self.coerce(date)),
                    None if key == "pageup" => 0,
                    None => self.count() - 1,
                }
            }
            "left" | "right" | "up" | "down" => {
                let step = match key {
                    "left" => -1,
                    "right" => 1,
                    "up" => -self.cols(),
                    _ => self.cols(),
                };
                let target = index + step;
                if target < 0 || target >= self.count() {
                    return None;
                }
                target
            }
            _ => return None,
        };
        (target != index).then(|| self.copy_date(self.date_at(target), focused))
    }

    /// `TemplateSettings.HeaderText` for the scope holding `scope`.
    pub fn header_text(&self, scope: Date) -> String {
        match self.mode {
            // The `month year` formatter.
            CalendarViewDisplayMode::Month => format!("{} {}", scope.month_name(), scope.year()),
            // The `year` formatter.
            CalendarViewDisplayMode::Year => scope.year().to_string(),
            // `CalendarViewGeneratorDecadeViewHost`: first and last year joined by " - ".
            CalendarViewDisplayMode::Decade => {
                let first = scope.year() - scope.year().rem_euclid(DECADE);
                format!("{} - {}", first, first + DECADE - 1)
            }
        }
    }
}

type DatesHandler = Rc<dyn Fn(&[Date], &mut Window, &mut App)>;
type BlackoutFn = Rc<dyn Fn(Date) -> bool>;

/// A WinUI `CalendarView`: a calendar to browse and select dates in.
///
/// ```
/// use gpui_winui_controls::date_time::{CalendarView, CalendarViewSelectionMode};
///
/// let calendar = CalendarView::new("calendar")
///     .selection_mode(CalendarViewSelectionMode::Multiple)
///     .on_selected_dates_changed(|dates, _, _| println!("{} dates", dates.len()));
/// ```
#[derive(IntoElement)]
pub struct CalendarView {
    id: ElementId,
    selection_mode: CalendarViewSelectionMode,
    selected_dates: Option<Vec<Date>>,
    on_selected_dates_changed: Option<DatesHandler>,
    min_date: Option<Date>,
    max_date: Option<Date>,
    today_highlighted: bool,
    group_label_visible: bool,
    out_of_scope_enabled: bool,
    blackout: Option<BlackoutFn>,
    display_mode: CalendarViewDisplayMode,
    display_date: Option<Date>,
    first_day_of_week: DayOfWeek,
    disabled: bool,
    corner_radius: Option<CornerRadius>,
    border_thickness: Option<Thickness>,
    focus: Option<FocusHandle>,
}

impl CalendarView {
    /// Creates a calendar view.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            selection_mode: CalendarViewSelectionMode::Single,
            selected_dates: None,
            on_selected_dates_changed: None,
            min_date: None,
            max_date: None,
            today_highlighted: true,
            group_label_visible: false,
            out_of_scope_enabled: true,
            blackout: None,
            display_mode: CalendarViewDisplayMode::Month,
            display_date: None,
            first_day_of_week: DayOfWeek::Sunday,
            disabled: false,
            corner_radius: None,
            border_thickness: None,
            focus: None,
        }
    }

    /// `SelectionMode`.
    pub fn selection_mode(mut self, mode: CalendarViewSelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    /// `SelectedDates`. Without it the view keeps its own selection.
    pub fn selected_dates(mut self, dates: impl IntoIterator<Item = Date>) -> Self {
        self.selected_dates = Some(dates.into_iter().collect());
        self
    }

    /// Handles `SelectedDatesChanged` with the new selection.
    pub fn on_selected_dates_changed(
        mut self,
        handler: impl Fn(&[Date], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selected_dates_changed = Some(Rc::new(handler));
        self
    }

    /// `MinDate` (100 years before today by default).
    pub fn min_date(mut self, date: Date) -> Self {
        self.min_date = Some(date);
        self
    }

    /// `MaxDate` (100 years after today by default).
    pub fn max_date(mut self, date: Date) -> Self {
        self.max_date = Some(date);
        self
    }

    /// `IsTodayHighlighted` (on by default).
    pub fn today_highlighted(mut self, highlighted: bool) -> Self {
        self.today_highlighted = highlighted;
        self
    }

    /// `IsGroupLabelVisible`: the month above the first day of each month, and
    /// the year above January.
    pub fn group_label_visible(mut self, visible: bool) -> Self {
        self.group_label_visible = visible;
        self
    }

    /// `IsOutOfScopeEnabled` (on by default): items outside the shown month,
    /// year, or decade use the out-of-scope brushes.
    pub fn out_of_scope_enabled(mut self, enabled: bool) -> Self {
        self.out_of_scope_enabled = enabled;
        self
    }

    /// Marks dates as blackout (`CalendarViewDayItem.IsBlackout`, which apps set
    /// in `CalendarViewDayItemChanging`): they cannot be selected.
    pub fn blackout(mut self, is_blackout: impl Fn(Date) -> bool + 'static) -> Self {
        self.blackout = Some(Rc::new(is_blackout));
        self
    }

    /// The initial `DisplayMode`.
    pub fn display_mode(mut self, mode: CalendarViewDisplayMode) -> Self {
        self.display_mode = mode;
        self
    }

    /// `SetDisplayDate`: the date shown first (today by default).
    pub fn display_date(mut self, date: Date) -> Self {
        self.display_date = Some(date);
        self
    }

    /// `FirstDayOfWeek` (Sunday by default).
    pub fn first_day_of_week(mut self, day: DayOfWeek) -> Self {
        self.first_day_of_week = day;
        self
    }

    /// Sets `IsEnabled` to the opposite of `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets `CornerRadius`, replacing the style's.
    pub fn corner_radius(mut self, radius: CornerRadius) -> Self {
        self.corner_radius = Some(radius);
        self
    }

    /// Sets `BorderThickness`, replacing the style's.
    pub fn border_thickness(mut self, thickness: Thickness) -> Self {
        self.border_thickness = Some(thickness);
        self
    }

    /// Uses `focus` for the item panel, so that a container can move focus to it.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }
}

/// The retained state of a calendar view.
struct CalendarState {
    initialized: bool,
    mode: CalendarViewDisplayMode,
    /// A date in the displayed scope.
    scope: Date,
    /// `m_lastDisplayedDate`: the focused item's date.
    focused: Date,
    /// The selection when the app does not control it.
    selected: Vec<Date>,
    mode_changed_at: Option<Instant>,
    wheel: f32,
}

impl Default for CalendarState {
    fn default() -> Self {
        let today = Date::today();
        Self {
            initialized: false,
            mode: CalendarViewDisplayMode::Month,
            scope: today,
            focused: today,
            selected: Vec::new(),
            mode_changed_at: None,
            wheel: 0.0,
        }
    }
}

/// The brushes a `CalendarView` style sets for its items.
#[derive(Clone)]
struct ItemBrushes {
    style: Style,
}

impl ItemBrushes {
    fn get(&self, property: &str) -> Brush {
        self.style
            .brush(property)
            .unwrap_or(Brush::Solid(Color::TRANSPARENT))
    }
}

/// The state flags `CCalendarViewBaseItemChrome` draws from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ItemFlags {
    pub today: bool,
    pub selected: bool,
    pub blackout: bool,
    pub out_of_scope: bool,
    pub hovered: bool,
    pub pressed: bool,
    pub disabled: bool,
}

impl ItemFlags {
    /// `GetItemBackgroundBrush` with rounded chrome.
    fn background(self) -> &'static str {
        if self.disabled {
            if self.today {
                "TodayDisabledBackground"
            } else {
                "CalendarItemDisabledBackground"
            }
        } else if self.today {
            if self.blackout {
                "TodayBlackoutBackground"
            } else if self.pressed {
                "TodayPressedBackground"
            } else if self.hovered {
                "TodayHoverBackground"
            } else {
                "TodayBackground"
            }
        } else if self.blackout {
            "BlackoutBackground"
        } else if self.pressed {
            "CalendarItemPressedBackground"
        } else if self.hovered {
            "CalendarItemHoverBackground"
        } else if self.out_of_scope {
            "OutOfScopeBackground"
        } else {
            "CalendarItemBackground"
        }
    }

    /// `GetItemBorderBrush(forFocus: false)` with rounded chrome.
    fn border(self) -> Option<&'static str> {
        if self.today {
            self.disabled.then_some("SelectedDisabledBorderBrush")
        } else if self.selected && !self.blackout {
            Some(if self.disabled {
                "SelectedDisabledBorderBrush"
            } else if self.pressed {
                "SelectedPressedBorderBrush"
            } else if self.hovered {
                "SelectedHoverBorderBrush"
            } else {
                "SelectedBorderBrush"
            })
        } else if self.pressed {
            Some(if self.blackout {
                "CalendarItemBorderBrush"
            } else {
                "PressedBorderBrush"
            })
        } else if self.hovered {
            Some(if self.blackout {
                "CalendarItemBorderBrush"
            } else {
                "HoverBorderBrush"
            })
        } else {
            Some("CalendarItemBorderBrush")
        }
    }

    /// `GetTextBlockForeground` with rounded chrome.
    pub fn foreground(self) -> &'static str {
        if self.disabled {
            if self.today {
                "TodayForeground"
            } else if self.selected {
                "SelectedDisabledForeground"
            } else {
                "DisabledForeground"
            }
        } else if self.today {
            if self.blackout {
                "TodayBlackoutForeground"
            } else {
                "TodayForeground"
            }
        } else if self.blackout {
            "BlackoutForeground"
        } else if self.selected {
            if self.pressed {
                "SelectedPressedForeground"
            } else if self.hovered {
                "SelectedHoverForeground"
            } else {
                "SelectedForeground"
            }
        } else if self.pressed {
            if self.out_of_scope {
                "OutOfScopePressedForeground"
            } else {
                "PressedForeground"
            }
        } else if self.out_of_scope {
            if self.hovered {
                "OutOfScopeHoverForeground"
            } else {
                "OutOfScopeForeground"
            }
        } else {
            "CalendarItemForeground"
        }
    }

    /// `SetBlackoutStrikethroughBrush`.
    fn strikethrough(self) -> Option<&'static str> {
        self.blackout.then_some(if self.today {
            "TodayForeground"
        } else if self.disabled {
            "DisabledForeground"
        } else {
            "BlackoutStrikethroughBrush"
        })
    }
}

fn is_transparent(brush: &Brush) -> bool {
    matches!(brush, Brush::Solid(color) if color.to_argb() >> 24 == 0)
}

/// What a click or Enter on an item does.
#[derive(Clone)]
struct Actions {
    state: gpui::Entity<CalendarState>,
    panel_focus: FocusHandle,
    selection_mode: CalendarViewSelectionMode,
    controlled: Option<Vec<Date>>,
    on_change: Option<DatesHandler>,
    blackout: Option<BlackoutFn>,
    min: Date,
    max: Date,
    first_day_of_week: DayOfWeek,
}

impl Actions {
    fn panel(&self, mode: CalendarViewDisplayMode) -> Panel {
        Panel {
            mode,
            min: self.min,
            max: self.max,
            first_day_of_week: self.first_day_of_week,
        }
    }

    fn selection(&self, cx: &App) -> Vec<Date> {
        self.controlled
            .clone()
            .unwrap_or_else(|| self.state.read(cx).selected.clone())
    }

    fn set_mode(&self, mode: CalendarViewDisplayMode, cx: &mut App) {
        let reduce_motion = cx.reduce_motion();
        self.state.update(cx, |state, cx| {
            if state.mode != mode {
                state.mode = mode;
                state.scope = state.focused;
                state.mode_changed_at = (!reduce_motion).then(Instant::now);
                cx.notify();
            }
        });
    }

    /// `OnSelectDayItem`.
    fn select_day(&self, date: Date, window: &mut Window, cx: &mut App) {
        if self.selection_mode == CalendarViewSelectionMode::None
            || self
                .blackout
                .as_ref()
                .is_some_and(|blackout| blackout(date))
        {
            return;
        }
        let mut selection = self.selection(cx);
        if selection.contains(&date) {
            selection.retain(|selected| *selected != date);
        } else {
            if self.selection_mode == CalendarViewSelectionMode::Single {
                selection.clear();
            }
            selection.push(date);
        }
        if self.controlled.is_none() {
            let selection = selection.clone();
            self.state.update(cx, |state, cx| {
                state.selected = selection;
                cx.notify();
            });
        }
        if let Some(on_change) = &self.on_change {
            on_change(&selection, window, cx);
        }
    }

    /// Activates the item at `date` in `mode` (tap, Enter, or Space).
    fn activate(
        &self,
        mode: CalendarViewDisplayMode,
        date: Date,
        window: &mut Window,
        cx: &mut App,
    ) {
        let panel = self.panel(mode);
        self.state.update(cx, |state, cx| {
            state.focused = panel.copy_date(date, state.focused);
            cx.notify();
        });
        match mode {
            CalendarViewDisplayMode::Month => self.select_day(date, window, cx),
            // `OnSelectMonthYearItem`: open the next view down.
            CalendarViewDisplayMode::Year => self.set_mode(CalendarViewDisplayMode::Month, cx),
            CalendarViewDisplayMode::Decade => self.set_mode(CalendarViewDisplayMode::Year, cx),
        }
    }

    /// `CalendarView::OnKeyDown` for a key pressed on an item.
    fn key_down(&self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) -> bool {
        let keystroke = &event.keystroke;
        let mode = self.state.read(cx).mode;
        let modifiers = keystroke.modifiers;
        let key = keystroke.key.as_str();
        if !modifiers.modified() {
            if matches!(key, "enter" | "space") {
                let focused = self.state.read(cx).focused;
                let panel = self.panel(mode);
                let date = panel.date_at(panel.index_of(focused));
                let date = if mode == CalendarViewDisplayMode::Month {
                    focused
                } else {
                    date
                };
                self.activate(mode, date, window, cx);
                return true;
            }
            let panel = self.panel(mode);
            let (focused, scope) = {
                let state = self.state.read(cx);
                (state.focused, state.scope)
            };
            if matches!(
                key,
                "home" | "end" | "pageup" | "pagedown" | "left" | "right" | "up" | "down"
            ) {
                if let Some(date) = panel.navigate(key, focused, scope) {
                    self.state.update(cx, |state, cx| {
                        state.focused = date;
                        // `FocusItem` scrolls the item into view.
                        if !panel.in_scope(date, state.scope) {
                            state.scope = date;
                        }
                        cx.notify();
                    });
                }
                return true;
            }
        } else if modifiers.control
            && !modifiers.alt
            && !modifiers.shift
            && matches!(key, "up" | "down")
        {
            let new_mode = match (mode, key) {
                (CalendarViewDisplayMode::Month, "up") => CalendarViewDisplayMode::Year,
                (CalendarViewDisplayMode::Year, "up") => CalendarViewDisplayMode::Decade,
                (CalendarViewDisplayMode::Year, _) => CalendarViewDisplayMode::Month,
                (CalendarViewDisplayMode::Decade, "down") => CalendarViewDisplayMode::Year,
                _ => mode,
            };
            if new_mode != mode {
                self.set_mode(new_mode, cx);
                return true;
            }
        }
        false
    }
}

/// The sizes the template's parts take.
struct Metrics {
    /// One month-view cell: `CalendarViewDayItem` `MinWidth`/`MinHeight` plus its `Margin`.
    day_cell: f32,
    day_margin: Thickness,
    day_padding: Thickness,
    day_focus_margin: Thickness,
    weekday_height: f32,
    views_width: f32,
    views_height: f32,
}

impl RenderOnce for CalendarView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let style = theme.control_style("CalendarView", Some(styles::DEFAULT_CALENDAR_VIEW_STYLE));
        let day_style = theme.control_style("CalendarViewDayItem", None);
        let brushes = ItemBrushes {
            style: style.clone(),
        };
        let today = Date::today();
        let min = self
            .min_date
            .unwrap_or_else(|| Date::clamped(today.year() - DEFAULT_YEAR_RANGE, 1, 1));
        let max = self
            .max_date
            .unwrap_or_else(|| Date::clamped(today.year() + DEFAULT_YEAR_RANGE, 12, 31))
            .max(min);

        let state = window.use_keyed_state((self.id.clone(), "state"), cx, |_, _| {
            CalendarState::default()
        });
        if !state.read(cx).initialized {
            let start = self.display_date.unwrap_or(today).clamp(min, max);
            let mode = self.display_mode;
            state.update(cx, |state, _| {
                state.initialized = true;
                state.mode = mode;
                state.scope = start;
                state.focused = start;
            });
        } else {
            // Keep the retained dates inside a changed range.
            state.update(cx, |state, _| {
                state.focused = state.focused.clamp(min, max);
                state.scope = state.scope.clamp(min, max);
            });
        }
        // `OnSelectionModeChanged`: `None` clears the selection and `Single`
        // keeps only the first date.
        if self.selected_dates.is_none() {
            let mode = self.selection_mode;
            state.update(cx, |state, _| match mode {
                CalendarViewSelectionMode::None => state.selected.clear(),
                CalendarViewSelectionMode::Single => state.selected.truncate(1),
                CalendarViewSelectionMode::Multiple => {}
            });
        }
        let panel_focus = match &self.focus {
            Some(focus) => focus.clone(),
            None => retained_focus((self.id.clone(), "panel-focus"), window, cx),
        };
        let actions = Actions {
            state: state.clone(),
            panel_focus: panel_focus.clone(),
            selection_mode: self.selection_mode,
            controlled: self.selected_dates.clone(),
            on_change: self.on_selected_dates_changed.clone(),
            blackout: self.blackout.clone(),
            min,
            max,
            first_day_of_week: self.first_day_of_week,
        };
        let (mode, scope, focused, mode_changed_at) = {
            let state = state.read(cx);
            (
                state.mode,
                state.scope,
                state.focused,
                state.mode_changed_at,
            )
        };
        let panel = actions.panel(mode);
        let selection = actions.selection(cx);
        let disabled = self.disabled;

        // Template metrics.
        let day_min = day_style.number("MinWidth").unwrap_or_default() as f32;
        let day_margin = day_style.thickness("Margin").unwrap_or_default();
        let metrics = {
            let weekday_spec = weekday_text(&theme);
            let weekday_margin = theme.thickness(keys::CALENDAR_VIEW_WEEK_DAY_MARGIN);
            let weekday_padding = theme.thickness(keys::CALENDAR_VIEW_WEEK_DAY_PADDING);
            let day_cell = day_min + day_margin.left + day_margin.right;
            let weekday_height = f32::from(weekday_spec.line_height(window))
                + weekday_padding.top
                + weekday_padding.bottom
                + weekday_margin.top
                + weekday_margin.bottom;
            Metrics {
                day_cell,
                day_margin,
                day_padding: day_style.thickness("Padding").unwrap_or_default(),
                day_focus_margin: day_style
                    .thickness("FocusVisualMargin")
                    .unwrap_or(Thickness::uniform(-3.0)),
                weekday_height,
                views_width: day_cell * DAYS_IN_WEEK as f32 + 2.0 * VIEW_MARGIN,
                views_height: VIEW_MARGIN
                    + weekday_height
                    + day_cell * WEEKS_IN_VIEW as f32
                    + 2.0 * VIEW_MARGIN,
            }
        };

        let border_thickness = self
            .border_thickness
            .or_else(|| style.thickness("BorderThickness"))
            .unwrap_or_default();
        let corner_radius = self
            .corner_radius
            .or_else(|| style.corner_radius("CornerRadius"))
            .unwrap_or_default();
        let border_brush = style
            .brush("BorderBrush")
            .unwrap_or(Brush::Solid(Color::TRANSPARENT));
        let background = style
            .brush("Background")
            .unwrap_or(Brush::Solid(Color::TRANSPARENT));
        let foreground = style
            .brush("Foreground")
            .map(|brush| brush.representative_color())
            .unwrap_or_default();

        // Transitions.
        let now = Instant::now();
        let elapsed = mode_changed_at.map(|start| now.saturating_duration_since(start));
        let spline = KeySpline::resource(&theme, keys::CONTROL_FAST_OUT_SLOW_IN_KEY_SPLINE);
        let (view_opacity, header_opacity) = match elapsed {
            Some(elapsed) if elapsed < VIEW_FADE_END => {
                window.request_animation_frame();
                let view = if elapsed < VIEW_FADE_DELAY {
                    0.0
                } else {
                    let t = (elapsed - VIEW_FADE_DELAY).as_secs_f32()
                        / (VIEW_FADE_END - VIEW_FADE_DELAY).as_secs_f32();
                    spline.easing().sample(t)
                };
                let header = (elapsed.as_secs_f32() / HEADER_FADE.as_secs_f32()).min(1.0);
                (view, header)
            }
            _ => (1.0, 1.0),
        };

        // Header row.
        let has_before = panel.index_of(panel.scope_first(scope)) > 0;
        let has_after = panel.index_of(panel.scope_last(scope)) < panel.count() - 1;
        let header = self.render_header(
            &panel,
            scope,
            mode,
            has_before,
            has_after,
            foreground,
            header_opacity,
            &actions,
            &theme,
            window,
            cx,
        );

        // Views.
        let panel_focused = keyboard_focused(&panel_focus, window);
        let views = match mode {
            CalendarViewDisplayMode::Month => self.render_month(
                &panel,
                &metrics,
                &brushes,
                &theme,
                scope,
                focused,
                panel_focused,
                today,
                &selection,
                disabled,
                &actions,
                window,
                cx,
            ),
            _ => self.render_year_decade(
                &panel,
                &metrics,
                &brushes,
                &theme,
                scope,
                focused,
                panel_focused,
                today,
                disabled,
                &actions,
                window,
                cx,
            ),
        };
        let key_actions = actions.clone();
        let wheel_state = state.clone();
        let wheel_panel = panel;
        let wheel_step = metrics.day_cell * 3.0;
        let views = div()
            .id((self.id.clone(), "views"))
            .role(Role::Grid)
            .track_focus(&panel_focus)
            .when(!disabled, |views| {
                views
                    .on_key_down(move |event, window, cx| {
                        if key_actions.key_down(event, window, cx) {
                            cx.stop_propagation();
                        }
                    })
                    .on_scroll(move |event: &ScrollEvent, _, cx| {
                        let steps = match event.delta {
                            // A horizontal wheel does not scroll (`0.0.signum()` is 1).
                            ScrollDelta::Lines(lines) if lines.y == 0.0 => 0,
                            ScrollDelta::Lines(lines) => -lines.y.signum() as i64,
                            ScrollDelta::Pixels(pixels) => {
                                let mut steps = 0;
                                wheel_state.update(cx, |state, _| {
                                    state.wheel -= f32::from(pixels.y);
                                    while state.wheel >= wheel_step {
                                        state.wheel -= wheel_step;
                                        steps += 1;
                                    }
                                    while state.wheel <= -wheel_step {
                                        state.wheel += wheel_step;
                                        steps -= 1;
                                    }
                                });
                                steps
                            }
                        };
                        if steps != 0 {
                            wheel_state.update(cx, |state, cx| {
                                state.scope = wheel_panel.scroll_scope(state.scope, steps);
                                cx.notify();
                            });
                            cx.stop_propagation();
                        }
                    })
            })
            .w(px(metrics.views_width))
            .h(px(metrics.views_height))
            .relative()
            .opacity(view_opacity)
            .child(views);

        let chrome = Chrome {
            background,
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: border_brush.clone(),
            border_thickness,
            corner_radius,
        };
        let divider = border_brush.representative_color();
        div()
            .id(self.id.clone())
            .flex()
            .flex_col()
            .flex_none()
            .relative()
            .pl(px(border_thickness.left))
            .pt(px(border_thickness.top))
            .pr(px(border_thickness.right))
            .pb(px(border_thickness.bottom))
            .child(crate::common::presenter::chrome_layer(chrome))
            .child(header)
            // `<Border Grid.Row="1" Height="1" Background="{TemplateBinding BorderBrush}" />`.
            .child(div().h(px(1.0)).bg(hsla(divider)))
            .child(views)
    }
}

/// `WeekDayNameStyle`: `CaptionTextBlockStyle` in `CalendarViewWeekDayFontWeight`.
fn weekday_text(theme: &Theme) -> TextSpec {
    TextSpec::ramp(theme, TypeRamp::Caption).with_weight(f32::from(
        theme
            .font_weight(keys::CALENDAR_VIEW_WEEK_DAY_FONT_WEIGHT)
            .0,
    ))
}

/// The font of an item's main text or label (`XamlAutoFontFamily` setters).
fn item_text(theme: &Theme, size_key: gpui_winui_theme::ResourceKey, weight: f32) -> TextSpec {
    TextSpec::new("XamlAutoFontFamily", theme.double(size_key) as f32, weight)
}

impl CalendarView {
    #[allow(clippy::too_many_arguments)]
    fn render_header(
        &self,
        panel: &Panel,
        scope: Date,
        mode: CalendarViewDisplayMode,
        has_before: bool,
        has_after: bool,
        foreground: Color,
        opacity: f32,
        actions: &Actions,
        theme: &Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let disabled = self.disabled;
        let radius = theme.corner_radius(keys::CONTROL_CORNER_RADIUS);
        let focus_margin =
            theme.thickness(keys::CALENDAR_VIEW_NAVIGATION_BUTTON_FOCUS_VISUAL_MARGIN);
        // `HeaderNavigationButtonStyle` and `NavigationButtonStyle` share the
        // `CommonStates` background and border setters.
        let button =
            |id: &'static str, enabled: bool, header: bool, window: &mut Window, cx: &mut App| {
                let pointer = pointer_state((self.id.clone(), id), window, cx);
                let focus = retained_focus(
                    (ElementId::from((self.id.clone(), id)), "focus"),
                    window,
                    cx,
                );
                let common = pointer.read(cx).common_state(!enabled);
                let background = match common {
                    CommonState::PointerOver => {
                        keys::CALENDAR_VIEW_NAVIGATION_BUTTON_BACKGROUND_POINTER_OVER
                    }
                    CommonState::Pressed => {
                        keys::CALENDAR_VIEW_NAVIGATION_BUTTON_BACKGROUND_PRESSED
                    }
                    _ => keys::CALENDAR_VIEW_NAVIGATION_BUTTON_BACKGROUND,
                };
                let border = match common {
                    CommonState::PointerOver => {
                        keys::CALENDAR_VIEW_NAVIGATION_BUTTON_BORDER_BRUSH_POINTER_OVER
                    }
                    _ => keys::CALENDAR_VIEW_NAVIGATION_BUTTON_BORDER_BRUSH,
                };
                let text = match (header, common) {
                    (_, CommonState::Normal) => foreground,
                    (true, CommonState::PointerOver) => theme.color(
                        keys::CALENDAR_VIEW_HEADER_NAVIGATION_BUTTON_FOREGROUND_POINTER_OVER,
                    ),
                    (true, CommonState::Pressed) => {
                        theme.color(keys::CALENDAR_VIEW_HEADER_NAVIGATION_BUTTON_FOREGROUND_PRESSED)
                    }
                    (true, CommonState::Disabled) => theme
                        .color(keys::CALENDAR_VIEW_HEADER_NAVIGATION_BUTTON_FOREGROUND_DISABLED),
                    (false, CommonState::PointerOver) => {
                        theme.color(keys::CALENDAR_VIEW_NAVIGATION_BUTTON_FOREGROUND_POINTER_OVER)
                    }
                    (false, CommonState::Pressed) => {
                        theme.color(keys::CALENDAR_VIEW_NAVIGATION_BUTTON_FOREGROUND_PRESSED)
                    }
                    (false, CommonState::Disabled) => {
                        theme.color(keys::CALENDAR_VIEW_NAVIGATION_BUTTON_FOREGROUND_DISABLED)
                    }
                };
                let chrome = Chrome {
                    background: theme.brush(background),
                    background_sizing: BackgroundSizing::InnerBorderEdge,
                    border_brush: theme.brush(border),
                    // The styles set no `BorderThickness`.
                    border_thickness: Thickness::default(),
                    corner_radius: radius,
                };
                let focus_visual = keyboard_focused(&focus, window).then_some(focus_margin);
                let element = gpui_base::Button::new((self.id.clone(), id))
                    .track_focus(&focus)
                    .disabled(!enabled)
                    .relative()
                    .text_color(hsla(text))
                    .child(crate::common::presenter::chrome_layer_with_focus(
                        chrome,
                        focus_visual,
                        theme,
                    ));
                track_pointer(element, &pointer)
            };

        // `HeaderButton`: enabled while a larger view exists (`HasMoreViews`).
        let header_enabled = !disabled && mode != CalendarViewDisplayMode::Decade;
        let header_padding = theme.thickness(keys::CALENDAR_VIEW_HEADER_NAVIGATION_BUTTON_PADDING);
        let header_margin = theme.thickness(keys::CALENDAR_VIEW_HEADER_NAVIGATION_BUTTON_MARGIN);
        let header_text = TextSpec::control(theme)
            .with_size(theme.double(keys::CALENDAR_VIEW_HEADER_NAVIGATION_BUTTON_FONT_SIZE) as f32)
            .with_weight(f32::from(
                theme
                    .font_weight(keys::CALENDAR_VIEW_HEADER_NAVIGATION_FONT_WEIGHT)
                    .0,
            ));
        let header_actions = actions.clone();
        let header_button = button("header", header_enabled, true, window, cx)
            .accessibility_label(panel.header_text(scope))
            .justify_start()
            .flex_1()
            .min_w_0()
            .ml(px(header_margin.left))
            .mt(px(header_margin.top))
            .mr(px(header_margin.right))
            .mb(px(header_margin.bottom))
            .pl(px(header_padding.left))
            .pt(px(header_padding.top))
            .pr(px(header_padding.right))
            .pb(px(header_padding.bottom))
            .font(header_text.font())
            .text_size(header_text.size)
            .line_height(header_text.line_height(window))
            .on_click(move |_, _, cx| {
                // `OnHeaderButtonClicked`: switch to the next larger view.
                let mode = header_actions.state.read(cx).mode;
                let next = match mode {
                    CalendarViewDisplayMode::Month => CalendarViewDisplayMode::Year,
                    _ => CalendarViewDisplayMode::Decade,
                };
                header_actions.set_mode(next, cx);
            })
            .child(
                div()
                    .opacity(opacity)
                    .whitespace_nowrap()
                    .child(panel.header_text(scope)),
            );

        let nav_padding = theme.thickness(keys::CALENDAR_VIEW_NAVIGATION_BUTTON_PADDING);
        let glyph = TextSpec::symbol(
            theme,
            theme.double(keys::CALENDAR_VIEW_NAVIGATION_BUTTON_FONT_SIZE) as f32,
        );
        let glyph_line = glyph.line_height(window);
        let nav = |id: &'static str,
                   enabled: bool,
                   margin: Thickness,
                   symbol: char,
                   scopes: i64,
                   window: &mut Window,
                   cx: &mut App| {
            let nav_actions = actions.clone();
            button(id, !disabled && enabled, false, window, cx)
                .flex_none()
                .ml(px(margin.left))
                .mt(px(margin.top))
                .mr(px(margin.right))
                .mb(px(margin.bottom))
                .pl(px(nav_padding.left))
                .pt(px(nav_padding.top))
                .pr(px(nav_padding.right))
                .pb(px(nav_padding.bottom))
                .font(glyph.font())
                .text_size(glyph.size)
                .line_height(glyph_line)
                .on_click(move |_, _, cx| {
                    let panel = nav_actions.panel(mode);
                    nav_actions.state.update(cx, |state, cx| {
                        state.scope = panel.scroll_scope(state.scope, scopes);
                        state.focused = panel.copy_date(state.scope, state.focused);
                        cx.notify();
                    });
                })
                .child(div().child(symbol.to_string()))
        };
        let previous = nav(
            "previous",
            has_before,
            theme.thickness(keys::CALENDAR_VIEW_NAVIGATION_PREVIOUS_BUTTON_MARGIN),
            glyphs::CARET_UP_SOLID8.char(),
            -1,
            window,
            cx,
        )
        .accessibility_label("Previous");
        let next = nav(
            "next",
            has_after,
            theme.thickness(keys::CALENDAR_VIEW_NAVIGATION_NEXT_BUTTON_MARGIN),
            glyphs::CARET_DOWN_SOLID8.char(),
            1,
            window,
            cx,
        )
        .accessibility_label("Next");
        div()
            .flex()
            .flex_row()
            .items_stretch()
            .child(header_button)
            .child(previous)
            .child(next)
            .into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    fn render_month(
        &self,
        panel: &Panel,
        metrics: &Metrics,
        brushes: &ItemBrushes,
        theme: &Theme,
        scope: Date,
        focused: Date,
        panel_focused: bool,
        today: Date,
        selection: &[Date],
        disabled: bool,
        actions: &Actions,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        // `WeekDayNames`.
        let weekday_spec = weekday_text(theme);
        let weekday_color = if disabled {
            theme.color(keys::CALENDAR_VIEW_WEEK_DAY_FOREGROUND_DISABLED)
        } else {
            brushes.get("CalendarItemForeground").representative_color()
        };
        let weekdays = (0..DAYS_IN_WEEK).map(|column| {
            let day = DayOfWeek::from_index(panel.first_day_of_week.index() as i64 + column);
            div()
                .w(px(metrics.day_cell))
                .h(px(metrics.weekday_height))
                .flex()
                .items_center()
                .justify_center()
                .whitespace_nowrap()
                .child(day.shortest_name())
        });
        let weekday_row = div()
            .mt(px(VIEW_MARGIN))
            .mx(px(VIEW_MARGIN))
            .flex()
            .flex_row()
            .font(weekday_spec.font())
            .text_size(weekday_spec.size)
            .line_height(weekday_spec.line_height(window))
            .text_color(hsla(weekday_color))
            .children(weekdays);

        let first_row = panel.first_row(scope);
        let font_size = keys::CALENDAR_VIEW_DAY_ITEM_FONT_SIZE;
        let today_weight = f32::from(theme.font_weight(keys::CALENDAR_VIEW_TODAY_FONT_WEIGHT).0);
        let label_spec = item_text(
            theme,
            keys::CALENDAR_VIEW_FIRST_OF_MONTH_LABEL_FONT_SIZE,
            400.0,
        );
        let mut rows = Vec::new();
        for row in 0..panel.rows() {
            let mut cells = Vec::new();
            for col in 0..panel.cols() {
                let Some(index) = panel.index_at(first_row + row, col) else {
                    cells.push(div().size(px(metrics.day_cell)).into_any_element());
                    continue;
                };
                let date = panel.date_at(index);
                let is_today = self.today_highlighted && date == today;
                let spec = item_text(
                    theme,
                    font_size,
                    if is_today { today_weight } else { 400.0 },
                );
                let label = (self.group_label_visible && date.day() == 1)
                    .then(|| SharedString::from(date.month_abbreviation()));
                let item = Item {
                    key: SharedString::from(format!("{}-day-{}", self.id, date)),
                    date,
                    mode: CalendarViewDisplayMode::Month,
                    text: date.day().to_string().into(),
                    label,
                    flags: ItemFlags {
                        today: is_today,
                        selected: selection.contains(&date),
                        blackout: self
                            .blackout
                            .as_ref()
                            .is_some_and(|blackout| blackout(date)),
                        out_of_scope: self.out_of_scope_enabled && !panel.in_scope(date, scope),
                        disabled,
                        ..Default::default()
                    },
                    focused: panel_focused && date == focused,
                    width: metrics.day_cell,
                    height: metrics.day_cell,
                    margin: metrics.day_margin,
                    padding: metrics.day_padding,
                    text_margin: theme.thickness(keys::CALENDAR_VIEW_DAY_ITEM_MARGIN),
                    label_margin: theme.thickness(keys::CALENDAR_VIEW_FIRST_OF_MONTH_LABEL_MARGIN),
                    focus_margin: metrics.day_focus_margin,
                    spec,
                    label_spec: label_spec.clone(),
                };
                cells.push(item.render(brushes, theme, actions, window, cx));
            }
            rows.push(div().flex().flex_row().children(cells));
        }
        div()
            .flex()
            .flex_col()
            .child(weekday_row)
            .child(div().m(px(VIEW_MARGIN)).flex().flex_col().children(rows))
            .into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    fn render_year_decade(
        &self,
        panel: &Panel,
        metrics: &Metrics,
        brushes: &ItemBrushes,
        theme: &Theme,
        scope: Date,
        focused: Date,
        panel_focused: bool,
        today: Date,
        disabled: bool,
        actions: &Actions,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let width = (metrics.views_width - 2.0 * VIEW_MARGIN) / panel.cols() as f32;
        let height = (metrics.views_height - 2.0 * VIEW_MARGIN) / panel.rows() as f32;
        let first_row = panel.first_row(scope);
        let today_weight = f32::from(theme.font_weight(keys::CALENDAR_VIEW_TODAY_FONT_WEIGHT).0);
        let label_spec = item_text(
            theme,
            keys::CALENDAR_VIEW_FIRST_OF_YEAR_DECADE_LABEL_FONT_SIZE,
            400.0,
        );
        let year_view = panel.mode == CalendarViewDisplayMode::Year;
        let mut rows = Vec::new();
        for row in 0..panel.rows() {
            let mut cells = Vec::new();
            for col in 0..panel.cols() {
                let Some(index) = panel.index_at(first_row + row, col) else {
                    cells.push(div().w(px(width)).h(px(height)).into_any_element());
                    continue;
                };
                let date = panel.date_at(index);
                let is_today = self.today_highlighted
                    && if year_view {
                        date.month_index() == today.month_index()
                    } else {
                        date.year() == today.year()
                    };
                let (text, label): (SharedString, Option<SharedString>) = if year_view {
                    (
                        date.month_abbreviation().into(),
                        (self.group_label_visible && date.month() == 1)
                            .then(|| date.year().to_string().into()),
                    )
                } else {
                    (date.year().to_string().into(), None)
                };
                let item = Item {
                    key: SharedString::from(format!(
                        "{}-{}-{}",
                        self.id,
                        if year_view { "month" } else { "year" },
                        index
                    )),
                    date,
                    mode: panel.mode,
                    text,
                    label,
                    flags: ItemFlags {
                        today: is_today,
                        out_of_scope: self.out_of_scope_enabled && !panel.in_scope(date, scope),
                        disabled,
                        ..Default::default()
                    },
                    focused: panel_focused && panel.index_of(focused) == index,
                    width,
                    height,
                    margin: Thickness::default(),
                    padding: Thickness::default(),
                    text_margin: theme.thickness(keys::CALENDAR_VIEW_MONTH_YEAR_ITEM_MARGIN),
                    label_margin: theme
                        .thickness(keys::CALENDAR_VIEW_FIRST_OF_YEAR_DECADE_LABEL_MARGIN),
                    focus_margin: Thickness::default(),
                    spec: item_text(
                        theme,
                        keys::CALENDAR_VIEW_MONTH_YEAR_ITEM_FONT_SIZE,
                        if is_today { today_weight } else { 400.0 },
                    ),
                    label_spec: label_spec.clone(),
                };
                cells.push(item.render(brushes, theme, actions, window, cx));
            }
            rows.push(div().flex().flex_row().children(cells));
        }
        div()
            .m(px(VIEW_MARGIN))
            .flex()
            .flex_col()
            .children(rows)
            .into_any_element()
    }
}

/// One `CalendarViewBaseItem`.
struct Item {
    key: SharedString,
    date: Date,
    mode: CalendarViewDisplayMode,
    text: SharedString,
    label: Option<SharedString>,
    flags: ItemFlags,
    focused: bool,
    /// The cell, including `margin`.
    width: f32,
    height: f32,
    margin: Thickness,
    padding: Thickness,
    text_margin: Thickness,
    label_margin: Thickness,
    focus_margin: Thickness,
    spec: TextSpec,
    label_spec: TextSpec,
}

impl Item {
    fn render(
        self,
        brushes: &ItemBrushes,
        theme: &Theme,
        actions: &Actions,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let pointer = pointer_state((ElementId::Name(self.key.clone()), "pointer"), window, cx);
        let mut flags = self.flags;
        if !flags.disabled {
            let pointer = *pointer.read(cx);
            flags.hovered = pointer.hovered;
            flags.pressed = pointer.pressed();
        }
        let background = brushes.get(flags.background());
        let border = flags.border().map(|key| brushes.get(key));
        let border_thickness = brushes
            .style
            .thickness("CalendarItemBorderThickness")
            .unwrap_or_default();
        let inner =
            (flags.today && flags.selected).then(|| brushes.get("TodaySelectedInnerBorderBrush"));
        let strike = flags.strikethrough().map(|key| brushes.get(key));
        let foreground = brushes.get(flags.foreground()).representative_color();
        let font_size = f32::from(self.spec.size);
        let focus_theme = self.focused.then(|| theme.clone());
        let focus_margin = self.focus_margin;

        let chrome = canvas(
            |bounds, _, _| bounds,
            move |bounds: Bounds<Pixels>, _, window, _| {
                // `GetOuterBorderCornerRadius`: half the smaller side.
                let radius = f32::from(bounds.size.width.min(bounds.size.height)) / 2.0;
                let outer = CornerRadius::uniform(radius);
                let border_brush = border.clone().filter(|brush| !is_transparent(brush));
                Chrome {
                    background: background.clone(),
                    background_sizing: BackgroundSizing::InnerBorderEdge,
                    border_brush: border_brush
                        .clone()
                        .unwrap_or(Brush::Solid(Color::TRANSPARENT)),
                    border_thickness: if border_brush.is_some() {
                        border_thickness
                    } else {
                        Thickness::default()
                    },
                    corner_radius: outer,
                }
                .paint(bounds, window);
                if let Some(inner) = &inner {
                    let (inner_bounds, inner_radius) =
                        gpui_winui_core::paint::inset(bounds, border_thickness, outer);
                    Chrome {
                        background: Brush::Solid(Color::TRANSPARENT),
                        background_sizing: BackgroundSizing::InnerBorderEdge,
                        border_brush: inner.clone(),
                        border_thickness: Thickness::uniform(INNER_BORDER_THICKNESS),
                        corner_radius: inner_radius,
                    }
                    .paint(inner_bounds, window);
                }
                if let Some(strike) = &strike {
                    // `SetBlackoutStrikethroughSize`: a diagonal of 1.25 font sizes.
                    let span = STRIKETHROUGH_FONT_SIZE_MULTIPLIER * font_size;
                    let width = f32::from(bounds.size.width);
                    let height = f32::from(bounds.size.height);
                    let x1 = ((width - span) / 2.0).floor().max(0.0);
                    let y1 = ((height - span) / 2.0).floor().max(0.0);
                    let mut path = PathBuilder::stroke(px(STRIKETHROUGH_THICKNESS));
                    path.move_to(point(bounds.left() + px(x1), bounds.top() + px(y1)));
                    path.line_to(point(
                        bounds.left() + px(width - x1),
                        bounds.top() + px(height - y1),
                    ));
                    if let Ok(path) = path.build() {
                        window.paint_path(path, hsla(strike.representative_color()));
                    }
                }
                if let Some(theme) = &focus_theme {
                    paint_focus_visual(bounds, outer, focus_margin, theme, window);
                }
            },
        )
        .absolute()
        .inset_0()
        .size_full();

        let border = border_thickness;
        let label = self.label.map(|label| {
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px(border.top + self.padding.top + self.label_margin.top))
                .flex()
                .justify_center()
                .font(self.label_spec.font())
                .text_size(self.label_spec.size)
                .line_height(self.label_spec.line_height(window))
                .whitespace_nowrap()
                .child(label)
        });
        let actions_click = actions.clone();
        let date = self.date;
        let mode = self.mode;
        // `CalendarViewDayItem::GetAutomationName`.
        let name = if flags.today && mode == CalendarViewDisplayMode::Month {
            format!("{}, today", self.text).into()
        } else {
            self.text.clone()
        };
        let button = gpui_base::Button::new(ElementId::Name(self.key.clone()))
            .focusable(false)
            .role(Role::GridCell)
            .accessibility_label(name)
            .aria_selected(flags.selected)
            .disabled(flags.disabled)
            .on_click(move |_, window, cx| {
                actions_click.panel_focus.focus(window, cx);
                actions_click.activate(mode, date, window, cx);
            });
        let button = track_pointer(button, &pointer)
            .relative()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .pl(px(border.left + self.padding.left + self.text_margin.left))
            .pt(px(border.top + self.padding.top + self.text_margin.top))
            .pr(px(border.right
                + self.padding.right
                + self.text_margin.right))
            .pb(px(border.bottom
                + self.padding.bottom
                + self.text_margin.bottom))
            .font(self.spec.font())
            .text_size(self.spec.size)
            .line_height(self.spec.line_height(window))
            .text_color(hsla(foreground))
            .child(chrome)
            .children(label)
            .child(div().whitespace_nowrap().child(self.text));
        div()
            .flex_none()
            .w(px(self.width))
            .h(px(self.height))
            .pl(px(self.margin.left))
            .pt(px(self.margin.top))
            .pr(px(self.margin.right))
            .pb(px(self.margin.bottom))
            .child(button)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn panel(mode: CalendarViewDisplayMode) -> Panel {
        Panel {
            mode,
            min: Date::new(1926, 1, 1).unwrap(),
            max: Date::new(2126, 12, 31).unwrap(),
            first_day_of_week: DayOfWeek::Sunday,
        }
    }

    fn date(y: i32, m: u32, d: u32) -> Date {
        Date::new(y, m, d).unwrap()
    }

    #[test]
    fn month_view_starts_at_the_week_of_the_first() {
        let panel = panel(CalendarViewDisplayMode::Month);
        let scope = date(2026, 12, 10);
        let row = panel.first_row(scope);
        // December 1, 2026 is a Tuesday: the row starts on Sunday, November 29.
        let first = panel.date_at(panel.index_at(row, 0).unwrap());
        assert_eq!(first, date(2026, 11, 29));
        assert_eq!(panel.header_text(scope), "December 2026");
    }

    #[test]
    fn decade_rows_follow_min_date() {
        let panel = panel(CalendarViewDisplayMode::Decade);
        let scope = date(2026, 12, 10);
        let row = panel.first_row(scope);
        // Rows of four years from 1926: the row holding 2020 starts at 2018.
        assert_eq!(panel.date_at(panel.index_at(row, 0).unwrap()).year(), 2018);
        assert_eq!(panel.header_text(scope), "2020 - 2029");
    }

    #[test]
    fn navigation_stops_at_the_date_limits() {
        // The 1920s start before MinDate, and the 2130s after MaxDate.
        let decade = panel(CalendarViewDisplayMode::Decade);
        assert_eq!(decade.scroll_scope(date(1935, 1, 1), -1), decade.min);
        assert_eq!(decade.scroll_scope(date(2119, 1, 1), 1), date(2120, 1, 1));
        // MinDate in the middle of a month: its month is still reachable.
        let month = Panel {
            min: date(2026, 11, 15),
            ..panel(CalendarViewDisplayMode::Month)
        };
        assert_eq!(month.scroll_scope(date(2026, 12, 1), -1), month.min);
        assert_eq!(month.scroll_scope(date(2026, 12, 1), 1), date(2027, 1, 1));
    }

    #[test]
    fn keyboard_navigation() {
        let panel = panel(CalendarViewDisplayMode::Month);
        let focused = date(2026, 12, 10);
        assert_eq!(
            panel.navigate("right", focused, focused),
            Some(date(2026, 12, 11))
        );
        assert_eq!(
            panel.navigate("up", focused, focused),
            Some(date(2026, 12, 3))
        );
        assert_eq!(
            panel.navigate("home", focused, focused),
            Some(date(2026, 12, 1))
        );
        assert_eq!(
            panel.navigate("end", focused, focused),
            Some(date(2026, 12, 31))
        );
        assert_eq!(
            panel.navigate("pagedown", focused, focused),
            Some(date(2027, 1, 10))
        );
        let year = Panel {
            mode: CalendarViewDisplayMode::Year,
            ..panel
        };
        // Year view keeps the focused day while moving between months.
        assert_eq!(
            year.navigate("down", focused, focused),
            Some(date(2027, 4, 10))
        );
        // At MinDate there is nothing to the left.
        assert_eq!(panel.navigate("left", panel.min, panel.min), None);
    }
}
