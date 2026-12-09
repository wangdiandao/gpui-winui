use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyElement, App, Corners, ElementId, FocusHandle, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, Window, canvas, div, px, transparent_black,
};
use gpui_base::{LogicalStyledExt as _, TestSupportExt as _};
use gpui_winui_foundation::{
    ColorRole, CornerRadiusRole, Direction, FocusVisual, MaterialSurface, animate,
    current_winui_strings, current_winui_theme, resolve_color_role,
};
use gpui_winui_icons::IconName;

use crate::{
    chrome::{PointerState, attach_pointer_tracking, faster_motion_spec, lerp_hsla},
    display::{Icon, TextBlock},
};

/// Semantic severity of a WinUI 3 [`InfoBar`] status banner.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum InfoBarSeverity {
    /// Informational notification (`SystemFillAttentionBackground`, `Role::Status`, default).
    #[default]
    Informational,
    /// Positive completion confirmation (`SystemFillSuccessBackground`, `Role::Status`).
    Success,
    /// Non-blocking warning (`SystemFillCautionBackground`, `Role::Alert`).
    Warning,
    /// Critical error banner (`SystemFillCriticalBackground`, `Role::Alert`).
    Error,
}

type CloseHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// WinUI 3 inline or floating status banner with severity glyph, title, message, optional action
/// slot, closable button (`on_close`), and `Role::Status` / `Role::Alert` accessibility semantics.
#[derive(IntoElement)]
pub struct InfoBar {
    id: ElementId,
    severity: InfoBarSeverity,
    open: bool,
    title: Option<SharedString>,
    message: Option<SharedString>,
    action: Option<AnyElement>,
    closable: bool,
    on_close: Option<CloseHandler>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    close_focus_handle: Option<FocusHandle>,
}

impl InfoBar {
    /// Creates an open informational [`InfoBar`] with a stable [`ElementId`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            severity: InfoBarSeverity::Informational,
            open: true,
            title: None,
            message: None,
            action: None,
            closable: true,
            on_close: None,
            accessibility_label: None,
            accessibility_id: None,
            close_focus_handle: None,
        }
    }

    /// Sets the semantic [`InfoBarSeverity`] (`Informational`, `Success`, `Warning`, `Error`).
    pub fn severity(mut self, severity: InfoBarSeverity) -> Self {
        self.severity = severity;
        self
    }

    /// Controls whether the banner is currently visible (`false` collapses it cleanly).
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the bold banner title (`BodyStrong`).
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the wrapping body message (`Body`).
    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        self.message = Some(message.into());
        self
    }

    /// Places an optional action button or hyperlink slot inside the banner.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    /// Controls whether the dismiss (`×`) button is shown (defaults to `true`).
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// Callback invoked when the user activates the dismiss (`×`) button.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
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

    /// Associates a caller-owned [`FocusHandle`] with the dismiss button.
    pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.close_focus_handle = Some(handle.clone());
        self
    }
}

