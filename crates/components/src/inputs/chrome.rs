use std::rc::Rc;

use gpui::{
    AccessibleAction, Anchor, AnyElement, App, Corners, ElementId, Entity, FocusHandle, Hsla,
    InteractiveElement, IntoElement, MouseButton, ParentElement, Pixels, Role, SharedString,
    StatefulInteractiveElement, Styled, Toggled, Window, canvas, div, px,
};
use gpui_base::{LayoutDirection, TestSupportExt as _};
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, CornerRadiusRole, CornerShape, Density, Direction,
    EasingCurve, ElevationBorder, ElevationBorderRole, FocusVisual, MaterialSurface,
    MotionDuration, MotionSpec, ThemeMode, WinUiTheme, animate, animate_with_status,
    logical_anchor, resolve_color_role,
};
use gpui_winui_icons::IconName;

use crate::{
    chrome::{PointerState, faster_motion_spec, lerp_hsla},
    display::{Icon, TextBlock},
};

/// Resolves the WinUI 3 `ControlCornerRadius` (`4 epx`) from [`CornerRadiusRole::Control`].
pub(crate) fn input_corner_radius() -> Pixels {
    MaterialSurface::corner_radius_pixels(CornerRadiusRole::Control)
}

/// Resolves a concentric nested corner radius inset from [`CornerRadiusRole::Control`].
pub(crate) fn nested_input_corner_radius(inset: f32) -> Pixels {
    match CornerRadiusRole::Control.nested(inset) {
        CornerShape::Radii([r, _, _, _]) => px(r),
        CornerShape::Full => MaterialSurface::corner_radius_pixels(CornerRadiusRole::Pill),
    }
}

/// Applies logical `TextControlThemePadding` (`10, 5, 6, 6` in Standard density, mirrored in RTL)
/// to an editable WinUI 3 input shell.
pub(crate) fn apply_input_shell_padding<E: Styled>(
    element: E,
    theme: &WinUiTheme,
    is_multiline: bool,
) -> E {
    let metrics = theme.layout.metrics();
    let (start, top, end, bottom) = match theme.layout.density {
        Density::Compact => (
            px(metrics.input_padding_horizontal),
            px(if is_multiline {
                metrics.padding_vertical
            } else {
                metrics.input_padding_vertical
            }),
            px(metrics.input_padding_horizontal),
            px(if is_multiline {
                metrics.padding_vertical
            } else {
                metrics.input_padding_vertical
            }),
        ),
        Density::Standard => (
            px(10.0),
            px(if is_multiline { 6.0 } else { 5.0 }),
            px(6.0),
            px(6.0),
        ),
    };
    let (left, right) = match theme.layout.direction {
        Direction::Ltr => (start, end),
        Direction::Rtl => (end, start),
    };
    element.pl(left).pt(top).pr(right).pb(bottom)
}

/// Resolves minimum height for single-line or multi-line WinUI 3 inputs from `theme.layout`.
pub(crate) fn input_min_height(theme: &WinUiTheme, is_multiline: bool) -> Pixels {
    let metrics = theme.layout.metrics();
    if is_multiline {
        px(metrics.control_height * 2.5)
    } else {
        px(metrics.control_height)
    }
}

/// Resolves minimum width for WinUI 3 inputs from `theme.layout` (`TextControlThemeMinWidth`).
pub(crate) fn input_min_width(theme: &WinUiTheme) -> Pixels {
    px(theme.layout.metrics().control_min_width)
}

/// Resolves the inline icon button square size for Standard (`24 epx`) vs Compact (`20 epx`) density.
pub(crate) fn inline_button_size(theme: &WinUiTheme) -> Pixels {
    match theme.layout.density {
        Density::Compact => px(20.0),
        Density::Standard => px(24.0),
    }
}

/// Resolves the horizontal slot gap inside WinUI 3 input shells for Standard vs Compact density.
pub(crate) fn input_slot_gap(theme: &WinUiTheme) -> Pixels {
    match theme.layout.density {
        Density::Compact => px(4.0),
        Density::Standard => px(6.0),
    }
}

/// Configures a horizontal flex row honoring `theme.layout.direction` (including local `ThemeScope` RTL).
pub(crate) fn apply_logical_row<E: Styled>(element: E, direction: Direction) -> E {
    match direction {
        Direction::Ltr => element.flex().flex_row(),
        Direction::Rtl => element.flex().flex_row_reverse(),
    }
}

/// Resolves a logical GPUI [`Anchor`] against `theme`'s local direction while avoiding
/// double-mirroring with `gpui_base::Popup` (which already mirrors against `LayoutDirection::global`).
pub(crate) fn resolve_popup_anchor(anchor: Anchor, theme: &WinUiTheme, cx: &App) -> Anchor {
    let global_rtl = LayoutDirection::global(cx).is_rtl();
    let local_rtl = theme.layout.direction == Direction::Rtl;
    if global_rtl == local_rtl {
        anchor
    } else {
        logical_anchor(anchor, Direction::Rtl)
    }
}

