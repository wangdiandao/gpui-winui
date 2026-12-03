//! Internal Fluent chrome helpers shared by WinUI 3 interactive controls.

use gpui::{
    AnyElement, App, Corners, ElementId, Entity, FocusHandle, IntoElement, MouseButton, Pixels,
    StatefulInteractiveElement, Styled, Window, canvas, px,
};
use gpui_winui_foundation::{ElevationBorder, FocusVisual, InteractionSource, InteractionState};

/// Keyed pointer state tracked per interactive control instance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PointerState {
    pub(crate) hovered: bool,
    pub(crate) pressed: bool,
}

impl PointerState {
    pub(crate) fn use_state(id: &ElementId, window: &mut Window, cx: &mut App) -> Entity<Self> {
        window.use_keyed_state((id.clone(), "winui-pointer-state"), cx, |_, _| {
            Self::default()
        })
    }

    pub(crate) fn snapshot(entity: &Entity<Self>, disabled: bool, cx: &mut App) -> (bool, bool) {
        if disabled {
            let current = *entity.read(cx);
            if current.hovered || current.pressed {
                entity.update(cx, |state, _| {
                    state.hovered = false;
                    state.pressed = false;
                });
            }
            (false, false)
        } else {
            let current = *entity.read(cx);
            (current.hovered, current.pressed)
        }
    }
}

/// Attaches hover and left-button press tracking to a stateful element when enabled.
pub(crate) fn attach_pointer_tracking<E: StatefulInteractiveElement>(
    element: E,
    state: Entity<PointerState>,
    disabled: bool,
) -> E {
    if disabled {
        return element;
    }
    let hover_state = state.clone();
    let down_state = state.clone();
    let up_state = state.clone();
    let up_out_state = state;
    element
        .on_hover(move |hovered, window, cx| {
            let changed = hover_state.update(cx, |s, _| {
                let changed = s.hovered != *hovered || (!*hovered && s.pressed);
                s.hovered = *hovered;
                if !*hovered {
                    s.pressed = false;
                }
                changed
            });
            if changed {
                window.refresh();
            }
        })
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            let changed = down_state.update(cx, |s, _| {
                let changed = !s.pressed;
                s.pressed = true;
                changed
            });
            if changed {
                window.refresh();
            }
        })
        .on_mouse_up(MouseButton::Left, move |_, window, cx| {
            let changed = up_state.update(cx, |s, _| {
                let changed = s.pressed;
                s.pressed = false;
                changed
            });
            if changed {
                window.refresh();
            }
        })
        .on_mouse_up_out(MouseButton::Left, move |_, window, cx| {
            let changed = up_out_state.update(cx, |s, _| {
                let changed = s.pressed;
                s.pressed = false;
                changed
            });
            if changed {
                window.refresh();
            }
        })
}

/// Resolves a caller-owned [`FocusHandle`] or allocates a stable keyed focus handle for `id`.
pub(crate) fn resolve_focus_handle(
    id: &ElementId,
    provided: Option<&FocusHandle>,
    window: &mut Window,
    cx: &mut App,
) -> FocusHandle {
    if let Some(handle) = provided {
        return handle.clone();
    }
    window
        .use_keyed_state((id.clone(), "winui-focus-handle"), cx, |_, cx| {
            cx.focus_handle()
        })
        .read(cx)
        .clone()
}

/// Returns `true` when WinUI 3's two-layer keyboard focus visual should paint.
pub(crate) fn is_keyboard_focus_visible(
    focus: &FocusHandle,
    disabled: bool,
    window: &Window,
) -> bool {
    !disabled && focus.is_focused(window) && window.last_input_was_keyboard()
}

/// Constructs an [`InteractionState`] snapshot across crate boundaries (`#[non_exhaustive]`).
pub(crate) fn interaction_state(
    hovered: bool,
    pressed: bool,
    focused: bool,
    disabled: bool,
    dragged: bool,
) -> InteractionState {
    let mut state = InteractionState::default();
    state.hovered = hovered;
    state.pressed = pressed;
    state.focused = focused;
    state.disabled = disabled;
    state.dragged = dragged;
    state
}

/// Records the control's [`InteractionState`] into an optional caller-owned [`InteractionSource`].
pub(crate) fn record_interaction(
    source: Option<&Entity<InteractionSource>>,
    id: &ElementId,
    state: InteractionState,
    window: &mut Window,
    cx: &mut App,
) {
    if let Some(source) = source {
        let tracker = InteractionSource::track(source, id, window, cx);
        tracker.record(state, cx);
    }
}

/// Paints directional WinUI 3 [`ElevationBorder`] and optional keyboard-only [`FocusVisual`]
/// as a non-interactive overlay filling its parent's bounds.
pub(crate) fn paint_control_chrome(
    border: Option<ElevationBorder>,
    corners: Corners<Pixels>,
    focus_visual: Option<FocusVisual>,
) -> AnyElement {
    canvas(
        |bounds, _, _| bounds,
        move |bounds, _, window, _| {
            if let Some(border) = border {
                border.paint(bounds, corners, window);
            }
            if let Some(focus) = focus_visual {
                focus.paint(bounds, corners, window);
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

/// Uniform `ControlCornerRadius` (`4 epx`) corners.
pub(crate) fn control_corners() -> Corners<Pixels> {
    Corners::all(px(4.0))
}
