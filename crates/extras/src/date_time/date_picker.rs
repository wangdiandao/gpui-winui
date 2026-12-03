//! WinUI 3 `DatePicker`: 3-column Month/Day/Year button + looping column-selector flyout with Accept/Dismiss buttons.

use std::rc::Rc;

use gpui::{
    AccessibleAction, Anchor, App, ElementId, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_base::{LogicalStyledExt as _, Popover, TestSupportExt as _};
use gpui_winui_foundation::{
    ColorRole, FocusVisual, MaterialSurface, ThemeScope, TypeRole, current_winui_theme,
    logical_anchor, resolve_color_role, text_style,
};
use jiff::civil::Date;

use super::helpers::{
    chrome_overlay, clamp_date, days_in_month, finish_a11y_disabled, format_date_long, month_name,
    picker_action_bar, picker_looping_column, picker_trigger_colors, render_picker_header,
    today_utc, wrap_index,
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
        let height = px(theme.layout.metrics().control_height);
        let disabled = self.disabled;
        let (rest, hover, press) = picker_trigger_colors(&theme, disabled);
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
        let focus_visible =
            !disabled && trigger_focus.is_focused(window) && window.last_input_was_keyboard();

        let label = self
            .accessibility_label
            .clone()
            .or_else(|| self.header.clone())
            .unwrap_or_else(|| SharedString::new_static("Date Picker"));

        let value_str: SharedString = self
            .date
            .map(|d| SharedString::from(format_date_long(d)))
            .unwrap_or_else(|| SharedString::new_static("Select a date"));

        let month_text: SharedString = self
            .date
            .map(|d| SharedString::new_static(month_name(d.month())))
            .unwrap_or_else(|| SharedString::new_static("month"));
        let day_text: SharedString = self
            .date
            .map(|d| SharedString::from(format!("{}", d.day())))
            .unwrap_or_else(|| SharedString::new_static("day"));
        let year_text: SharedString = self
            .date
            .map(|d| SharedString::from(format!("{}", d.year())))
            .unwrap_or_else(|| SharedString::new_static("year"));

        let text_color = if disabled || self.date.is_some() {
            rest.foreground
        } else {
            secondary_fg
        };

        let month_visible = self.month_visible;
        let day_visible = self.day_visible;
        let year_visible = self.year_visible;

        let build_trigger = {
            let id = self.id.clone();
            let a11y_id = self.accessibility_id.clone();
            let label = label.clone();
            let value_str = value_str.clone();
            let state = state.clone();
            let trigger_focus = trigger_focus.clone();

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

                let mut btn = div()
                    .id(id.clone())
                    .test_support()
                    .relative()
                    .role(Role::Button)
                    .aria_label(label.clone())
                    .aria_expanded(expanded)
                    .aria_value(value_str.clone())
                    .h(height)
                    .rounded(px(4.0))
                    .bg(rest.background)
                    .flex_row_dir(cx)
                    .items_stretch()
                    .children(segments)
                    .child(chrome_overlay(
                        rest.border,
                        px(4.0),
                        focus_visible.then_some(focus_visual),
                    ));

                if let Some(ref aid) = a11y_id {
                    btn = btn.accessibility_id(aid.clone());
                }

                if !disabled {
                    let set_open = Rc::new({
                        let state = state.clone();
                        move |next: bool, window: &mut Window, cx: &mut App| {
                            state.update(cx, |s, cx| {
                                s.open = next;
                                if s.open {
                                    s.pending = default_date;
                                }
                                cx.notify();
                            });
                            window.refresh();
                        }
                    });
                    let set_click = set_open.clone();
                    let set_expand = set_open.clone();
                    let set_collapse = set_open;
                    btn = btn
                        .track_focus(&trigger_focus)
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover.background))
                        .active(move |s| s.bg(press.background))
                        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                            set_click(!expanded, window, cx);
                        })
                        .on_a11y_action(AccessibleAction::Expand, move |_, window, cx| {
                            set_expand(true, window, cx);
                        })
                        .on_a11y_action(AccessibleAction::Collapse, move |_, window, cx| {
                            set_collapse(false, window, cx);
                        });
                }

                finish_a11y_disabled(btn, disabled).into_any_element()
            }
        };

        let header_el = render_picker_header(self.header, disabled, &theme, window, cx);

        let control = if disabled {
            build_trigger(false, window, cx)
        } else {
            let anchor = logical_anchor(Anchor::BottomLeft, theme.layout.direction);
            let state_open = state.clone();
            let state_content = state.clone();
            let on_change = self.on_change;
            let id = self.id.clone();
            let a11y_id = self.accessibility_id.clone();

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
                    window.refresh();
                })
                .trigger_with(move |expanded, window, cx| build_trigger(expanded, window, cx))
                .content(move |_popover_state, window, cx| {
                    let flyout_theme = (*current_winui_theme(window, cx)).clone();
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
                            &format!("{label} Month"),
                            col_prefix.as_deref(),
                            SharedString::new_static(month_name(prev_m)),
                            SharedString::new_static(month_name(pending.month())),
                            SharedString::new_static(month_name(next_m)),
                            px(116.0),
                            &flyout_theme,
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
                            &format!("{label} Day"),
                            col_prefix.as_deref(),
                            SharedString::from(format!("{prev_d}")),
                            SharedString::from(format!("{}", pending.day())),
                            SharedString::from(format!("{next_d}")),
                            px(64.0),
                            &flyout_theme,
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
                            &format!("{label} Year"),
                            col_prefix.as_deref(),
                            SharedString::from(format!("{prev_y}")),
                            SharedString::from(format!("{}", pending.year())),
                            SharedString::from(format!("{next_y}")),
                            px(80.0),
                            &flyout_theme,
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

                    let st_accept = state_content.clone();
                    let pop_accept = pop_entity.clone();
                    let on_change = on_change.clone();
                    let st_dismiss = state_content.clone();
                    let pop_dismiss = pop_entity;

                    let actions = picker_action_bar(
                        (id.clone(), "actions").into(),
                        &label,
                        a11y_id.as_deref(),
                        &flyout_theme,
                        move |window, cx| {
                            let committed = st_accept.read(cx).pending;
                            st_accept.update(cx, |s, cx| {
                                s.open = false;
                                cx.notify();
                            });
                            if let Some(ref cb) = on_change {
                                cb(&committed, window, cx);
                            }
                            let _ = pop_accept.update(cx, |p, cx| p.dismiss(window, cx));
                            window.refresh();
                        },
                        move |window, cx| {
                            st_dismiss.update(cx, |s, cx| {
                                s.open = false;
                                cx.notify();
                            });
                            let _ = pop_dismiss.update(cx, |p, cx| p.dismiss(window, cx));
                            window.refresh();
                        },
                        window,
                        cx,
                    );

                    ThemeScope::inherit(
                        MaterialSurface::flyout(div().flex().flex_col(), &flyout_theme, window)
                            .child(div().flex_row_dir(cx).items_stretch().children(cols))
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
