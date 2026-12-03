//! WinUI 3 [`RepeatButton`] control that fires on press and repeats while held.

use std::{rc::Rc, time::Duration};

use gpui::{
    AccessibleAction, AnyElement, App, ElementId, Entity, FocusHandle, InteractiveElement as _,
    IntoElement, KeyDownEvent, KeyUpEvent, MouseButton, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled, Task, Window, div, px,
};
use gpui_base::TestSupportExt as _;
use gpui_winui_foundation::{
    A11yDisabledExt as _, Direction, FocusVisual, InteractionSource, TypeRole, current_winui_theme,
    text_style,
};
use gpui_winui_icons::IconName;

use crate::{
    actions::ButtonStyle,
    chrome::{
        PointerState, control_corners, control_radius, interaction_state,
        is_keyboard_focus_visible, paint_control_chrome, record_interaction, resolve_focus_handle,
    },
    display::Icon,
};

type RepeatClickHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Default initial hold delay before [`RepeatButton`] starts repeating (`250 ms`).
pub const DEFAULT_REPEAT_DELAY: Duration = Duration::from_millis(250);

/// Default interval between repeated invocations while [`RepeatButton`] is held (`50 ms`).
pub const DEFAULT_REPEAT_INTERVAL: Duration = Duration::from_millis(50);

#[derive(Default)]
struct RepeatState {
    task: Option<Task<()>>,
    keyboard_held: bool,
}

impl RepeatState {
    fn cancel(&mut self) {
        self.task = None;
        self.keyboard_held = false;
    }

    fn start(
        state: &Entity<Self>,
        delay: Duration,
        interval: Duration,
        on_click: RepeatClickHandler,
        window: &mut Window,
        cx: &mut App,
    ) {
        on_click(window, cx);
        let was_active = window.is_window_active();
        let executor = cx.background_executor().clone();
        let weak = state.downgrade();
        let task = window.spawn(cx, async move |cx| {
            executor.timer(delay).await;
            loop {
                let keep_going = cx.update(|window, cx| {
                    let Some(entity) = weak.upgrade() else {
                        return false;
                    };
                    if entity.read(cx).task.is_none() || (was_active && !window.is_window_active())
                    {
                        entity.update(cx, |s, _| s.cancel());
                        return false;
                    }
                    on_click(window, cx);
                    true
                });
                if !keep_going.unwrap_or(false) {
                    break;
                }
                executor.timer(interval).await;
            }
        });
        state.update(cx, |s, _| {
            s.task = Some(task);
        });
    }
}

/// WinUI 3 button that invokes `on_click` immediately on press and repeats continuously
/// while held via pointer or Space/Enter.
///
/// Cancels cleanly on release, pointer leave, `Escape`, focus loss, or disabling.
#[derive(IntoElement)]
pub struct RepeatButton {
    id: ElementId,
    label: Option<SharedString>,
    style_variant: ButtonStyle,
    leading_icon: Option<IconName>,
    trailing_icon: Option<IconName>,
    content: Option<AnyElement>,
    delay: Duration,
    interval: Duration,
    disabled: bool,
    on_click: Option<RepeatClickHandler>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
    interaction_source: Option<Entity<InteractionSource>>,
}

impl RepeatButton {
    /// Creates a new [`RepeatButton`] with default `250 ms` delay and `50 ms` interval.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            style_variant: ButtonStyle::Standard,
            leading_icon: None,
            trailing_icon: None,
            content: None,
            delay: DEFAULT_REPEAT_DELAY,
            interval: DEFAULT_REPEAT_INTERVAL,
            disabled: false,
            on_click: None,
            accessibility_label: None,
            accessibility_id: None,
            focus_handle: None,
            interaction_source: None,
        }
    }

    /// Sets the button's visible text label.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the visual [`ButtonStyle`] variant.
    pub fn style_variant(mut self, style: ButtonStyle) -> Self {
        self.style_variant = style;
        self
    }

    /// Places a leading Fluent icon.
    pub fn leading_icon(mut self, icon: IconName) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    /// Places a trailing Fluent icon.
    pub fn trailing_icon(mut self, icon: IconName) -> Self {
        self.trailing_icon = Some(icon);
        self
    }

    /// Replaces the default content with arbitrary elements.
    pub fn content(mut self, element: impl IntoElement) -> Self {
        self.content = Some(element.into_any_element());
        self
    }

    /// Sets the initial hold delay before repetition begins (default `250 ms`).
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay.max(Duration::from_millis(1));
        self
    }

    /// Sets the repeat interval while held (default `50 ms`).
    pub fn interval(mut self, interval: Duration) -> Self {
        self.interval = interval.max(Duration::from_millis(1));
        self
    }

    /// Disables activation and cancels any active repeat timer.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Registers the callback invoked on press and on every repeat tick while held.
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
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

