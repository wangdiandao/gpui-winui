//! WinUI 3 [`ComboBox`] (non-editable and editable) selection control with Acrylic dropdown.

use std::rc::Rc;

use gpui::{
    AccessibleAction, Anchor, App, Corners, ElementId, Entity, FocusHandle, Focusable as _,
    InteractiveElement as _, IntoElement, KeyDownEvent, MouseButton, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled, TextAlign, Window,
    div, px,
};
use gpui_base::{
    Popup, TestSupportExt as _,
    input::{Input, InputAccessibility, InputState},
};
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, ControlColors, CornerRadiusRole, Direction, ElevationBorder,
    ElevationBorderRole, FocusVisual, InteractionSource, MaterialSurface, MotionSpec,
    PopupThemeTransition, ThemeScope, TooltipPlacement, TypeRole, animate, current_winui_strings,
    current_winui_theme, logical_anchor, resolve_color_role, text_style,
};
use gpui_winui_icons::IconName;

use crate::{
    chrome::{
        PointerState, animated_control_colors, attach_pointer_tracking, control_corners,
        control_radius, faster_motion_spec, interaction_state, is_keyboard_focus_visible,
        lerp_elevation_border, lerp_hsla, overlay_radius, paint_control_chrome, record_interaction,
        resolve_focus_handle,
    },
    display::Icon,
    popup_scope::{
        PopupDismissCallback, clear_active_transient_popup, register_active_transient_popup,
        sync_active_transient_popup,
    },
};

type ComboSelectHandler = Rc<dyn Fn(usize, &ComboBoxItem, &mut Window, &mut App)>;
type ComboOpenHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type ComboTextHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;
type ComboSetOpenFn = Rc<dyn Fn(bool, bool, &mut Window, &mut App)>;
type ComboCommitFn = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// One selectable item in a WinUI 3 [`ComboBox`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComboBoxItem {
    /// Display label rendered in the trigger and dropdown list.
    pub label: SharedString,
    /// Optional explicit Windows UIA `AutomationId` for this option row.
    pub accessibility_id: Option<SharedString>,
    /// Whether this item is disabled and skipped during keyboard traversal.
    pub disabled: bool,
}

impl ComboBoxItem {
    /// Creates an enabled [`ComboBoxItem`] with `label`.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            accessibility_id: None,
            disabled: false,
        }
    }

    /// Marks this item as disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the Windows UIA `AutomationId` of this dropdown option.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

#[derive(Default)]
struct ComboRuntimeState {
    uncontrolled_open: bool,
    highlighted: Option<usize>,
    last_text: SharedString,
}

/// WinUI 3 combo box supporting both non-editable selection and editable text entry,
/// optional header and placeholder, Acrylic dropdown flyout with selected accent pill,
/// IME-safe keyboard handling, and focus restoration on close.
#[derive(IntoElement)]
pub struct ComboBox {
    id: ElementId,
    header: Option<SharedString>,
    placeholder: Option<SharedString>,
    items: Vec<ComboBoxItem>,
    selected_index: Option<usize>,
    editable: bool,
    input_state: Option<Entity<InputState>>,
    open: Option<bool>,
    disabled: bool,
    width: gpui::Pixels,
    on_select: Option<ComboSelectHandler>,
    on_open_change: Option<ComboOpenHandler>,
    on_text_change: Option<ComboTextHandler>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
    interaction_source: Option<Entity<InteractionSource>>,
}

