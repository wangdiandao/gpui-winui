//! WinUI 3 [`RadioButton`] and [`RadioButtons`] group controls.

use std::rc::Rc;

use gpui::{
    AccessibleAction, App, Axis, ClickEvent, ElementId, Entity, FocusHandle,
    InteractiveElement as _, IntoElement, KeyDownEvent, KeyboardClickEvent, ParentElement as _,
    RenderOnce, SharedString, StatefulInteractiveElement as _, Styled, Window, div, px,
};
use gpui_base::TestSupportExt as _;
use gpui_winui_foundation::{
    ColorRole, Direction, FocusVisual, InteractionSource, MotionSpec, ThemeMode, TypeRole, animate,
    current_winui_theme, resolve_color_role, text_style,
};

use crate::chrome::{
    PointerState, attach_pointer_tracking, control_corners, control_radius, fast_motion_spec,
    faster_motion_spec, interaction_state, is_keyboard_focus_visible, lerp_hsla,
    paint_control_chrome, record_interaction, resolve_focus_handle,
};

type RadioChangeHandler = Rc<dyn Fn(bool, &ClickEvent, &mut Window, &mut App)>;
type RadioGroupSelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Single WinUI 3 radio button with a `20 × 20 epx` circular indicator and scaling inner dot.
#[derive(IntoElement)]
pub struct RadioButton {
    id: ElementId,
    label: Option<SharedString>,
    checked: bool,
    disabled: bool,
    position: Option<(usize, usize)>,
    on_change: Option<RadioChangeHandler>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
    interaction_source: Option<Entity<InteractionSource>>,
}

