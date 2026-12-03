//! WinUI 3 `RefreshContainer` with pull/overscroll trigger, accessible Refresh action,
//! and controlled refreshing status indicator.

use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyElement, App, ElementId, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, RenderOnce, Role, ScrollEvent, SharedString, StatefulInteractiveElement, Styled,
    Window, div, px,
};
use gpui_base::TestSupportExt as _;
use gpui_winui_components::display::{Icon, TextBlock};
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, ControlColors, EasingCurve, MotionDuration, MotionSpec,
    TypeRole, animate, current_winui_theme, resolve_color_role,
};
use gpui_winui_icons::IconName;

use crate::support::{
    apply_a11y, focus_visual_overlay, is_activation_key, is_keyboard_focused, row_for_direction,
};

type RefreshHandler = Rc<dyn Fn(&(), &mut Window, &mut App)>;

/// WinUI 3 `RefreshContainer` providing pull-to-refresh and an accessible Refresh command bar
/// with controlled `refreshing` state feedback.
#[derive(IntoElement)]
pub struct RefreshContainer {
    id: ElementId,
    refreshing: bool,
    status_text: Option<SharedString>,
    refresh_button_label: Option<SharedString>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_refresh_requested: Option<RefreshHandler>,
    child: Option<AnyElement>,
}

impl RefreshContainer {
    /// Creates a new [`RefreshContainer`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            refreshing: false,
            status_text: None,
            refresh_button_label: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            on_refresh_requested: None,
            child: None,
        }
    }

    /// Sets the controlled refreshing state.
    pub fn refreshing(mut self, refreshing: bool) -> Self {
        self.refreshing = refreshing;
        self
    }

    /// Sets status feedback text displayed in the refresh header bar.
    pub fn status_text(mut self, text: impl Into<SharedString>) -> Self {
        self.status_text = Some(text.into());
        self
    }

    /// Overrides the accessible/visible label of the Refresh command button (defaults to `"Refresh"`).
    pub fn refresh_button_label(mut self, label: impl Into<SharedString>) -> Self {
        self.refresh_button_label = Some(label.into());
        self
    }

    /// Disables pull and button refresh triggers.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the accessible label for the refresh container.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` prefix for the container and its Refresh button.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a callback invoked when the user pulls to refresh, clicks Refresh, or presses `F5`.
    pub fn on_refresh_requested(
        mut self,
        callback: impl Fn(&(), &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_refresh_requested = Some(Rc::new(callback));
        self
    }

    /// Sets the scrollable/refreshable child content.
    pub fn content(mut self, child: impl IntoElement) -> Self {
        self.child = Some(child.into_any_element());
        self
    }
}

impl ParentElement for RefreshContainer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        if let Some(first) = elements.into_iter().next() {
            self.child = Some(first);
        }
    }
}

