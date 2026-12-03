use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyElement, App, Corners, ElementId, FocusHandle, Hsla, InteractiveElement,
    IntoElement, MouseButton, ParentElement, Pixels, Role, SharedString,
    StatefulInteractiveElement, Styled, Toggled, Window, canvas, div, px,
};
use gpui_base::TestSupportExt as _;
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, ElevationBorder, ElevationBorderRole, FocusVisual, ThemeMode,
    WinUiTheme, resolve_color_role,
};
use gpui_winui_icons::IconName;

use crate::display::{Icon, TextBlock};

/// Resolves the WinUI 3 input surface fill colors (`rest`, `hover`) for `focused`/`disabled`.
pub(crate) fn input_surface_fills(
    theme: &WinUiTheme,
    focused: bool,
    disabled: bool,
) -> (Hsla, Hsla) {
    if disabled {
        let fill = resolve_color_role(ColorRole::ControlFillDisabled, theme);
        (fill, fill)
    } else if focused {
        let fill = resolve_color_role(ColorRole::ControlFillInputActive, theme);
        (fill, fill)
    } else {
        (
            resolve_color_role(ColorRole::ControlFillDefault, theme),
            resolve_color_role(ColorRole::ControlFillSecondary, theme),
        )
    }
}

/// Resolves WinUI 3 `TextControlElevationBorder` (1 epx bottom line at rest, 2 epx Accent or
/// Critical bottom line on focus, uniform 2 epx outline in High Contrast when focused).
pub(crate) fn text_control_border(
    theme: &WinUiTheme,
    focused: bool,
    disabled: bool,
    has_error: bool,
) -> ElevationBorder {
    let mut border = if focused && !disabled {
        ElevationBorder::resolve(ElevationBorderRole::TextControlFocused, theme, false)
    } else {
        ElevationBorder::resolve(ElevationBorderRole::TextControl, theme, disabled)
    };
    if has_error && !disabled {
        let critical = resolve_color_role(ColorRole::SystemFillCritical, theme);
        border.bottom = critical;
        border.bottom_stroke_width = px(if focused { 2.0 } else { 1.5 });
        border.flattened = false;
        if theme.mode() == ThemeMode::HighContrast {
            border.top = critical;
        }
    }
    border
}

/// Paints the directional `TextControlElevationBorder` (and optional keyboard focus visual in HC)
/// as a non-interactive overlay canvas covering its parent input shell.
pub(crate) fn text_control_border_overlay(
    border: ElevationBorder,
    radius: Pixels,
) -> impl IntoElement {
    canvas(
        |bounds, _, _| bounds,
        move |bounds, _, window, _| {
            border.paint(bounds, Corners::all(radius), window);
        },
    )
    .absolute()
    .inset_0()
}

/// Wraps an input frame with optional WinUI 3 header (`Body`) and description or validation error
/// (`Caption` in `TextFillSecondary` or `SystemFillCritical`).
pub(crate) fn wrap_field_chrome(
    header: Option<SharedString>,
    description: Option<SharedString>,
    error: Option<SharedString>,
    disabled: bool,
    input_shell: AnyElement,
) -> impl IntoElement {
    let mut column = div().flex().flex_col().gap(px(4.0)).w_full().min_w_0();
    if let Some(header) = header {
        let mut label = TextBlock::body(header);
        if disabled {
            label = label.color(ColorRole::TextFillDisabled);
        }
        column = column.child(label);
    }
    column = column.child(input_shell);
    if let Some(error) = error {
        column = column.child(
            TextBlock::caption(error)
                .color(ColorRole::SystemFillCritical)
                .wrap(true),
        );
    } else if let Some(description) = description {
        column = column.child(TextBlock::caption(description).wrap(true));
    }
    column
}

/// Renders a compact subtle WinUI 3 inline input action button (clear `×`, reveal eye, query search,
/// or compact spin button) with hover/press states and keyboard `FocusVisual`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn inline_icon_button(
    id: impl Into<ElementId>,
    icon: IconName,
    icon_size: Pixels,
    aria_label: SharedString,
    accessibility_id: Option<SharedString>,
    toggled: Option<bool>,
    disabled: bool,
    theme: &WinUiTheme,
    focus_handle: Option<&FocusHandle>,
    window: &Window,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, theme);
    let active_bg = resolve_color_role(ColorRole::SubtleFillTertiary, theme);
    let fg = resolve_color_role(
        if disabled {
            ColorRole::TextFillDisabled
        } else {
            ColorRole::TextFillSecondary
        },
        theme,
    );
    let hover_fg = resolve_color_role(ColorRole::TextFillPrimary, theme);
    let focus_visible = !disabled
        && focus_handle.is_some_and(|h| h.is_focused(window) && window.last_input_was_keyboard());
    let focus_visual = FocusVisual::from_theme(theme);
    let btn_size = px(if theme.layout.metrics().control_height <= 26.0 {
        20.0
    } else {
        24.0
    });

    let mut btn = div()
        .id(id)
        .test_support()
        .relative()
        .role(Role::Button)
        .aria_label(aria_label)
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .size(btn_size)
        .rounded(px(4.0))
        .text_color(fg);

    if let Some(a11y_id) = accessibility_id {
        btn = btn.accessibility_id(a11y_id);
    }
    if let Some(toggled) = toggled {
        btn = btn.aria_toggled(if toggled {
            Toggled::True
        } else {
            Toggled::False
        });
    }
    if let Some(handle) = focus_handle {
        btn = btn.track_focus(handle);
    }

    if !disabled {
        let on_click = Rc::new(on_click);
        let a11y_click = on_click.clone();
        btn = btn
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
            .active(move |s| s.bg(active_bg))
            .on_mouse_down(MouseButton::Left, |_, window, cx| {
                // Keep text input focused when pressing inline buttons like Clear / Peek / Spin.
                window.prevent_default();
                cx.stop_propagation();
            })
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                on_click(window, cx);
            })
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                a11y_click(window, cx);
                window.refresh();
            });
    }

    if focus_visible {
        btn = btn.child(
            canvas(
                |bounds, _, _| bounds,
                move |bounds, _, window, _| {
                    focus_visual.paint(bounds, Corners::all(px(4.0)), window);
                },
            )
            .absolute()
            .inset_0(),
        );
    }

    btn.child(Icon::new(icon).size(icon_size))
        .a11y_disabled(disabled)
}

/// Derives a unique child accessible label from the parent control's label/header.
pub(crate) fn derived_child_label(parent: Option<&SharedString>, action: &str) -> SharedString {
    match parent {
        Some(p) if !p.is_empty() => SharedString::from(format!("{action} {p}")),
        _ => SharedString::from(action.to_owned()),
    }
}

/// Derives a child Windows UIA `AutomationId` from an optional parent `accessibility_id`.
pub(crate) fn derived_child_a11y_id(
    parent: Option<&SharedString>,
    suffix: &str,
) -> Option<SharedString> {
    parent.map(|id| SharedString::from(format!("{id}.{suffix}")))
}
