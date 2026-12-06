//! WinUI 3 modal and transient overlay controls: [`ContentDialog`], [`Flyout`],
//! [`MenuFlyout`], and [`TeachingTip`].

mod content_dialog;
mod flyout;
mod menu_flyout;
mod teaching_tip;

pub use content_dialog::{ContentDialog, ContentDialogButton};
pub use flyout::{Flyout, FlyoutPlacement};
pub use menu_flyout::{
    MenuFlyout, MenuFlyoutEntry, MenuFlyoutItem, MenuFlyoutSeparator, MenuFlyoutSubItem,
    RadioMenuFlyoutItem, ToggleMenuFlyoutItem,
};
pub use teaching_tip::{TeachingTip, TeachingTipPlacement};

#[cfg(not(feature = "actions"))]
use std::rc::Rc;

#[cfg(not(feature = "actions"))]
use gpui::{
    AccessibleAction, KeyboardClickEvent, ParentElement as _, StatefulInteractiveElement as _, div,
    prelude::FluentBuilder as _, px,
};
use gpui::{
    Anchor, AnyElement, App, ClickEvent, Corners, ElementId, FocusHandle, IntoElement, Pixels,
    SharedString, Styled, Window, canvas,
};
#[cfg(not(feature = "actions"))]
use gpui_base::Button as BaseButton;
use gpui_base::LayoutDirection;
#[cfg(not(feature = "actions"))]
use gpui_winui_foundation::{
    ControlColors, CornerRadiusRole, MaterialSurface, TypeRole, text_style,
};
use gpui_winui_foundation::{
    Direction, FocusVisual, TooltipPlacement, WinUiTheme, logical_anchor,
};

#[cfg(feature = "actions")]
use crate::actions::{Button, ButtonStyle};
#[cfg(not(feature = "actions"))]
use crate::chrome::{
    PointerState, animated_control_colors, attach_pointer_tracking, is_keyboard_focus_visible,
    paint_control_chrome,
};

/// Maps a logical [`FlyoutPlacement`] to the corresponding [`TooltipPlacement`]
/// for [`gpui_winui_foundation::PopupThemeTransition::from_placement`].
pub(crate) const fn flyout_to_tooltip_placement(placement: FlyoutPlacement) -> TooltipPlacement {
    match placement {
        FlyoutPlacement::Top | FlyoutPlacement::TopStart | FlyoutPlacement::TopEnd => {
            TooltipPlacement::Top
        }
        FlyoutPlacement::Bottom | FlyoutPlacement::BottomStart | FlyoutPlacement::BottomEnd => {
            TooltipPlacement::Bottom
        }
        FlyoutPlacement::Start => TooltipPlacement::Start,
        FlyoutPlacement::End => TooltipPlacement::End,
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

/// Returns a non-interactive overlay canvas that paints WinUI 3's two-layer keyboard
/// [`FocusVisual`] outside control bounds whenever `focus_handle` has keyboard focus.
pub(crate) fn focus_visual_overlay(
    focus_handle: FocusHandle,
    corners: Corners<Pixels>,
    focus_visual: FocusVisual,
    disabled: bool,
) -> AnyElement {
    canvas(
        |bounds, _, _| bounds,
        move |bounds, _, window, _| {
            if !disabled && focus_handle.is_focused(window) && window.last_input_was_keyboard() {
                focus_visual.paint(bounds, corners, window);
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

/// Fluent button styling preset used internally by overlay action footers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OverlayButtonStyle {
    Standard,
    Accent,
}

/// Builds a WinUI 3 styled action button for overlay footers and headers, delegating to the
/// animated WinUI [`Button`] (83 ms transitions, press border flattening, two-layer keyboard
/// `FocusVisual`, density sizing, and Windows UIA `AutomationId`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn overlay_button(
    id: ElementId,
    label: SharedString,
    a11y_label: Option<SharedString>,
    a11y_id: Option<SharedString>,
    style: OverlayButtonStyle,
    disabled: bool,
    focus_handle: Option<&FocusHandle>,
    #[allow(unused_variables)] theme: &WinUiTheme,
    window: &mut Window,
    cx: &mut App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let resolved_focus = focus_handle.cloned().unwrap_or_else(|| {
        window
            .use_keyed_state((id.clone(), "winui-overlay-btn-focus"), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone()
    });
    let accessible_name = a11y_label.unwrap_or_else(|| label.clone());

    #[cfg(feature = "actions")]
    {
        let mut btn = Button::new(id)
            .label(label)
            .style_variant(match style {
                OverlayButtonStyle::Standard => ButtonStyle::Standard,
                OverlayButtonStyle::Accent => ButtonStyle::Accent,
            })
            .disabled(disabled)
            .accessibility_label(accessible_name)
            .track_focus(&resolved_focus)
            .on_click(on_click);
        if let Some(a11y_id) = a11y_id {
            btn = btn.accessibility_id(a11y_id);
        }
        btn.into_any_element()
    }

    #[cfg(not(feature = "actions"))]
    {
        let pointer_state = PointerState::use_state(&id, window, cx);
        let (hovered, pressed) = PointerState::snapshot(&pointer_state, disabled, cx);
        let rest = match style {
            OverlayButtonStyle::Standard => ControlColors::standard(theme, false, false, false),
            OverlayButtonStyle::Accent => ControlColors::accent(theme, false, false, false),
        };
        let hover = match style {
            OverlayButtonStyle::Standard => ControlColors::standard(theme, true, false, false),
            OverlayButtonStyle::Accent => ControlColors::accent(theme, true, false, false),
        };
        let press = match style {
            OverlayButtonStyle::Standard => ControlColors::standard(theme, true, true, false),
            OverlayButtonStyle::Accent => ControlColors::accent(theme, true, true, false),
        };
        let disabled_colors = match style {
            OverlayButtonStyle::Standard => ControlColors::standard(theme, false, false, true),
            OverlayButtonStyle::Accent => ControlColors::accent(theme, false, false, true),
        };
        let colors = animated_control_colors(
            &id,
            rest,
            hover,
            press,
            disabled_colors,
            hovered,
            pressed,
            disabled,
            theme,
            window,
            cx,
        );
        let metrics = theme.layout.metrics();
        let radius = MaterialSurface::corner_radius_pixels(CornerRadiusRole::Control);
        let corners = Corners::all(radius);
        let show_focus = is_keyboard_focus_visible(&resolved_focus, disabled, window);
        let focus_visual = show_focus.then(|| FocusVisual::from_theme(theme));

        let on_click = Rc::new(on_click);
        let a11y_click = on_click.clone();
        let mut btn = BaseButton::new(id)
            .disabled(disabled)
            .track_focus(&resolved_focus)
            .accessibility_label(accessible_name)
            .relative()
            .h(px(metrics.control_height))
            .px(px(metrics.padding_horizontal))
            .rounded(radius)
            .bg(colors.background)
            .text_color(colors.foreground)
            .when(!disabled, |this| {
                this.on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    let ev = ClickEvent::Keyboard(KeyboardClickEvent::default());
                    a11y_click(&ev, window, cx);
                    window.refresh();
                })
            })
            .on_click(move |ev, window, cx| on_click(ev, window, cx))
            .child(text_style(div(), TypeRole::Body, window, cx).child(label))
            .child(paint_control_chrome(
                Some(colors.border),
                corners,
                focus_visual,
            ));
        btn = attach_pointer_tracking(btn, pointer_state, disabled);

        if let Some(a11y_id) = a11y_id {
            btn = btn.accessibility_id(a11y_id);
        }

        btn.into_any_element()
    }
}