/// Attaches hover tracking for an input shell without interfering with mouse-down focus handlers.
pub(crate) fn attach_hover_tracking<E: StatefulInteractiveElement>(
    element: E,
    state: Entity<PointerState>,
    disabled: bool,
) -> E {
    if disabled {
        return element;
    }
    element.on_hover(move |hovered, window, cx| {
        let changed = state.update(cx, |s, _| {
            let changed = s.hovered != *hovered;
            s.hovered = *hovered;
            changed
        });
        if changed {
            window.refresh();
        }
    })
}

/// Animates WinUI 3 `83 ms` (`MotionDuration::Faster`) hover and focus fill transitions for
/// text input shells (`TextBox`, `PasswordBox`, `NumberBox`, `AutoSuggestBox`).
pub(crate) fn animated_input_surface_fill(
    id: &ElementId,
    theme: &WinUiTheme,
    hovered: bool,
    focused: bool,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> Hsla {
    let spec = if disabled {
        MotionSpec::Instant
    } else {
        faster_motion_spec(theme)
    };
    let hover_t = animate(
        ElementId::NamedChild(id.clone().into(), "input-hover-mix".into()),
        if !disabled && hovered && !focused {
            1.0
        } else {
            0.0
        },
        spec,
        window,
        cx,
    );
    let focus_t = animate(
        ElementId::NamedChild(id.clone().into(), "input-focus-mix".into()),
        if !disabled && focused { 1.0 } else { 0.0 },
        spec,
        window,
        cx,
    );
    if disabled {
        return resolve_color_role(ColorRole::ControlFillDisabled, theme);
    }
    let rest = resolve_color_role(ColorRole::ControlFillDefault, theme);
    let hover = resolve_color_role(ColorRole::ControlFillSecondary, theme);
    let active = resolve_color_role(ColorRole::ControlFillInputActive, theme);
    lerp_hsla(lerp_hsla(rest, hover, hover_t), active, focus_t)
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
            border.flattened = true;
        }
    }
    border
}

/// Samples the WinUI 3 focus bottom accent underline transition progress (`0.0..=1.0`).
///
/// - Focusing animates over `167 ms` (`MotionDuration::Fast`, `EasingCurve::FastOutSlowIn`).
/// - Blurring animates over `83 ms` (`MotionDuration::Faster`, `EasingCurve::SlowOutFastIn`).
/// - Disabled inputs and reduced motion (`theme.motion.reduced_motion` or `cx.reduce_motion()`)
///   settle immediately with zero animation frames.
pub(crate) fn sample_focus_underline_progress(
    id: &ElementId,
    focused: bool,
    disabled: bool,
    theme: &WinUiTheme,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let active = focused && !disabled;
    let target = if active { 1.0 } else { 0.0 };
    let spec = if disabled {
        MotionSpec::Instant
    } else if active {
        theme
            .motion
            .resolve(MotionDuration::Fast, EasingCurve::FastOutSlowIn)
    } else {
        theme
            .motion
            .resolve(MotionDuration::Faster, EasingCurve::SlowOutFastIn)
    };
    animate_with_status((id.clone(), "focus-underline"), target, spec, window, cx)
        .value
        .clamp(0.0, 1.0)
}

/// Interpolates the WinUI 3 `TextControlElevationBorder` between its resting (`1 epx`
/// `ControlStrongStrokeDefault`) and focused (`2 epx` `AccentFillDefault` / `SystemFillCritical`)
/// states using `focus_progress` in `0.0..=1.0`.
pub(crate) fn animated_text_control_border(
    id: &ElementId,
    theme: &WinUiTheme,
    focused: bool,
    disabled: bool,
    has_error: bool,
    window: &mut Window,
    cx: &mut App,
) -> ElevationBorder {
    let progress = sample_focus_underline_progress(id, focused, disabled, theme, window, cx);
    interpolate_text_control_border(theme, progress, disabled, has_error)
}

fn interpolate_text_control_border(
    theme: &WinUiTheme,
    focus_progress: f32,
    disabled: bool,
    has_error: bool,
) -> ElevationBorder {
    if disabled {
        return text_control_border(theme, false, true, false);
    }
    let t = focus_progress.clamp(0.0, 1.0);
    let rest = text_control_border(theme, false, false, has_error);
    if t <= 1e-4 {
        return rest;
    }
    let focused = text_control_border(theme, true, false, has_error);
    if t >= 1.0 - 1e-4 {
        return focused;
    }
    let lerp_px = |a: Pixels, b: Pixels| px(f32::from(a) + (f32::from(b) - f32::from(a)) * t);
    ElevationBorder {
        top: lerp_hsla(rest.top, focused.top, t),
        bottom: lerp_hsla(rest.bottom, focused.bottom, t),
        stroke_width: lerp_px(rest.stroke_width, focused.stroke_width),
        bottom_stroke_width: lerp_px(rest.bottom_stroke_width, focused.bottom_stroke_width),
        flattened: theme.mode() == ThemeMode::HighContrast,
        role: Some(ElevationBorderRole::TextControlFocused),
        top_highlight: false,
    }
}

