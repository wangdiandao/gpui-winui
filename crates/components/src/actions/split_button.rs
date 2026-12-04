//! WinUI 3 [`SplitButton`] and [`ToggleSplitButton`] dual-segment action controls.

use std::rc::Rc;

use gpui::{
    AccessibleAction, Anchor, AnyElement, App, ClickEvent, Context, Corners, ElementId, Entity,
    FocusHandle, InteractiveElement as _, IntoElement, KeyDownEvent, KeyboardClickEvent,
    ParentElement as _, RenderOnce, SharedString, StatefulInteractiveElement as _, Styled, Window,
    div, px,
};
use gpui_base::PopoverState;
use gpui_winui_foundation::{
    ColorRole, ControlColors, CornerShape, Direction, FocusVisual, InteractionSource,
    MaterialSurface, MotionSpec, PopupThemeTransition, ThemeScope, TooltipPlacement, TypeRole,
    animate, current_winui_strings, current_winui_theme, logical_anchor, resolve_color_role,
    text_style,
};
use gpui_winui_icons::IconName;

use crate::{
    chrome::{
        PointerState, animated_control_colors, attach_pointer_tracking, control_corners,
        control_radius, directional_corners, faster_motion_spec, interaction_state,
        is_keyboard_focus_visible, lerp_control_colors, lerp_hsla, paint_control_chrome,
        record_interaction, resolve_focus_handle,
    },
    display::Icon,
    popup_scope::{
        FlyoutDismissScope, PopupDismissCallback, clear_active_transient_popup,
        register_active_transient_popup, sync_active_transient_popup,
    },
};

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type ToggleChangeHandler = Rc<dyn Fn(bool, &ClickEvent, &mut Window, &mut App)>;
type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type FlyoutBuilder =
    Box<dyn FnOnce(&mut PopoverState, &mut Window, &mut Context<PopoverState>) -> AnyElement>;

fn primary_corners(direction: Direction) -> Corners<gpui::Pixels> {
    let radius = f32::from(control_radius());
    directional_corners(CornerShape::start(radius), direction)
}

fn flyout_corners(direction: Direction) -> Corners<gpui::Pixels> {
    let radius = f32::from(control_radius());
    directional_corners(CornerShape::end(radius), direction)
}

/// WinUI 3 split button pairing a primary action segment, a 1 epx vertical divider, and a
/// secondary chevron flyout segment inside one shared `ControlCornerRadius` shell.
#[derive(IntoElement)]
pub struct SplitButton {
    id: ElementId,
    label: Option<SharedString>,
    leading_icon: Option<IconName>,
    content: Option<AnyElement>,
    anchor: Anchor,
    open: Option<bool>,
    default_open: bool,
    disabled: bool,
    on_click: Option<ClickHandler>,
    on_open_change: Option<OpenChangeHandler>,
    flyout: Option<FlyoutBuilder>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    flyout_accessibility_label: Option<SharedString>,
    flyout_accessibility_id: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
    interaction_source: Option<Entity<InteractionSource>>,
}

