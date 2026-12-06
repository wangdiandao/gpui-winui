//! Internal shared helpers for WinUI 3 collections controls (radii, tri-state checkboxes,
//! and 2D grid roving keyboard navigation).

use gpui::{
    AnyElement, App, FocusHandle, IntoElement, ParentElement, Pixels, Styled, Window, div, px,
    transparent_black,
};
use gpui_winui_components::display::Icon;
use gpui_winui_foundation::{
    CheckboxState, ColorRole, CornerRadiusRole, Direction, WinUiTheme, resolve_color_role,
};
use gpui_winui_icons::IconName;

/// Resolves WinUI 3 `ControlCornerRadius` (`4 epx`) from theme tokens.
pub(crate) fn control_radius() -> Pixels {
    px(CornerRadiusRole::Control.radius().unwrap_or(4.0))
}

/// Resolves WinUI 3 `OverlayCornerRadius` (`8 epx`) from theme tokens.
#[allow(dead_code)]
pub(crate) fn overlay_radius() -> Pixels {
    px(CornerRadiusRole::Overlay.radius().unwrap_or(8.0))
}

/// Renders WinUI 3's signature `3 × height` epx vertical Accent selection indicator pill
/// (`ListViewItemSelectionIndicatorCornerRadius = 1.5`, `AccentFillDefault` / `AccentFillDisabled`).
pub(crate) fn selection_indicator_pill(
    selected: bool,
    disabled: bool,
    height: Pixels,
    theme: &WinUiTheme,
) -> AnyElement {
    let color = if !selected {
        transparent_black()
    } else if disabled {
        resolve_color_role(ColorRole::AccentFillDisabled, theme)
    } else {
        resolve_color_role(ColorRole::AccentFillDefault, theme)
    };
    div()
        .w(px(3.0))
        .h(height)
        .rounded(px(1.5))
        .flex_shrink_0()
        .bg(color)
        .into_any_element()
}

/// Renders an absolutely positioned `3 × height` epx WinUI 3 selection indicator pill anchored
/// at the logical start edge of a relative-positioned row (`ListViewItem` / `TreeViewItem`).
pub(crate) fn selection_indicator_overlay(
    selected: bool,
    disabled: bool,
    height: Pixels,
    direction: Direction,
    theme: &WinUiTheme,
) -> Option<AnyElement> {
    if !selected {
        return None;
    }
    let mut slot = div()
        .absolute()
        .top_0()
        .bottom_0()
        .flex()
        .items_center()
        .child(selection_indicator_pill(true, disabled, height, theme));
    slot = match direction {
        Direction::Ltr => slot.left(px(0.0)),
        Direction::Rtl => slot.right(px(0.0)),
    };
    Some(slot.into_any_element())
}

/// Renders a crisp WinUI 3 `20 × 20 epx` multi-select checkbox matching `ListViewItem` /
/// `TreeViewItem` selection check visuals (`ListViewItemCheckBoxCornerRadius = 3`).
pub(crate) fn list_selection_checkbox(
    checked: bool,
    hovered: bool,
    pressed: bool,
    disabled: bool,
    theme: &WinUiTheme,
) -> AnyElement {
    let (bg, border, fg) = if checked {
        if disabled {
            (
                resolve_color_role(ColorRole::AccentFillDisabled, theme),
                resolve_color_role(ColorRole::AccentFillDisabled, theme),
                resolve_color_role(ColorRole::TextOnAccentFillDisabled, theme),
            )
        } else if pressed {
            (
                resolve_color_role(ColorRole::AccentFillTertiary, theme),
                resolve_color_role(ColorRole::AccentFillTertiary, theme),
                resolve_color_role(ColorRole::TextOnAccentFillSecondary, theme),
            )
        } else if hovered {
            (
                resolve_color_role(ColorRole::AccentFillSecondary, theme),
                resolve_color_role(ColorRole::AccentFillSecondary, theme),
                resolve_color_role(ColorRole::TextOnAccentFillPrimary, theme),
            )
        } else {
            (
                resolve_color_role(ColorRole::AccentFillDefault, theme),
                resolve_color_role(ColorRole::AccentFillDefault, theme),
                resolve_color_role(ColorRole::TextOnAccentFillPrimary, theme),
            )
        }
    } else if disabled {
        (
            resolve_color_role(ColorRole::ControlAltFillDisabled, theme),
            resolve_color_role(ColorRole::ControlStrongStrokeDisabled, theme),
            transparent_black(),
        )
    } else {
        (
            resolve_color_role(ColorRole::ControlAltFillSecondary, theme),
            resolve_color_role(ColorRole::ControlStrongStrokeDefault, theme),
            transparent_black(),
        )
    };

    let mut box_el = div()
        .size(px(20.0))
        .flex_shrink_0()
        .rounded(px(3.0))
        .border_1()
        .border_color(border)
        .bg(bg)
        .flex()
        .items_center()
        .justify_center();

    if checked {
        box_el = box_el.child(Icon::new(IconName::Checkmark).size(px(12.0)).color(fg));
    }

    box_el.into_any_element()
}

