//! WinUI 3 `SwipeControl` revealing primary and secondary contextual commands via horizontal
//! swipe gesture, keyboard shortcuts, or an accessible action toggle.

use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyElement, App, ElementId, InteractiveElement, IntoElement, KeyDownEvent,
    MouseButton, MouseDownEvent, MouseUpEvent, ParentElement, Pixels, RenderOnce, Role,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_base::TestSupportExt as _;
use gpui_winui_components::display::{Icon, TextBlock};
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, ControlColors, Direction, EasingCurve, MotionDuration,
    TypeRole, animate_with_status, current_winui_theme, resolve_color_role,
};
use gpui_winui_icons::IconName;

use crate::{
    collections::helpers::control_radius,
    support::{
        PointerState, animated_control_colors, animated_hsla, apply_a11y, attach_pointer_tracking,
        focus_visual_overlay, is_activation_key, is_keyboard_focused, row_for_direction,
    },
};

type InvokeHandler = Rc<dyn Fn(&(), &mut Window, &mut App)>;
type RevealChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;
type BoolSetter = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Interaction mode for [`SwipeControl`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SwipeMode {
    /// Swiping or toggling reveals action command buttons for explicit invocation (default).
    #[default]
    Reveal,
    /// Swiping past the threshold executes the primary command immediately.
    Execute,
}

/// One swipe action command displayed by [`SwipeControl`].
pub struct SwipeItem {
    /// Stable identifier for this command.
    pub id: SharedString,
    /// Short visible label (`Caption` type role).
    pub label: SharedString,
    /// Optional Fluent icon shown above or beside `label`.
    pub icon: Option<IconName>,
    /// Styles this command using WinUI Accent fill.
    pub accent: bool,
    /// Styles this command using WinUI Critical/destructive fill.
    pub destructive: bool,
    /// Disables this command.
    pub disabled: bool,
    /// Optional accessible name override (defaults to `label`).
    pub accessibility_label: Option<SharedString>,
    /// Optional Windows UIA `AutomationId`.
    pub accessibility_id: Option<SharedString>,
    on_invoke: Option<InvokeHandler>,
}

impl SwipeItem {
    /// Creates a new enabled [`SwipeItem`].
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            accent: false,
            destructive: false,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            on_invoke: None,
        }
    }

    /// Sets the Fluent icon for this swipe command.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Emphasizes this swipe command with the active Accent fill.
    pub fn accent(mut self, accent: bool) -> Self {
        self.accent = accent;
        self
    }

    /// Emphasizes this swipe command with `SystemFillCritical` for destructive actions.
    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }

    /// Disables this swipe command.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the accessible label exposed to Windows UIA.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for this command button.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a callback invoked when the user activates this command.
    pub fn on_invoke(mut self, callback: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.on_invoke = Some(Rc::new(callback));
        self
    }
}

#[derive(Default)]
struct SwipeInternalState {
    revealed: bool,
    drag_start_x: Option<Pixels>,
}

/// WinUI 3 `SwipeControl` wrapping row content with pointer-swipe and accessible-toggle
/// contextual command buttons.
#[derive(IntoElement)]
pub struct SwipeControl {
    id: ElementId,
    content: AnyElement,
    left_items: Vec<SwipeItem>,
    right_items: Vec<SwipeItem>,
    mode: SwipeMode,
    revealed: Option<bool>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_revealed_change: Option<RevealChangeHandler>,
}

impl SwipeControl {
    /// Creates a new [`SwipeControl`] wrapping `content`.
    pub fn new(id: impl Into<ElementId>, content: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            content: content.into_any_element(),
            left_items: Vec::new(),
            right_items: Vec::new(),
            mode: SwipeMode::Reveal,
            revealed: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            on_revealed_change: None,
        }
    }

    /// Adds a leading (start-side) swipe command.
    pub fn left_item(mut self, item: SwipeItem) -> Self {
        self.left_items.push(item);
        self
    }

    /// Adds multiple leading swipe commands.
    pub fn left_items(mut self, items: impl IntoIterator<Item = SwipeItem>) -> Self {
        self.left_items.extend(items);
        self
    }

    /// Adds a trailing (end-side) swipe command.
    pub fn right_item(mut self, item: SwipeItem) -> Self {
        self.right_items.push(item);
        self
    }

    /// Adds multiple trailing swipe commands.
    pub fn right_items(mut self, items: impl IntoIterator<Item = SwipeItem>) -> Self {
        self.right_items.extend(items);
        self
    }

    /// Sets [`SwipeMode::Reveal`] (default) or [`SwipeMode::Execute`].
    pub fn mode(mut self, mode: SwipeMode) -> Self {
        self.mode = mode;
        self
    }

    /// Sets the controlled revealed state. When omitted, [`SwipeControl`] manages reveal state internally.
    pub fn revealed(mut self, revealed: bool) -> Self {
        self.revealed = Some(revealed);
        self
    }

    /// Disables swiping and command invocation.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the accessible label for the swipe row and reveal button.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` prefix for the swipe row and reveal button.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a callback notified whenever revealed state toggles.
    pub fn on_revealed_change(
        mut self,
        callback: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_revealed_change = Some(Rc::new(callback));
        self
    }
}

