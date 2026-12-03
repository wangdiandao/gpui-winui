//! WinUI 3 [`HyperlinkButton`] accent text link control.

use std::rc::Rc;

use gpui::{
    AccessibleAction, App, ClickEvent, ElementId, Entity, FocusHandle, IntoElement,
    KeyboardClickEvent, ParentElement as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled, Window, div, px,
};
use gpui_winui_foundation::{
    ColorRole, Direction, FocusVisual, InteractionSource, MotionSpec, ThemeMode, TypeRole, animate,
    current_winui_theme, resolve_color_role, text_style,
};
use gpui_winui_icons::IconName;

use crate::{
    chrome::{
        PointerState, attach_pointer_tracking, control_corners, control_radius, faster_motion_spec,
        interaction_state, is_keyboard_focus_visible, lerp_hsla, paint_control_chrome,
        record_interaction, resolve_focus_handle,
    },
    display::Icon,
};

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type OpenHandler = Rc<dyn Fn(&str, &ClickEvent, &mut Window, &mut App)>;

/// WinUI 3 hyperlink button styled with `AccentTextFill*` ink, hover underline, and subtle
/// background feedback.
#[derive(IntoElement)]
pub struct HyperlinkButton {
    id: ElementId,
    label: SharedString,
    href: Option<SharedString>,
    leading_icon: Option<IconName>,
    trailing_icon: Option<IconName>,
    disabled: bool,
    open_with: Option<OpenHandler>,
    on_click: Option<ClickHandler>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
    interaction_source: Option<Entity<InteractionSource>>,
}

impl HyperlinkButton {
    /// Creates a new [`HyperlinkButton`] displaying `label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            href: None,
            leading_icon: None,
            trailing_icon: None,
            disabled: false,
            open_with: None,
            on_click: None,
            accessibility_label: None,
            accessibility_id: None,
            focus_handle: None,
            interaction_source: None,
        }
    }

    /// Associates a target URI/route string passed to [`Self::open_with`] when activated.
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// Supplies the handler invoked with [`Self::href`] when the hyperlink is activated.
    pub fn open_with(
        mut self,
        handler: impl Fn(&str, &ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.open_with = Some(Rc::new(handler));
        self
    }

    /// Places a leading Fluent icon alongside the hyperlink text.
    pub fn leading_icon(mut self, icon: IconName) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    /// Places a trailing Fluent icon alongside the hyperlink text.
    pub fn trailing_icon(mut self, icon: IconName) -> Self {
        self.trailing_icon = Some(icon);
        self
    }

    /// Disables pointer and keyboard activation.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Registers a click activation callback.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Sets an explicit accessible name (defaults to the visible label).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` (`author_id`).
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Uses a caller-owned [`FocusHandle`].
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus_handle = Some(focus.clone());
        self
    }

    /// Connects a passive [`InteractionSource`] observer.
    pub fn interaction_source(mut self, source: &Entity<InteractionSource>) -> Self {
        self.interaction_source = Some(source.clone());
        self
    }
}

