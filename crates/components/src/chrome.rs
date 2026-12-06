//! Internal Fluent chrome helpers shared by WinUI 3 interactive controls.
#![allow(dead_code)]

use gpui::{
    AnyElement, App, Corners, ElementId, Entity, FocusHandle, Hsla, IntoElement, MouseButton,
    Pixels, Rgba, StatefulInteractiveElement, Styled, Window, canvas, px, transparent_black,
};
use gpui_winui_foundation::{
    ControlColors, CornerRadiusRole, CornerShape, DensityMetrics, Direction, EasingCurve,
    ElevationBorder, FocusVisual, InteractionSource, InteractionState, MaterialSurface,
    MotionDuration, MotionSpec, WinUiTheme, animate, resolve_corners,
};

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

/// Applies WinUI 3 `ButtonPadding` (`11, 5, 11, 6` in Standard density; scaled proportionally
/// in Compact density).
pub(crate) fn apply_button_padding<E: Styled>(element: E, metrics: DensityMetrics) -> E {
    let horizontal = (metrics.padding_horizontal - 1.0).max(4.0);
    let top = (metrics.padding_vertical - 1.0).max(2.0);
    let bottom = metrics.padding_vertical;
    element
        .pl(px(horizontal))
        .pr(px(horizontal))
        .pt(px(top))
        .pb(px(bottom))
}

/// Resolves a WinUI 3 [`CornerRadiusRole`] token into GPUI [`Pixels`].
pub(crate) fn corner_radius(role: CornerRadiusRole) -> Pixels {
    MaterialSurface::corner_radius_pixels(role)
}

/// Resolves `CornerRadiusRole::Control` (`ControlCornerRadius`) from theme geometry tokens.
pub(crate) fn control_radius() -> Pixels {
    corner_radius(CornerRadiusRole::Control)
}

/// Resolves `CornerRadiusRole::Overlay` (`OverlayCornerRadius`) from theme geometry tokens.
#[allow(dead_code)]
pub(crate) fn overlay_radius() -> Pixels {
    corner_radius(CornerRadiusRole::Overlay)
}

/// Resolves `CornerRadiusRole::Pill` from theme geometry tokens.
#[allow(dead_code)]
pub(crate) fn pill_radius() -> Pixels {
    corner_radius(CornerRadiusRole::Pill)
}

/// Resolves uniform GPUI [`Corners<Pixels>`] for a [`CornerRadiusRole`].
pub(crate) fn corners_for_role(role: CornerRadiusRole) -> Corners<Pixels> {
    Corners::all(corner_radius(role))
}

/// Uniform `CornerRadiusRole::Control` corners derived from theme geometry tokens.
pub(crate) fn control_corners() -> Corners<Pixels> {
    corners_for_role(CornerRadiusRole::Control)
}

/// Uniform `CornerRadiusRole::Pill` corners derived from theme geometry tokens.
#[allow(dead_code)]
pub(crate) fn pill_corners() -> Corners<Pixels> {
    corners_for_role(CornerRadiusRole::Pill)
}

/// Resolves a logical [`CornerShape`] into direction-aware physical GPUI [`Corners<Pixels>`].
#[allow(dead_code)]
pub(crate) fn directional_corners(shape: CornerShape, direction: Direction) -> Corners<Pixels> {
    // Pass a large virtual box so logical radii are mirrored without clamping to a small box.
    resolve_corners(shape, 10_000.0, 10_000.0, direction)
}

/// Resolves WinUI 3 `83 ms` (`MotionDuration::Faster`) micro-interaction [`MotionSpec`],
/// collapsing to [`MotionSpec::Instant`] under `theme.motion.reduced_motion`.
pub(crate) fn faster_motion_spec(theme: &WinUiTheme) -> MotionSpec {
    theme
        .motion
        .resolve(MotionDuration::Faster, EasingCurve::FastOutSlowIn)
}

