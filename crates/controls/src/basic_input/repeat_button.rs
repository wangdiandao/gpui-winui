//! `RepeatButton`.
//!
//! Port of `DefaultRepeatButtonStyle` in
//! `controls/dev/CommonStyles/RepeatButton_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`). The template matches
//! `Button`'s with the `RepeatButton*` resources. `RepeatButton` raises `Click`
//! when pressed (`ClickMode.Press`), then again after `Delay` and every `Interval`
//! while the pointer stays pressed over it or Space is held.

use std::{rc::Rc, time::Duration};

use gpui::{
    App, ClickEvent, ElementId, Entity, InteractiveElement, IntoElement, KeyboardButton,
    MouseButton, ParentElement, RenderOnce, SharedString, StyleRefinement, Styled, Task, Window,
};
use gpui_base::StyledExt as _;
use gpui_winui_theme::{Thickness, keys};

use super::accessible_name;
use crate::common::{
    button_base::{ButtonChrome, ButtonKeys},
    pointer::{handle_enter, track_pointer},
    presenter::Content,
    style::StateKeys,
};

/// `RepeatButton.Delay` default, in milliseconds.
const DEFAULT_DELAY: Duration = Duration::from_millis(250);
/// `RepeatButton.Interval` default, in milliseconds.
const DEFAULT_INTERVAL: Duration = Duration::from_millis(33);
/// A repeat without a wait would never leave the timer.
const MIN_WAIT: Duration = Duration::from_millis(1);

const KEYS: ButtonKeys = ButtonKeys {
    target_type: "RepeatButton",
    style: None,
    background: StateKeys {
        normal: keys::REPEAT_BUTTON_BACKGROUND,
        pointer_over: keys::REPEAT_BUTTON_BACKGROUND_POINTER_OVER,
        pressed: keys::REPEAT_BUTTON_BACKGROUND_PRESSED,
        disabled: keys::REPEAT_BUTTON_BACKGROUND_DISABLED,
    },
    border: StateKeys {
        normal: keys::REPEAT_BUTTON_BORDER_BRUSH,
        pointer_over: keys::REPEAT_BUTTON_BORDER_BRUSH_POINTER_OVER,
        pressed: keys::REPEAT_BUTTON_BORDER_BRUSH_PRESSED,
        disabled: keys::REPEAT_BUTTON_BORDER_BRUSH_DISABLED,
    },
    foreground: StateKeys {
        normal: keys::REPEAT_BUTTON_FOREGROUND,
        pointer_over: keys::REPEAT_BUTTON_FOREGROUND_POINTER_OVER,
        pressed: keys::REPEAT_BUTTON_FOREGROUND_PRESSED,
        disabled: keys::REPEAT_BUTTON_FOREGROUND_DISABLED,
    },
    background_sizing: None,
};

type ClickHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// A WinUI `RepeatButton`: raises `Click` when pressed and again while it stays pressed.
///
/// ```
/// # use gpui::{App, IntoElement, Window};
/// use gpui_winui_controls::basic_input::RepeatButton;
///
/// # fn view(increase: impl Fn(&mut Window, &mut App) + 'static) -> impl IntoElement {
/// RepeatButton::new("increase").content("Increase").on_click(increase)
/// # }
/// ```
#[derive(IntoElement)]
pub struct RepeatButton {
    id: ElementId,
    content: Option<Content>,
    disabled: bool,
    delay: Duration,
    interval: Duration,
    padding: Option<Thickness>,
    accessibility_label: Option<SharedString>,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
}

impl RepeatButton {
    /// Creates a repeat button.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            content: None,
            disabled: false,
            delay: DEFAULT_DELAY,
            interval: DEFAULT_INTERVAL,
            padding: None,
            accessibility_label: None,
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets the content: a string or any element.
    pub fn content(mut self, content: impl Into<Content>) -> Self {
        self.content = Some(content.into());
        self
    }