impl RenderOnce for RefreshContainer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let direction = theme.layout.direction;
        let card_bg = resolve_color_role(ColorRole::CardBackgroundFillDefault, &theme);
        let card_border = resolve_color_role(ColorRole::CardStrokeDefault, &theme);
        let divider = resolve_color_role(ColorRole::DividerStrokeDefault, &theme);
        let accent = resolve_color_role(ColorRole::AccentFillDefault, &theme);

        let id_prefix = self
            .accessibility_id
            .clone()
            .unwrap_or_else(|| SharedString::from(format!("{}", self.id)));
        let btn_label = self
            .refresh_button_label
            .unwrap_or_else(|| SharedString::from("Refresh"));
        let status = self.status_text.unwrap_or_else(|| {
            if self.refreshing {
                SharedString::from("Refreshing...")
            } else {
                SharedString::from("Pull down or select Refresh to update")
            }
        });

        let btn_disabled = self.disabled || self.refreshing;
        let btn_colors = ControlColors::standard(&theme, false, false, btn_disabled);
        let btn_hover = ControlColors::standard(&theme, true, false, btn_disabled);
        let btn_active = ControlColors::standard(&theme, false, true, btn_disabled);

        let btn_focus = window
            .use_keyed_state(
                ElementId::Name(format!("{}-refresh-btn-focus", self.id).into()),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone();
        let btn_focus_visible = !btn_disabled && is_keyboard_focused(&btn_focus, window);

        let mut refresh_btn = apply_a11y(
            div()
                .id(ElementId::Name(format!("{}-refresh-btn", self.id).into()))
                .test_support(),
            Role::Button,
            Some(btn_label.clone()),
            None,
            Some(SharedString::from(format!("{id_prefix}.refresh"))),
        )
        .relative()
        .h(px(theme.layout.metrics().control_height))
        .px(px(10.0))
        .rounded(px(4.0))
        .bg(btn_colors.background)
        .text_color(btn_colors.foreground)
        .border_1()
        .border_color(btn_colors.border.top)
        .items_center()
        .gap(px(6.0));

        refresh_btn =
            row_for_direction(refresh_btn, direction)
                .child(Icon::new(IconName::Refresh).size(px(14.0)))
                .child(TextBlock::new(btn_label).type_role(TypeRole::Body).color(
                    if btn_disabled {
                        ColorRole::TextFillDisabled
                    } else {
                        ColorRole::TextFillPrimary
                    },
                ));

        if !btn_disabled {
            let on_refresh = self.on_refresh_requested.clone();
            let on_refresh_a11y = on_refresh.clone();
            let on_refresh_key = on_refresh.clone();
            refresh_btn = refresh_btn
                .track_focus(&btn_focus)
                .cursor_pointer()
                .hover(move |s| s.bg(btn_hover.background))
                .active(move |s| s.bg(btn_active.background))
                .on_click(move |_, window, cx| {
                    if let Some(cb) = on_refresh.as_ref() {
                        cb(&(), window, cx);
                    }
                    window.refresh();
                })
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    if let Some(cb) = on_refresh_a11y.as_ref() {
                        cb(&(), window, cx);
                    }
                    window.refresh();
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if is_activation_key(event.keystroke.key.as_str()) {
                        if let Some(cb) = on_refresh_key.as_ref() {
                            cb(&(), window, cx);
                        }
                        window.refresh();
                        cx.stop_propagation();
                    }
                });
        }
        if let Some(overlay) = focus_visual_overlay(btn_focus_visible, px(4.0), &theme) {
            refresh_btn = refresh_btn.child(overlay);
        }

        let bar_progress = animate(
            ElementId::Name(format!("{}-progress", self.id).into()),
            if self.refreshing { 1.0 } else { 0.0 },
            MotionSpec::resolve(MotionDuration::Normal, EasingCurve::FastOutSlowIn, false),
            window,
            cx,
        );

        let status_node = apply_a11y(
            div()
                .id(ElementId::Name(format!("{}-status", self.id).into()))
                .test_support(),
            Role::Status,
            Some(status.clone()),
            None,
            Some(SharedString::from(format!("{id_prefix}.status"))),
        )
        .flex_1()
        .min_w_0()
        .child(
            TextBlock::new(status)
                .type_role(TypeRole::Caption)
                .color(if self.refreshing {
                    ColorRole::AccentTextFillPrimary
                } else {
                    ColorRole::TextFillSecondary
                })
                .truncate(true),
        );

        let header = row_for_direction(
            div()
                .w_full()
                .px(px(12.0))
                .py(px(8.0))
                .border_b_1()
                .border_color(divider)
                .items_center()
                .justify_between()
                .gap(px(10.0)),
            direction,
        )
        .child(status_node)
        .child(refresh_btn.a11y_disabled(btn_disabled));

        let progress_strip = (bar_progress > 0.01).then(|| {
            div().w_full().h(px(3.0)).bg(divider).child(
                div()
                    .h_full()
                    .w(gpui::relative(bar_progress.clamp(0.0, 1.0)))
                    .bg(accent),
            )
        });

        let mut root = apply_a11y(
            div().id(self.id).test_support(),
            Role::Region,
            self.accessibility_label,
            None,
            self.accessibility_id,
        )
        .w_full()
        .rounded(px(4.0))
        .bg(card_bg)
        .border_1()
        .border_color(card_border)
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(header)
        .children(progress_strip)
        .child(div().w_full().p(px(8.0)).children(self.child));

        if !btn_disabled {
            let on_wheel = self.on_refresh_requested.clone();
            let on_key = self.on_refresh_requested;
            root = root
                .on_scroll(move |event: &ScrollEvent, window, cx| {
                    let delta = event.delta.pixel_delta(px(20.0));
                    if delta.y >= px(48.0)
                        && let Some(cb) = on_wheel.as_ref()
                    {
                        cb(&(), window, cx);
                    }
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let key = event.keystroke.key.as_str();
                    if key == "f5"
                        || (key == "r"
                            && (event.keystroke.modifiers.control
                                || event.keystroke.modifiers.platform))
                    {
                        if let Some(cb) = on_key.as_ref() {
                            cb(&(), window, cx);
                        }
                        cx.stop_propagation();
                    }
                });
        }

        root.a11y_disabled(self.disabled)
    }
}