impl RadioButton {
    /// Creates a new unchecked [`RadioButton`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            checked: false,
            disabled: false,
            position: None,
            on_change: None,
            accessibility_label: None,
            accessibility_id: None,
            focus_handle: None,
            interaction_source: None,
        }
    }

    /// Sets the visible label text beside the radio circle.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the controlled selected state.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Disables pointer and keyboard activation.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets 1-based position and total set size for assistive technologies.
    pub fn set_position(mut self, position: usize, size: usize) -> Self {
        self.position = Some((position, size));
        self
    }

    /// Registers a callback invoked with `true` when this radio button is selected.
    pub fn on_change(
        mut self,
        handler: impl Fn(bool, &ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Sets the accessible name exposed to Windows UIA (defaults to the visible label).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` (`author_id`).
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Uses a caller-owned [`FocusHandle`].
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus_handle = Some(focus.clone());
        self
    }

    /// Connects a passive [`InteractionSource`] observer.
    pub fn interaction_source(mut self, source: &Entity<InteractionSource>) -> Self {
        self.interaction_source = Some(source.clone());
        self
    }
}

impl RenderOnce for RadioButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let metrics = theme.layout.metrics();
        let is_rtl = theme.layout.direction == Direction::Rtl;
        let pointer_state = PointerState::use_state(&self.id, window, cx);
        let (hovered, pressed) = PointerState::snapshot(&pointer_state, self.disabled, cx);
        let focus_handle = resolve_focus_handle(&self.id, self.focus_handle.as_ref(), window, cx);
        let focus_visible = is_keyboard_focus_visible(&focus_handle, self.disabled, window);

        record_interaction(
            self.interaction_source.as_ref(),
            &self.id,
            interaction_state(hovered, pressed, focus_visible, self.disabled, false),
            window,
            cx,
        );

        let radio_size = metrics.radio_size;
        let scale = radio_size / 20.0;
        let fast_spec = if self.disabled {
            MotionSpec::Instant
        } else {
            fast_motion_spec(&theme)
        };
        let faster_spec = if self.disabled {
            MotionSpec::Instant
        } else {
            faster_motion_spec(&theme)
        };

        let target_dot_size = if self.checked {
            if self.disabled {
                12.0 * scale
            } else if pressed {
                10.0 * scale
            } else if hovered {
                14.0 * scale
            } else {
                12.0 * scale
            }
        } else if !self.disabled && pressed {
            10.0 * scale
        } else {
            0.0
        };

        let dot_size = animate(
            ElementId::NamedChild(self.id.clone().into(), "dot-size".into()),
            target_dot_size,
            fast_spec,
            window,
            cx,
        );
        let checked_t = animate(
            ElementId::NamedChild(self.id.clone().into(), "checked-fill".into()),
            if self.checked { 1.0 } else { 0.0 },
            fast_spec,
            window,
            cx,
        );
        let hover_t = animate(
            ElementId::NamedChild(self.id.clone().into(), "hover-mix".into()),
            if !self.disabled && (hovered || pressed) {
                1.0
            } else {
                0.0
            },
            faster_spec,
            window,
            cx,
        );
        let press_t = animate(
            ElementId::NamedChild(self.id.clone().into(), "press-mix".into()),
            if !self.disabled && pressed { 1.0 } else { 0.0 },
            faster_spec,
            window,
            cx,
        );

        let (outer_bg, outer_border, dot_color) = if self.disabled {
            if self.checked {
                (
                    resolve_color_role(ColorRole::AccentFillDisabled, &theme),
                    resolve_color_role(ColorRole::AccentFillDisabled, &theme),
                    resolve_color_role(ColorRole::TextOnAccentFillPrimary, &theme),
                )
            } else {
                (
                    resolve_color_role(ColorRole::ControlAltFillDisabled, &theme),
                    resolve_color_role(ColorRole::ControlStrongStrokeDisabled, &theme),
                    resolve_color_role(ColorRole::TextFillDisabled, &theme),
                )
            }
        } else {
            let unchecked_bg = lerp_hsla(
                lerp_hsla(
                    resolve_color_role(ColorRole::ControlAltFillSecondary, &theme),
                    resolve_color_role(ColorRole::ControlAltFillTertiary, &theme),
                    hover_t,
                ),
                resolve_color_role(ColorRole::ControlAltFillQuarternary, &theme),
                press_t,
            );
            let unchecked_border = lerp_hsla(
                resolve_color_role(ColorRole::ControlStrongStrokeDefault, &theme),
                resolve_color_role(ColorRole::ControlStrongStrokeDisabled, &theme),
                press_t,
            );
            let checked_bg = lerp_hsla(
                lerp_hsla(
                    resolve_color_role(ColorRole::AccentFillDefault, &theme),
                    resolve_color_role(ColorRole::AccentFillSecondary, &theme),
                    hover_t,
                ),
                resolve_color_role(ColorRole::AccentFillTertiary, &theme),
                press_t,
            );
            let checked_border = if theme.mode() == ThemeMode::HighContrast {
                resolve_color_role(ColorRole::ControlStrokeOnAccentDefault, &theme)
            } else {
                checked_bg
            };
            let unchecked_dot = resolve_color_role(ColorRole::TextFillSecondary, &theme);
            let checked_dot = resolve_color_role(ColorRole::TextOnAccentFillPrimary, &theme);
            (
                lerp_hsla(unchecked_bg, checked_bg, checked_t),
                lerp_hsla(unchecked_border, checked_border, checked_t),
                lerp_hsla(unchecked_dot, checked_dot, checked_t),
            )
        };

        let label_color = resolve_color_role(
            if self.disabled {
                ColorRole::TextFillDisabled
            } else {
                ColorRole::TextFillPrimary
            },
            &theme,
        );

        let ring_id = ElementId::NamedChild(self.id.clone().into(), "ring".into());
        let dot_id = ElementId::NamedChild(self.id.clone().into(), "dot".into());
        let mut circle = div()
            .id(ring_id)
            .test_support()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .size(px(radio_size))
            .rounded_full()
            .bg(outer_bg)
            .border_1()
            .border_color(outer_border);

        if dot_size > 0.25 {
            circle = circle.child(
                div()
                    .id(dot_id)
                    .test_support()
                    .size(px(dot_size))
                    .rounded_full()
                    .bg(dot_color),
            );
        }

        let focus_visual = focus_visible.then(|| FocusVisual::from_theme(&theme));
        let a11y_label = self.accessibility_label.or_else(|| self.label.clone());

        // `gpui_base::Radio` projects `Role::RadioButton`, `aria_toggled`, `aria_selected`,
        // `position_in_set`/`size_of_set`, disabled state, and `RadioGroup` roving focus.
        let mut radio = gpui_base::Radio::new(self.id)
            .checked(self.checked)
            .disabled(self.disabled)
            .track_focus(&focus_handle)
            .relative()
            .flex()
            .items_center()
            .gap(px(metrics.item_spacing))
            .min_h(px(metrics.control_height))
            .px(px(2.0))
            .rounded(control_radius())
            .cursor(gpui::CursorStyle::Arrow);

        if is_rtl {
            radio = radio.flex_row_reverse();
        } else {
            radio = radio.flex_row();
        }
        if let Some((pos, size)) = self.position {
            radio = radio.set_position(pos, size);
        }
        if let Some(label) = a11y_label {
            radio = radio.accessibility_label(label);
        }
        if let Some(a11y_id) = self.accessibility_id {
            radio = radio.accessibility_id(a11y_id);
        }
        let a11y_change = self.on_change.clone();
        if let Some(on_change) = self.on_change {
            radio = radio.on_change(move |checked, ev, window, cx| {
                on_change(checked, ev, window, cx);
            });
        }
        if !self.disabled {
            let was_checked = self.checked;
            let a11y_focus = focus_handle.clone();
            radio = radio.on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                a11y_focus.focus(window, cx);
                if !was_checked && let Some(on_change) = &a11y_change {
                    let ev = ClickEvent::Keyboard(KeyboardClickEvent::default());
                    on_change(true, &ev, window, cx);
                }
                window.refresh();
            });
        }

        radio = attach_pointer_tracking(radio, pointer_state, self.disabled);
        radio = radio.child(circle);
        if let Some(label) = self.label {
            radio = radio.child(
                text_style(div(), TypeRole::Body, window, cx)
                    .text_color(label_color)
                    .child(label),
            );
        }
        radio.child(paint_control_chrome(None, control_corners(), focus_visual))
    }
}

/// One item inside a WinUI 3 [`RadioButtons`] group.
#[derive(Clone, Debug)]
pub struct RadioButtonOption {
    /// Visible option label.
    pub label: SharedString,
    /// Optional explicit accessible name (defaults to [`Self::label`]).
    pub accessibility_label: Option<SharedString>,
    /// Optional explicit Windows UIA `AutomationId`.
    pub accessibility_id: Option<SharedString>,
    /// Whether this option is disabled.
    pub disabled: bool,
}

impl RadioButtonOption {
    /// Creates an enabled radio option with `label`.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            accessibility_label: None,
            accessibility_id: None,
            disabled: false,
        }
    }

    /// Marks this option as disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the accessible name of this option.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Overrides the Windows UIA `AutomationId` of this option.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

/// WinUI 3 [`RadioButtons`] group providing optional header, multi-column wrapping layout,
/// single roving Tab stop, arrow/Home/End keyboard navigation, and disabled-item skipping.
#[derive(IntoElement)]
pub struct RadioButtons {
    id: ElementId,
    header: Option<SharedString>,
    items: Vec<RadioButtonOption>,
    selected_index: Option<usize>,
    max_columns: usize,
    disabled: bool,
    on_select: Option<RadioGroupSelectHandler>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
}

impl RadioButtons {
    /// Creates an empty [`RadioButtons`] group with 1 column by default.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            header: None,
            items: Vec::new(),
            selected_index: None,
            max_columns: 1,
            disabled: false,
            on_select: None,
            accessibility_label: None,
            accessibility_id: None,
        }
    }

    /// Sets an optional header label rendered above the radio group.
    pub fn header(mut self, header: impl Into<SharedString>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// Appends one [`RadioButtonOption`] to the group.
    pub fn item(mut self, item: RadioButtonOption) -> Self {
        self.items.push(item);
        self
    }

    /// Replaces the group's options from an iterator.
    pub fn items(mut self, items: impl IntoIterator<Item = RadioButtonOption>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    /// Sets the controlled selected option index.
    pub fn selected_index(mut self, index: Option<usize>) -> Self {
        self.selected_index = index;
        self
    }

    /// Sets the maximum number of columns for multi-column wrapping layout (minimum `1`).
    pub fn max_columns(mut self, max_columns: usize) -> Self {
        self.max_columns = max_columns.max(1);
        self
    }

    /// Disables all options in the group.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Registers a callback invoked with the newly selected item index.
    pub fn on_select(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Sets the accessible name of the radio group container.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` prefix for the group and its items.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

impl RenderOnce for RadioButtons {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let spacing = px(theme.layout.metrics().item_spacing);
        let header_color = resolve_color_role(
            if self.disabled {
                ColorRole::TextFillDisabled
            } else {
                ColorRole::TextFillPrimary
            },
            &theme,
        );

        let total = self.items.len();
        let handles: Vec<(FocusHandle, bool)> = self
            .items
            .iter()
            .enumerate()
            .map(|(ix, item)| {
                let item_id =
                    ElementId::NamedChild(self.id.clone().into(), format!("item-{ix}").into());
                let handle = resolve_focus_handle(&item_id, None, window, cx);
                (handle, !(self.disabled || item.disabled))
            })
            .collect();

        let axis = if self.max_columns > 1 {
            Axis::Horizontal
        } else {
            Axis::Vertical
        };
        let mut group = gpui_base::RadioGroup::new((self.id.clone(), "group"))
            .axis(axis)
            .aria_size_of_set(total);
        if let Some(label) = self.accessibility_label.or_else(|| self.header.clone()) {
            group = group.aria_label(label);
        }
        if let Some(a11y_id) = self.accessibility_id.as_ref() {
            group = group.accessibility_id(a11y_id.clone());
        }

        // Home / End keyboard support complementing gpui_base::RadioGroup arrow roving.
        let home_end_handles = handles.clone();
        let home_end_select = self.on_select.clone();
        let group_disabled = self.disabled;
        group = group.on_key_down(move |event: &KeyDownEvent, window, cx| {
            if group_disabled || event.keystroke.modifiers.modified() {
                return;
            }
            let target = match event.keystroke.key.as_str() {
                "home" => home_end_handles
                    .iter()
                    .enumerate()
                    .find_map(|(ix, (h, enabled))| enabled.then_some((ix, h))),
                "end" => home_end_handles
                    .iter()
                    .enumerate()
                    .rev()
                    .find_map(|(ix, (h, enabled))| enabled.then_some((ix, h))),
                _ => None,
            };
            if let Some((ix, handle)) = target {
                handle.focus(window, cx);
                if let Some(on_select) = &home_end_select {
                    on_select(ix, window, cx);
                }
                cx.stop_propagation();
            }
        });

        let item_elements: Vec<_> = self
            .items
            .into_iter()
            .enumerate()
            .map(|(ix, item)| {
                let item_id =
                    ElementId::NamedChild(self.id.clone().into(), format!("item-{ix}").into());
                let checked = self.selected_index == Some(ix);
                let item_disabled = self.disabled || item.disabled;
                let (focus_handle, _) = &handles[ix];
                let mut radio = RadioButton::new(item_id)
                    .label(item.label)
                    .checked(checked)
                    .disabled(item_disabled)
                    .set_position(ix + 1, total)
                    .track_focus(focus_handle);
                if let Some(label) = item.accessibility_label {
                    radio = radio.accessibility_label(label);
                }
                if let Some(a11y_id) = item.accessibility_id {
                    radio = radio.accessibility_id(a11y_id);
                } else if let Some(prefix) = &self.accessibility_id {
                    radio = radio.accessibility_id(format!("{prefix}.item-{ix}"));
                }
                if let Some(on_select) = self.on_select.clone() {
                    radio = radio.on_change(move |selected, _, window, cx| {
                        if selected {
                            on_select(ix, window, cx);
                        }
                    });
                }
                radio
            })
            .collect();

        if self.max_columns > 1 {
            // Chunk into rows of up to `max_columns` items for clean WinUI multi-column layout.
            let cols = self.max_columns;
            let mut rows = div().flex().flex_col().gap(spacing);
            let mut iter = item_elements.into_iter().peekable();
            while iter.peek().is_some() {
                let mut row = div().flex().flex_wrap().items_center().gap(px(16.0));
                if theme.layout.direction == Direction::Rtl {
                    row = row.flex_row_reverse();
                } else {
                    row = row.flex_row();
                }
                for _ in 0..cols {
                    if let Some(el) = iter.next() {
                        row = row.child(el);
                    }
                }
                rows = rows.child(row);
            }
            group = group.child(rows);
        } else {
            group = group.flex().flex_col().gap(px(4.0)).children(item_elements);
        }

        let mut root = div().flex().flex_col().gap(px(6.0));
        if let Some(header) = self.header {
            root = root.child(
                text_style(div(), TypeRole::Body, window, cx)
                    .text_color(header_color)
                    .child(header),
            );
        }
        root.child(group)
    }
}
