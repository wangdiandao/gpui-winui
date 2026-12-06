use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyElement, App, ElementId, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, StyleRefinement, Styled, Toggled, Window, canvas, div, px,
};
use gpui_base::{StyledExt as _, TestSupportExt as _};
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, CornerRadiusRole, ElevationBorder, ElevationBorderRole,
    ElevationLevel, FocusVisual, MaterialSurface, MotionSpec, animate, current_winui_theme,
    elevation_shadows, resolve_color_role, resolve_corners,
};

use crate::chrome::{
    PointerState, attach_pointer_tracking, faster_motion_spec, lerp_elevation_border, lerp_hsla,
};

type CardClickHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// WinUI 3 Card container (`CardBackgroundFillDefault` + `CardStrokeDefault`), static or clickable.
///
/// Use [`Card::new`] for static grouping surfaces, or [`Card::interactive`] / `.on_click(...)`
/// for interactive cards with WinUI hover/pressed fills, directional `ControlElevationBorder`,
/// selected accent styling, and two-layer keyboard [`FocusVisual`].
#[derive(IntoElement)]
pub struct Card {
    id: Option<ElementId>,
    style: StyleRefinement,
    elevation: Option<ElevationLevel>,
    corner_radius: CornerRadiusRole,
    padding: Option<Pixels>,
    solid: bool,
    selected: Option<bool>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
    on_click: Option<CardClickHandler>,
    children: Vec<AnyElement>,
}

impl Card {
    /// Default WinUI 3 corner radius role shared with [`MaterialSurface::card`] (`OverlayCornerRadius`, `8 epx`).
    pub const DEFAULT_CORNER_RADIUS: CornerRadiusRole = MaterialSurface::CARD_CORNER_RADIUS;

    /// Creates a static WinUI 3 [`Card`] (`OverlayCornerRadius` `8 epx`, `CardStrokeDefault`).
    pub fn new() -> Self {
        Self {
            id: None,
            style: StyleRefinement::default(),
            elevation: None,
            corner_radius: Self::DEFAULT_CORNER_RADIUS,
            padding: Some(px(16.0)),
            solid: false,
            selected: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            focus_handle: None,
            on_click: None,
            children: Vec::new(),
        }
    }

    /// Creates an identifiable/interactive [`Card`] with a stable [`ElementId`].
    pub fn interactive(id: impl Into<ElementId>) -> Self {
        Self {
            id: Some(id.into()),
            ..Self::new()
        }
    }

    /// Sets the card's elevation shadow tier (for example, [`ElevationLevel::Card`]).
    pub fn elevation(mut self, level: ElevationLevel) -> Self {
        self.elevation = Some(level);
        self
    }

    /// Overrides the [`CornerRadiusRole`] (defaults to [`Self::DEFAULT_CORNER_RADIUS`], `OverlayCornerRadius` `8 epx`).
    pub fn corner_radius(mut self, role: CornerRadiusRole) -> Self {
        self.corner_radius = role;
        self
    }

    /// Uses opaque WinUI 3 solid card chrome (`CardBackgroundFillDefaultSolid` + `CardStrokeDefaultSolid`)
    /// when `solid` is `true`.
    pub fn solid(mut self, solid: bool) -> Self {
        self.solid = solid;
        self
    }

    /// Sets uniform internal padding (defaults to `16 epx`).
    pub fn padding(mut self, padding: impl Into<Pixels>) -> Self {
        self.padding = Some(padding.into());
        self
    }

