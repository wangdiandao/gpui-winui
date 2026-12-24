//! Keyboard focus of a light-dismissible `SplitView` pane.

use gpui::{App, ElementId, Entity, FocusHandle, Window};

struct State {
    /// Whether the pane is open and light-dismissible.
    open: bool,
    container: FocusHandle,
    previous: Option<FocusHandle>,
}

/// Moves focus into a pane that opens over the content and returns it when the pane
/// closes (`CSplitView::SetFocusToPane` and `RestoreSavedFocusElement`). The result is
/// the handle that the pane's element tracks.
///
/// `fallback` takes focus instead when the pane closes and nothing had focus before it
/// opened.
pub(crate) fn pane_focus(
    id: impl Into<ElementId>,
    open: bool,
    fallback: Option<FocusHandle>,
    window: &mut Window,
    cx: &mut App,
) -> FocusHandle {
    let state = window.use_keyed_state(id, cx, |_, cx| State {
        open,
        container: cx.focus_handle(),
        previous: None,
    });
    let container = state.read(cx).container.clone();
    if state.read(cx).open == open {
        return container;
    }
    let previous = state.update(cx, |state, _| {
        state.open = open;
        state.previous.take()
    });
    if open {
        // Deferred twice: once the pane is drawn, after focus that closes elsewhere.
        window.defer(cx, move |window, cx| {
            window.defer(cx, move |window, cx| move_in(&state, window, cx))
        });
    } else {
        let focused = window.focused(cx);
        let inside = container.contains_focused(window, cx);
        window.defer(cx, move |window, cx| {
            // Focus that the application has moved elsewhere stays there.
            let current = window.focused(cx);
            if inside && current == focused {
                match previous.or(fallback) {
                    Some(focus) => focus.focus(window, cx),
                    None => window.blur(cx),
                }
            }
        });
    }
    container
}

fn move_in(state: &Entity<State>, window: &mut Window, cx: &mut App) {
    let (open, container) = {
        let state = state.read(cx);
        (state.open, state.container.clone())
    };
    if !open || container.contains_focused(window, cx) {
        return;
    }
    let previous = window.focused(cx);
    container.focus(window, cx);
    window.focus_next(cx);
    if !container.contains_focused(window, cx) || container.is_focused(window) {
        // Nothing in the pane takes focus.
        match &previous {
            Some(previous) => previous.focus(window, cx),
            None => window.blur(cx),
        }
        return;
    }
    state.update(cx, |state, _| state.previous = previous);
}
