//! WinUI 3 [`DropDownButton`] pairing a button with a trailing chevron and anchored flyout.

use std::rc::Rc;

use gpui::{
    AccessibleAction, Anchor, AnyElement, App, Context, ElementId, Entity, FocusHandle,
    InteractiveElement as _, IntoElement, KeyDownEvent, ParentElement as _, RenderOnce,
    SharedString, StatefulInteractiveElement as _, Styled, Window, div, px,
};
use gpui_base::PopoverState;
use gpui_winui_foundation::{
    ColorRole, Direction, FocusVisual, InteractionSource, MaterialSurface, MotionSpec,
    PopupThemeTransition, ThemeScope, TooltipPlacement, TypeRole, animate, current_winui_strings,
    current_winui_theme, logical_anchor, resolve_color_role, text_style,
};
use gpui_winui_icons::IconName;

use crate::{
    actions::ButtonStyle,
    chrome::{
        PointerState, attach_pointer_tracking, control_corners, control_radius, faster_motion_spec,
        interaction_state, is_keyboard_focus_visible, paint_control_chrome, record_interaction,
        resolve_focus_handle,
    },
    display::Icon,
    popup_scope::{
        FlyoutDismissScope, PopupDismissCallback, clear_active_transient_popup,
        register_active_transient_popup, sync_active_transient_popup,
    },
};

type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type FlyoutBuilder =
    Box<dyn FnOnce(&mut PopoverState, &mut Window, &mut Context<PopoverState>) -> AnyElement>;

/// WinUI 3 drop-down button with a trailing chevron that anchors an Acrylic flyout popover.
#[derive(IntoElement)]
pub struct DropDownButton {
    id: ElementId,
    label: Option<SharedString>,
    style_variant: ButtonStyle,
    leading_icon: Option<IconName>,
    content: Option<AnyElement>,
    anchor: Anchor,
    open: Option<bool>,
    default_open: bool,
    disabled: bool,
    on_open_change: Option<OpenChangeHandler>,
    flyout: Option<FlyoutBuilder>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
    interaction_source: Option<Entity<InteractionSource>>,
}

impl DropDownButton {
    /// Creates a new [`DropDownButton`] with [`ButtonStyle::Standard`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            style_variant: ButtonStyle::Standard,
            leading_icon: None,
            content: None,
            anchor: Anchor::TopLeft,
            open: None,
            default_open: false,
            disabled: false,
            on_open_change: None,
            flyout: None,
            accessibility_label: None,
            accessibility_id: None,
            focus_handle: None,
            interaction_source: None,
        }
    }

    /// Sets the button's visible label text.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the visual [`ButtonStyle`] variant.
    pub fn style_variant(mut self, style: ButtonStyle) -> Self {
        self.style_variant = style;
        self
    }

    /// Places a leading Fluent icon before the label.
    pub fn leading_icon(mut self, icon: IconName) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    /// Replaces the default label slot with custom content (the trailing chevron remains).
    pub fn content(mut self, element: impl IntoElement) -> Self {
        self.content = Some(element.into_any_element());
        self
    }

    /// Sets the logical anchor corner for the flyout (mirrored automatically in RTL).
    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    /// Controls whether the flyout is currently open.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Sets the initial open state when uncontrolled.
    pub fn default_open(mut self, default_open: bool) -> Self {
        self.default_open = default_open;
        self
    }

    /// Disables the button and prevents opening the flyout.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Registers a callback invoked when the flyout requests an open-state change.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Supplies the content builder rendered inside the anchored Acrylic flyout.
    pub fn flyout<E: IntoElement>(
        mut self,
        builder: impl FnOnce(&mut PopoverState, &mut Window, &mut Context<PopoverState>) -> E + 'static,
    ) -> Self {
        self.flyout = Some(Box::new(move |state, window, cx| {
            builder(state, window, cx).into_any_element()
        }));
        self
    }

    /// Sets the accessible name exposed to Windows UIA.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` (`author_id`).
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Uses a caller-owned [`FocusHandle`] on the trigger button.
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