    /// Marks an interactive card as selectable and sets its selected state
    /// (`aria_selected` + `aria_toggled` + accent border highlight).
    ///
    /// Omit this method on action/navigation cards so they expose standard `Role::Button`
    /// (`InvokePattern`) semantics without toggle state.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    /// Disables pointer and keyboard activation on clickable cards.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the accessible name exposed to Windows UIA / AccessKit.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` exposed via AccessKit `author_id`.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Associates a caller-owned [`FocusHandle`] with this card.
    pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.focus_handle = Some(handle.clone());
        self
    }

    /// Handles click and keyboard (`Enter`/`Space`) activation.
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl Default for Card {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for Card {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Card {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Card {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let radius = MaterialSurface::corner_radius_pixels(self.corner_radius);
        let corner_shape = self.corner_radius.shape();
        let direction = theme.layout.direction;
        let fg = resolve_color_role(
            if self.disabled {
                ColorRole::TextFillDisabled
            } else {
                ColorRole::TextFillPrimary
            },
            &theme,
        );
        let is_selected = self.selected.unwrap_or(false);
        let bg = resolve_color_role(
            if self.disabled {
                ColorRole::ControlFillDisabled
            } else if is_selected {
                ColorRole::CardBackgroundFillSecondary
            } else if self.solid {
                ColorRole::CardBackgroundFillDefaultSolid
            } else {
                ColorRole::CardBackgroundFillDefault
            },
            &theme,
        );
        let stroke = resolve_color_role(
            if is_selected && !self.disabled {
                ColorRole::AccentFillDefault
            } else if self.solid {
                ColorRole::CardStrokeDefaultSolid
            } else {
                ColorRole::CardStrokeDefault
            },
            &theme,
        );

        let is_clickable = self.on_click.is_some();
        let Some(id) = self.id else {
            let mut el = div()
                .relative()
                .bg(bg)
                .text_color(fg)
                .border_1()
                .border_color(stroke)
                .rounded(radius);
            if let Some(level) = self.elevation {
                el = el.shadow(elevation_shadows(level, theme.mode()));
            }
            if let Some(padding) = self.padding {
                el = el.p(padding);
            }
            return el
                .children(self.children)
                .refine_style(&self.style)
                .into_any_element();
        };

        let focus_handle = self.focus_handle.unwrap_or_else(|| {
            window
                .use_keyed_state((id.clone(), "winui-card-focus"), cx, |_, cx| {
                    cx.focus_handle()
                })
                .read(cx)
                .clone()
        });
        let focus_visible = !self.disabled
            && is_clickable
            && focus_handle.is_focused(window)
            && window.last_input_was_keyboard();
        let pointer_state = PointerState::use_state(&id, window, cx);
        let (hovered, pressed) =
            PointerState::snapshot(&pointer_state, self.disabled || !is_clickable, cx);
        let motion_spec = if self.disabled || !is_clickable {
            MotionSpec::Instant
        } else {
            faster_motion_spec(&theme)
        };
        let hover_t = animate(
            ElementId::NamedChild(id.clone().into(), "hover-mix".into()),
            if is_clickable && !self.disabled && (hovered || pressed) {
                1.0
            } else {
                0.0
            },
            motion_spec,
            window,
            cx,
        );
        let press_t = animate(
            ElementId::NamedChild(id.clone().into(), "press-mix".into()),
            if is_clickable && !self.disabled && pressed {
                1.0
            } else {
                0.0
            },
            motion_spec,
            window,
            cx,
        );
        let hover_bg = resolve_color_role(ColorRole::CardBackgroundFillSecondary, &theme);
        let active_bg = resolve_color_role(ColorRole::ControlFillTertiary, &theme);
        let animated_bg = if is_clickable && !self.disabled {
            lerp_hsla(lerp_hsla(bg, hover_bg, hover_t), active_bg, press_t)
        } else {
            bg
        };
        let rest_elev_border =
            ElevationBorder::resolve(ElevationBorderRole::Control, &theme, self.disabled);
        let pressed_elev_border =
            ElevationBorder::resolve(ElevationBorderRole::Control, &theme, true);
        let elev_border = lerp_elevation_border(rest_elev_border, pressed_elev_border, press_t);
        let focus_visual = FocusVisual::from_theme(&theme);

        let mut el = div()
            .id(id)
            .test_support()
            .relative()
            .bg(animated_bg)
            .text_color(fg)
            .rounded(radius);

        if is_selected {
            el = el.border_2().border_color(stroke);
        } else if !is_clickable {
            el = el.border_1().border_color(stroke);
        }

        if let Some(level) = self.elevation {
            el = el.shadow(elevation_shadows(level, theme.mode()));
        }
        if let Some(padding) = self.padding {
            el = el.p(padding);
        }

        if is_clickable {
            el = el.role(Role::Button);
            if let Some(sel) = self.selected {
                el = el.aria_selected(sel).aria_toggled(if sel {
                    Toggled::True
                } else {
                    Toggled::False
                });
            }
            if !self.disabled {
                el = el.track_focus(&focus_handle);
            }
        }
        if let Some(label) = self.accessibility_label {
            el = el.aria_label(label);
        }
        if let Some(a11y_id) = self.accessibility_id {
            el = el.accessibility_id(a11y_id);
        }

        if let Some(on_click) = self.on_click
            && !self.disabled
        {
            let on_key = on_click.clone();
            let on_a11y = on_click.clone();
            el = attach_pointer_tracking(el, pointer_state, false)
                .on_click(move |_, window, cx| {
                    on_click(window, cx);
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                        cx.stop_propagation();
                        on_key(window, cx);
                    }
                })
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    on_a11y(window, cx);
                    window.refresh();
                });
        }

        if is_clickable && !is_selected {
            el = el.child(
                canvas(
                    |bounds, _, _| bounds,
                    move |bounds, _, window, _| {
                        let corners = resolve_corners(
                            corner_shape,
                            f32::from(bounds.size.width),
                            f32::from(bounds.size.height),
                            direction,
                        );
                        elev_border.paint(bounds, corners, window);
                    },
                )
                .absolute()
                .inset_0(),
            );
        }

        if focus_visible {
            el = el.child(
                canvas(
                    |bounds, _, _| bounds,
                    move |bounds, _, window, _| {
                        let corners = resolve_corners(
                            corner_shape,
                            f32::from(bounds.size.width),
                            f32::from(bounds.size.height),
                            direction,
                        );
                        focus_visual.paint(bounds, corners, window);
                    },
                )
                .absolute()
                .inset_0(),
            );
        }

        el.children(self.children)
            .refine_style(&self.style)
            .a11y_disabled(self.disabled)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_corner_radius_matches_material_surface_card_geometry_token() {
        assert_eq!(
            Card::DEFAULT_CORNER_RADIUS,
            MaterialSurface::CARD_CORNER_RADIUS
        );
        assert_eq!(Card::new().corner_radius, CornerRadiusRole::Overlay);
        assert_eq!(
            MaterialSurface::corner_radius_pixels(Card::new().corner_radius),
            px(CornerRadiusRole::Overlay.radius().expect("overlay radius"))
        );
    }
}
