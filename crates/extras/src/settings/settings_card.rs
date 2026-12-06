//! Windows 11 `SettingsCard` row control (`CardBackgroundFillDefault`, `CardStrokeDefault`,
//! 4px `ControlCornerRadius`, 16px padding, leading icon, header, description, trailing slot,
//! and clickable navigation/action variant with trailing chevron).

use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyElement, App, ElementId, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement,
    Styled, Window, div, px,
};
use gpui_base::TestSupportExt as _;
use gpui_winui_components::display::{Icon, TextBlock};
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, CornerRadiusRole, Density, TypeRole, current_winui_theme,
    resolve_color_role,
};
use gpui_winui_icons::IconName;

use crate::support::{
    PointerState, animated_hsla, apply_a11y, attach_pointer_tracking, focus_visual_overlay,
    is_activation_key, is_keyboard_focused, row_for_direction,
};

type ClickHandler = Rc<dyn Fn(&(), &mut Window, &mut App)>;

/// Windows 11 `SettingsCard` row layout primitive.
///
/// Renders a Fluent settings row with `CardBackgroundFillDefault` + `CardStrokeDefault`,
/// `4 epx` corner radius, `16 epx` padding (`12 epx` compact), optional leading icon,
/// `Body` header, `Caption` description in `TextFillSecondary`, optional trailing content slot,
/// and an optional clickable navigation/action variant with a trailing chevron.
#[derive(IntoElement)]
pub struct SettingsCard {
    id: ElementId,
    header: SharedString,
    description: Option<SharedString>,
    header_icon: Option<IconName>,
    custom_icon: Option<AnyElement>,
    content: Option<AnyElement>,
    clickable: bool,
    action_icon: IconName,
    disabled: bool,
    focus_handle: Option<FocusHandle>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_click: Option<ClickHandler>,
}

impl SettingsCard {
    /// Creates a new [`SettingsCard`] with a primary `header`.
    pub fn new(id: impl Into<ElementId>, header: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            header: header.into(),
            description: None,
            header_icon: None,
            custom_icon: None,
            content: None,
            clickable: false,
            action_icon: IconName::ChevronRight,
            disabled: false,
            focus_handle: None,
            accessibility_label: None,
            accessibility_id: None,
            on_click: None,
        }
    }

    /// Sets the secondary description text rendered beneath the header (`Caption`, `TextFillSecondary`).
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets a leading Fluent icon (`20 × 20 epx`).
    pub fn header_icon(mut self, icon: IconName) -> Self {
        self.header_icon = Some(icon);
        self.custom_icon = None;
        self
    }

    /// Supplies a custom leading icon element.
    pub fn custom_icon(mut self, icon: impl IntoElement) -> Self {
        self.custom_icon = Some(icon.into_any_element());
        self.header_icon = None;
        self
    }

    /// Sets the trailing interactive or informational content slot.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Enables or disables the clickable action card appearance (hover/press + trailing chevron).
    pub fn clickable(mut self, clickable: bool) -> Self {
        self.clickable = clickable;
        self
    }

    /// Overrides the trailing action icon shown on clickable cards (defaults to [`IconName::ChevronRight`]).
    pub fn action_icon(mut self, icon: IconName) -> Self {
        self.action_icon = icon;
        self
    }

    /// Disables the card and dims its foreground copy.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Attaches a caller-owned [`FocusHandle`] (used for clickable cards).
    pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.focus_handle = Some(handle.clone());
        self
    }

    /// Overrides the accessible label exposed to Windows UIA (defaults to `header`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for this settings card.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a click handler and automatically enables the clickable card variant.
    pub fn on_click(mut self, callback: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.clickable = true;
        self.on_click = Some(Rc::new(callback));
        self
    }
}

