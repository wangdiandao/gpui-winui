//! Windows 11 `SettingsExpander` expandable card with header, description, leading icon,
//! header action slot, rotating chevron, and stacked nested settings items.

use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyElement, App, ElementId, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement,
    Styled, Transformation, Window, div, px, radians,
};
use gpui_base::{Collapsible, TestSupportExt as _};
use gpui_winui_components::display::{Icon, TextBlock};
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, CornerRadiusRole, Density, EasingCurve,
    FOCUS_STROKE_INNER_WIDTH, FOCUS_STROKE_OUTER_OFFSET, MotionDuration, TypeRole,
    animate_with_status, current_winui_theme, resolve_color_role,
};
use gpui_winui_icons::IconName;

use crate::support::{
    PointerState, animated_hsla, apply_a11y, attach_pointer_tracking, focus_visual_overlay,
    is_activation_key, is_keyboard_focused, pad_start, row_for_direction,
};

type ExpandedChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;
type ClickHandler = Rc<dyn Fn(&(), &mut Window, &mut App)>;
type BoolSetter = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// One nested settings row stacked inside an expanded [`SettingsExpander`].
pub struct SettingsExpanderItem {
    id: ElementId,
    header: SharedString,
    description: Option<SharedString>,
    icon: Option<IconName>,
    content: Option<AnyElement>,
    clickable: bool,
    action_icon: IconName,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_click: Option<ClickHandler>,
}

impl SettingsExpanderItem {
    /// Creates a new nested [`SettingsExpanderItem`].
    pub fn new(id: impl Into<ElementId>, header: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            header: header.into(),
            description: None,
            icon: None,
            content: None,
            clickable: false,
            action_icon: IconName::ChevronRight,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            on_click: None,
        }
    }

    /// Sets optional secondary caption text.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets an optional leading Fluent icon for this nested row.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the trailing content slot (e.g., toggle, pill, action button).
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Disables this nested item.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the accessible label exposed to Windows UIA.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for this nested row.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Makes this nested item clickable with hover feedback and a trailing chevron.
    pub fn on_click(mut self, callback: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.clickable = true;
        self.on_click = Some(Rc::new(callback));
        self
    }

    /// Overrides the trailing action icon shown on clickable nested items (defaults to
    /// [`IconName::ChevronRight`]).
    pub fn action_icon(mut self, icon: IconName) -> Self {
        self.action_icon = icon;
        self
    }
}

/// Windows 11 `SettingsExpander` backed by `gpui_base::Collapsible` with a header card,
/// optional header action slot, rotating disclosure chevron, and stacked nested items.
#[derive(IntoElement)]
pub struct SettingsExpander {
    id: ElementId,
    header: SharedString,
    description: Option<SharedString>,
    header_icon: Option<IconName>,
    header_content: Option<AnyElement>,
    items_header: Option<AnyElement>,
    items: Vec<SettingsExpanderItem>,
    custom_items: Vec<AnyElement>,
    items_footer: Option<AnyElement>,
    expanded: Option<bool>,
    default_expanded: bool,
    disabled: bool,
    focus_handle: Option<FocusHandle>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_expanded_change: Option<ExpandedChangeHandler>,
}

