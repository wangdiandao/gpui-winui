//! WinUI 3 `DatePicker`: 3-column Month/Day/Year button + looping column-selector flyout with Accept/Dismiss buttons.

use std::rc::Rc;

use gpui::{
    AccessibleAction, Anchor, App, ElementId, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement,
    Styled, Window, div, px,
};
use gpui_base::{Popover, TestSupportExt as _};
use gpui_winui_foundation::{
    ColorRole, Direction, FocusVisual, MaterialSurface, ThemeScope, TypeRole,
    current_winui_strings, current_winui_theme, logical_anchor, resolve_color_role, text_style,
};
use jiff::civil::Date;

use crate::support::{PointerState, attach_pointer_tracking};

use super::helpers::{
    animated_picker_trigger_colors, chrome_overlay, clamp_date, days_in_month,
    finish_a11y_disabled, format_date_long, month_name, picker_action_bar, picker_looping_column,
    render_picker_header, row_for_direction, today_utc, wrap_index,
};

type DateChangeCallback = Rc<dyn Fn(&Date, &mut Window, &mut App)>;

#[derive(Clone, Debug)]
struct DatePickerPending {
    open: bool,
    pending: Date,
}

/// WinUI 3 `DatePicker` featuring a 3-column segmented `[ Month | Day | Year ]` button
/// and a looping column-selector Acrylic flyout with Accept/Dismiss buttons.
#[derive(IntoElement)]
pub struct DatePicker {
    id: ElementId,
    header: Option<SharedString>,
    date: Option<Date>,
    min_year: i16,
    max_year: i16,
    month_visible: bool,
    day_visible: bool,
    year_visible: bool,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_change: Option<DateChangeCallback>,
}