impl RenderOnce for HyperlinkButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let metrics = theme.layout.metrics();
        let pointer_state = PointerState::use_state(&self.id, window, cx);
        let (hovered, pressed) = PointerState::snapshot(&pointer_state, self.disabled, cx);
        let focus_handle = resolve_focus_handle(&self.id, self.focus_handle.as_ref(), window, cx);
        let focus_visible = is_keyboard_focus_visible(&focus_handle, self.disabled, window);

        record_interaction(
            self.interaction_source.as_ref(),
            &self.id,
            interaction_state(hovered, pressed, focus_visible, self.disabled, false),
            window,
            cx,
        );

        let motion_spec = if self.disabled {
            MotionSpec::Instant
        } else {
            faster_motion_spec(&theme)
        };
        let hover_t = animate(
            ElementId::NamedChild(self.id.clone().into(), "hover-mix".into()),
            if !self.disabled && (hovered || pressed) {
                1.0
            } else {
                0.0
            },
            motion_spec,
            window,
            cx,
        );
        let press_t = animate(
            ElementId::NamedChild(self.id.clone().into(), "press-mix".into()),
            if !self.disabled && pressed { 1.0 } else { 0.0 },
            motion_spec,
            window,
            cx,
        );
        let (fg, bg) = if self.disabled {
            (
                resolve_color_role(ColorRole::AccentTextFillDisabled, &theme),
                resolve_color_role(ColorRole::SubtleFillDisabled, &theme),
            )
        } else {
            let fg_rest = resolve_color_role(ColorRole::AccentTextFillPrimary, &theme);
            let fg_hover = resolve_color_role(ColorRole::AccentTextFillSecondary, &theme);
            let fg_press = resolve_color_role(ColorRole::AccentTextFillTertiary, &theme);
            let bg_rest = resolve_color_role(ColorRole::SubtleFillTransparent, &theme);
            let bg_hover = resolve_color_role(ColorRole::SubtleFillSecondary, &theme);
            let bg_press = resolve_color_role(ColorRole::SubtleFillTertiary, &theme);
            (
                lerp_hsla(lerp_hsla(fg_rest, fg_hover, hover_t), fg_press, press_t),
                lerp_hsla(lerp_hsla(bg_rest, bg_hover, hover_t), bg_press, press_t),
            )
        };
        let focus_visual = focus_visible.then(|| FocusVisual::from_theme(&theme));
        let show_underline =
            !self.disabled && (hovered || pressed || theme.mode() == ThemeMode::HighContrast);
        let is_rtl = theme.layout.direction == Direction::Rtl;
        let content_gap = px(metrics.item_spacing.min(6.0));

        let mut content = div()
            .flex()
            .items_center()
            .justify_center()
            .gap(content_gap);
        if is_rtl {
            content = content.flex_row_reverse();
        } else {
            content = content.flex_row();
        }
        if let Some(icon) = self.leading_icon {
            content = content.child(Icon::new(icon).size(px(14.0)).color(fg));
        }
        let mut label_el = text_style(div(), TypeRole::Body, window, cx).text_color(fg);
        if show_underline {
            label_el = label_el.underline();
        }
        content = content.child(label_el.child(self.label.clone()));
        if let Some(icon) = self.trailing_icon {
            content = content.child(Icon::new(icon).size(px(14.0)).color(fg));
        }

        let a11y_label = self.accessibility_label.unwrap_or(self.label);
        let href = self.href;
        let open_with = self.open_with;
        let on_click = self.on_click;

        let mut link = gpui_base::Button::new(self.id)
            .role(Role::Link)
            .disabled(self.disabled)
            .track_focus(&focus_handle)
            .accessibility_label(a11y_label)
            .relative()
            .min_h(px(metrics.control_height))
            .px(px(metrics.padding_horizontal))
            .py(px(metrics.padding_vertical))
            .rounded(control_radius())
            .bg(bg)
            .text_color(fg)
            .cursor(if self.disabled {
                gpui::CursorStyle::Arrow
            } else {
                gpui::CursorStyle::PointingHand
            });

        if let Some(a11y_id) = self.accessibility_id {
            link = link.accessibility_id(a11y_id);
        }
        if !self.disabled && (on_click.is_some() || (href.is_some() && open_with.is_some())) {
            let href_a11y = href.clone();
            let open_a11y = open_with.clone();
            let click_a11y = on_click.clone();
            link = link
                .on_click(move |event, window, cx| {
                    if let (Some(href), Some(open)) = (&href, &open_with) {
                        open(href.as_ref(), event, window, cx);
                    }
                    if let Some(on_click) = &on_click {
                        on_click(event, window, cx);
                    }
                })
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    let event = ClickEvent::Keyboard(KeyboardClickEvent::default());
                    if let (Some(href), Some(open)) = (&href_a11y, &open_a11y) {
                        open(href.as_ref(), &event, window, cx);
                    }
                    if let Some(on_click) = &click_a11y {
                        on_click(&event, window, cx);
                    }
                    window.refresh();
                });
        }

        link = attach_pointer_tracking(link, pointer_state, self.disabled);
        link.child(content)
            .child(paint_control_chrome(None, control_corners(), focus_visual))
    }
}