impl SettingsExpander {
    /// Creates a new collapsed [`SettingsExpander`].
    pub fn new(id: impl Into<ElementId>, header: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            header: header.into(),
            description: None,
            header_icon: None,
            header_content: None,
            items_header: None,
            items: Vec::new(),
            custom_items: Vec::new(),
            items_footer: None,
            expanded: None,
            default_expanded: false,
            disabled: false,
            focus_handle: None,
            accessibility_label: None,
            accessibility_id: None,
            on_expanded_change: None,
        }
    }

    /// Sets secondary description copy displayed under the header (`Caption`, `TextFillSecondary`).
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets a leading Fluent icon (`20 × 20 epx`).
    pub fn header_icon(mut self, icon: IconName) -> Self {
        self.header_icon = Some(icon);
        self
    }

    /// Sets an interactive or status slot rendered in the header before the expand chevron.
    pub fn header_content(mut self, content: impl IntoElement) -> Self {
        self.header_content = Some(content.into_any_element());
        self
    }

    /// Sets an optional header slot rendered at the top of the expanded items region
    /// (`SettingsExpander.ItemsHeader`).
    pub fn items_header(mut self, header: impl IntoElement) -> Self {
        self.items_header = Some(header.into_any_element());
        self
    }

    /// Appends one nested [`SettingsExpanderItem`] displayed when expanded.
    pub fn item(mut self, item: SettingsExpanderItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple nested [`SettingsExpanderItem`] rows.
    pub fn items(mut self, items: impl IntoIterator<Item = SettingsExpanderItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Appends a custom nested element inside the expanded body.
    pub fn custom_item(mut self, element: impl IntoElement) -> Self {
        self.custom_items.push(element.into_any_element());
        self
    }

    /// Sets an optional footer slot rendered at the bottom of the expanded items region
    /// (`SettingsExpander.ItemsFooter`).
    pub fn items_footer(mut self, footer: impl IntoElement) -> Self {
        self.items_footer = Some(footer.into_any_element());
        self
    }

    /// Controls the expanded state externally. When omitted, [`SettingsExpander`] manages state internally.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Sets the initial expanded state for uncontrolled usage.
    pub fn default_expanded(mut self, expanded: bool) -> Self {
        self.default_expanded = expanded;
        self
    }

    /// Disables expanding/collapsing and nested interactions.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Attaches a caller-owned [`FocusHandle`] to the expand toggle trigger.
    pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.focus_handle = Some(handle.clone());
        self
    }

    /// Overrides the accessible label of the expand toggle button (defaults to `header`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for the expand toggle button.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a callback invoked with the next expanded boolean.
    pub fn on_expanded_change(
        mut self,
        callback: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_expanded_change = Some(Rc::new(callback));
        self
    }
}

impl RenderOnce for SettingsExpander {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let direction = theme.layout.direction;
        let radius = px(CornerRadiusRole::Control.radius().unwrap_or(4.0));
        let dense = theme.layout.density == Density::Compact;
        let pad_x = px(if dense { 12.0 } else { 16.0 });
        let pad_y = px(if dense { 10.0 } else { 14.0 });
        let header_min_h = px(if dense { 56.0 } else { 68.0 });

        let card_bg = if self.disabled {
            resolve_color_role(ColorRole::ControlFillDisabled, &theme)
        } else {
            resolve_color_role(ColorRole::CardBackgroundFillDefault, &theme)
        };
        let nested_bg = resolve_color_role(ColorRole::CardBackgroundFillSecondary, &theme);
        let hover_bg = resolve_color_role(ColorRole::ControlFillSecondary, &theme);
        let active_bg = resolve_color_role(ColorRole::ControlFillTertiary, &theme);
        let border = resolve_color_role(ColorRole::CardStrokeDefault, &theme);
        let divider = resolve_color_role(ColorRole::DividerStrokeDefault, &theme);

        let fg_role = if self.disabled {
            ColorRole::TextFillDisabled
        } else {
            ColorRole::TextFillPrimary
        };
        let desc_role = if self.disabled {
            ColorRole::TextFillDisabled
        } else {
            ColorRole::TextFillSecondary
        };

        let internal_state = window.use_keyed_state(
            ElementId::Name(format!("{}-se-open", self.id).into()),
            cx,
            |_, _| self.default_expanded,
        );
        let controlled = self.expanded.is_some();
        let is_expanded = self.expanded.unwrap_or_else(|| *internal_state.read(cx));