impl DatePicker {
    /// Creates a new WinUI 3 [`DatePicker`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            header: None,
            date: None,
            min_year: 1920,
            max_year: 2120,
            month_visible: true,
            day_visible: true,
            year_visible: true,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            on_change: None,
        }
    }

    /// Sets the optional header label above the control.
    pub fn header(mut self, header: impl Into<SharedString>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// Sets the controlled selected [`Date`].
    pub fn date(mut self, date: Option<Date>) -> Self {
        self.date = date;
        self
    }

    /// Sets the minimum selectable year (default `1920`).
    pub fn min_year(mut self, year: i16) -> Self {
        self.min_year = year.clamp(1900, 2200);
        self
    }

    /// Sets the maximum selectable year (default `2120`).
    pub fn max_year(mut self, year: i16) -> Self {
        self.max_year = year.clamp(1900, 2200);
        self
    }

    /// Controls visibility of the Month segment/column.
    pub fn month_visible(mut self, visible: bool) -> Self {
        self.month_visible = visible;
        self
    }

    /// Controls visibility of the Day segment/column.
    pub fn day_visible(mut self, visible: bool) -> Self {
        self.day_visible = visible;
        self
    }

    /// Controls visibility of the Year segment/column.
    pub fn year_visible(mut self, visible: bool) -> Self {
        self.year_visible = visible;
        self
    }

    /// Disables the picker trigger and prevents opening the flyout.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the Windows UIA accessible name for the date picker.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for the date picker (and flyout controls prefix).
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Callback invoked when the user confirms a date with the flyout Accept button.
    pub fn on_change(mut self, handler: impl Fn(&Date, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for DatePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let strings = current_winui_strings(window, cx);
        let direction = theme.layout.direction;
        let is_rtl = direction == Direction::Rtl;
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
        let divider = resolve_color_role(ColorRole::DividerStrokeDefault, &theme);
        let secondary_fg = resolve_color_role(ColorRole::TextFillSecondary, &theme);
        let focus_visual = FocusVisual::from_theme(&theme);

        let min_year = self.min_year.min(self.max_year);
        let max_year = self.max_year.max(self.min_year);
        let default_date = self.date.unwrap_or_else(today_utc);

        let state = window.use_keyed_state((self.id.clone(), "dp-state"), cx, |_, _| {
            DatePickerPending {
                open: false,
                pending: default_date,
            }
        });
        let is_open = !disabled && state.read(cx).open;

        let trigger_focus = window
            .use_keyed_state((self.id.clone(), "dp-focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let month_focus = window
            .use_keyed_state((self.id.clone(), "dp-month-focus"), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone();
        let day_focus = window
            .use_keyed_state((self.id.clone(), "dp-day-focus"), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone();
        let year_focus = window
            .use_keyed_state((self.id.clone(), "dp-year-focus"), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone();
        let focus_visible =
            !disabled && trigger_focus.is_focused(window) && window.last_input_was_keyboard();

        let label = self
            .accessibility_label
            .clone()
            .or_else(|| self.header.clone())
            .unwrap_or_else(|| SharedString::from(strings.select_date.as_ref().to_owned()));

        let value_str: SharedString = self
            .date
            .map(|d| SharedString::from(format_date_long(d, &strings)))
            .unwrap_or_else(|| SharedString::from(strings.select_date.as_ref().to_owned()));

        let month_text: SharedString = self
            .date
            .map(|d| month_name(d.month(), &strings))
            .unwrap_or_else(|| SharedString::from(strings.month.as_ref().to_owned()));
        let day_text: SharedString = self
            .date
            .map(|d| SharedString::from(format!("{}", d.day())))
            .unwrap_or_else(|| SharedString::from(strings.day.as_ref().to_owned()));
        let year_text: SharedString = self
            .date
            .map(|d| SharedString::from(format!("{}", d.year())))
            .unwrap_or_else(|| SharedString::from(strings.year.as_ref().to_owned()));

        let text_color = if disabled || self.date.is_some() {
            trigger_colors.foreground
        } else {
            secondary_fg
        };

        let month_visible = self.month_visible;
        let day_visible = self.day_visible;
        let year_visible = self.year_visible;

        let mut visible_col_handles: Vec<FocusHandle> = Vec::new();
        if month_visible {
            visible_col_handles.push(month_focus.clone());
        }
        if day_visible {
            visible_col_handles.push(day_focus.clone());
        }
        if year_visible {
            visible_col_handles.push(year_focus.clone());
        }
        let first_col_focus = visible_col_handles.first().cloned();

        let build_trigger = {
            let id = self.id.clone();
            let a11y_id = self.accessibility_id.clone();
            let label = label.clone();
            let value_str = value_str.clone();
            let state = state.clone();
            let trigger_focus = trigger_focus.clone();
            let first_col_focus = first_col_focus.clone();
            let trigger_pointer = trigger_pointer.clone();

            move |expanded: bool, window: &Window, cx: &App| {
                let mut segments: Vec<gpui::AnyElement> = Vec::new();
                if month_visible {
                    segments.push(
                        div()
                            .flex_1()
                            .min_w(px(96.0))
                            .px(px(12.0))
                            .flex()
                            .items_center()
                            .child(
                                text_style(div().truncate(), TypeRole::Body, window, cx)
                                    .text_color(text_color)
                                    .child(month_text.clone()),
                            )
                            .into_any_element(),
                    );
                }
                if day_visible {
                    if !segments.is_empty() {
                        segments.push(div().w(px(1.0)).h_full().bg(divider).into_any_element());
                    }
                    segments.push(
                        div()
                            .w(px(56.0))
                            .px(px(10.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                text_style(div().truncate(), TypeRole::Body, window, cx)
                                    .text_color(text_color)
                                    .child(day_text.clone()),
                            )
                            .into_any_element(),
                    );
                }
                if year_visible {
                    if !segments.is_empty() {
                        segments.push(div().w(px(1.0)).h_full().bg(divider).into_any_element());
                    }
                    segments.push(
                        div()
                            .w(px(72.0))
                            .px(px(10.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                text_style(div().truncate(), TypeRole::Body, window, cx)
                                    .text_color(text_color)
                                    .child(year_text.clone()),
                            )
                            .into_any_element(),
                    );
                }

                let mut btn = row_for_direction(
                    div()
                        .id(id.clone())
                        .test_support()
                        .relative()
                        .role(Role::Button)
                        .aria_label(label.clone())
                        .aria_expanded(expanded)
                        .aria_value(value_str.clone())
                        .h(height)
                        .rounded(px(4.0))
                        .bg(trigger_colors.background)
                        .items_stretch(),
                    direction,
                )
                .children(segments)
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
                        let state = state.clone();
                        let first_col_focus = first_col_focus.clone();
                        move |next: bool, focus_col: bool, window: &mut Window, cx: &mut App| {
                            state.update(cx, |s, cx| {
                                s.open = next;
                                if s.open {
                                    s.pending = default_date;
                                }
                                cx.notify();
                            });
                            if next
                                && focus_col
                                && let Some(ref col) = first_col_focus
                            {
                                col.focus(window, cx);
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

        let control = if disabled {
            build_trigger(false, window, cx)
        } else {
            let anchor = logical_anchor(Anchor::BottomLeft, direction);
            let state_open = state.clone();
            let state_content = state.clone();
            let on_change = self.on_change;
            let id = self.id.clone();
            let a11y_id = self.accessibility_id.clone();
            let trigger_focus_flyout = trigger_focus.clone();
            let month_focus_flyout = month_focus.clone();
            let day_focus_flyout = day_focus.clone();
            let year_focus_flyout = year_focus.clone();
            let col_handles_flyout = visible_col_handles.clone();

            let first_col_focus_open = first_col_focus.clone();

            Popover::new((self.id.clone(), "popover"))
                .anchor(anchor)
                .offset(px(4.0))
                .open(is_open)
                .overlay_closable(true)
                .on_open_change(move |&next, window, cx| {
                    state_open.update(cx, |s, cx| {
                        s.open = next;
                        if next {
                            s.pending = default_date;
                        }
                        cx.notify();
                    });
                    if next && let Some(ref col) = first_col_focus_open {
                        col.focus(window, cx);
                    }
                    window.refresh();
                })
                .trigger_with(move |expanded, window, cx| build_trigger(expanded, window, cx))
                .content(move |_popover_state, window, cx| {
                    let flyout_theme = (*current_winui_theme(window, cx)).clone();
                    let flyout_strings = current_winui_strings(window, cx);
                    let flyout_dir = flyout_theme.layout.direction;
                    let pending = state_content.read(cx).pending;
                    let divider_c =
                        resolve_color_role(ColorRole::DividerStrokeDefault, &flyout_theme);
                    let pop_entity = cx.entity().downgrade();
                    let year_span = (max_year - min_year + 1).max(1) as usize;

                    let mut cols: Vec<gpui::AnyElement> = Vec::new();

                    if month_visible {
                        let m_idx = (pending.month() - 1) as usize;
                        let prev_m = (wrap_index(m_idx, -1, 12) + 1) as i8;
                        let next_m = (wrap_index(m_idx, 1, 12) + 1) as i8;
                        let st = state_content.clone();
                        let col_prefix = a11y_id.as_ref().map(|p| format!("{p}.month"));
                        cols.push(picker_looping_column(
                            (id.clone(), "col-month").into(),
                            &format!("{label} {}", flyout_strings.month),
                            col_prefix.as_deref(),
                            month_name(prev_m, &flyout_strings),
                            month_name(pending.month(), &flyout_strings),
                            month_name(next_m, &flyout_strings),
                            px(116.0),
                            &flyout_theme,
                            Some(month_focus_flyout.clone()),
                            move |delta, window, cx| {
                                st.update(cx, |s, cx| {
                                    let idx = (s.pending.month() - 1) as usize;
                                    let next_month = (wrap_index(idx, delta, 12) + 1) as i8;
                                    s.pending =
                                        clamp_date(s.pending.year(), next_month, s.pending.day());
                                    cx.notify();
                                });
                                window.refresh();
                            },
                            window,
                            cx,
                        ));
                    }

                    if day_visible {
                        if !cols.is_empty() {
                            cols.push(div().w(px(1.0)).bg(divider_c).into_any_element());
                        }
                        let max_d = days_in_month(pending.year(), pending.month()) as usize;
                        let d_idx = (pending.day() - 1) as usize;
                        let prev_d = wrap_index(d_idx, -1, max_d) + 1;
                        let next_d = wrap_index(d_idx, 1, max_d) + 1;
                        let st = state_content.clone();
                        let col_prefix = a11y_id.as_ref().map(|p| format!("{p}.day"));
                        cols.push(picker_looping_column(
                            (id.clone(), "col-day").into(),
                            &format!("{label} {}", flyout_strings.day),
                            col_prefix.as_deref(),
                            SharedString::from(format!("{prev_d}")),
                            SharedString::from(format!("{}", pending.day())),
                            SharedString::from(format!("{next_d}")),
                            px(64.0),
                            &flyout_theme,
                            Some(day_focus_flyout.clone()),
                            move |delta, window, cx| {
                                st.update(cx, |s, cx| {
                                    let max_d =
                                        days_in_month(s.pending.year(), s.pending.month()) as usize;
                                    let idx = (s.pending.day() - 1) as usize;
                                    let next_day = (wrap_index(idx, delta, max_d) + 1) as i8;
                                    s.pending =
                                        clamp_date(s.pending.year(), s.pending.month(), next_day);
                                    cx.notify();
                                });
                                window.refresh();
                            },
                            window,
                            cx,
                        ));
                    }

                    if year_visible {
                        if !cols.is_empty() {
                            cols.push(div().w(px(1.0)).bg(divider_c).into_any_element());
                        }
                        let y_idx = (pending.year().clamp(min_year, max_year) - min_year) as usize;
                        let prev_y = min_year + wrap_index(y_idx, -1, year_span) as i16;
                        let next_y = min_year + wrap_index(y_idx, 1, year_span) as i16;
                        let st = state_content.clone();
                        let col_prefix = a11y_id.as_ref().map(|p| format!("{p}.year"));
                        cols.push(picker_looping_column(
                            (id.clone(), "col-year").into(),
                            &format!("{label} {}", flyout_strings.year),
                            col_prefix.as_deref(),
                            SharedString::from(format!("{prev_y}")),
                            SharedString::from(format!("{}", pending.year())),
                            SharedString::from(format!("{next_y}")),
                            px(80.0),
                            &flyout_theme,
                            Some(year_focus_flyout.clone()),
                            move |delta, window, cx| {
                                st.update(cx, |s, cx| {
                                    let idx = (s.pending.year().clamp(min_year, max_year)
                                        - min_year)
                                        as usize;
                                    let next_year =
                                        min_year + wrap_index(idx, delta, year_span) as i16;
                                    s.pending =
                                        clamp_date(next_year, s.pending.month(), s.pending.day());
                                    cx.notify();
                                });
                                window.refresh();
                            },
                            window,
                            cx,
                        ));
                    }

                    let accept_action = Rc::new({
                        let st_accept = state_content.clone();
                        let pop_accept = pop_entity.clone();
                        let on_change = on_change.clone();
                        let trigger_focus = trigger_focus_flyout.clone();
                        move |window: &mut Window, cx: &mut App| {
                            let committed = st_accept.read(cx).pending;
                            st_accept.update(cx, |s, cx| {
                                s.open = false;
                                cx.notify();
                            });
                            if let Some(ref cb) = on_change {
                                cb(&committed, window, cx);
                            }
                            let _ = pop_accept.update(cx, |p, cx| p.dismiss(window, cx));
                            trigger_focus.focus(window, cx);
                            window.refresh();
                        }
                    });
                    let dismiss_action = Rc::new({
                        let st_dismiss = state_content.clone();
                        let pop_dismiss = pop_entity;
                        let trigger_focus = trigger_focus_flyout.clone();
                        move |window: &mut Window, cx: &mut App| {
                            st_dismiss.update(cx, |s, cx| {
                                s.open = false;
                                cx.notify();
                            });
                            let _ = pop_dismiss.update(cx, |p, cx| p.dismiss(window, cx));
                            trigger_focus.focus(window, cx);
                            window.refresh();
                        }
                    });

                    let accept_btn_cb = accept_action.clone();
                    let dismiss_btn_cb = dismiss_action.clone();
                    let actions = picker_action_bar(
                        (id.clone(), "actions").into(),
                        &label,
                        a11y_id.as_deref(),
                        &flyout_theme,
                        &flyout_strings,
                        move |window, cx| accept_btn_cb(window, cx),
                        move |window, cx| dismiss_btn_cb(window, cx),
                        window,
                        cx,
                    );

                    let col_handles_key = col_handles_flyout.clone();
                    let flyout_body = div().flex().flex_col().on_key_down(
                        move |event: &KeyDownEvent, window, cx| {
                            if event.keystroke.modifiers.modified() {
                                return;
                            }
                            match event.keystroke.key.as_str() {
                                "enter" => {
                                    cx.stop_propagation();
                                    accept_action(window, cx);
                                }
                                "escape" => {
                                    cx.stop_propagation();
                                    dismiss_action(window, cx);
                                }
                                "left" | "right" if col_handles_key.len() > 1 => {
                                    cx.stop_propagation();
                                    let is_right = event.keystroke.key.as_str() == "right";
                                    let delta: isize = match (is_right, is_rtl) {
                                        (true, false) | (false, true) => 1,
                                        (false, false) | (true, true) => -1,
                                    };
                                    let cur = col_handles_key
                                        .iter()
                                        .position(|h| h.is_focused(window))
                                        .unwrap_or(0);
                                    let next = wrap_index(cur, delta, col_handles_key.len());
                                    col_handles_key[next].focus(window, cx);
                                    window.refresh();
                                }
                                _ => {}
                            }
                        },
                    );

                    ThemeScope::inherit(
                        MaterialSurface::flyout(flyout_body, &flyout_theme, window)
                            .child(
                                row_for_direction(div().items_stretch(), flyout_dir).children(cols),
                            )
                            .child(actions),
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
        container.child(control)
    }
}