/// Resolves WinUI 3 `167 ms` (`MotionDuration::Fast`) micro-interaction [`MotionSpec`],
/// collapsing to [`MotionSpec::Instant`] under `theme.motion.reduced_motion`.
#[allow(dead_code)]
pub(crate) fn fast_motion_spec(theme: &WinUiTheme) -> MotionSpec {
    theme
        .motion
        .resolve(MotionDuration::Fast, EasingCurve::FastOutSlowIn)
}

/// Premultiplied-alpha sRGB color interpolation preventing dark fringes when blending
/// from or toward transparent WinUI fills (`SubtleFillTransparent`).
pub(crate) fn lerp_hsla(from: Hsla, to: Hsla, t: f32) -> Hsla {
    let t = t.clamp(0.0, 1.0);
    if t <= 0.0 {
        return from;
    }
    if t >= 1.0 {
        return to;
    }
    let a: Rgba = from.into();
    let b: Rgba = to.into();
    let a_out = a.a + (b.a - a.a) * t;
    if a_out <= 1e-5 {
        return transparent_black();
    }
    let inv = 1.0 - t;
    let r = (a.r * a.a * inv + b.r * b.a * t) / a_out;
    let g = (a.g * a.a * inv + b.g * b.a * t) / a_out;
    let bl = (a.b * a.a * inv + b.b * b.a * t) / a_out;
    Rgba {
        r: r.clamp(0.0, 1.0),
        g: g.clamp(0.0, 1.0),
        b: bl.clamp(0.0, 1.0),
        a: a_out.clamp(0.0, 1.0),
    }
    .into()
}

/// Smoothly interpolates two [`ElevationBorder`] values (e.g., resting directional highlight
/// flattening into a pressed uniform stroke over `83 ms`).
pub(crate) fn lerp_elevation_border(
    from: ElevationBorder,
    to: ElevationBorder,
    t: f32,
) -> ElevationBorder {
    let t = t.clamp(0.0, 1.0);
    if t <= 0.0 {
        return from;
    }
    if t >= 1.0 {
        return to;
    }
    let stroke_w = f32::from(from.stroke_width)
        + (f32::from(to.stroke_width) - f32::from(from.stroke_width)) * t;
    let bottom_w = f32::from(from.bottom_stroke_width)
        + (f32::from(to.bottom_stroke_width) - f32::from(from.bottom_stroke_width)) * t;
    ElevationBorder {
        top: lerp_hsla(from.top, to.top, t),
        bottom: lerp_hsla(from.bottom, to.bottom, t),
        stroke_width: px(stroke_w),
        bottom_stroke_width: px(bottom_w),
        flattened: from.flattened && to.flattened,
        role: if t >= 0.5 { to.role } else { from.role },
        top_highlight: if t >= 0.5 {
            to.top_highlight
        } else {
            from.top_highlight
        },
    }
}

/// Smoothly interpolates two [`ControlColors`] palettes.
pub(crate) fn lerp_control_colors(from: ControlColors, to: ControlColors, t: f32) -> ControlColors {
    let t = t.clamp(0.0, 1.0);
    if t <= 0.0 {
        return from;
    }
    if t >= 1.0 {
        return to;
    }
    ControlColors {
        background: lerp_hsla(from.background, to.background, t),
        foreground: lerp_hsla(from.foreground, to.foreground, t),
        secondary_foreground: lerp_hsla(from.secondary_foreground, to.secondary_foreground, t),
        border: lerp_elevation_border(from.border, to.border, t),
    }
}

/// Animates WinUI 3 `83 ms` (`MotionDuration::Faster`) hover and press fill/elevation
/// micro-interactions for an interactive control, settling immediately when `disabled` or
/// `reduced_motion` is active.
#[allow(clippy::too_many_arguments)]
pub(crate) fn animated_control_colors(
    id: &ElementId,
    rest: ControlColors,
    hover: ControlColors,
    press: ControlColors,
    disabled_colors: ControlColors,
    hovered: bool,
    pressed: bool,
    disabled: bool,
    theme: &WinUiTheme,
    window: &mut Window,
    cx: &mut App,
) -> ControlColors {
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
    if disabled {
        return disabled_colors;
    }
    let hovered_colors = lerp_control_colors(rest, hover, hover_t);
    lerp_control_colors(hovered_colors, press, press_t)
}