impl SplitButton {
    /// Creates a new [`SplitButton`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            leading_icon: None,
            content: None,
            anchor: Anchor::TopLeft,
            open: None,
            default_open: false,
            disabled: false,
            on_click: None,
            on_open_change: None,
            flyout: None,
            accessibility_label: None,
            accessibility_id: None,
            flyout_accessibility_label: None,
            flyout_accessibility_id: None,
            focus_handle: None,
            interaction_source: None,
        }
    }

    /// Sets the primary segment text label.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Places a leading Fluent icon in the primary segment.
    pub fn leading_icon(mut self, icon: IconName) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    /// Replaces the primary segment's default label with custom content.
    pub fn content(mut self, element: impl IntoElement) -> Self {
        self.content = Some(element.into_any_element());
        self
    }

    /// Sets the logical anchor corner for the flyout popover.
    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    /// Controls whether the flyout is currently open.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Sets the initial uncontrolled flyout state.
    pub fn default_open(mut self, default_open: bool) -> Self {
        self.default_open = default_open;
        self
    }

    /// Disables both primary and flyout segments.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Registers the primary segment activation callback.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Registers the flyout open-state change callback.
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

    /// Sets the accessible name of the primary action segment.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` of the primary action segment.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Sets the accessible name of the secondary flyout chevron segment.
    pub fn flyout_accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.flyout_accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` of the secondary flyout chevron segment.
    pub fn flyout_accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.flyout_accessibility_id = Some(id.into());
        self
    }

    /// Uses a caller-owned [`FocusHandle`] on the primary segment.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus_handle = Some(focus.clone());
        self
    }

    /// Connects a passive [`InteractionSource`] observer to the primary segment.
    pub fn interaction_source(mut self, source: &Entity<InteractionSource>) -> Self {
        self.interaction_source = Some(source.clone());
        self
    }
}

impl RenderOnce for SplitButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        render_split_shell(
            SplitShellConfig {
                id: self.id,
                label: self.label,
                leading_icon: self.leading_icon,
                content: self.content,
                anchor: self.anchor,
                open: self.open,
                default_open: self.default_open,
                disabled: self.disabled,
                primary_mode: PrimaryMode::Action(self.on_click),
                on_open_change: self.on_open_change,
                flyout: self.flyout,
                accessibility_label: self.accessibility_label,
                accessibility_id: self.accessibility_id,
                flyout_accessibility_label: self.flyout_accessibility_label,
                flyout_accessibility_id: self.flyout_accessibility_id,
                focus_handle: self.focus_handle,
                interaction_source: self.interaction_source,
            },
            window,
            cx,
        )
    }
}

/// WinUI 3 toggle split button pairing a checked/unchecked primary toggle segment, a 1 epx
/// vertical divider, and a secondary chevron flyout segment inside a shared 4 epx shell.
#[derive(IntoElement)]
pub struct ToggleSplitButton {
    id: ElementId,
    label: Option<SharedString>,
    leading_icon: Option<IconName>,
    content: Option<AnyElement>,
    checked: bool,
    anchor: Anchor,
    open: Option<bool>,
    default_open: bool,
    disabled: bool,
    on_change: Option<ToggleChangeHandler>,
    on_open_change: Option<OpenChangeHandler>,
    flyout: Option<FlyoutBuilder>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    flyout_accessibility_label: Option<SharedString>,
    flyout_accessibility_id: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
    interaction_source: Option<Entity<InteractionSource>>,
}

impl ToggleSplitButton {
    /// Creates a new unchecked [`ToggleSplitButton`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            leading_icon: None,
            content: None,
            checked: false,
            anchor: Anchor::TopLeft,
            open: None,
            default_open: false,
            disabled: false,
            on_change: None,
            on_open_change: None,
            flyout: None,
            accessibility_label: None,
            accessibility_id: None,
            flyout_accessibility_label: None,
            flyout_accessibility_id: None,
            focus_handle: None,
            interaction_source: None,
        }
    }

    /// Sets the primary toggle segment label.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Places a leading Fluent icon in the primary toggle segment.
    pub fn leading_icon(mut self, icon: IconName) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    /// Replaces the primary segment's default label with custom content.
    pub fn content(mut self, element: impl IntoElement) -> Self {
        self.content = Some(element.into_any_element());
        self
    }

    /// Sets the controlled checked state of the primary segment.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Sets the logical anchor corner for the flyout popover.
    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    /// Controls whether the flyout is currently open.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Sets the initial uncontrolled flyout state.
    pub fn default_open(mut self, default_open: bool) -> Self {
        self.default_open = default_open;
        self
    }

    /// Disables both primary toggle and flyout segments.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Registers a callback invoked with the requested next checked value.
    pub fn on_change(
        mut self,
        handler: impl Fn(bool, &ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Registers the flyout open-state change callback.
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

    /// Sets the accessible name of the primary toggle segment.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` of the primary toggle segment.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Sets the accessible name of the secondary flyout chevron segment.
    pub fn flyout_accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.flyout_accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` of the secondary flyout chevron segment.
    pub fn flyout_accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.flyout_accessibility_id = Some(id.into());
        self
    }

    /// Uses a caller-owned [`FocusHandle`] on the primary toggle segment.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus_handle = Some(focus.clone());
        self
    }

    /// Connects a passive [`InteractionSource`] observer to the primary toggle segment.
    pub fn interaction_source(mut self, source: &Entity<InteractionSource>) -> Self {
        self.interaction_source = Some(source.clone());
        self
    }
}

impl RenderOnce for ToggleSplitButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        render_split_shell(
            SplitShellConfig {
                id: self.id,
                label: self.label,
                leading_icon: self.leading_icon,
                content: self.content,
                anchor: self.anchor,
                open: self.open,
                default_open: self.default_open,
                disabled: self.disabled,
                primary_mode: PrimaryMode::Toggle {
                    checked: self.checked,
                    on_change: self.on_change,
                },
                on_open_change: self.on_open_change,
                flyout: self.flyout,
                accessibility_label: self.accessibility_label,
                accessibility_id: self.accessibility_id,
                flyout_accessibility_label: self.flyout_accessibility_label,
                flyout_accessibility_id: self.flyout_accessibility_id,
                focus_handle: self.focus_handle,
                interaction_source: self.interaction_source,
            },
            window,
            cx,
        )
    }
}

enum PrimaryMode {
    Action(Option<ClickHandler>),
    Toggle {
        checked: bool,
        on_change: Option<ToggleChangeHandler>,
    },
}

struct SplitShellConfig {
    id: ElementId,
    label: Option<SharedString>,
    leading_icon: Option<IconName>,
    content: Option<AnyElement>,
    anchor: Anchor,
    open: Option<bool>,
    default_open: bool,
    disabled: bool,
    primary_mode: PrimaryMode,
    on_open_change: Option<OpenChangeHandler>,
    flyout: Option<FlyoutBuilder>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    flyout_accessibility_label: Option<SharedString>,
    flyout_accessibility_id: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
    interaction_source: Option<Entity<InteractionSource>>,
}

fn render_split_shell(cfg: SplitShellConfig, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = current_winui_theme(window, cx);
    let strings = current_winui_strings(window, cx);
    let metrics = theme.layout.metrics();
    let direction = theme.layout.direction;
    let is_rtl = direction == Direction::Rtl;

    let primary_id = cfg.id.clone();
    let secondary_id = ElementId::NamedChild(cfg.id.clone().into(), "flyout-trigger".into());
    let popover_id = ElementId::NamedChild(cfg.id.clone().into(), "popover".into());
    let flyout_transition_id =
        ElementId::NamedChild(cfg.id.clone().into(), "flyout-transition".into());

    let primary_pointer = PointerState::use_state(&primary_id, window, cx);
    let secondary_pointer = PointerState::use_state(&secondary_id, window, cx);
    let (p_hover, p_press) = PointerState::snapshot(&primary_pointer, cfg.disabled, cx);
    let (s_hover, s_press) = PointerState::snapshot(&secondary_pointer, cfg.disabled, cx);

    let primary_focus = resolve_focus_handle(&primary_id, cfg.focus_handle.as_ref(), window, cx);
    let secondary_focus = resolve_focus_handle(&secondary_id, None, window, cx);
    let p_focus_visible = is_keyboard_focus_visible(&primary_focus, cfg.disabled, window);
    let s_focus_visible = is_keyboard_focus_visible(&secondary_focus, cfg.disabled, window);

    record_interaction(
        cfg.interaction_source.as_ref(),
        &primary_id,
        interaction_state(p_hover, p_press, p_focus_visible, cfg.disabled, false),
        window,
        cx,
    );

    let disabled = cfg.disabled;
    let open_state = window.use_keyed_state((cfg.id.clone(), "winui-split-open"), cx, |_, _| {
        cfg.default_open
    });
    let controlled_open = cfg.open;
    let effective_open = !disabled && controlled_open.unwrap_or_else(|| *open_state.read(cx));
    if disabled && *open_state.read(cx) {
        open_state.update(cx, |open, _| *open = false);
    }

    let is_checked = matches!(cfg.primary_mode, PrimaryMode::Toggle { checked: true, .. });
    let faster_spec = if disabled {
        MotionSpec::Instant
    } else {
        faster_motion_spec(&theme)
    };
    let checked_t = animate(
        ElementId::NamedChild(cfg.id.clone().into(), "checked-mix".into()),
        if is_checked { 1.0 } else { 0.0 },
        faster_spec,
        window,
        cx,
    );
    let p_std = animated_control_colors(
        &primary_id,
        ControlColors::standard(&theme, false, false, false),
        ControlColors::standard(&theme, true, false, false),
        ControlColors::standard(&theme, true, true, false),
        ControlColors::standard(&theme, false, false, true),
        p_hover,
        p_press,
        disabled,
        &theme,
        window,
        cx,
    );
    let p_acc = animated_control_colors(
        &ElementId::NamedChild(primary_id.clone().into(), "accent".into()),
        ControlColors::accent(&theme, false, false, false),
        ControlColors::accent(&theme, true, false, false),
        ControlColors::accent(&theme, true, true, false),
        ControlColors::accent(&theme, false, false, true),
        p_hover,
        p_press,
        disabled,
        &theme,
        window,
        cx,
    );
    let primary_colors = lerp_control_colors(p_std, p_acc, checked_t);

    let s_std = animated_control_colors(
        &secondary_id,
        ControlColors::standard(&theme, false, false, false),
        ControlColors::standard(&theme, true, false, false),
        ControlColors::standard(&theme, true, true, false),
        ControlColors::standard(&theme, false, false, true),
        s_hover,
        s_press || effective_open,
        disabled,
        &theme,
        window,
        cx,
    );
    let s_acc = animated_control_colors(
        &ElementId::NamedChild(secondary_id.clone().into(), "accent".into()),
        ControlColors::accent(&theme, false, false, false),
        ControlColors::accent(&theme, true, false, false),
        ControlColors::accent(&theme, true, true, false),
        ControlColors::accent(&theme, false, false, true),
        s_hover,
        s_press || effective_open,
        disabled,
        &theme,
        window,
        cx,
    );
    let secondary_colors = lerp_control_colors(s_std, s_acc, checked_t);
    let chevron_offset_y = animate(
        ElementId::NamedChild(secondary_id.clone().into(), "chevron-nudge".into()),
        if !disabled && (s_press || effective_open) {
            2.0
        } else {
            0.0
        },
        faster_spec,
        window,
        cx,
    );

    let shell_border = if s_press || effective_open {
        secondary_colors.border
    } else {
        primary_colors.border
    };
    let divider_color = lerp_hsla(
        resolve_color_role(ColorRole::DividerStrokeDefault, &theme),
        resolve_color_role(ColorRole::ControlStrokeOnAccentDefault, &theme),
        checked_t,
    );

    let radius = control_radius();
    let content_gap = px(metrics.item_spacing.min(6.0));
    let mut primary_content = div()
        .flex()
        .items_center()
        .justify_center()
        .gap(content_gap);
    if is_rtl {
        primary_content = primary_content.flex_row_reverse();
    } else {
        primary_content = primary_content.flex_row();
    }
    if let Some(custom) = cfg.content {
        primary_content = primary_content.child(custom);
    } else {
        if let Some(icon) = cfg.leading_icon {
            primary_content = primary_content.child(
                Icon::new(icon)
                    .filled(is_checked)
                    .size(px(16.0))
                    .color(primary_colors.foreground),
            );
        }
        if let Some(label) = cfg.label.clone() {
            primary_content = primary_content.child(
                text_style(div(), TypeRole::Body, window, cx)
                    .text_color(primary_colors.foreground)
                    .child(label),
            );
        }
    }

    let primary_a11y_label = cfg.accessibility_label.or_else(|| cfg.label.clone());
    let flyout_a11y_label = cfg.flyout_accessibility_label.unwrap_or_else(|| {
        if let Some(ref primary) = primary_a11y_label {
            SharedString::from(format!("{primary} {}", strings.open_options))
        } else {
            SharedString::from(strings.open_options.as_ref().to_owned())
        }
    });
    let flyout_a11y_id = cfg.flyout_accessibility_id.or_else(|| {
        cfg.accessibility_id
            .as_ref()
            .map(|id| SharedString::from(format!("{id}.flyout")))
    });

    let popup_owner = ElementId::NamedChild(cfg.id.clone().into(), "transient-popup".into());
    let dismiss_self: PopupDismissCallback = Rc::new({
        let open_state = open_state.clone();
        let on_open_change = cfg.on_open_change.clone();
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
        let on_open_change = cfg.on_open_change;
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

    let p_focus_visual = p_focus_visible.then(|| FocusVisual::from_theme(&theme));
    let p_key_open = set_open.clone();
    let primary_segment: AnyElement = match cfg.primary_mode {
        PrimaryMode::Action(on_click) => {
            let mut btn = gpui_base::Button::new(primary_id)
                .disabled(disabled)
                .track_focus(&primary_focus)
                .relative()
                .min_h(px(metrics.control_height))
                .px(px(metrics.padding_horizontal))
                .py(px(metrics.padding_vertical))
                .bg(primary_colors.background)
                .text_color(primary_colors.foreground)
                .cursor(if disabled {
                    gpui::CursorStyle::Arrow
                } else {
                    gpui::CursorStyle::PointingHand
                });
            if is_rtl {
                btn = btn.rounded_r(radius);
            } else {
                btn = btn.rounded_l(radius);
            }
            if let Some(label) = primary_a11y_label {
                btn = btn.accessibility_label(label);
            }
            if let Some(a11y_id) = cfg.accessibility_id {
                btn = btn.accessibility_id(a11y_id);
            }
            if !disabled {
                btn = btn.on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let key = event.keystroke.key.as_str();
                    let open_shortcut = (key == "f4" && !event.keystroke.modifiers.modified())
                        || (key == "down"
                            && event.keystroke.modifiers.alt
                            && !event.keystroke.modifiers.control
                            && !event.keystroke.modifiers.shift);
                    if open_shortcut {
                        p_key_open(!effective_open, window, cx);
                        cx.stop_propagation();
                    }
                });
            }
            if let Some(on_click) = on_click {
                let a11y_click = on_click.clone();
                btn = btn.on_click(move |ev, window, cx| on_click(ev, window, cx));
                if !disabled {
                    btn = btn.on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        let ev = ClickEvent::Keyboard(KeyboardClickEvent::default());
                        a11y_click(&ev, window, cx);
                    });
                }
            }
            btn = attach_pointer_tracking(btn, primary_pointer, disabled);
            btn.child(primary_content)
                .child(paint_control_chrome(
                    None,
                    primary_corners(direction),
                    p_focus_visual,
                ))
                .into_any_element()
        }
        PrimaryMode::Toggle { checked, on_change } => {
            let mut toggle = gpui_base::Toggle::new(primary_id)
                .pressed(checked)
                .disabled(disabled)
                .track_focus(&primary_focus)
                .relative()
                .min_h(px(metrics.control_height))
                .px(px(metrics.padding_horizontal))
                .py(px(metrics.padding_vertical))
                .bg(primary_colors.background)
                .text_color(primary_colors.foreground)
                .cursor(if disabled {
                    gpui::CursorStyle::Arrow
                } else {
                    gpui::CursorStyle::PointingHand
                });
            if is_rtl {
                toggle = toggle.rounded_r(radius);
            } else {
                toggle = toggle.rounded_l(radius);
            }
            if let Some(label) = primary_a11y_label {
                toggle = toggle.accessibility_label(label);
            }
            if let Some(a11y_id) = cfg.accessibility_id {
                toggle = toggle.accessibility_id(a11y_id);
            }
            if !disabled {
                toggle = toggle.on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let key = event.keystroke.key.as_str();
                    let open_shortcut = (key == "f4" && !event.keystroke.modifiers.modified())
                        || (key == "down"
                            && event.keystroke.modifiers.alt
                            && !event.keystroke.modifiers.control
                            && !event.keystroke.modifiers.shift);
                    if open_shortcut {
                        p_key_open(!effective_open, window, cx);
                        cx.stop_propagation();
                    }
                });
            }
            if let Some(on_change) = on_change {
                let a11y_change = on_change.clone();
                toggle = toggle.on_change(move |next, ev, window, cx| {
                    on_change(next, ev, window, cx);
                });
                if !disabled {
                    toggle =
                        toggle.on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                            let ev = ClickEvent::Keyboard(KeyboardClickEvent::default());
                            a11y_change(!checked, &ev, window, cx);
                        });
                }
            }
            toggle = attach_pointer_tracking(toggle, primary_pointer, disabled);
            toggle
                .child(primary_content)
                .child(paint_control_chrome(
                    None,
                    primary_corners(direction),
                    p_focus_visual,
                ))
                .into_any_element()
        }
    };

    let a11y_set_open = set_open.clone();
    let s_key_open = set_open.clone();
    let chevron_w = px(metrics.control_height.min(30.0));
    let build_secondary = move |is_open: bool, window: &Window, cx: &App| {
        let theme = current_winui_theme(window, cx);
        let s_focus_visual = s_focus_visible.then(|| FocusVisual::from_theme(&theme));

        let mut btn = gpui_base::Button::new(secondary_id)
            .disabled(disabled)
            .selected(is_open)
            .track_focus(&secondary_focus)
            .accessibility_label(flyout_a11y_label)
            .aria_expanded(is_open)
            .relative()
            .min_h(px(metrics.control_height))
            .w(chevron_w)
            .bg(secondary_colors.background)
            .text_color(secondary_colors.foreground)
            .cursor(if disabled {
                gpui::CursorStyle::Arrow
            } else {
                gpui::CursorStyle::PointingHand
            });
        if is_rtl {
            btn = btn.rounded_l(radius);
        } else {
            btn = btn.rounded_r(radius);
        }
        if let Some(a11y_id) = flyout_a11y_id {
            btn = btn.accessibility_id(a11y_id);
        }
        if !disabled {
            let on_click = a11y_set_open.clone();
            let on_expand = a11y_set_open.clone();
            let on_collapse = a11y_set_open;
            btn = btn
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let key = event.keystroke.key.as_str();
                    let open_shortcut = (key == "f4" && !event.keystroke.modifiers.modified())
                        || (key == "down"
                            && event.keystroke.modifiers.alt
                            && !event.keystroke.modifiers.control
                            && !event.keystroke.modifiers.shift);
                    if open_shortcut {
                        s_key_open(!is_open, window, cx);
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
        btn = attach_pointer_tracking(btn, secondary_pointer, disabled);
        btn.child(
            div().relative().top(px(chevron_offset_y)).child(
                Icon::new(IconName::ChevronDown)
                    .size(px(12.0))
                    .color(if is_checked {
                        secondary_colors.foreground
                    } else {
                        secondary_colors.secondary_foreground
                    }),
            ),
        )
        .child(paint_control_chrome(
            None,
            flyout_corners(direction),
            s_focus_visual,
        ))
        .into_any_element()
    };

    let secondary_segment: AnyElement = if disabled {
        build_secondary(false, window, cx)
    } else {
        let resolved_anchor = logical_anchor(cfg.anchor, direction);
        let popover_open_change = set_open;
        let mut popover = gpui_base::Popover::new(popover_id)
            .anchor(resolved_anchor)
            .offset(px(4.0))
            .open(effective_open)
            .trigger_with(build_secondary)
            .on_open_change(move |open, window, cx| {
                popover_open_change(*open, window, cx);
            });
        if let Some(flyout) = cfg.flyout {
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
    };

    let divider = div()
        .w(px(1.0))
        .h(px(metrics.control_height))
        .bg(divider_color)
        .flex_shrink_0();

    let mut shell = div().relative().flex().items_center().rounded(radius);
    if is_rtl {
        shell = shell.flex_row_reverse();
    } else {
        shell = shell.flex_row();
    }
    shell
        .child(primary_segment)
        .child(divider)
        .child(secondary_segment)
        .child(paint_control_chrome(
            Some(shell_border),
            control_corners(),
            None,
        ))
        .into_any_element()
}
