//! WinUI 3 `CalendarDatePicker`: date input button with calendar icon + anchored `CalendarView` flyout.

use std::rc::Rc;

use gpui::{
    AccessibleAction, Anchor, App, ElementId, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Window, div,
    px,
};
use gpui_base::{Popover, TestSupportExt as _};
use gpui_winui_components::display::Icon;
use gpui_winui_foundation::{
    ColorRole, FocusVisual, MaterialSurface, ThemeScope, TypeRole, current_winui_strings,
    current_winui_theme, logical_anchor, resolve_color_role, text_style,
};
use gpui_winui_icons::IconName;
use jiff::civil::{Date, Weekday};

use crate::support::{PointerState, attach_pointer_tracking};

use super::{
    CalendarSelectionMode, CalendarView,
    helpers::{
        animated_picker_trigger_colors, chrome_overlay, finish_a11y_disabled, format_date_short,
        render_picker_header, row_for_direction,
    },
};

type DateChangeCallback = Rc<dyn Fn(&Date, &mut Window, &mut App)>;
type OpenChangeCallback = Rc<dyn Fn(&bool, &mut Window, &mut App)>;
type BlackoutPredicate = Rc<dyn Fn(Date) -> bool>;

/// WinUI 3 `CalendarDatePicker` combining a Fluent date trigger button (with calendar icon)
/// and an anchored Acrylic [`CalendarView`] flyout.
#[derive(IntoElement)]
pub struct CalendarDatePicker {
    id: ElementId,
    header: Option<SharedString>,
    placeholder: Option<SharedString>,
    date: Option<Date>,
    today: Option<Date>,
    min_date: Option<Date>,
    max_date: Option<Date>,
    first_day_of_week: Weekday,
    blackout: Option<BlackoutPredicate>,
    open: Option<bool>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_change: Option<DateChangeCallback>,
    on_open_change: Option<OpenChangeCallback>,
}