        let reveal_spec = theme
            .motion
            .resolve(MotionDuration::Normal, EasingCurve::FastOutSlowIn);
        let progress = animate_with_status(
            ElementId::Name(format!("{}-se-progress", self.id).into()),
            if is_expanded { 1.0 } else { 0.0 },
            reveal_spec,
            window,
            cx,
        );
        let is_open_or_animating = is_expanded || progress.is_running();

        let focus_handle = self.focus_handle.unwrap_or_else(|| {
            window
                .use_keyed_state(
                    ElementId::Name(format!("{}-se-focus", self.id).into()),
                    cx,
                    |_, cx| cx.focus_handle(),
                )
                .read(cx)
                .clone()
        });
        let focus_visible = !self.disabled && is_keyboard_focused(&focus_handle, window);

        let set_expanded: BoolSetter = {
            let internal_state = internal_state.clone();
            let on_change = self.on_expanded_change.clone();
            Rc::new(move |next, window, cx| {
                if !controlled {
                    internal_state.update(cx, |s, cx| {
                        *s = next;
                        cx.notify();
                    });
                }
                if let Some(cb) = on_change.as_ref() {
                    cb(&next, window, cx);
                }
                window.refresh();
            })
        };

        let chevron_angle = std::f32::consts::PI * progress.value.clamp(0.0, 1.0);
        let chevron_fg = resolve_color_role(desc_role, &theme);

        let trigger_label = self
            .accessibility_label
            .unwrap_or_else(|| self.header.clone());

        let trigger_id = ElementId::Name(format!("{}-trigger", self.id).into());
        let trigger_pointer = PointerState::use_state(&trigger_id, window, cx);
        let (trigger_hovered, trigger_pressed) =
            PointerState::snapshot(&trigger_pointer, self.disabled, cx);
        let header_bg = animated_hsla(
            &trigger_id,
            card_bg,
            hover_bg,
            active_bg,
            card_bg,
            trigger_hovered,
            trigger_pressed,
            self.disabled,
            &theme,
            window,
            cx,
        );

        let mut header_trigger = apply_a11y(
            div().id(trigger_id).test_support(),
            Role::Button,
            Some(trigger_label),
            self.description.clone(),
            self.accessibility_id,
        )
        .aria_expanded(is_expanded)
        .relative()
        .w_full()
        .min_w_0()
        .min_h(header_min_h)
        .px(pad_x)
        .py(pad_y)
        .bg(header_bg)
        .items_center()
        .justify_between()
        .gap(px(16.0));

        header_trigger = row_for_direction(header_trigger, direction);

