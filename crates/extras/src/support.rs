//! Internal Fluent visual, RTL layout, and accessibility helpers shared across optional families.
#![allow(dead_code)]

use gpui::{
    AnyElement, App, Corners, IntoElement, ParentElement, Pixels, Role, SharedString,
    StatefulInteractiveElement, Styled, Window, canvas, div, px, transparent_black,
};
use gpui_winui_components::display::Icon;
use gpui_winui_foundation::{
    ColorRole, Direction, FocusVisual, MaterialSurface, ThemeMode, WinUiTheme, apply_control_a11y,
    resolve_color_role,
};
use gpui_winui_icons::IconName;

/// Applies logical horizontal flex direction (`flex_row` in LTR, `flex_row_reverse` in RTL).
pub(crate) fn row_for_direction<E: Styled>(el: E, direction: Direction) -> E {
    match direction {
        Direction::Ltr => el.flex().flex_row(),
        Direction::Rtl => el.flex().flex_row_reverse(),
    }
}

/// Applies logical start padding (`pl` in LTR, `pr` in RTL).
pub(crate) fn pad_start<E: Styled>(el: E, amount: Pixels, direction: Direction) -> E {
    match direction {
        Direction::Ltr => el.pl(amount),
        Direction::Rtl => el.pr(amount),
    }
}

/// Applies logical end padding (`pr` in LTR, `pl` in RTL).
#[allow(dead_code)]
pub(crate) fn pad_end<E: Styled>(el: E, amount: Pixels, direction: Direction) -> E {
    match direction {
        Direction::Ltr => el.pr(amount),
        Direction::Rtl => el.pl(amount),
    }
}

/// Paints WinUI 3's two-layer keyboard-only [`FocusVisual`] around a relative-positioned control.
pub(crate) fn focus_visual_overlay(
    focus_visible: bool,
    radius: Pixels,
    theme: &WinUiTheme,
) -> Option<AnyElement> {
    if !focus_visible {
        return None;
    }
    let visual = FocusVisual::from_theme(theme);
    let corners = Corners::all(radius);
    Some(
        div()
            .absolute()
            .inset_0()
            .child(
                canvas(
                    |bounds, _, _| bounds,
                    move |bounds, _, window, _| {
                        visual.paint(bounds, corners, window);
                    },
                )
                .size_full(),
            )
            .into_any_element(),
    )
}

/// Renders WinUI 3's signature `3 × height` epx vertical Accent selection pill.
pub(crate) fn accent_selection_pill(
    selected: bool,
    height: Pixels,
    theme: &WinUiTheme,
) -> AnyElement {
    let color = if selected {
        resolve_color_role(ColorRole::AccentFillDefault, theme)
    } else {
        transparent_black()
    };
    div()
        .w(px(3.0))
        .h(height)
        .rounded(px(2.0))
        .flex_shrink_0()
        .bg(color)
        .into_any_element()
}

/// Renders a decorative WinUI 3 `18 × 18 epx` multi-select checkbox indicator.
pub(crate) fn selection_checkbox_indicator(
    checked: bool,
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
            resolve_color_role(ColorRole::ControlStrokeDefault, theme),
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
        .size(px(18.0))
        .flex_shrink_0()
        .rounded(px(4.0))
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

/// Styles an Acrylic/Flyout popover menu container (`OverlayCornerRadius` 8px, `ElevationLevel::Flyout`).
#[allow(dead_code)]
pub(crate) fn fluent_menu_surface<E: Styled>(el: E, theme: &WinUiTheme, window: &Window) -> E {
    MaterialSurface::flyout(el, theme, window)
        .text_color(resolve_color_role(ColorRole::TextFillPrimary, theme))
        .p(px(4.0))
}

/// Applies WinUI 3 control accessibility role, label, description, and UIA `AutomationId`.
pub(crate) fn apply_a11y<E: StatefulInteractiveElement>(
    el: E,
    role: Role,
    label: Option<SharedString>,
    description: Option<SharedString>,
    accessibility_id: Option<SharedString>,
) -> E {
    apply_control_a11y(el, role, label, description, accessibility_id)
}

/// Returns whether a subtle control should render an explicit perimeter border in High Contrast.
pub(crate) fn subtle_selected_border(selected: bool, theme: &WinUiTheme) -> gpui::Hsla {
    if theme.mode() == ThemeMode::HighContrast && selected {
        resolve_color_role(ColorRole::AccentFillDefault, theme)
    } else {
        transparent_black()
    }
}

/// Returns whether `focus_handle` currently has keyboard-originated focus.
pub(crate) fn is_keyboard_focused(focus_handle: &gpui::FocusHandle, window: &Window) -> bool {
    focus_handle.is_focused(window) && window.last_input_was_keyboard()
}

/// Checks whether a keystroke activates a button/item (`enter` or `space`).
pub(crate) fn is_activation_key(key: &str) -> bool {
    matches!(key, "enter" | "space")
}

/// Helper to read whether a modifier key is held for extended selection.
#[allow(dead_code)]
pub(crate) fn is_primary_shortcut_modifier(modifiers: gpui::Modifiers, cx: &App) -> bool {
    let _ = cx;
    modifiers.control || modifiers.platform
}