impl RenderOnce for RepeatButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let metrics = theme.layout.metrics();
        let pointer_state = PointerState::use_state(&self.id, window, cx);
        let repeat_state = window.use_keyed_state((self.id.clone(), "winui-repeat"), cx, |_, _| {
            RepeatState::default()
        });
        if self.disabled {
            repeat_state.update(cx, |s, _| s.cancel());
        }

        let (hovered, pressed) = PointerState::snapshot(&pointer_state, self.disabled, cx);
        let focus_handle = resolve_focus_handle(&self.id, self.focus_handle.as_ref(), window, cx);
        let focus_visible = is_keyboard_focus_visible(&focus_handle, self.disabled, window);
        let visually_pressed = pressed || repeat_state.read(cx).keyboard_held;

        record_interaction(
            self.interaction_source.as_ref(),
            &self.id,
            interaction_state(
                hovered,
                visually_pressed,
                focus_visible,
                self.disabled,
                false,
            ),
            window,
            cx,
        );

        let colors = self.style_variant.animated_colors(
            &self.id,
            &theme,
            hovered,
            visually_pressed,
            self.disabled,
            window,
            cx,
        );
        let border = self
            .style_variant
            .paints_border(&theme, hovered, visually_pressed)
            .then_some(colors.border);
        let focus_visual = focus_visible.then(|| FocusVisual::from_theme(&theme));
        let is_rtl = theme.layout.direction == Direction::Rtl;
        let content_gap = px(metrics.item_spacing.min(6.0));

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
        if let Some(custom) = self.content {
            inner = inner.child(custom);
        } else {
            if let Some(icon) = self.leading_icon {
                inner = inner.child(Icon::new(icon).size(px(16.0)).color(colors.foreground));
            }
            if let Some(label) = self.label.clone() {
                inner = inner.child(
                    text_style(div(), TypeRole::Body, window, cx)
                        .text_color(colors.foreground)
                        .child(label),
                );
            }
            if let Some(icon) = self.trailing_icon {
                inner = inner.child(Icon::new(icon).size(px(16.0)).color(colors.foreground));
            }
        }

        let a11y_label = self.accessibility_label.or(self.label);
        let mut root = div()
            .id(self.id)
            .test_support()
            .role(Role::Button)
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .min_h(px(metrics.control_height))
            .px(px(metrics.padding_horizontal))
            .py(px(metrics.padding_vertical))
            .rounded(control_radius())
            .bg(colors.background)
            .text_color(colors.foreground)
            .cursor(if self.disabled {
                gpui::CursorStyle::Arrow
            } else {
                gpui::CursorStyle::PointingHand
            });

        if let Some(label) = a11y_label {
            root = root.aria_label(label);
        }
        if let Some(a11y_id) = self.accessibility_id {
            root = root.accessibility_id(a11y_id);
        }
        if !self.disabled || focus_handle.is_focused(window) {
            root = root.track_focus(&focus_handle.clone().tab_stop(!self.disabled));
        }

        if self.disabled {
            root = root.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
        } else {
            let hover_pointer = pointer_state.clone();
            let hover_repeat = repeat_state.clone();
            let down_pointer = pointer_state.clone();
            let down_repeat = repeat_state.clone();
            let down_focus = focus_handle.clone();
            let up_pointer = pointer_state.clone();
            let up_repeat = repeat_state.clone();
            let up_out_pointer = pointer_state.clone();
            let up_out_repeat = repeat_state.clone();
            let key_down_repeat = repeat_state.clone();
            let key_down_pointer = pointer_state.clone();
            let key_up_repeat = repeat_state.clone();
            let key_up_pointer = pointer_state;
            let delay = self.delay;
            let interval = self.interval;

            root = root
                .on_hover(move |hovered, window, cx| {
                    let changed = hover_pointer.update(cx, |s, _| {
                        let changed = s.hovered != *hovered || (!*hovered && s.pressed);
                        s.hovered = *hovered;
                        if !*hovered {
                            s.pressed = false;
                        }
                        changed
                    });
                    if !*hovered {
                        hover_repeat.update(cx, |s, _| s.cancel());
                    }
                    if changed {
                        window.refresh();
                    }
                })
                .on_mouse_down(MouseButton::Left, {
                    let on_click = self.on_click.clone();
                    move |_, window, cx| {
                        cx.stop_propagation();
                        down_focus.focus(window, cx);
                        down_pointer.update(cx, |s, _| s.pressed = true);
                        window.refresh();
                        if let Some(on_click) = on_click.clone() {
                            RepeatState::start(&down_repeat, delay, interval, on_click, window, cx);
                        }
                    }
                })
                .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                    up_pointer.update(cx, |s, _| s.pressed = false);
                    up_repeat.update(cx, |s, _| s.cancel());
                    window.refresh();
                })
                .on_mouse_up_out(MouseButton::Left, move |_, window, cx| {
                    up_out_pointer.update(cx, |s, _| s.pressed = false);
                    up_out_repeat.update(cx, |s, _| s.cancel());
                    window.refresh();
                })
                .on_key_down({
                    let on_click = self.on_click.clone();
                    move |event: &KeyDownEvent, window, cx| {
                        if event.keystroke.modifiers.modified() {
                            return;
                        }
                        match event.keystroke.key.as_str() {
                            "escape" => {
                                key_down_repeat.update(cx, |s, _| s.cancel());
                                key_down_pointer.update(cx, |s, _| s.pressed = false);
                                window.refresh();
                                cx.stop_propagation();
                            }
                            "space" | "enter" if !event.is_held => {
                                cx.stop_propagation();
                                let already_held = key_down_repeat.read(cx).keyboard_held;
                                if !already_held {
                                    key_down_repeat.update(cx, |s, _| s.keyboard_held = true);
                                    window.refresh();
                                    if let Some(on_click) = on_click.clone() {
                                        RepeatState::start(
                                            &key_down_repeat,
                                            delay,
                                            interval,
                                            on_click,
                                            window,
                                            cx,
                                        );
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                })
                .on_key_up(move |event: &KeyUpEvent, window, cx| {
                    if matches!(event.keystroke.key.as_str(), "space" | "enter" | "escape") {
                        key_up_repeat.update(cx, |s, _| s.cancel());
                        key_up_pointer.update(cx, |s, _| s.pressed = false);
                        window.refresh();
                    }
                });

            if let Some(on_click) = self.on_click {
                root = root.on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    on_click(window, cx);
                });
            }
        }

        root.child(inner)
            .child(paint_control_chrome(
                border,
                control_corners(),
                focus_visual,
            ))
            .a11y_disabled(self.disabled)
    }
}