        if !self.disabled {
            let set_click = set_expanded.clone();
            let set_a11y = set_expanded.clone();
            let set_expand = set_expanded.clone();
            let set_collapse = set_expanded.clone();
            let set_key = set_expanded;
            let key_focus = focus_handle.clone();
            header_trigger = attach_pointer_tracking(header_trigger, trigger_pointer, false)
                .track_focus(&focus_handle)
                .on_click(move |event, window, cx| {
                    if matches!(event, gpui::ClickEvent::Keyboard(_)) {
                        return;
                    }
                    set_click(!is_expanded, window, cx);
                })
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    set_a11y(!is_expanded, window, cx);
                })
                .on_a11y_action(AccessibleAction::Expand, move |_, window, cx| {
                    set_expand(true, window, cx);
                })
                .on_a11y_action(AccessibleAction::Collapse, move |_, window, cx| {
                    set_collapse(false, window, cx);
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    // Only the header itself toggles; activation keys pressed on a focused
                    // control inside the header content slot belong to that control.
                    if key_focus.is_focused(window)
                        && is_activation_key(event.keystroke.key.as_str())
                    {
                        set_key(!is_expanded, window, cx);
                        cx.stop_propagation();
                    }
                });
        }

        let mut leading = row_for_direction(
            div().flex_1().min_w_0().items_center().gap(px(16.0)),
            direction,
        );
        if let Some(icon) = self.header_icon {
            leading = leading.child(Icon::new(icon).size(px(20.0)).color_spec(fg_role));
        }
        let mut text_col = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(
                TextBlock::new(self.header)
                    .type_role(TypeRole::Body)
                    .color(fg_role),
            );
        if let Some(desc) = self.description {
            text_col = text_col.child(
                TextBlock::new(desc)
                    .type_role(TypeRole::Caption)
                    .color(desc_role)
                    .wrap(true),
            );
        }
        leading = leading.child(text_col);
        header_trigger = header_trigger.child(leading);

        let chevron_box = div()
            .id(ElementId::Name(format!("{}-chevron", self.id).into()))
            .test_support()
            .size(px(32.0))
            .flex_shrink_0()
            .rounded(radius)
            .flex()
            .items_center()
            .justify_center()
            .child(
                gpui::svg()
                    .data(IconName::ChevronDown.svg_bytes(false))
                    .size(px(14.0))
                    .text_color(chevron_fg)
                    .with_transformation(Transformation::rotate(radians(chevron_angle))),
            );

        // WinUI `SettingsExpander` header: `[icon] [header/description] … [content] [chevron]`.
        // The whole header row is the expand toggle, so the trailing content sits between the
        // text and the chevron (chevron at the far end). Pointer presses inside the content
        // slot stop propagation so nested controls never toggle the expander.
        if let Some(header_content) = self.header_content {
            header_trigger = header_trigger.child(
                div()
                    .id(ElementId::Name(
                        format!("{}-header-content", self.id).into(),
                    ))
                    .test_support()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(header_content),
            );
        }
        header_trigger = header_trigger.child(chevron_box);
        // FocusVisual paints outside its bounds; the card clips (`overflow_hidden`) for its
        // rounded corners, so inset the overlay by the full stroke extent to keep the
        // whole two-layer ring visible around the entire header.
        if let Some(overlay) = focus_visual_overlay(focus_visible, radius, &theme) {
            let extent = FOCUS_STROKE_OUTER_OFFSET + FOCUS_STROKE_INNER_WIDTH;
            header_trigger = header_trigger.child(div().absolute().inset(extent).child(overlay));
        }
        let header_row = div()
            .w_full()
            .bg(card_bg)
            .child(header_trigger.a11y_disabled(self.disabled));

        let nested_indent = px(if dense { 44.0 } else { 52.0 });
        let mut nested_stack = div().w_full().flex().flex_col();

        if let Some(items_header) = self.items_header {
            nested_stack = nested_stack.child(
                div()
                    .id(ElementId::Name(format!("{}-items-header", self.id).into()))
                    .test_support()
                    .w_full()
                    .bg(nested_bg)
                    .border_t_1()
                    .border_color(divider)
                    .px(pad_x)
                    .py(px(if dense { 8.0 } else { 10.0 }))
                    .child(items_header),
            );
        }

        for item in self.items {
            let item_disabled = self.disabled || item.disabled;
            let item_fg = if item_disabled {
                ColorRole::TextFillDisabled
            } else {
                ColorRole::TextFillPrimary
            };
            let item_desc = if item_disabled {
                ColorRole::TextFillDisabled
            } else {
                ColorRole::TextFillSecondary
            };
            let item_label = item
                .accessibility_label
                .unwrap_or_else(|| item.header.clone());

            let item_interactive = item.clickable && !item_disabled;
            let item_pointer = PointerState::use_state(&item.id, window, cx);
            let (item_hovered, item_pressed) =
                PointerState::snapshot(&item_pointer, !item_interactive, cx);
            let item_bg = if item.clickable {
                animated_hsla(
                    &item.id,
                    nested_bg,
                    hover_bg,
                    active_bg,
                    nested_bg,
                    item_hovered,
                    item_pressed,
                    item_disabled,
                    &theme,
                    window,
                    cx,
                )
            } else {
                nested_bg
            };

            let mut row = apply_a11y(
                div().id(item.id).test_support(),
                if item.clickable {
                    Role::Button
                } else {
                    Role::Region
                },
                Some(item_label),
                item.description.clone(),
                item.accessibility_id,
            )
            .w_full()
            .min_h(px(if dense { 44.0 } else { 52.0 }))
            .py(px(if dense { 8.0 } else { 10.0 }))
            .pr(pad_x)
            .bg(item_bg)
            .border_t_1()
            .border_color(divider)
            .items_center()
            .justify_between()
            .gap(px(12.0));

            row = pad_start(
                row_for_direction(row, direction),
                if item.icon.is_some() {
                    pad_x
                } else {
                    nested_indent
                },
                direction,
            );

            if item_interactive {
                let on_click = item.on_click.clone();
                let on_a11y = item.on_click.clone();
                let on_key = item.on_click;
                row = attach_pointer_tracking(row, item_pointer, false)
                    .focusable()
                    .on_click(move |_, window, cx| {
                        if let Some(cb) = on_click.as_ref() {
                            cb(&(), window, cx);
                        }
                        window.refresh();
                    })
                    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        if let Some(cb) = on_a11y.as_ref() {
                            cb(&(), window, cx);
                        }
                        window.refresh();
                    })
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        if is_activation_key(event.keystroke.key.as_str()) {
                            if let Some(cb) = on_key.as_ref() {
                                cb(&(), window, cx);
                            }
                            window.refresh();
                            cx.stop_propagation();
                        }
                    });
            }

            let mut item_leading = row_for_direction(
                div().flex_1().min_w_0().items_center().gap(px(12.0)),
                direction,
            );
            if let Some(icon) = item.icon {
                item_leading =
                    item_leading.child(Icon::new(icon).size(px(16.0)).color_spec(item_fg));
            }
            let mut item_text = div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    TextBlock::new(item.header)
                        .type_role(TypeRole::Body)
                        .color(item_fg),
                );
            if let Some(desc) = item.description {
                item_text = item_text.child(
                    TextBlock::new(desc)
                        .type_role(TypeRole::Caption)
                        .color(item_desc)
                        .wrap(true),
                );
            }
            item_leading = item_leading.child(item_text);
            row = row.child(item_leading);

            if item.content.is_some() || item.clickable {
                let mut trailing = row_for_direction(
                    div().flex_shrink_0().items_center().gap(px(10.0)),
                    direction,
                );
                if let Some(content) = item.content {
                    trailing = trailing.child(content);
                }
                if item.clickable {
                    trailing = trailing.child(
                        Icon::new(item.action_icon)
                            .size(px(14.0))
                            .color_spec(item_desc),
                    );
                }
                row = row.child(trailing);
            }

            nested_stack = nested_stack.child(row.a11y_disabled(item_disabled));
        }

        for custom in self.custom_items {
            nested_stack = nested_stack.child(
                div()
                    .w_full()
                    .bg(nested_bg)
                    .border_t_1()
                    .border_color(divider)
                    .px(pad_x)
                    .py(px(10.0))
                    .child(custom),
            );
        }

        if let Some(items_footer) = self.items_footer {
            nested_stack = nested_stack.child(
                div()
                    .id(ElementId::Name(format!("{}-items-footer", self.id).into()))
                    .test_support()
                    .w_full()
                    .bg(nested_bg)
                    .border_t_1()
                    .border_color(divider)
                    .px(pad_x)
                    .py(px(if dense { 8.0 } else { 10.0 }))
                    .child(items_footer),
            );
        }

        let mut collapsible = Collapsible::new()
            .open(is_expanded)
            .w_full()
            .flex()
            .flex_col()
            .child(header_row)
            .content(nested_stack);

        if is_open_or_animating {
            collapsible = collapsible.reveal(
                ElementId::Name(format!("{}-se-reveal", self.id).into()),
                progress.value,
            );
        }

        div()
            .id(self.id)
            .test_support()
            .w_full()
            .rounded(radius)
            .border_1()
            .border_color(border)
            .overflow_hidden()
            .child(collapsible)
    }
}