    /// Sets `IsEnabled` to the opposite of `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets `Delay`: the wait after the press before repeating, at least 1 ms.
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay.max(MIN_WAIT);
        self
    }

    /// Sets `Interval`: the time between repeats, at least 1 ms.
    pub fn interval(mut self, interval: Duration) -> Self {
        self.interval = interval.max(MIN_WAIT);
        self
    }

    /// Overrides `Padding`.
    pub fn padding(mut self, padding: Thickness) -> Self {
        self.padding = Some(padding);
        self
    }

    /// Sets the accessible name (`AutomationProperties.Name`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Handles `Click`, raised on press and on every repeat.
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl Styled for RepeatButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What a pending repeat does (`RepeatButton::UpdateRepeatState`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Held {
    /// Clicks again.
    Repeat,
    /// The pressed pointer is outside the button: waits for it to return.
    Paused,
    /// Stops.
    Released,
}

fn start_repeating(
    timer: &Entity<Option<Task<()>>>,
    held: impl Fn(&Window, &App) -> Held + 'static,
    handler: ClickHandler,
    delay: Duration,
    interval: Duration,
    window: &mut Window,
    cx: &mut App,
) {
    handler(window, cx);
    let task = window.spawn(cx, async move |cx| {
        let mut wait = delay;
        loop {
            cx.background_executor().timer(wait).await;
            wait = interval;
            let still_pressed = cx
                .update(|window, cx| {
                    let held = held(window, cx);
                    if held == Held::Repeat {
                        handler(window, cx);
                    }
                    held != Held::Released
                })
                .unwrap_or(false);
            if !still_pressed {
                break;
            }
        }
    });
    timer.update(cx, |slot, _| *slot = Some(task));
}

impl RenderOnce for RepeatButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrome =
            ButtonChrome::resolve(&self.id, &KEYS, self.disabled, self.padding, window, cx);
        let theme = gpui_winui_core::theme(cx).clone();
        let timer = window.use_keyed_state((self.id.clone(), "repeat"), cx, |_, _| None);
        if (self.disabled || self.on_click.is_none()) && timer.read(cx).is_some() {
            // `OnIsEnabledChanged` stops the repeats.
            timer.update(cx, |slot, _| *slot = None);
        }

        let mut button = gpui_base::Button::new(self.id.clone())
            .track_focus(&chrome.focus)
            .disabled(self.disabled);
        if let Some(label) = accessible_name(self.accessibility_label, self.content.as_ref()) {
            button = button.accessibility_label(label);
        }
        if let Some(handler) = self.on_click.clone() {
            // Pointer and Space clicks are raised on press below.
            button = button.on_click(move |event: &ClickEvent, window, cx| {
                if matches!(event, ClickEvent::Keyboard(key) if key.button != KeyboardButton::Space)
                {
                    handler(window, cx);
                }
            });
        }
        let mut button = handle_enter(track_pointer(button, &chrome.pointer));
        if let (Some(handler), false) = (self.on_click, self.disabled) {
            let (delay, interval) = (self.delay, self.interval);
            let pointer = chrome.pointer.clone();
            let down_timer = timer.clone();
            let key_timer = timer.clone();
            let key_handler = handler.clone();
            let focus = chrome.focus.clone();
            button = button.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                let pointer = pointer.clone();
                start_repeating(
                    &down_timer,
                    move |_, cx| {
                        let state = pointer.read(cx);
                        match (state.captured, state.hovered) {
                            (true, true) => Held::Repeat,
                            (true, false) => Held::Paused,
                            (false, _) => Held::Released,
                        }
                    },
                    handler.clone(),
                    delay,
                    interval,
                    window,
                    cx,
                );
            });
            // `OnKeyDown`: a held Space repeats too (`m_keyboardCausingRepeat`).
            button = button.on_key_down(move |event, window, cx| {
                if event.is_held
                    || event.keystroke.key != "space"
                    || event.keystroke.modifiers.modified()
                {
                    return;
                }
                let focus = focus.clone();
                start_repeating(
                    &key_timer,
                    move |window, _| {
                        if focus.is_focused(window) {
                            Held::Repeat
                        } else {
                            Held::Released
                        }
                    },
                    key_handler.clone(),
                    delay,
                    interval,
                    window,
                    cx,
                );
            });
            let released = timer.clone();
            button = button.on_key_up(move |event, _, cx| {
                if event.keystroke.key == "space" {
                    released.update(cx, |slot, _| *slot = None);
                }
            });
            let stop = |timer: Entity<Option<Task<()>>>| {
                move |_: &gpui::MouseUpEvent, _: &mut Window, cx: &mut App| {
                    timer.update(cx, |slot, _| *slot = None);
                }
            };
            button = button
                .on_mouse_up(MouseButton::Left, stop(timer.clone()))
                .on_mouse_up_out(MouseButton::Left, stop(timer));
        }
        chrome
            .presenter
            .apply(button, &theme, window)
            .flex_none()
            .refine_style(&self.style)
            .children(self.content.map(Content::into_any))
    }
}