impl RenderOnce for SwipeControl {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let direction = theme.layout.direction;
        let radius = control_radius();
        let row_min_h = px(theme.layout.metrics().list_item_height + 12.0);
        let card_bg = resolve_color_role(ColorRole::CardBackgroundFillDefault, &theme);
        let card_border = resolve_color_role(ColorRole::CardStrokeDefault, &theme);
        let critical_bg = resolve_color_role(ColorRole::SystemFillCritical, &theme);
        let on_accent = resolve_color_role(ColorRole::TextOnAccentFillPrimary, &theme);

        let state = window.use_keyed_state(
            ElementId::Name(format!("{}-swipe-state", self.id).into()),
            cx,
            |_, _| SwipeInternalState::default(),
        );
        let focus_handle = window
            .use_keyed_state(
                ElementId::Name(format!("{}-swipe-focus", self.id).into()),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone();
        let focus_visible = !self.disabled && is_keyboard_focused(&focus_handle, window);

        let is_revealed = self.revealed.unwrap_or_else(|| state.read(cx).revealed);
        let controlled = self.revealed.is_some();
        let mode = self.mode;
        let id_prefix = self
            .accessibility_id
            .clone()
            .unwrap_or_else(|| SharedString::from(format!("{}", self.id)));
        let base_label = self
            .accessibility_label
            .clone()
            .unwrap_or_else(|| SharedString::from("Swipe row"));

        let primary_left_invoke = self
            .left_items
            .first()
            .filter(|i| !i.disabled)
            .and_then(|i| i.on_invoke.clone());
        let primary_right_invoke = self
            .right_items
            .first()
            .filter(|i| !i.disabled)
            .and_then(|i| i.on_invoke.clone());

        let set_revealed: BoolSetter = {
            let state = state.clone();
            let on_change = self.on_revealed_change.clone();
            Rc::new(move |next: bool, window: &mut Window, cx: &mut App| {
                if !controlled {
                    state.update(cx, |s, cx| {
                        s.revealed = next;
                        cx.notify();
                    });
                }
                if let Some(cb) = on_change.as_ref() {
                    cb(&next, window, cx);
                }
                window.refresh();
            })
        };

        let render_action =
            |item: SwipeItem, side: &'static str, window: &mut Window, cx: &mut App| {
                let disabled = self.disabled || item.disabled;
                let (bg, fg, hover_bg, press_bg) = if disabled {
                    let d = resolve_color_role(ColorRole::ControlFillDisabled, &theme);
                    (
                        d,
                        resolve_color_role(ColorRole::TextFillDisabled, &theme),
                        d,
                        d,
                    )
                } else if item.destructive {
                    (
                        critical_bg,
                        on_accent,
                        critical_bg.opacity(0.9),
                        critical_bg.opacity(0.8),
                    )
                } else if item.accent {
                    let c = ControlColors::accent(&theme, false, false, false);
                    let h = ControlColors::accent(&theme, true, false, false);
                    let p = ControlColors::accent(&theme, false, true, false);
                    (c.background, c.foreground, h.background, p.background)
                } else {
                    let c = ControlColors::standard(&theme, false, false, false);
                    let h = ControlColors::standard(&theme, true, false, false);
                    let p = ControlColors::standard(&theme, false, true, false);
                    (c.background, c.foreground, h.background, p.background)
                };

                let label = item
                    .accessibility_label
                    .unwrap_or_else(|| item.label.clone());
                let a11y_id = item.accessibility_id.unwrap_or_else(|| {
                    SharedString::from(format!("{id_prefix}.{side}.{}", item.id))
                });

                let btn_id = ElementId::Name(format!("{}-{side}-{}", self.id, item.id).into());
                let btn_pointer = PointerState::use_state(&btn_id, window, cx);
                let (btn_hovered, btn_pressed) = PointerState::snapshot(&btn_pointer, disabled, cx);
                let animated_bg = animated_hsla(
                    &btn_id,
                    bg,
                    hover_bg,
                    press_bg,
                    bg,
                    btn_hovered,
                    btn_pressed,
                    disabled,
                    &theme,
                    window,
                    cx,
                );

                let mut btn = apply_a11y(
                    div().id(btn_id).test_support(),
                    Role::Button,
                    Some(label),
                    None,
                    Some(a11y_id),
                )
                .min_w(px(68.0))
                .h_full()
                .px(px(10.0))
                .py(px(6.0))
                .bg(animated_bg)
                .text_color(fg)
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(2.0));

