//! Internal Fluent visual, animated chrome, RTL layout, and accessibility helpers shared across
//! optional families.
#![allow(dead_code)]

use std::cell::RefCell;

use gpui::{
    AnyElement, App, Corners, ElementId, Entity, Font, FontFallbacks, Hsla, IntoElement,
    MouseButton, ParentElement, Pixels, Rgba, Role, SharedString, StatefulInteractiveElement,
    Styled, Transformation, Window, canvas, div, px, size, svg, transparent_black,
};
#[cfg(feature = "collections")]
use gpui_winui_components::display::Icon;
use gpui_winui_foundation::{
    ColorRole, ControlColors, Direction, EasingCurve, ElevationBorder, FocusVisual,
    MaterialSurface, MotionDuration, MotionSpec, ThemeMode, WinUiTheme, animate,
    apply_control_a11y, font_cache_revision, resolve_color_role,
};
use gpui_winui_icons::{IconName, SegoeGlyph};

/// Keyed pointer state tracked per interactive control instance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PointerState {
    pub(crate) hovered: bool,
    pub(crate) pressed: bool,
}

impl PointerState {
    pub(crate) fn use_state(id: &ElementId, window: &mut Window, cx: &mut App) -> Entity<Self> {
        window.use_keyed_state((id.clone(), "winui-extras-pointer-state"), cx, |_, _| {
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
    pub(crate) fn set_hovered(
        entity: &Entity<Self>,
        hovered: bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        let changed = entity.update(cx, |s, _| {
            let changed = s.hovered != hovered || (!hovered && s.pressed);
            s.hovered = hovered;
            if !hovered {
                s.pressed = false;
            }
            changed
        });
        if changed {
            window.refresh();
        }
    }
}

/// Attaches left-button press tracking (without `on_hover`) for elements that manage their own
/// `on_hover` listener and call [`PointerState::set_hovered`].
pub(crate) fn attach_press_tracking<E: StatefulInteractiveElement>(
    element: E,
    state: Entity<PointerState>,
    disabled: bool,
) -> E {
    if disabled {
        return element;
    }
    let down_state = state.clone();
    let up_state = state.clone();
    let up_out_state = state;
    element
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
    attach_press_tracking(element, state, false).on_hover(move |hovered, window, cx| {
        PointerState::set_hovered(&hover_state, *hovered, window, cx);
    })
}

/// Resolves WinUI 3 `83 ms` (`MotionDuration::Faster`) micro-interaction [`MotionSpec`],
/// collapsing to [`MotionSpec::Instant`] under `theme.motion.reduced_motion`.
pub(crate) fn faster_motion_spec(theme: &WinUiTheme) -> MotionSpec {
    theme
        .motion
        .resolve(MotionDuration::Faster, EasingCurve::FastOutSlowIn)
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

/// Animates normalized `(hover_t, press_t)` progress values over WinUI 3's `83 ms`
/// (`MotionDuration::Faster`) micro-interaction timing.
pub(crate) fn animated_hover_press_t(
    id: &ElementId,
    hovered: bool,
    pressed: bool,
    disabled: bool,
    theme: &WinUiTheme,
    window: &mut Window,
    cx: &mut App,
) -> (f32, f32) {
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
    (hover_t, press_t)
}

/// Animates a single [`Hsla`] fill across rest, hover, and pressed states over `83 ms`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn animated_hsla(
    id: &ElementId,
    rest: Hsla,
    hover: Hsla,
    press: Hsla,
    disabled_color: Hsla,
    hovered: bool,
    pressed: bool,
    disabled: bool,
    theme: &WinUiTheme,
    window: &mut Window,
    cx: &mut App,
) -> Hsla {
    let (hover_t, press_t) =
        animated_hover_press_t(id, hovered, pressed, disabled, theme, window, cx);
    if disabled {
        return disabled_color;
    }
    let hovered_color = lerp_hsla(rest, hover, hover_t);
    lerp_hsla(hovered_color, press, press_t)
}

/// Animates a `(background, foreground)` color pair across rest, hover, and pressed states over
/// `83 ms`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn animated_bg_fg(
    id: &ElementId,
    rest: (Hsla, Hsla),
    hover: (Hsla, Hsla),
    press: (Hsla, Hsla),
    disabled_pair: (Hsla, Hsla),
    hovered: bool,
    pressed: bool,
    disabled: bool,
    theme: &WinUiTheme,
    window: &mut Window,
    cx: &mut App,
) -> (Hsla, Hsla) {
    let (hover_t, press_t) =
        animated_hover_press_t(id, hovered, pressed, disabled, theme, window, cx);
    if disabled {
        return disabled_pair;
    }
    let bg = lerp_hsla(lerp_hsla(rest.0, hover.0, hover_t), press.0, press_t);
    let fg = lerp_hsla(lerp_hsla(rest.1, hover.1, hover_t), press.1, press_t);
    (bg, fg)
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
    let (hover_t, press_t) =
        animated_hover_press_t(id, hovered, pressed, disabled, theme, window, cx);
    if disabled {
        return disabled_colors;
    }
    let hovered_colors = lerp_control_colors(rest, hover, hover_t);
    lerp_control_colors(hovered_colors, press, press_t)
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

/// Returns the installed Windows symbol font family (`Segoe Fluent Icons` preferred, then
/// `Segoe MDL2 Assets`), cached against `font_cache_revision`.
pub(crate) fn resolve_segoe_symbol_font(cx: &App) -> Option<&'static str> {
    thread_local! {
        static CACHE: RefCell<Option<(u64, Option<&'static str>)>> = const { RefCell::new(None) };
    }
    let rev = font_cache_revision(cx);
    CACHE.with(|slot| {
        if let Some((cached_rev, family)) = *slot.borrow()
            && cached_rev == rev
        {
            return family;
        }
        let mut has_fluent = false;
        let mut has_mdl2 = false;
        for name in cx.text_system().all_font_names() {
            if name.eq_ignore_ascii_case(SegoeGlyph::FONT_FAMILY) {
                has_fluent = true;
                break;
            }
            if name.eq_ignore_ascii_case(SegoeGlyph::FALLBACK_FONT_FAMILY) {
                has_mdl2 = true;
            }
        }
        let resolved = if has_fluent {
            Some(SegoeGlyph::FONT_FAMILY)
        } else if has_mdl2 {
            Some(SegoeGlyph::FALLBACK_FONT_FAMILY)
        } else {
            None
        };
        *slot.borrow_mut() = Some((rev, resolved));
        resolved
    })
}

/// Renders a WinUI 3 chrome glyph using native `Segoe Fluent Icons` (or `Segoe MDL2 Assets`)
/// when installed on the host OS, falling back automatically to the embedded Fluent SVG.
pub(crate) fn render_chrome_glyph(
    glyph: char,
    fallback_icon: IconName,
    glyph_size: Pixels,
    color: Hsla,
    direction: Direction,
    cx: &App,
) -> AnyElement {
    let should_mirror = direction == Direction::Rtl
        && (SegoeGlyph::mirrored_rtl(glyph).is_some() || fallback_icon.default_mirror_in_rtl());

    if let Some(family) = resolve_segoe_symbol_font(cx) {
        let resolved_char = if should_mirror {
            SegoeGlyph::mirrored_rtl(glyph)
        } else {
            Some(glyph)
        };
        if let Some(ch) = resolved_char {
            let font = Font {
                family: SharedString::from(family),
                features: Default::default(),
                fallbacks: Some(FontFallbacks::from_fonts(vec![
                    SegoeGlyph::FALLBACK_FONT_FAMILY.to_owned(),
                ])),
                weight: Default::default(),
                style: Default::default(),
            };
            return div()
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .size(glyph_size)
                .font(font)
                .text_size(glyph_size)
                .line_height(glyph_size)
                .text_color(color)
                .child(SharedString::from(ch.to_string()))
                .into_any_element();
        }
    }

    let mut graphic = svg()
        .data(fallback_icon.svg_bytes(false))
        .size(glyph_size)
        .flex_shrink_0()
        .text_color(color);
    if should_mirror {
        graphic = graphic.with_transformation(Transformation::scale(size(-1.0, 1.0)));
    }
    graphic.into_any_element()
}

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
    Some(paint_control_chrome(
        None,
        Corners::all(radius),
        Some(FocusVisual::from_theme(theme)),
    ))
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
#[cfg(feature = "collections")]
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