impl ComboBox {
    /// Creates a new non-editable [`ComboBox`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            header: None,
            placeholder: None,
            items: Vec::new(),
            selected_index: None,
            editable: false,
            input_state: None,
            open: None,
            disabled: false,
            width: px(220.0),
            on_select: None,
            on_open_change: None,
            on_text_change: None,
            accessibility_label: None,
            accessibility_id: None,
            focus_handle: None,
            interaction_source: None,
        }
    }

    /// Sets an optional header rendered above the combo box.
    pub fn header(mut self, header: impl Into<SharedString>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// Sets placeholder text shown when no item is selected.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Appends one [`ComboBoxItem`].
    pub fn item(mut self, item: ComboBoxItem) -> Self {
        self.items.push(item);
        self
    }

    /// Replaces the item collection from an iterator.
    pub fn items(mut self, items: impl IntoIterator<Item = ComboBoxItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    /// Sets the controlled selected item index.
    pub fn selected_index(mut self, index: Option<usize>) -> Self {
        self.selected_index = index;
        self
    }

    /// Enables editable text input inside the combo box (IME-safe).
    pub fn editable(mut self, editable: bool) -> Self {
        self.editable = editable;
        self
    }

    /// Supplies a caller-owned `gpui_base::input::InputState` for an editable combo box.
    pub fn input_state(mut self, state: &Entity<InputState>) -> Self {
        self.editable = true;
        self.input_state = Some(state.clone());
        self
    }

    /// Controls whether the dropdown flyout is currently open.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Sets the trigger width in logical pixels (defaults to `220 epx`).
    pub fn width(mut self, width: impl Into<gpui::Pixels>) -> Self {
        self.width = width.into();
        self
    }

    /// Disables pointer, text, and keyboard interaction.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Registers a callback invoked when an option is selected.
    pub fn on_select(
        mut self,
        handler: impl Fn(usize, &ComboBoxItem, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Registers a callback invoked when the dropdown opens or closes.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Registers a callback invoked when the text of an editable combo box changes.
    pub fn on_text_change(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_text_change = Some(Rc::new(handler));
        self
    }

    /// Sets the accessible name exposed to Windows UIA (defaults to header or placeholder).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` (`author_id`).
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Uses a caller-owned [`FocusHandle`] on the trigger.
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

fn next_enabled_index(
    items: &[ComboBoxItem],
    current: Option<usize>,
    delta: isize,
) -> Option<usize> {
    if items.is_empty() {
        return None;
    }
    let len = items.len();
    let start = match current {
        Some(ix) => ix,
        None if delta >= 0 => len.saturating_sub(1),
        None => 0,
    };
    (1..=len).find_map(|step| {
        let candidate = if delta >= 0 {
            (start + step) % len
        } else {
            (start + len - (step % len)) % len
        };
        (!items[candidate].disabled).then_some(candidate)
    })
}

impl RenderOnce for ComboBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let strings = current_winui_strings(window, cx);
        let metrics = theme.layout.metrics();
        let direction = theme.layout.direction;
        let is_rtl = direction == Direction::Rtl;

        let runtime =
            window.use_keyed_state((self.id.clone(), "winui-combo-runtime"), cx, |_, _| {
                ComboRuntimeState::default()
            });
        let pointer_state = PointerState::use_state(&self.id, window, cx);
        let (hovered, pressed) = PointerState::snapshot(&pointer_state, self.disabled, cx);

        let editable_input: Option<Entity<InputState>> = if self.editable {
            let input = self.input_state.unwrap_or_else(|| {
                let placeholder = self.placeholder.clone();
                let initial = self
                    .selected_index
                    .and_then(|ix| self.items.get(ix))
                    .map(|item| item.label.clone());
                window.use_keyed_state((self.id.clone(), "winui-combo-input"), cx, |window, cx| {
                    let mut state = InputState::new(window, cx);
                    if let Some(ph) = placeholder {
                        state = state.placeholder(ph);
                    }
                    if let Some(val) = initial {
                        state = state.default_value(val);
                    }
                    state
                })
            });
            let a11y_label = self
                .accessibility_label
                .clone()
                .or_else(|| self.header.clone())
                .or_else(|| self.placeholder.clone());
            let a11y_id = self
                .accessibility_id
                .as_ref()
                .map(|id| SharedString::from(format!("{id}.input")));
            input.update(cx, |state, cx| {
                state.set_disabled(self.disabled, cx);
                state.set_text_align(
                    if is_rtl {
                        TextAlign::Right
                    } else {
                        TextAlign::Left
                    },
                    cx,
                );
                state.set_accessibility(
                    InputAccessibility::new(Some(Role::TextInput))
                        .with_label(a11y_label)
                        .with_placeholder(self.placeholder.clone())
                        .with_accessibility_id(a11y_id),
                );
            });
            let current_text = input.read(cx).value();
            let prev_text = runtime.read(cx).last_text.clone();
            if current_text != prev_text {
                runtime.update(cx, |r, _| r.last_text = current_text.clone());
                if let Some(on_text_change) = &self.on_text_change {
                    let on_text_change = on_text_change.clone();
                    let next_text = current_text;
                    window.defer(cx, move |window, cx| on_text_change(next_text, window, cx));
                }
            }
            Some(input)
        } else {
            None
        };

        let trigger_focus = if let Some(input) = &editable_input {
            input.read(cx).focus_handle(cx)
        } else {
            resolve_focus_handle(&self.id, self.focus_handle.as_ref(), window, cx)
        };
        let is_focused = trigger_focus.is_focused(window);
        let focus_visible = is_keyboard_focus_visible(&trigger_focus, self.disabled, window);

        let controlled_open = self.open;
        let is_open =
            !self.disabled && controlled_open.unwrap_or_else(|| runtime.read(cx).uncontrolled_open);
        if self.disabled && runtime.read(cx).uncontrolled_open {
            runtime.update(cx, |r, _| r.uncontrolled_open = false);
        }

        record_interaction(
            self.interaction_source.as_ref(),
            &self.id,
            interaction_state(hovered, pressed, focus_visible, self.disabled, false),
            window,
            cx,
        );

        let selected_label = self
            .selected_index
            .and_then(|ix| self.items.get(ix))
            .map(|item| item.label.clone());
        let current_value = if let Some(input) = &editable_input {
            input.read(cx).value()
        } else {
            selected_label.clone().unwrap_or_default()
        };

        let popup_owner = ElementId::NamedChild(self.id.clone().into(), "transient-popup".into());
        let dismiss_self: PopupDismissCallback = Rc::new({
            let runtime = runtime.clone();
            let on_open_change = self.on_open_change.clone();
            let popup_owner = popup_owner.clone();
            move |window, cx| {
                clear_active_transient_popup(&popup_owner, window, cx);
                if controlled_open.is_none() {
                    runtime.update(cx, |r, _| {
                        r.uncontrolled_open = false;
                    });
                }
                if let Some(cb) = &on_open_change {
                    cb(false, window, cx);
                }
                window.refresh();
            }
        });
        sync_active_transient_popup(
            popup_owner.clone(),
            is_open,
            dismiss_self.clone(),
            window,
            cx,
        );

        let set_open: ComboSetOpenFn = Rc::new({
            let runtime = runtime.clone();
            let on_open_change = self.on_open_change.clone();
            let restore_focus = trigger_focus.clone();
            let selected = self.selected_index;
            let popup_owner = popup_owner.clone();
            let dismiss_self = dismiss_self.clone();
            move |next_open, restore, window, cx| {
                if next_open {
                    register_active_transient_popup(
                        popup_owner.clone(),
                        dismiss_self.clone(),
                        window,
                        cx,
                    );
                } else {
                    clear_active_transient_popup(&popup_owner, window, cx);
                }
                if controlled_open.is_none() {
                    runtime.update(cx, |r, _| {
                        r.uncontrolled_open = next_open;
                        if next_open {
                            r.highlighted = selected;
                        }
                    });
                } else if next_open {
                    runtime.update(cx, |r, _| r.highlighted = selected);
                }
                if let Some(cb) = &on_open_change {
                    cb(next_open, window, cx);
                }
                if !next_open && restore {
                    restore_focus.focus(window, cx);
                }
                window.refresh();
            }
        });

        let commit_selection: ComboCommitFn = Rc::new({
            let items = self.items.clone();
            let on_select = self.on_select.clone();
            let editable_input = editable_input.clone();
            let set_open = set_open.clone();
            move |index, window, cx| {
                if let Some(item) = items.get(index)
                    && !item.disabled
                {
                    if let Some(input) = &editable_input {
                        let label = item.label.clone();
                        input.update(cx, |state, cx| state.set_value(label, window, cx));
                    }
                    if let Some(cb) = &on_select {
                        cb(index, item, window, cx);
                    }
                    set_open(false, true, window, cx);
                }
            }
        });

        let colors = animated_control_colors(
            &self.id,
            ControlColors::standard(&theme, false, false, false),
            ControlColors::standard(&theme, true, false, false),
            ControlColors::standard(&theme, true, true, false),
            ControlColors::standard(&theme, false, false, true),
            hovered,
            !self.editable && (pressed || is_open),
            self.disabled,
            &theme,
            window,
            cx,
        );
        let chevron_spec = if self.disabled {
            MotionSpec::Instant
        } else {
            faster_motion_spec(&theme)
        };
        let focus_t = animate(
            ElementId::NamedChild(self.id.clone().into(), "editable-focus-mix".into()),
            if self.editable && is_focused && !self.disabled {
                1.0
            } else {
                0.0
            },
            chevron_spec,
            window,
            cx,
        );
        let chevron_offset_y = animate(
            ElementId::NamedChild(self.id.clone().into(), "chevron-nudge".into()),
            if !self.disabled && (is_open || (pressed && !self.editable)) {
                2.0
            } else {
                0.0
            },
            chevron_spec,
            window,
            cx,
        );
        let border = if self.editable {
            if self.disabled {
                ElevationBorder::resolve(ElevationBorderRole::TextControl, &theme, true)
            } else {
                lerp_elevation_border(
                    ElevationBorder::resolve(ElevationBorderRole::TextControl, &theme, false),
                    ElevationBorder::resolve(
                        ElevationBorderRole::TextControlFocused,
                        &theme,
                        false,
                    ),
                    focus_t,
                )
            }
        } else {
            colors.border
        };
        let trigger_bg = if self.editable && !self.disabled {
            lerp_hsla(
                colors.background,
                resolve_color_role(ColorRole::ControlFillInputActive, &theme),
                focus_t,
            )
        } else {
            colors.background
        };
        let focus_visual =
            (!self.editable && focus_visible).then(|| FocusVisual::from_theme(&theme));
        let radius = control_radius();
        let inner_btn_radius = px(CornerRadiusRole::Control
            .nested(1.0)
            .radii(100.0, 100.0, direction)[0]);

        let a11y_label = self
            .accessibility_label
            .clone()
            .or_else(|| self.header.clone())
            .or_else(|| self.placeholder.clone())
            .unwrap_or_else(|| SharedString::from(strings.open_options.as_ref().to_owned()));

        let trigger_px = (metrics.padding_horizontal - 1.0).max(4.0);
        let trigger_pt = (metrics.padding_vertical - 1.0).max(2.0);
        let trigger_pb = metrics.padding_vertical;

        let mut trigger = div()
            .id(self.id.clone())
            .test_support()
            .role(Role::ComboBox)
            .aria_label(a11y_label)
            .aria_expanded(is_open)
            .aria_value(current_value.clone())
            .relative()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(metrics.item_spacing))
            .w(self.width)
            .min_h(px(metrics.control_height))
            .pl(px(trigger_px))
            .pr(px(trigger_px))
            .pt(px(trigger_pt))
            .pb(px(trigger_pb))
            .rounded(radius)
            .bg(trigger_bg)
            .text_color(colors.foreground)
            .cursor(gpui::CursorStyle::Arrow);

        if is_rtl {
            trigger = trigger.flex_row_reverse();
        } else {
            trigger = trigger.flex_row();
        }
        if let Some(ph) = &self.placeholder {
            trigger = trigger.aria_placeholder(ph.clone());
        }
        if let Some(a11y_id) = &self.accessibility_id {
            trigger = trigger.accessibility_id(a11y_id.clone());
        }
        if !self.editable && (!self.disabled || is_focused) {
            trigger = trigger.track_focus(&trigger_focus.clone().tab_stop(!self.disabled));
        }

        if let Some(input) = &editable_input {
            let toggle_open = set_open.clone();
            let toggle_btn_id =
                ElementId::NamedChild(self.id.clone().into(), "dropdown-toggle".into());
            let toggle_pointer = PointerState::use_state(&toggle_btn_id, window, cx);
            let (toggle_hovered, toggle_pressed) =
                PointerState::snapshot(&toggle_pointer, self.disabled, cx);
            let toggle_colors = animated_control_colors(
                &toggle_btn_id,
                ControlColors::subtle(&theme, false, false, false),
                ControlColors::subtle(&theme, true, false, false),
                ControlColors::subtle(&theme, true, true, false),
                ControlColors::subtle(&theme, false, false, true),
                toggle_hovered,
                toggle_pressed || is_open,
                self.disabled,
                &theme,
                window,
                cx,
            );
            let toggle_btn_size = px((metrics.control_height - 10.0).clamp(16.0, 20.0));
            let mut chevron_btn = div()
                .id(toggle_btn_id)
                .flex()
                .items_center()
                .justify_center()
                .size(toggle_btn_size)
                .rounded(inner_btn_radius)
                .bg(toggle_colors.background)
                .cursor(gpui::CursorStyle::Arrow)
                .child(
                    div().relative().top(px(chevron_offset_y)).child(
                        Icon::new(IconName::ChevronDown)
                            .size(px(12.0))
                            .color(colors.secondary_foreground),
                    ),
                );
            if !self.disabled {
                chevron_btn = attach_pointer_tracking(chevron_btn, toggle_pointer, false)
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        cx.stop_propagation();
                        toggle_open(!is_open, false, window, cx);
                    });
            }

            trigger = trigger
                .child(div().flex_1().min_w_0().child(Input::new(input)))
                .child(chevron_btn);
        } else {
            let display_text = selected_label
                .clone()
                .or_else(|| self.placeholder.clone())
                .unwrap_or_default();
            let text_color = if selected_label.is_some() {
                colors.foreground
            } else {
                resolve_color_role(
                    if self.disabled {
                        ColorRole::TextFillDisabled
                    } else if pressed {
                        ColorRole::TextFillTertiary
                    } else {
                        ColorRole::TextFillSecondary
                    },
                    &theme,
                )
            };
            trigger = trigger
                .child(
                    text_style(
                        div().flex_1().min_w_0().truncate(),
                        TypeRole::Body,
                        window,
                        cx,
                    )
                    .text_color(text_color)
                    .child(display_text),
                )
                .child(
                    div().relative().top(px(chevron_offset_y)).child(
                        Icon::new(IconName::ChevronDown)
                            .size(px(12.0))
                            .color(colors.secondary_foreground),
                    ),
                );
        }

        if self.disabled {
            trigger = trigger.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
        } else {
            let a11y_toggle = set_open.clone();
            let a11y_expand = set_open.clone();
            let a11y_collapse = set_open.clone();
            trigger = trigger
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    a11y_toggle(!is_open, false, window, cx);
                })
                .on_a11y_action(AccessibleAction::Expand, move |_, window, cx| {
                    if !is_open {
                        a11y_expand(true, false, window, cx);
                    }
                })
                .on_a11y_action(AccessibleAction::Collapse, move |_, window, cx| {
                    if is_open {
                        a11y_collapse(false, false, window, cx);
                    }
                });

            if !self.editable {
                let click_toggle = set_open.clone();
                let click_focus = trigger_focus.clone();
                trigger = trigger.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    cx.stop_propagation();
                    click_focus.focus(window, cx);
                    click_toggle(!is_open, false, window, cx);
                });
            }

            let key_items = self.items.clone();
            let key_runtime = runtime.clone();
            let key_set_open = set_open.clone();
            let key_commit = commit_selection.clone();
            let key_input = editable_input.clone();
            let is_editable = self.editable;
            let current_selected = self.selected_index;

            trigger = trigger.on_key_down(move |event: &KeyDownEvent, window, cx| {
                // IME composition veto: never hijack Enter/Arrow/Escape while composing.
                if let Some(input) = &key_input
                    && input.read(cx).is_composing()
                {
                    return;
                }
                match event.keystroke.key.as_str() {
                    "escape" if is_open => {
                        key_set_open(false, true, window, cx);
                        cx.stop_propagation();
                    }
                    "down" => {
                        if !is_open {
                            key_set_open(true, false, window, cx);
                        } else {
                            let cur = key_runtime.read(cx).highlighted.or(current_selected);
                            if let Some(next) = next_enabled_index(&key_items, cur, 1) {
                                key_runtime.update(cx, |r, _| r.highlighted = Some(next));
                                window.refresh();
                            }
                        }
                        cx.stop_propagation();
                    }
                    "up" => {
                        if !is_open {
                            key_set_open(true, false, window, cx);
                        } else {
                            let cur = key_runtime.read(cx).highlighted.or(current_selected);
                            if let Some(next) = next_enabled_index(&key_items, cur, -1) {
                                key_runtime.update(cx, |r, _| r.highlighted = Some(next));
                                window.refresh();
                            }
                        }
                        cx.stop_propagation();
                    }
                    "enter" => {
                        if is_open {
                            let chosen = key_runtime.read(cx).highlighted.or(current_selected);
                            if let Some(ix) = chosen {
                                key_commit(ix, window, cx);
                            } else {
                                key_set_open(false, true, window, cx);
                            }
                            cx.stop_propagation();
                        } else if !is_editable {
                            key_set_open(true, false, window, cx);
                            cx.stop_propagation();
                        }
                    }
                    "space" if !is_editable => {
                        if is_open {
                            if let Some(ix) = key_runtime.read(cx).highlighted.or(current_selected)
                            {
                                key_commit(ix, window, cx);
                            } else {
                                key_set_open(false, true, window, cx);
                            }
                        } else {
                            key_set_open(true, false, window, cx);
                        }
                        cx.stop_propagation();
                    }
                    _ => {}
                }
            });
        }

        trigger = attach_pointer_tracking(trigger, pointer_state, self.disabled);
        let corners: Corners<gpui::Pixels> = control_corners();
        let trigger = trigger
            .child(paint_control_chrome(Some(border), corners, focus_visual))
            .a11y_disabled(self.disabled);

        let popup_id = ElementId::NamedChild(self.id.clone().into(), "popup".into());
        let mut popup = Popup::new(popup_id, trigger)
            .anchor(logical_anchor(Anchor::TopLeft, direction))
            .offset(px(4.0));

        if is_open {
            let filter_query = editable_input
                .as_ref()
                .map(|input| input.read(cx).value().to_lowercase());
            let highlighted = runtime.read(cx).highlighted;
            let accent = resolve_color_role(ColorRole::AccentFillDefault, &theme);
            let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, &theme);
            let selected_bg = resolve_color_role(ColorRole::SubtleFillSecondary, &theme);
            let row_h = px(metrics.menu_item_height.min(metrics.list_item_height));
            let text_fg = resolve_color_role(ColorRole::TextFillPrimary, &theme);
            let disabled_fg = resolve_color_role(ColorRole::TextFillDisabled, &theme);
            let flyout_radius = overlay_radius();
            let option_radius = control_radius();

            let mut list = div()
                .id((self.id.clone(), "listbox"))
                .role(Role::ListBox)
                .occlude()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .w(self.width)
                .p(px(4.0))
                .rounded(flyout_radius);

            let close_outside = set_open.clone();
            list = list.on_mouse_down_out(move |_, window, cx| {
                close_outside(false, false, window, cx);
            });

            let mut rendered_any = false;
            for (ix, item) in self.items.iter().enumerate() {
                if let Some(ref query) = filter_query
                    && !query.is_empty()
                    && !item.label.to_lowercase().contains(query)
                    && selected_label.as_deref() != Some(item.label.as_ref())
                {
                    continue;
                }
                rendered_any = true;
                let is_selected = self.selected_index == Some(ix);
                let is_highlighted = highlighted == Some(ix);
                let option_id =
                    ElementId::NamedChild(self.id.clone().into(), format!("option-{ix}").into());
                let option_a11y_id = item.accessibility_id.clone().or_else(|| {
                    self.accessibility_id
                        .as_ref()
                        .map(|prefix| SharedString::from(format!("{prefix}.option-{ix}")))
                });

                let option_pointer = PointerState::use_state(&option_id, window, cx);
                let (option_hovered, option_pressed) =
                    PointerState::snapshot(&option_pointer, item.disabled, cx);
                let option_spec = if item.disabled {
                    MotionSpec::Instant
                } else {
                    faster_motion_spec(&theme)
                };
                let option_hover_t = animate(
                    ElementId::NamedChild(option_id.clone().into(), "hover-mix".into()),
                    if !item.disabled && (option_hovered || option_pressed) {
                        1.0
                    } else {
                        0.0
                    },
                    option_spec,
                    window,
                    cx,
                );
                let option_press_t = animate(
                    ElementId::NamedChild(option_id.clone().into(), "press-mix".into()),
                    if !item.disabled && option_pressed {
                        1.0
                    } else {
                        0.0
                    },
                    option_spec,
                    window,
                    cx,
                );
                let option_base_bg = if is_selected || is_highlighted {
                    selected_bg
                } else {
                    gpui::transparent_black()
                };
                let option_press_bg = resolve_color_role(ColorRole::SubtleFillTertiary, &theme);
                let option_bg = lerp_hsla(
                    lerp_hsla(option_base_bg, hover_bg, option_hover_t),
                    option_press_bg,
                    option_press_t,
                );

                let option_fg = if item.disabled {
                    disabled_fg
                } else if option_pressed {
                    resolve_color_role(ColorRole::TextFillSecondary, &theme)
                } else {
                    text_fg
                };

                // Expose `aria_selected(is_selected)` alongside `AccessibleAction::Click` so
                // Windows UIA exposes `SelectionItemPattern` (`states: ["selected"]` on the active
                // option and `Select()` -> `AccessibleAction::Click` to commit selection).
                let mut row = div()
                    .id(option_id)
                    .test_support()
                    .role(Role::ListBoxOption)
                    .aria_label(item.label.clone())
                    .aria_selected(is_selected)
                    .relative()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .min_h(row_h)
                    .pl(px(4.0))
                    .pr(px(11.0))
                    .pt(px(5.0))
                    .pb(px(6.0))
                    .rounded(option_radius)
                    .bg(option_bg)
                    .text_color(option_fg)
                    .cursor(gpui::CursorStyle::Arrow);

                if is_rtl {
                    row = row.flex_row_reverse();
                } else {
                    row = row.flex_row();
                }
                if let Some(a11y_id) = option_a11y_id {
                    row = row.accessibility_id(a11y_id);
                }
                if !item.disabled {
                    let select = commit_selection.clone();
                    let a11y_select = commit_selection.clone();
                    row = attach_pointer_tracking(row, option_pointer, false)
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            cx.stop_propagation();
                            select(ix, window, cx);
                        })
                        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                            a11y_select(ix, window, cx);
                        });
                }

                // WinUI 3 signature 3x16 vertical accent selection pill on the leading edge.
                let pill = if is_selected {
                    div()
                        .w(px(3.0))
                        .h(px(16.0))
                        .rounded_full()
                        .bg(accent)
                        .flex_shrink_0()
                } else {
                    div().w(px(3.0)).h(px(16.0)).flex_shrink_0()
                };

                row = row.child(pill).child(
                    text_style(
                        div().flex_1().min_w_0().truncate(),
                        TypeRole::Body,
                        window,
                        cx,
                    )
                    .child(item.label.clone()),
                );

                list = list.child(row.a11y_disabled(item.disabled));
            }

            if !rendered_any {
                list = list.child(
                    div().px(px(12.0)).py(px(8.0)).child(
                        text_style(div(), TypeRole::Caption, window, cx)
                            .text_color(resolve_color_role(ColorRole::TextFillSecondary, &theme))
                            .child(SharedString::from(strings.no_results.as_ref().to_owned())),
                    ),
                );
            }

            let surface = MaterialSurface::flyout(list, &theme, window).rounded(flyout_radius);
            let transition_id =
                ElementId::NamedChild(self.id.clone().into(), "flyout-transition".into());
            let animated = PopupThemeTransition::from_placement(TooltipPlacement::Bottom)
                .wrap(transition_id, surface);
            popup = popup.content(ThemeScope::inherit(animated, window, cx));
        }

        if let Some(header) = self.header {
            let header_color = resolve_color_role(
                if self.disabled {
                    ColorRole::TextFillDisabled
                } else {
                    ColorRole::TextFillPrimary
                },
                &theme,
            );
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    text_style(div(), TypeRole::Body, window, cx)
                        .text_color(header_color)
                        .child(header),
                )
                .child(popup)
                .into_any_element()
        } else {
            popup.into_any_element()
        }
    }
}
