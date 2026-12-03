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

use std::rc::Rc;

use gpui::{
    AccessibleAction, Anchor, AnyElement, App, ClickEvent, Corners, ElementId, FocusHandle,
    InteractiveElement as _, IntoElement, KeyboardClickEvent, ParentElement as _, Pixels,
    SharedString, StatefulInteractiveElement as _, Styled, Window, canvas, div,
    prelude::FluentBuilder as _, px,
};
use gpui_base::{Button as BaseButton, LayoutDirection};
use gpui_winui_foundation::{
    ControlColors, CornerRadiusRole, Direction, ElevationBorder, FocusVisual, MaterialSurface,
    TooltipPlacement, TypeRole, WinUiTheme, logical_anchor, text_style,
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

/// Returns a non-interactive overlay canvas painting a WinUI 3 directional [`ElevationBorder`].
pub(crate) fn elevation_border_overlay(
    border: ElevationBorder,
    corners: Corners<Pixels>,
) -> AnyElement {
    canvas(
        |bounds, _, _| bounds,
        move |bounds, _, window, _| {
            border.paint(bounds, corners, window);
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

/// Builds a WinUI 3 styled action button backed by `gpui_base::Button` for overlay footers
/// and headers, complete with directional elevation border, two-layer keyboard `FocusVisual`,
/// density sizing, and Windows UIA `AutomationId`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn overlay_button(
    id: ElementId,
    label: SharedString,
    a11y_label: Option<SharedString>,
    a11y_id: Option<SharedString>,
    style: OverlayButtonStyle,
    disabled: bool,
    focus_handle: Option<&FocusHandle>,
    theme: &WinUiTheme,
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
    let rest = match style {
        OverlayButtonStyle::Standard => ControlColors::standard(theme, false, false, disabled),
        OverlayButtonStyle::Accent => ControlColors::accent(theme, false, false, disabled),
    };
    let hover = match style {
        OverlayButtonStyle::Standard => ControlColors::standard(theme, true, false, disabled),
        OverlayButtonStyle::Accent => ControlColors::accent(theme, true, false, disabled),
    };
    let pressed = match style {
        OverlayButtonStyle::Standard => ControlColors::standard(theme, false, true, disabled),
        OverlayButtonStyle::Accent => ControlColors::accent(theme, false, true, disabled),
    };
    let metrics = theme.layout.metrics();
    let radius = MaterialSurface::corner_radius_pixels(CornerRadiusRole::Control);
    let corners = Corners::all(radius);
    let focus_visual = FocusVisual::from_theme(theme);
    let accessible_name = a11y_label.unwrap_or_else(|| label.clone());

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
        .bg(rest.background)
        .text_color(rest.foreground)
        .when(!disabled, |this| {
            this.cursor_pointer()
                .hover(move |s| s.bg(hover.background).text_color(hover.foreground))
                .active(move |s| s.bg(pressed.background).text_color(pressed.foreground))
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    let ev = ClickEvent::Keyboard(KeyboardClickEvent::default());
                    a11y_click(&ev, window, cx);
                    window.refresh();
                })
        })
        .on_click(move |ev, window, cx| on_click(ev, window, cx))
        .child(text_style(div(), TypeRole::Body, window, cx).child(label))
        .child(elevation_border_overlay(rest.border, corners))
        .child(focus_visual_overlay(
            resolved_focus,
            corners,
            focus_visual,
            disabled,
        ));

    if let Some(a11y_id) = a11y_id {
        btn = btn.accessibility_id(a11y_id);
    }

    btn.into_any_element()
}