impl CalendarDatePicker {
    /// Creates a new WinUI 3 [`CalendarDatePicker`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            header: None,
            placeholder: None,
            date: None,
            today: None,
            min_date: None,
            max_date: None,
            first_day_of_week: Weekday::Sunday,
            blackout: None,
            open: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            on_change: None,
            on_open_change: None,
        }
    }

    /// Sets the optional header label above the date input button.
    pub fn header(mut self, header: impl Into<SharedString>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// Sets the placeholder text displayed when no date is selected (defaults to
    /// `WinUiStrings::select_date`).
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Sets the controlled selected [`Date`].
    pub fn date(mut self, date: Option<Date>) -> Self {
        self.date = date;
        self
    }

    /// Overrides the "Today" date highlighted inside the calendar flyout.
    pub fn today(mut self, today: Date) -> Self {
        self.today = Some(today);
        self
    }

    /// Sets the earliest selectable date.
    pub fn min_date(mut self, min: Date) -> Self {
        self.min_date = Some(min);
        self
    }

    /// Sets the latest selectable date.
    pub fn max_date(mut self, max: Date) -> Self {
        self.max_date = Some(max);
        self
    }

    /// Sets the first column weekday inside the calendar flyout.
    pub fn first_day_of_week(mut self, weekday: Weekday) -> Self {
        self.first_day_of_week = weekday;
        self
    }

    /// Predicate marking blackout dates inside the calendar flyout.
    pub fn is_date_blackout(mut self, predicate: impl Fn(Date) -> bool + 'static) -> Self {
        self.blackout = Some(Rc::new(predicate));
        self
    }

    /// Optionally controls the flyout open state externally.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Disables the picker trigger and prevents opening the flyout.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the Windows UIA accessible name for the date picker trigger.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for the date picker trigger (and flyout prefix).
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Callback invoked when the user chooses a date from the flyout.
    pub fn on_change(mut self, handler: impl Fn(&Date, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Callback invoked when the flyout opens or closes.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for CalendarDatePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let strings = current_winui_strings(window, cx);
        let direction = theme.layout.direction;
        let height = px(theme.layout.metrics().control_height);
        let disabled = self.disabled;
        let trigger_pointer = PointerState::use_state(&self.id, window, cx);
        let (trigger_hovered, trigger_pressed) =
            PointerState::snapshot(&trigger_pointer, disabled, cx);
        let trigger_colors = animated_picker_trigger_colors(
            &self.id,
            &theme,
            trigger_hovered,
            trigger_pressed,
            disabled,
            window,
            cx,
        );
        let focus_visual = FocusVisual::from_theme(&theme);

        let open_state = window.use_keyed_state((self.id.clone(), "cdp-open"), cx, |_, _| false);
        let is_open = if disabled {
            false
        } else {
            self.open.unwrap_or_else(|| *open_state.read(cx))
        };

        let trigger_focus = window
            .use_keyed_state((self.id.clone(), "cdp-focus"), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone();
        let cal_grid_focus = window
            .use_keyed_state((self.id.clone(), "cdp-cal-focus"), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone();
        let focus_visible =
            !disabled && trigger_focus.is_focused(window) && window.last_input_was_keyboard();

        let resolved_placeholder = self
            .placeholder
            .clone()
            .unwrap_or_else(|| SharedString::from(strings.select_date.as_ref().to_owned()));
        let display_text: SharedString = self
            .date
            .map(|d| SharedString::from(format_date_short(d)))
            .unwrap_or_else(|| resolved_placeholder.clone());
        let text_color = if disabled || self.date.is_some() {
            trigger_colors.foreground
        } else {
            resolve_color_role(ColorRole::TextFillSecondary, &theme)
        };
        let icon_color = if disabled {
            trigger_colors.foreground
        } else {
            resolve_color_role(ColorRole::TextFillSecondary, &theme)
        };

        let label = self
            .accessibility_label
            .clone()
            .or_else(|| self.header.clone())
            .unwrap_or_else(|| SharedString::from(strings.select_date.as_ref().to_owned()));

        let build_trigger = {
            let id = self.id.clone();
            let a11y_id = self.accessibility_id.clone();
            let label = label.clone();
            let display_text = display_text.clone();
            let open_state = open_state.clone();
            let on_open_change = self.on_open_change.clone();
            let controlled_open = self.open;
            let trigger_focus = trigger_focus.clone();
            let cal_grid_focus = cal_grid_focus.clone();
            let trigger_pointer = trigger_pointer.clone();

            move |expanded: bool, window: &Window, cx: &App| {
                let mut btn = row_for_direction(
                    div()
                        .id(id.clone())
                        .test_support()
                        .relative()
                        .role(Role::ComboBox)
                        .aria_label(label.clone())
                        .aria_expanded(expanded)
                        .aria_value(display_text.clone())
                        .min_w(px(160.0))
                        .h(height)
                        .px(px(12.0))
                        .rounded(px(4.0))
                        .bg(trigger_colors.background)
                        .items_center()
                        .justify_between()
                        .gap(px(10.0)),
                    direction,
                )
                .child(
                    text_style(div().truncate().flex_1(), TypeRole::Body, window, cx)
                        .text_color(text_color)
                        .child(display_text.clone()),
                )
                .child(
                    Icon::new(IconName::Calendar)
                        .size(px(16.0))
                        .color(icon_color),
                )
                .child(chrome_overlay(
                    trigger_colors.border,
                    px(4.0),
                    focus_visible.then_some(focus_visual),
                ));

                if let Some(ref aid) = a11y_id {
                    btn = btn.accessibility_id(aid.clone());
                }

                if !disabled {
                    let set_open = Rc::new({
                        let open_state = open_state.clone();
                        let on_open_change = on_open_change.clone();
                        let cal_grid_focus = cal_grid_focus.clone();
                        move |next: bool, focus_grid: bool, window: &mut Window, cx: &mut App| {
                            if controlled_open.is_none() {
                                open_state.update(cx, |s, cx| {
                                    *s = next;
                                    cx.notify();
                                });
                            }
                            if let Some(ref cb) = on_open_change {
                                cb(&next, window, cx);
                            }
                            if next && focus_grid {
                                cal_grid_focus.focus(window, cx);
                            }
                            window.refresh();
                        }
                    });
                    let set_click = set_open.clone();
                    let set_expand = set_open.clone();
                    let set_collapse = set_open.clone();
                    let set_key = set_open;
                    btn = attach_pointer_tracking(btn, trigger_pointer.clone(), false)
                        .track_focus(&trigger_focus)
                        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                            set_click(!expanded, false, window, cx);
                        })
                        .on_a11y_action(AccessibleAction::Expand, move |_, window, cx| {
                            set_expand(true, false, window, cx);
                        })
                        .on_a11y_action(AccessibleAction::Collapse, move |_, window, cx| {
                            set_collapse(false, false, window, cx);
                        })
                        .on_key_down(move |event: &KeyDownEvent, window, cx| {
                            if event.keystroke.modifiers.modified() {
                                return;
                            }
                            match event.keystroke.key.as_str() {
                                "enter" | "space" | "down" => {
                                    cx.stop_propagation();
                                    set_key(true, true, window, cx);
                                }
                                "escape" if expanded => {
                                    cx.stop_propagation();
                                    set_key(false, false, window, cx);
                                }
                                _ => {}
                            }
                        });
                }

                finish_a11y_disabled(btn, disabled).into_any_element()
            }
        };

        let header_el = render_picker_header(self.header, disabled, &theme, window, cx);

        let picker_control = if disabled {
            build_trigger(false, window, cx)
        } else {
            let anchor = logical_anchor(Anchor::BottomLeft, direction);
            let open_state_change = open_state.clone();
            let on_open_change = self.on_open_change.clone();
            let controlled_open = self.open;

            let open_state_select = open_state.clone();
            let on_open_change_select = self.on_open_change.clone();
            let on_change = self.on_change.clone();
            let cal_id = (self.id.clone(), "calendar");
            let cal_label = SharedString::from(format!("{label} Calendar"));
            let cal_a11y_id = self
                .accessibility_id
                .as_ref()
                .map(|p| SharedString::from(format!("{p}.calendar")));
            let selected_date = self.date;
            let today = self.today;
            let min_date = self.min_date;
            let max_date = self.max_date;
            let first_dow = self.first_day_of_week;
            let blackout = self.blackout;
            let trigger_focus_flyout = trigger_focus.clone();
            let cal_grid_focus_flyout = cal_grid_focus.clone();

            let cal_grid_focus_open = cal_grid_focus.clone();

            Popover::new((self.id.clone(), "popover"))
                .anchor(anchor)
                .offset(px(4.0))
                .open(is_open)
                .overlay_closable(true)
                .on_open_change(move |&next, window, cx| {
                    if controlled_open.is_none() {
                        open_state_change.update(cx, |s, cx| {
                            *s = next;
                            cx.notify();
                        });
                    }
                    if let Some(ref cb) = on_open_change {
                        cb(&next, window, cx);
                    }
                    if next {
                        cal_grid_focus_open.focus(window, cx);
                    }
                    window.refresh();
                })
                .trigger_with(move |expanded, window, cx| build_trigger(expanded, window, cx))
                .content(move |popover_state, window, cx| {
                    let flyout_theme = current_winui_theme(window, cx);
                    let pop_entity = cx.entity().downgrade();
                    let pop_entity_esc = pop_entity.clone();
                    let open_state_select = open_state_select.clone();
                    let open_state_esc = open_state_select.clone();
                    let on_open_change_select = on_open_change_select.clone();
                    let on_open_change_esc = on_open_change_select.clone();
                    let on_change = on_change.clone();
                    let trigger_focus_select = trigger_focus_flyout.clone();
                    let trigger_focus_esc = trigger_focus_flyout.clone();

                    let mut cal = CalendarView::new(cal_id.clone())
                        .track_focus(&cal_grid_focus_flyout)
                        .selection_mode(CalendarSelectionMode::Single)
                        .selected_date(selected_date)
                        .first_day_of_week(first_dow)
                        .accessibility_label(cal_label.clone())
                        .on_select(move |date, window, cx| {
                            if let Some(ref cb) = on_change {
                                cb(date, window, cx);
                            }
                            if controlled_open.is_none() {
                                open_state_select.update(cx, |s, cx| {
                                    *s = false;
                                    cx.notify();
                                });
                            }
                            if let Some(ref cb) = on_open_change_select {
                                cb(&false, window, cx);
                            }
                            let _ = pop_entity.update(cx, |st, cx| st.dismiss(window, cx));
                            trigger_focus_select.focus(window, cx);
                            window.refresh();
                        });
                    if let Some(t) = today {
                        cal = cal.today(t);
                    }
                    if let Some(min) = min_date {
                        cal = cal.min_date(min);
                    }
                    if let Some(max) = max_date {
                        cal = cal.max_date(max);
                    }
                    if let Some(ref pred) = blackout {
                        let pred = pred.clone();
                        cal = cal.is_date_blackout(move |d| pred(d));
                    }
                    if let Some(ref cid) = cal_a11y_id {
                        cal = cal.accessibility_id(cid.clone());
                    }
                    let _ = popover_state;

                    ThemeScope::inherit(
                        MaterialSurface::flyout(
                            div().p(px(4.0)).on_key_down(
                                move |event: &KeyDownEvent, window, cx| {
                                    if !event.keystroke.modifiers.modified()
                                        && event.keystroke.key.as_str() == "escape"
                                    {
                                        cx.stop_propagation();
                                        if controlled_open.is_none() {
                                            open_state_esc.update(cx, |s, cx| {
                                                *s = false;
                                                cx.notify();
                                            });
                                        }
                                        if let Some(ref cb) = on_open_change_esc {
                                            cb(&false, window, cx);
                                        }
                                        let _ = pop_entity_esc
                                            .update(cx, |st, cx| st.dismiss(window, cx));
                                        trigger_focus_esc.focus(window, cx);
                                        window.refresh();
                                    }
                                },
                            ),
                            &flyout_theme,
                            window,
                        )
                        .child(cal),
                        window,
                        cx,
                    )
                })
                .into_any_element()
        };

        let mut container = div().flex().flex_col();
        if let Some(h) = header_el {
            container = container.child(h);
        }
        container.child(picker_control)
    }
}