impl RenderOnce for DropDownButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let strings = current_winui_strings(window, cx);
        let metrics = theme.layout.metrics();
        let direction = theme.layout.direction;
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

        let a11y_label = self
            .accessibility_label
            .or_else(|| self.label.clone())
            .unwrap_or_else(|| SharedString::from(strings.open_options.as_ref().to_owned()));
        let trigger_id = self.id.clone();
        let popover_id = (self.id.clone(), "popover");
        let flyout_transition_id =
            ElementId::NamedChild(self.id.clone().into(), "flyout-transition".into());
        let open_state =
            window.use_keyed_state((self.id.clone(), "winui-dropdown-open"), cx, |_, _| {
                self.default_open
            });
        let controlled_open = self.open;
        let effective_open =
            !self.disabled && controlled_open.unwrap_or_else(|| *open_state.read(cx));
        if self.disabled && *open_state.read(cx) {
            open_state.update(cx, |open, _| *open = false);
        }

        let colors = self.style_variant.animated_colors(
            &self.id,
            &theme,
            hovered,
            pressed || effective_open,
            self.disabled,
            window,
            cx,
        );
        let chevron_spec = if self.disabled {
            MotionSpec::Instant
        } else {
            faster_motion_spec(&theme)
        };
        let chevron_offset_y = animate(
            ElementId::NamedChild(self.id.clone().into(), "chevron-nudge".into()),
            if !self.disabled && (pressed || effective_open) {
                2.0
            } else {
                0.0
            },
            chevron_spec,
            window,
            cx,
        );

        let style_variant = self.style_variant;
        let disabled = self.disabled;
        let is_rtl = direction == Direction::Rtl;
        let leading_icon = self.leading_icon;
        let label = self.label;
        let custom_content = self.content;
        let a11y_id = self.accessibility_id;
        let on_open_change = self.on_open_change;
        let content_gap = px(metrics.item_spacing);

        let popup_owner = ElementId::NamedChild(self.id.clone().into(), "transient-popup".into());
        let dismiss_self: PopupDismissCallback = Rc::new({
            let open_state = open_state.clone();
            let on_open_change = on_open_change.clone();
            let popup_owner = popup_owner.clone();
            move |window, cx| {
                clear_active_transient_popup(&popup_owner, window, cx);
                let was_open = controlled_open.unwrap_or_else(|| *open_state.read(cx));
                if controlled_open.is_none() {
                    open_state.update(cx, |open, _| *open = false);
                }
                if was_open && let Some(cb) = &on_open_change {
                    cb(false, window, cx);
                }
                window.refresh();
            }
        });
        sync_active_transient_popup(
            popup_owner.clone(),
            effective_open,
            dismiss_self.clone(),
            window,
            cx,
        );

        let set_open: OpenChangeHandler = Rc::new({
            let open_state = open_state.clone();
            let on_open_change = on_open_change.clone();
            let popup_owner = popup_owner.clone();
            let dismiss_self = dismiss_self.clone();
            move |next_open, window, cx| {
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
                    open_state.update(cx, |open, _| *open = next_open);
                }
                if let Some(cb) = &on_open_change {
                    cb(next_open, window, cx);
                }
                window.refresh();
            }
        });

        let a11y_set_open = set_open.clone();
        let key_set_open = set_open.clone();
        let build_trigger = move |is_open: bool, window: &Window, cx: &App| {
            let theme = current_winui_theme(window, cx);
            let border = style_variant
                .paints_border(&theme, hovered, pressed || is_open)
                .then_some(colors.border);
            let focus_visual = focus_visible.then(|| FocusVisual::from_theme(&theme));

            let mut inner = div()
                .flex()
                .items_center()
                .justify_center()
                .gap(content_gap);
            if is_rtl {
                inner = inner.flex_row_reverse();
            } else {
                inner = inner.flex_row();
            }
            if let Some(custom) = custom_content {
                inner = inner.child(custom);
            } else {
                if let Some(icon) = leading_icon {
                    inner = inner.child(Icon::new(icon).size(px(16.0)).color(colors.foreground));
                }
                if let Some(label) = label {
                    inner = inner.child(
                        text_style(div(), TypeRole::Body, window, cx)
                            .text_color(colors.foreground)
                            .child(label),
                    );
                }
            }
            inner = inner.child(
                div().relative().top(px(chevron_offset_y)).child(
                    Icon::new(IconName::ChevronDown)
                        .size(px(12.0))
                        .color(colors.secondary_foreground),
                ),
            );

            let mut button = gpui_base::Button::new(trigger_id)
                .disabled(disabled)
                .selected(is_open)
                .track_focus(&focus_handle)
                .accessibility_label(a11y_label)
                .aria_expanded(is_open)
                .relative()
                .min_h(px(metrics.control_height))
                .px(px(metrics.padding_horizontal))
                .py(px(metrics.padding_vertical))
                .rounded(control_radius())
                .bg(colors.background)
                .text_color(colors.foreground)
                .cursor(if disabled {
                    gpui::CursorStyle::Arrow
                } else {
                    gpui::CursorStyle::PointingHand
                });

            if let Some(a11y_id) = a11y_id {
                button = button.accessibility_id(a11y_id);
            }
            if !disabled {
                let on_click = a11y_set_open.clone();
                let on_expand = a11y_set_open.clone();
                let on_collapse = a11y_set_open;
                button = button
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        let key = event.keystroke.key.as_str();
                        let open_shortcut = (key == "f4" && !event.keystroke.modifiers.modified())
                            || (key == "down"
                                && event.keystroke.modifiers.alt
                                && !event.keystroke.modifiers.control
                                && !event.keystroke.modifiers.shift);
                        if open_shortcut {
                            key_set_open(!is_open, window, cx);
                            cx.stop_propagation();
                        }
                    })
                    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        on_click(!is_open, window, cx);
                    })
                    .on_a11y_action(AccessibleAction::Expand, move |_, window, cx| {
                        if !is_open {
                            on_expand(true, window, cx);
                        }
                    })
                    .on_a11y_action(AccessibleAction::Collapse, move |_, window, cx| {
                        if is_open {
                            on_collapse(false, window, cx);
                        }
                    });
            }
            button = attach_pointer_tracking(button, pointer_state, disabled);
            button
                .child(inner)
                .child(paint_control_chrome(
                    border,
                    control_corners(),
                    focus_visual,
                ))
                .into_any_element()
        };

        if disabled {
            return build_trigger(false, window, cx);
        }

        let resolved_anchor = logical_anchor(self.anchor, direction);
        let popover_open_change = set_open;
        let mut popover = gpui_base::Popover::new(popover_id)
            .anchor(resolved_anchor)
            .offset(px(4.0))
            .open(effective_open)
            .trigger_with(build_trigger)
            .on_open_change(move |open, window, cx| {
                popover_open_change(*open, window, cx);
            });
        if let Some(flyout) = self.flyout {
            popover = popover.content(move |state, window, cx| {
                let theme = current_winui_theme(window, cx);
                let popover_entity = cx.entity().downgrade();
                let dismiss_item: PopupDismissCallback = Rc::new(move |window, cx| {
                    let _ = popover_entity.update(cx, |pop, cx| pop.dismiss(window, cx));
                });
                let body = FlyoutDismissScope::new(dismiss_item, flyout(state, window, cx));
                let surface = MaterialSurface::flyout(
                    div()
                        .min_w(px(160.0))
                        .p(px(4.0))
                        .text_color(resolve_color_role(ColorRole::TextFillPrimary, &theme))
                        .child(body),
                    &theme,
                    window,
                );
                let animated = PopupThemeTransition::from_placement(TooltipPlacement::Bottom)
                    .wrap(flyout_transition_id, surface);
                ThemeScope::inherit(animated, window, cx)
            });
        }

        popover.into_any_element()
    }
}