/// Renders a decorative WinUI 3 `20 × 20 epx` tri-state checkbox indicator supporting
/// [`CheckboxState::Unchecked`], [`CheckboxState::Checked`], and [`CheckboxState::Indeterminate`].
pub(crate) fn tri_state_checkbox_indicator(
    state: CheckboxState,
    disabled: bool,
    theme: &WinUiTheme,
) -> AnyElement {
    let is_active = state != CheckboxState::Unchecked;
    let (bg, border, fg) = if is_active {
        if disabled {
            (
                resolve_color_role(ColorRole::AccentFillDisabled, theme),
                resolve_color_role(ColorRole::AccentFillDisabled, theme),
                resolve_color_role(ColorRole::TextOnAccentFillDisabled, theme),
            )
        } else {
            (
                resolve_color_role(ColorRole::AccentFillDefault, theme),
                resolve_color_role(ColorRole::AccentFillDefault, theme),
                resolve_color_role(ColorRole::TextOnAccentFillPrimary, theme),
            )
        }
    } else if disabled {
        (
            resolve_color_role(ColorRole::ControlAltFillDisabled, theme),
            resolve_color_role(ColorRole::ControlStrongStrokeDisabled, theme),
            transparent_black(),
        )
    } else {
        (
            resolve_color_role(ColorRole::ControlAltFillSecondary, theme),
            resolve_color_role(ColorRole::ControlStrongStrokeDefault, theme),
            transparent_black(),
        )
    };

    let mut box_el = div()
        .size(px(20.0))
        .flex_shrink_0()
        .rounded(px(3.0))
        .border_1()
        .border_color(border)
        .bg(bg)
        .flex()
        .items_center()
        .justify_center();

    match state {
        CheckboxState::Checked => {
            box_el = box_el.child(Icon::new(IconName::Checkmark).size(px(12.0)).color(fg));
        }
        CheckboxState::Indeterminate => {
            box_el = box_el.child(
                Icon::new(IconName::IndeterminateDash)
                    .size(px(12.0))
                    .color(fg),
            );
        }
        CheckboxState::Unchecked => {}
    }

    box_el.into_any_element()
}

/// Moves focus within a 2D grid of items (`GridView`, `ItemsView` grid/flow layouts).
///
/// - `left` / `right` step horizontally by 1 (mirrored in RTL), skipping disabled items.
/// - `up` / `down` step vertically by `columns`, skipping disabled items and falling back
///   to the last enabled item on a partial final row when moving down.
/// - `home` / `end` jump to the first / last enabled item.
pub(crate) fn move_grid_roving_focus(
    items: &[(&FocusHandle, bool)],
    columns: usize,
    key: &str,
    direction: Direction,
    window: &mut Window,
    cx: &mut App,
) -> Option<usize> {
    let len = items.len();
    if len == 0 {
        return None;
    }
    let cols = columns.max(1);

    match key {
        "home" => {
            return items.iter().enumerate().find_map(|(ix, (focus, enabled))| {
                enabled.then(|| {
                    focus.focus(window, cx);
                    ix
                })
            });
        }
        "end" => {
            return items
                .iter()
                .enumerate()
                .rev()
                .find_map(|(ix, (focus, enabled))| {
                    enabled.then(|| {
                        focus.focus(window, cx);
                        ix
                    })
                });
        }
        _ => {}
    }

    let current = items.iter().position(|(focus, _)| focus.is_focused(window));

    match key {
        "left" | "right" => {
            let backward = (key == "left" && direction == Direction::Ltr)
                || (key == "right" && direction == Direction::Rtl);
            let start = current.unwrap_or(if backward { 0 } else { len.saturating_sub(1) });
            (1..=len).find_map(|offset| {
                let ix = if backward {
                    (start + len - offset) % len
                } else {
                    (start + offset) % len
                };
                let (focus, enabled) = items[ix];
                enabled.then(|| {
                    focus.focus(window, cx);
                    ix
                })
            })
        }
        "down" => {
            let Some(cur) = current else {
                return items.iter().enumerate().find_map(|(ix, (focus, enabled))| {
                    enabled.then(|| {
                        focus.focus(window, cx);
                        ix
                    })
                });
            };
            let mut candidate = cur + cols;
            while candidate < len {
                let (focus, enabled) = items[candidate];
                if enabled {
                    focus.focus(window, cx);
                    return Some(candidate);
                }
                candidate += cols;
            }
            // If `cur` is not already on the last row and `cur + cols >= len` (partial last row),
            // land on the last enabled item in the final row (WinUI 3 GridView behavior).
            let last_row_start = ((len - 1) / cols) * cols;
            if cur < last_row_start {
                for ix in (last_row_start..len).rev() {
                    let (focus, enabled) = items[ix];
                    if enabled {
                        focus.focus(window, cx);
                        return Some(ix);
                    }
                }
            }
            None
        }
        "up" => {
            let Some(cur) = current else {
                return items
                    .iter()
                    .enumerate()
                    .rev()
                    .find_map(|(ix, (focus, enabled))| {
                        enabled.then(|| {
                            focus.focus(window, cx);
                            ix
                        })
                    });
            };
            let mut candidate = cur;
            while let Some(prev) = candidate.checked_sub(cols) {
                let (focus, enabled) = items[prev];
                if enabled {
                    focus.focus(window, cx);
                    return Some(prev);
                }
                candidate = prev;
            }
            None
        }
        _ => None,
    }
}
