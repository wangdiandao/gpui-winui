//! Pointer state shared by interactive controls.
//!
//! XAML's `ButtonBase` and friends drive `CommonStates` from `IsPointerOver` and
//! `IsPressed`. GPUI reports hover and mouse buttons as events, so each control
//! keeps a small retained [`PointerState`] keyed by its element id.

use std::rc::Rc;

use gpui::{
    AccessibleAction, App, DispatchPhase, ElementId, Entity, InteractiveElement, IntoElement,
    MouseButton, MouseMoveEvent, ParentElement, StatefulInteractiveElement, Styled, Window, canvas,
};
use gpui_winui_core::visual_state::CommonState;

use super::overlay::FlyoutHandle;

/// Whether the pointer is over a control and whether the left button is held on it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PointerState {
    /// The pointer is over the control (`IsPointerOver`).
    pub hovered: bool,
    /// The left button went down on the control and has not been released (pointer capture).
    pub captured: bool,
}

impl PointerState {
    /// `IsPressed`: captured and still over the control, as in `ButtonBase`.
    pub fn pressed(self) -> bool {
        self.captured && self.hovered
    }

    /// The `CommonStates` state for these flags.
    pub fn common_state(self, disabled: bool) -> CommonState {
        CommonState::from_flags(disabled, self.pressed(), self.hovered)
    }
}

/// The retained pointer state for the element `id`.
pub fn pointer_state(
    id: impl Into<ElementId>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<PointerState> {
    window.use_keyed_state(id, cx, |_, _| PointerState::default())
}

/// Wires hover and left-button events of `element` into `state`.
pub fn track_pointer<E: StatefulInteractiveElement + ParentElement>(
    element: E,
    state: &Entity<PointerState>,
) -> E {
    track_pointer_with_hover(element, state, |_, _, _| {})
}

/// Marks an unmodified Enter as handled, as `ButtonBase::OnKeyDown` does, so that an
/// ancestor such as a `ContentDialog` with a default button does not act on it too.
///
/// GPUI arms the click before it calls the element's own key listeners, so the button
/// is still clicked.
pub(crate) fn handle_enter<E: InteractiveElement>(button: E) -> E {
    button.on_key_down(|event, _, cx| {
        if event.keystroke.key == "enter" && !event.keystroke.modifiers.modified() {
            cx.stop_propagation();
        }
    })
}

/// [`track_pointer`] that also reports hover changes to `on_hover`, for
/// elements that need their own hover handling (GPUI allows one hover listener).
pub fn track_pointer_with_hover<E: StatefulInteractiveElement + ParentElement>(
    element: E,
    state: &Entity<PointerState>,
    on_hover: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> E {
    let hover = state.clone();
    let down = state.clone();
    let up = state.clone();
    let out = state.clone();
    element
        .on_hover(move |hovered, window, cx| {
            // GPUI reports the first move of a pressed pointer as leaving the
            // element, wherever it is: `capture_probe` tracks a captured pointer.
            if *hovered || !hover.read(cx).captured {
                set(&hover, cx, |s| s.hovered = *hovered);
            }
            on_hover(*hovered, window, cx);
        })
        .on_mouse_down(MouseButton::Left, move |_, _, cx| {
            set(&down, cx, |s| s.captured = true)
        })
        .on_mouse_up(MouseButton::Left, move |_, _, cx| {
            set(&up, cx, |s| s.captured = false)
        })
        .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
            // `on_hover` may have skipped the leave while captured.
            set(&out, cx, |s| *s = PointerState::default())
        })
        .child(capture_probe(state))
}

/// Handles the expand and collapse requests of assistive technology, which GPUI does
/// not turn into clicks. Pair it with `aria_expanded`.
pub fn expand_actions<E: StatefulInteractiveElement>(
    element: E,
    set_expanded: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> E {
    let set_expanded = Rc::new(set_expanded);
    let collapse = set_expanded.clone();
    element
        .on_a11y_action(AccessibleAction::Expand, move |_, window, cx| {
            set_expanded(true, window, cx)
        })
        .on_a11y_action(AccessibleAction::Collapse, move |_, window, cx| {
            collapse(false, window, cx)
        })
}

/// [`expand_actions`] that shows and hides `handle`'s flyout.
pub fn flyout_actions<E: StatefulInteractiveElement>(element: E, handle: FlyoutHandle) -> E {
    expand_actions(element, move |expanded, window, cx| {
        if expanded {
            handle.show(window, cx);
        } else {
            handle.hide(window, cx);
        }
    })
}

fn set(state: &Entity<PointerState>, cx: &mut App, f: impl FnOnce(&mut PointerState)) {
    state.update(cx, |state, cx| {
        let before = *state;
        f(state);
        if *state != before {
            cx.notify();
        }
    });
}

/// While the pointer is captured, keeps `hovered` to whether it is over the element.
fn capture_probe(state: &Entity<PointerState>) -> impl IntoElement {
    let state = state.clone();
    canvas(
        |_, _, _| {},
        move |bounds, _, window, cx| {
            if !state.read(cx).captured {
                return;
            }
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture && state.read(cx).captured {
                    let over = bounds.contains(&event.position);
                    set(&state, cx, |s| s.hovered = over);
                }
            });
        },
    )
    .absolute()
    .inset_0()
}

/// Creates a focus handle retained across frames for the element `id`.
pub fn retained_focus(
    id: impl Into<ElementId>,
    window: &mut Window,
    cx: &mut App,
) -> gpui::FocusHandle {
    window
        .use_keyed_state(id, cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone()
}

/// Whether `focus` shows a focus visual: focused by keyboard.
pub fn keyboard_focused(focus: &gpui::FocusHandle, window: &Window) -> bool {
    focus.is_focused(window) && window.last_input_was_keyboard()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// UI Automation asks an element with an expanded state to expand, never to click.
    #[test]
    fn expandable_elements_offer_expand_and_collapse() {
        let element = expand_actions(gpui::div().id("menu").aria_expanded(false), |_, _, _| {});
        let mut node = gpui::accesskit::Node::new(gpui::Role::Button);
        gpui::Element::write_a11y_info(&element, &mut node);
        assert!(node.supports_action(AccessibleAction::Expand));
        assert!(node.supports_action(AccessibleAction::Collapse));
    }

    #[test]
    fn pressed_requires_capture_and_hover() {
        let captured_outside = PointerState {
            hovered: false,
            captured: true,
        };
        assert!(!captured_outside.pressed());
        assert_eq!(captured_outside.common_state(false), CommonState::Normal);
        let pressed = PointerState {
            hovered: true,
            captured: true,
        };
        assert_eq!(pressed.common_state(false), CommonState::Pressed);
        assert_eq!(pressed.common_state(true), CommonState::Disabled);
    }
}