/// Paints the directional `TextControlElevationBorder` as a non-interactive overlay canvas
/// covering its parent input shell.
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
    theme: &WinUiTheme,
    input_shell: AnyElement,
) -> impl IntoElement + use<> {
    let field_gap = match theme.layout.density {
        Density::Compact => px(2.0),
        Density::Standard => px(4.0),
    };
    let mut column = div().flex().flex_col().gap(field_gap).w_full().min_w_0();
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

/// Renders a compact subtle WinUI 3 inline input action button (clear `×`, query search,
/// or inline spin button) with `83 ms` hover/press transitions, Arrow cursor, theme corner radius,
/// and keyboard `FocusVisual`.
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
    window: &mut Window,
    cx: &mut App,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let id = id.into();
    let pointer_state = PointerState::use_state(&id, window, cx);
    let (hovered, pressed) = PointerState::snapshot(&pointer_state, disabled, cx);
    let spec = if disabled {
        MotionSpec::Instant
    } else {
        faster_motion_spec(theme)
    };
    let hover_t = animate(
        ElementId::NamedChild(id.clone().into(), "hover-mix".into()),
        if !disabled && (hovered || pressed) {
            1.0
        } else {
            0.0
        },
        spec,
        window,
        cx,
    );
    let press_t = animate(
        ElementId::NamedChild(id.clone().into(), "press-mix".into()),
        if !disabled && pressed { 1.0 } else { 0.0 },
        spec,
        window,
        cx,
    );

    let (bg, fg) = if disabled {
        (
            resolve_color_role(ColorRole::SubtleFillDisabled, theme),
            resolve_color_role(ColorRole::TextFillDisabled, theme),
        )
    } else {
        let rest_bg = resolve_color_role(ColorRole::SubtleFillTransparent, theme);
        let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, theme);
        let active_bg = resolve_color_role(ColorRole::SubtleFillTertiary, theme);
        let rest_fg = resolve_color_role(ColorRole::TextFillSecondary, theme);
        let press_fg = resolve_color_role(ColorRole::TextFillTertiary, theme);
        (
            lerp_hsla(lerp_hsla(rest_bg, hover_bg, hover_t), active_bg, press_t),
            lerp_hsla(rest_fg, press_fg, press_t),
        )
    };
    let focus_visible = !disabled
        && focus_handle.is_some_and(|h| h.is_focused(window) && window.last_input_was_keyboard());
    let focus_visual = FocusVisual::from_theme(theme);
    let btn_size = inline_button_size(theme);
    let radius = input_corner_radius();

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
        .rounded(radius)
        .bg(bg)
        .text_color(fg)
        .cursor(gpui::CursorStyle::Arrow);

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
        let hover_state = pointer_state.clone();
        let down_state = pointer_state.clone();
        let up_state = pointer_state.clone();
        let up_out_state = pointer_state;
        btn = btn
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
                // Keep text input focused when pressing inline buttons like Clear / Search / Spin.
                window.prevent_default();
                cx.stop_propagation();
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
                    focus_visual.paint(bounds, Corners::all(radius), window);
                },
            )
            .absolute()
            .inset_0(),
        );
    }

    btn.child(Icon::new(icon).size(icon_size).color(fg))
        .a11y_disabled(disabled)
}

/// Derives a unique child accessible label from the parent control's explicit label/header,
/// avoiding duplicate prefixes such as `"Search Search ..."` when the parent label already
/// equals or begins with `action`.
pub(crate) fn derived_child_label(parent: Option<&SharedString>, action: &str) -> SharedString {
    let action_trimmed = action.trim();
    match parent.map(|p| p.trim()).filter(|p| !p.is_empty()) {
        Some(trimmed) => {
            if trimmed.eq_ignore_ascii_case(action_trimmed) {
                return SharedString::from(trimmed.to_owned());
            }
            if !action_trimmed.is_empty()
                && trimmed.len() > action_trimmed.len()
                && trimmed.is_char_boundary(action_trimmed.len())
                && trimmed[..action_trimmed.len()].eq_ignore_ascii_case(action_trimmed)
                && trimmed[action_trimmed.len()..].starts_with(char::is_whitespace)
            {
                return SharedString::from(trimmed.to_owned());
            }
            SharedString::from(format!("{action} {trimmed}"))
        }
        None => SharedString::from(action.to_owned()),
    }
}

/// Derives a child Windows UIA `AutomationId` from an optional parent `accessibility_id`.
pub(crate) fn derived_child_a11y_id(
    parent: Option<&SharedString>,
    suffix: &str,
) -> Option<SharedString> {
    parent.map(|id| SharedString::from(format!("{id}.{suffix}")))
}