                if let Some(icon) = item.icon {
                    btn = btn.child(Icon::new(icon).size(px(16.0)).color(fg));
                }
                btn = btn.child(
                    TextBlock::new(item.label)
                        .type_role(TypeRole::Caption)
                        .color(if disabled {
                            ColorRole::TextFillDisabled
                        } else if item.accent || item.destructive {
                            ColorRole::TextOnAccentFillPrimary
                        } else {
                            ColorRole::TextFillPrimary
                        }),
                );

                if !disabled {
                    let on_invoke = item.on_invoke;
                    let set_rev = set_revealed.clone();
                    let on_invoke_a11y = on_invoke.clone();
                    let set_rev_a11y = set_rev.clone();
                    let on_invoke_key = on_invoke.clone();
                    let set_rev_key = set_rev.clone();
                    btn = attach_pointer_tracking(btn, btn_pointer, false)
                        .focusable()
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            if let Some(cb) = on_invoke.as_ref() {
                                cb(&(), window, cx);
                            }
                            set_rev(false, window, cx);
                        })
                        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                            if let Some(cb) = on_invoke_a11y.as_ref() {
                                cb(&(), window, cx);
                            }
                            set_rev_a11y(false, window, cx);
                        })
                        .on_key_down(move |event: &KeyDownEvent, window, cx| {
                            if is_activation_key(event.keystroke.key.as_str()) {
                                if let Some(cb) = on_invoke_key.as_ref() {
                                    cb(&(), window, cx);
                                }
                                set_rev_key(false, window, cx);
                                cx.stop_propagation();
                            }
                        });
                }

                btn.a11y_disabled(disabled)
            };

        let reveal_spec = theme
            .motion
            .resolve(MotionDuration::Fast, EasingCurve::FastOutSlowIn);
        let reveal_sample = animate_with_status(
            ElementId::Name(format!("{}-swipe-reveal", self.id).into()),
            if is_revealed { 1.0 } else { 0.0 },
            reveal_spec,
            window,
            cx,
        );
        let reveal_t = reveal_sample.value.clamp(0.0, 1.0);
        let show_strips = is_revealed || reveal_sample.is_running();
        let slide_distance = 16.0 * (1.0 - reveal_t);
        let strip_opacity = (0.35 + 0.65 * reveal_t).clamp(0.35, 1.0);
        let dir_sign = match direction {
            Direction::Ltr => 1.0,
            Direction::Rtl => -1.0,
        };

        let left_strip = if show_strips && !self.left_items.is_empty() {
            let mut strip = row_for_direction(
                div()
                    .relative()
                    .h_full()
                    .items_stretch()
                    .flex_shrink_0()
                    .opacity(strip_opacity),
                direction,
            )
            .children(
                self.left_items
                    .into_iter()
                    .map(|item| render_action(item, "left", window, cx)),
            );
            if slide_distance > 0.01 {
                strip = strip.left(px(-slide_distance * dir_sign));
            }
            Some(
                div()
                    .h_full()
                    .overflow_hidden()
                    .flex_shrink_0()
                    .child(strip),
            )
        } else {
            None
        };

        let right_strip = if show_strips && !self.right_items.is_empty() {
            let mut strip = row_for_direction(
                div()
                    .relative()
                    .h_full()
                    .items_stretch()
                    .flex_shrink_0()
                    .opacity(strip_opacity),
                direction,
            )
            .children(
                self.right_items
                    .into_iter()
                    .map(|item| render_action(item, "right", window, cx)),
            );
            if slide_distance > 0.01 {
                strip = strip.left(px(slide_distance * dir_sign));
            }
            Some(
                div()
                    .h_full()
                    .overflow_hidden()
                    .flex_shrink_0()
                    .child(strip),
            )
        } else {
            None
        };

        // Accessible reveal toggle button (guarantees mouse, keyboard, and UIA access to swipe actions)
        let toggle_id = ElementId::Name(format!("{}-reveal-btn", self.id).into());
        let toggle_pointer = PointerState::use_state(&toggle_id, window, cx);
        let (toggle_hovered, toggle_pressed) =
            PointerState::snapshot(&toggle_pointer, self.disabled, cx);
        let toggle_colors = animated_control_colors(
            &toggle_id,
            ControlColors::subtle(&theme, false, false, false),
            ControlColors::subtle(&theme, true, false, false),
            ControlColors::subtle(&theme, false, true, false),
            ControlColors::subtle(&theme, false, false, true),
            toggle_hovered,
            toggle_pressed,
            self.disabled,
            &theme,
            window,
            cx,
        );
        let mut reveal_toggle = apply_a11y(
            div().id(toggle_id).test_support(),
            Role::Button,
            Some(SharedString::from(format!("{base_label} actions"))),
            None,
            Some(SharedString::from(format!("{id_prefix}.actions"))),
        )
        .aria_expanded(is_revealed)
        .size(px(32.0))
        .flex_shrink_0()
        .rounded(radius)
        .bg(toggle_colors.background)
        .text_color(toggle_colors.foreground)
        .flex()
        .items_center()
        .justify_center()
        .child(Icon::new(IconName::MoreHorizontal).size(px(16.0)));

        if !self.disabled {
            let set_rev = set_revealed.clone();
            let set_rev_a11y = set_revealed.clone();
            let set_rev_expand = set_revealed.clone();
            let set_rev_collapse = set_revealed.clone();
            let set_rev_key = set_revealed.clone();
            reveal_toggle = attach_pointer_tracking(reveal_toggle, toggle_pointer, false)
                .focusable()
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    set_rev(!is_revealed, window, cx);
                })
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    set_rev_a11y(!is_revealed, window, cx);
                })
                .on_a11y_action(AccessibleAction::Expand, move |_, window, cx| {
                    set_rev_expand(true, window, cx);
                })
                .on_a11y_action(AccessibleAction::Collapse, move |_, window, cx| {
                    set_rev_collapse(false, window, cx);
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if is_activation_key(event.keystroke.key.as_str()) {
                        set_rev_key(!is_revealed, window, cx);
                        cx.stop_propagation();
                    }
                });
        }

        let mut body = row_for_direction(
            div()
                .flex_1()
                .min_w_0()
                .px(px(12.0))
                .py(px(8.0))
                .items_center()
                .justify_between()
                .gap(px(8.0)),
            direction,
        )
        .child(div().flex_1().min_w_0().child(self.content))
        .child(reveal_toggle.a11y_disabled(self.disabled));

        if !self.disabled {
            let state_down = state.clone();
            let state_up = state.clone();
            let set_rev_swipe = set_revealed.clone();
            body = body
                .on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, _, cx| {
                    state_down.update(cx, |s, _| {
                        s.drag_start_x = Some(ev.position.x);
                    });
                })
                .on_mouse_up(MouseButton::Left, move |ev: &MouseUpEvent, window, cx| {
                    let start_x = state_up.update(cx, |s, _| s.drag_start_x.take());
                    if let Some(start_x) = start_x {
                        let dx = ev.position.x - start_x;
                        let threshold = px(32.0);
                        let swiped_forward = match direction {
                            Direction::Ltr => dx >= threshold,
                            Direction::Rtl => dx <= -threshold,
                        };
                        let swiped_backward = match direction {
                            Direction::Ltr => dx <= -threshold,
                            Direction::Rtl => dx >= threshold,
                        };
                        if swiped_forward || swiped_backward {
                            match mode {
                                SwipeMode::Reveal => set_rev_swipe(!is_revealed, window, cx),
                                SwipeMode::Execute => {
                                    let cb = if swiped_forward {
                                        primary_left_invoke
                                            .as_ref()
                                            .or(primary_right_invoke.as_ref())
                                    } else {
                                        primary_right_invoke
                                            .as_ref()
                                            .or(primary_left_invoke.as_ref())
                                    };
                                    if let Some(cb) = cb {
                                        cb(&(), window, cx);
                                    }
                                    set_rev_swipe(false, window, cx);
                                }
                            }
                        }
                    }
                });
        }

        let mut root = apply_a11y(
            div().id(self.id).test_support(),
            Role::Group,
            Some(base_label),
            None,
            self.accessibility_id,
        )
        .relative()
        .w_full()
        .min_h(row_min_h)
        .rounded(radius)
        .bg(card_bg)
        .border_1()
        .border_color(card_border)
        .overflow_hidden()
        .items_stretch();

        root = row_for_direction(root, direction);

        if !self.disabled {
            let set_rev_key = set_revealed.clone();
            root = root.track_focus(&focus_handle).on_key_down(
                move |event: &KeyDownEvent, window, cx| match event.keystroke.key.as_str() {
                    "escape" if is_revealed => {
                        set_rev_key(false, window, cx);
                        cx.stop_propagation();
                    }
                    "left" | "right" => {
                        set_rev_key(!is_revealed, window, cx);
                        cx.stop_propagation();
                    }
                    _ => {}
                },
            );
        }

        if let Some(left_strip) = left_strip {
            root = root.child(left_strip);
        }
        root = root.child(body);
        if let Some(right_strip) = right_strip {
            root = root.child(right_strip);
        }
        if let Some(overlay) = focus_visual_overlay(focus_visible, radius, &theme) {
            root = root.child(overlay);
        }

        root.a11y_disabled(self.disabled)
    }
}