impl RenderOnce for InfoBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if !self.open {
            return div().into_any_element();
        }

        let theme = current_winui_theme(window, cx);
        let strings = current_winui_strings(window, cx);
        let metrics = theme.layout.metrics();

        let (bg_role, icon_role, icon_name, role) = match self.severity {
            InfoBarSeverity::Informational => (
                ColorRole::SystemFillAttentionBackground,
                ColorRole::SystemFillAttention,
                IconName::Info,
                Role::Status,
            ),
            InfoBarSeverity::Success => (
                ColorRole::SystemFillSuccessBackground,
                ColorRole::SystemFillSuccess,
                IconName::CheckmarkCircle,
                Role::Status,
            ),
            InfoBarSeverity::Warning => (
                ColorRole::SystemFillCautionBackground,
                ColorRole::SystemFillCaution,
                IconName::Warning,
                Role::Alert,
            ),
            InfoBarSeverity::Error => (
                ColorRole::SystemFillCriticalBackground,
                ColorRole::SystemFillCritical,
                IconName::ErrorCircle,
                Role::Alert,
            ),
        };

        let bg = resolve_color_role(bg_role, &theme);
        let icon_color = resolve_color_role(icon_role, &theme);
        let border = resolve_color_role(ColorRole::CardStrokeDefault, &theme);
        let fg = resolve_color_role(ColorRole::TextFillPrimary, &theme);
        let close_hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, &theme);
        let close_active_bg = resolve_color_role(ColorRole::SubtleFillTertiary, &theme);
        let focus_visual = FocusVisual::from_theme(&theme);

        let effective_label = self
            .accessibility_label
            .clone()
            .or_else(|| self.title.clone())
            .or_else(|| self.message.clone())
            .unwrap_or_else(|| SharedString::from(strings.notification.as_ref().to_owned()));

        let mut copy = div().flex_1().min_w_0().flex().flex_col().gap(px(2.0));
        if let Some(title) = self.title {
            copy = copy.child(TextBlock::body_strong(title).wrap(true));
        }
        if let Some(message) = self.message {
            copy = copy.child(TextBlock::body(message).wrap(true));
        }

        let control_radius = MaterialSurface::corner_radius_pixels(CornerRadiusRole::Control);
        let is_rtl = theme.layout.direction == Direction::Rtl;
        let is_compact = metrics.control_height <= 26.0;
        let pad_y = px(if is_compact { 8.0 } else { 12.0 });
        let min_h = px(if is_compact { 36.0 } else { 48.0 });
        let close_btn_size = px(if is_compact { 28.0 } else { 36.0 });
        let mut bar = div()
            .id(self.id.clone())
            .test_support()
            .role(role)
            .aria_label(effective_label.clone())
            .w_full()
            .min_h(min_h)
            .px(px(16.0))
            .py(pad_y)
            .rounded(control_radius)
            .bg(bg)
            .border_1()
            .border_color(border)
            .text_color(fg)
            .flex()
            .items_start()
            .gap(px(12.0));
        if is_rtl {
            bar = bar.flex_row_reverse();
        } else {
            bar = bar.flex_row_dir(cx);
        }

        if let Some(ref a11y_id) = self.accessibility_id {
            bar = bar.accessibility_id(a11y_id.clone());
        }

        bar = bar
            .child(
                div().pt(px(2.0)).flex_shrink_0().child(
                    Icon::new(icon_name)
                        .filled(true)
                        .size(px(16.0))
                        .color(icon_color),
                ),
            )
            .child(copy);

        if let Some(action) = self.action {
            bar = bar.child(div().flex_shrink_0().flex().items_center().child(action));
        }

        if self.closable {
            let close_focus = self.close_focus_handle.unwrap_or_else(|| {
                window
                    .use_keyed_state(
                        (self.id.clone(), "winui-infobar-close-focus"),
                        cx,
                        |_, cx| cx.focus_handle(),
                    )
                    .read(cx)
                    .clone()
            });
            let focus_visible = close_focus.is_focused(window) && window.last_input_was_keyboard();
            let close_label = SharedString::from(format!(
                "{} {}",
                strings.dismiss_infobar.as_ref(),
                effective_label
            ));
            let close_a11y_id = self
                .accessibility_id
                .as_ref()
                .map(|id| SharedString::from(format!("{id}.close")));

            let close_id: ElementId = (self.id, "close").into();
            let close_pointer = PointerState::use_state(&close_id, window, cx);
            let (close_hovered, close_pressed) = PointerState::snapshot(&close_pointer, false, cx);
            let motion_spec = faster_motion_spec(&theme);
            let hover_t = animate(
                ElementId::NamedChild(close_id.clone().into(), "hover-mix".into()),
                if close_hovered || close_pressed {
                    1.0
                } else {
                    0.0
                },
                motion_spec,
                window,
                cx,
            );
            let press_t = animate(
                ElementId::NamedChild(close_id.clone().into(), "press-mix".into()),
                if close_pressed { 1.0 } else { 0.0 },
                motion_spec,
                window,
                cx,
            );
            let close_bg = lerp_hsla(
                lerp_hsla(transparent_black(), close_hover_bg, hover_t),
                close_active_bg,
                press_t,
            );

            let mut close_btn = div()
                .id(close_id)
                .test_support()
                .relative()
                .role(Role::Button)
                .aria_label(close_label)
                .track_focus(&close_focus)
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .size(close_btn_size)
                .rounded(control_radius)
                .bg(close_bg)
                .text_color(fg)
                .child(Icon::new(IconName::Dismiss).size(px(12.0)).color(fg));
            close_btn = attach_pointer_tracking(close_btn, close_pointer, false);

            if let Some(a11y_id) = close_a11y_id {
                close_btn = close_btn.accessibility_id(a11y_id);
            }

            if let Some(on_close) = self.on_close {
                let on_key = on_close.clone();
                let on_a11y = on_close.clone();
                close_btn = close_btn
                    .on_click(move |_, window, cx| {
                        on_close(window, cx);
                    })
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                            cx.stop_propagation();
                            on_key(window, cx);
                        }
                    })
                    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        on_a11y(window, cx);
                    });
            }

            if focus_visible {
                close_btn = close_btn.child(
                    canvas(
                        |bounds, _, _| bounds,
                        move |bounds, _, window, _| {
                            focus_visual.paint(bounds, Corners::all(control_radius), window);
                        },
                    )
                    .absolute()
                    .inset_0(),
                );
            }

            bar = bar.child(close_btn);
        }

        bar.into_any_element()
    }
}