impl RenderOnce for SettingsCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let direction = theme.layout.direction;
        let radius = px(CornerRadiusRole::Control.radius().unwrap_or(4.0));
        let dense = theme.layout.density == Density::Compact;
        let pad_x = px(if dense { 12.0 } else { 16.0 });
        let pad_y = px(if dense { 10.0 } else { 14.0 });
        let min_h = px(if dense {
            if self.description.is_some() {
                52.0
            } else {
                44.0
            }
        } else if self.description.is_some() {
            64.0
        } else {
            54.0
        });

        let rest_bg = resolve_color_role(ColorRole::CardBackgroundFillDefault, &theme);
        let disabled_bg = resolve_color_role(ColorRole::ControlFillDisabled, &theme);
        let hover_bg = resolve_color_role(ColorRole::ControlFillSecondary, &theme);
        let active_bg = resolve_color_role(ColorRole::ControlFillTertiary, &theme);
        let border = resolve_color_role(ColorRole::CardStrokeDefault, &theme);

        let interactive = self.clickable && !self.disabled;
        let pointer_state = PointerState::use_state(&self.id, window, cx);
        let (hovered, pressed) = PointerState::snapshot(&pointer_state, !interactive, cx);
        let bg = if self.clickable {
            animated_hsla(
                &self.id,
                rest_bg,
                hover_bg,
                active_bg,
                disabled_bg,
                hovered,
                pressed,
                self.disabled,
                &theme,
                window,
                cx,
            )
        } else if self.disabled {
            disabled_bg
        } else {
            rest_bg
        };

        let fg_role = if self.disabled {
            ColorRole::TextFillDisabled
        } else {
            ColorRole::TextFillPrimary
        };
        let desc_role = if self.disabled {
            ColorRole::TextFillDisabled
        } else {
            ColorRole::TextFillSecondary
        };

        let focus_handle = self.focus_handle.unwrap_or_else(|| {
            window
                .use_keyed_state(
                    ElementId::Name(format!("{}-sc-focus", self.id).into()),
                    cx,
                    |_, cx| cx.focus_handle(),
                )
                .read(cx)
                .clone()
        });
        let focus_visible =
            self.clickable && !self.disabled && is_keyboard_focused(&focus_handle, window);

        let a11y_label = self
            .accessibility_label
            .unwrap_or_else(|| self.header.clone());

        let mut card = apply_a11y(
            div().id(self.id).test_support(),
            if self.clickable {
                Role::Button
            } else {
                Role::Region
            },
            Some(a11y_label),
            self.description.clone(),
            self.accessibility_id,
        )
        .relative()
        .w_full()
        .min_h(min_h)
        .px(pad_x)
        .py(pad_y)
        .rounded(radius)
        .bg(bg)
        .border_1()
        .border_color(border)
        .items_center()
        .justify_between()
        .gap(px(16.0));

        card = row_for_direction(card, direction);

        if self.clickable && !self.disabled {
            let on_click = self.on_click.clone();
            let on_a11y = self.on_click.clone();
            let on_key = self.on_click;
            card = attach_pointer_tracking(card, pointer_state, false)
                .track_focus(&focus_handle)
                .on_click(move |_, window, cx| {
                    if let Some(cb) = on_click.as_ref() {
                        cb(&(), window, cx);
                    }
                    window.refresh();
                })
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    if let Some(cb) = on_a11y.as_ref() {
                        cb(&(), window, cx);
                    }
                    window.refresh();
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if is_activation_key(event.keystroke.key.as_str()) {
                        if let Some(cb) = on_key.as_ref() {
                            cb(&(), window, cx);
                        }
                        window.refresh();
                        cx.stop_propagation();
                    }
                });
        }

        // Leading icon + header/description column
        let mut leading = row_for_direction(
            div().flex_1().min_w_0().items_center().gap(px(16.0)),
            direction,
        );
        if let Some(custom) = self.custom_icon {
            leading = leading.child(custom);
        } else if let Some(icon) = self.header_icon {
            leading = leading.child(Icon::new(icon).size(px(20.0)).color_spec(fg_role));
        }

        let mut text_col = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(
                TextBlock::new(self.header)
                    .type_role(TypeRole::Body)
                    .color(fg_role),
            );
        if let Some(description) = self.description {
            text_col = text_col.child(
                TextBlock::new(description)
                    .type_role(TypeRole::Caption)
                    .color(desc_role)
                    .wrap(true),
            );
        }
        leading = leading.child(text_col);
        card = card.child(leading);

        // Trailing content slot + optional action chevron
        if self.content.is_some() || self.clickable {
            let mut trailing = row_for_direction(
                div().flex_shrink_0().items_center().gap(px(12.0)),
                direction,
            );
            if let Some(content) = self.content {
                trailing = trailing.child(content);
            }
            if self.clickable {
                trailing = trailing.child(
                    Icon::new(self.action_icon)
                        .size(px(14.0))
                        .color_spec(desc_role),
                );
            }
            card = card.child(trailing);
        }

        if let Some(overlay) = focus_visual_overlay(focus_visible, radius, &theme) {
            card = card.child(overlay);
        }

        card.a11y_disabled(self.disabled)
    }
}
