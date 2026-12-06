use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement, Pixels, RenderOnce, Role, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled, Window, anchored, deferred, div, point, px,
};
use gpui_base::{
    FocusTrapElement as _, LogicalStyledExt as _, TestSupportExt as _,
    actions::{Cancel, Confirm},
};
use gpui_winui_foundation::{
    ColorRole, CornerRadiusRole, Direction, EasingCurve, ElevationLevel, MaterialSurface,
    MotionDuration, RetargetTransition, Scrim, ThemeMode, ThemeScope, TypeRole,
    current_winui_strings, current_winui_theme, elevation_shadows, isolated_scroll,
    resolve_color_role, text_style,
};

use super::{OverlayButtonStyle, overlay_button};

/// Subtle non-reflowing vertical slide offset for `ContentDialog` entrance/exit (`-8 epx -> 0`).
const DIALOG_ENTRANCE_OFFSET_PX: f32 = -8.0;

fn content_dialog_offset_y(progress: f32) -> Pixels {
    let t = progress.clamp(0.0, 1.0);
    px(DIALOG_ENTRANCE_OFFSET_PX * (1.0 - t))
}

type DialogActionCallback = Rc<dyn Fn(&mut Window, &mut App)>;
type OpenChangeCallback = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Identifies which footer button in a [`ContentDialog`] carries WinUI 3 Accent emphasis
/// and handles `Enter` key submission.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ContentDialogButton {
    /// No button receives Accent styling or `Enter` auto-submission.
    None,
    /// Primary footer button receives Accent styling and handles `Enter` (WinUI default).
    #[default]
    Primary,
    /// Secondary footer button receives Accent styling and handles `Enter`.
    Secondary,
    /// Close footer button receives Accent styling and handles `Enter`.
    Close,
}

struct ContentDialogState {
    dialog_focus: FocusHandle,
    primary_focus: FocusHandle,
    secondary_focus: FocusHandle,
    close_focus: FocusHandle,
    scroll_handle: ScrollHandle,
    was_open: bool,
    previous_focus: Option<FocusHandle>,
    open_transition: RetargetTransition,
}

impl ContentDialogState {
    fn new(cx: &mut App) -> Self {
        Self {
            dialog_focus: cx.focus_handle(),
            primary_focus: cx.focus_handle(),
            secondary_focus: cx.focus_handle(),
            close_focus: cx.focus_handle(),
            scroll_handle: ScrollHandle::new(),
            was_open: false,
            previous_focus: None,
            open_transition: RetargetTransition::settled(0.0),
        }
    }
}

/// WinUI 3 modal dialog centered over a `SmokeFillDefault` scrim with title, scrollable body,
/// up to three footer command buttons (`Primary`, `Secondary`, `Close`), keyboard focus trapping,
/// `Enter`/`Escape` routing, and automatic focus restoration on close.
#[derive(IntoElement)]
pub struct ContentDialog {
    id: ElementId,
    open: bool,
    title: Option<SharedString>,
    body: Option<AnyElement>,
    primary_button_text: Option<SharedString>,
    secondary_button_text: Option<SharedString>,
    close_button_text: Option<SharedString>,
    primary_button_disabled: bool,
    secondary_button_disabled: bool,
    close_button_disabled: bool,
    primary_button_accessibility_id: Option<SharedString>,
    secondary_button_accessibility_id: Option<SharedString>,
    close_button_accessibility_id: Option<SharedString>,
    default_button: ContentDialogButton,
    close_on_escape: bool,
    close_on_backdrop_press: bool,
    min_width: Pixels,
    max_width: Pixels,
    max_body_height: Pixels,
    accessibility_label: Option<SharedString>,
    accessibility_description: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_primary: Option<DialogActionCallback>,
    on_secondary: Option<DialogActionCallback>,
    on_close: Option<DialogActionCallback>,
    on_open_change: Option<OpenChangeCallback>,
}

impl ContentDialog {
    /// Creates a new modal [`ContentDialog`] identified by `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: false,
            title: None,
            body: None,
            primary_button_text: None,
            secondary_button_text: None,
            close_button_text: None,
            primary_button_disabled: false,
            secondary_button_disabled: false,
            close_button_disabled: false,
            primary_button_accessibility_id: None,
            secondary_button_accessibility_id: None,
            close_button_accessibility_id: None,
            default_button: ContentDialogButton::Primary,
            close_on_escape: true,
            close_on_backdrop_press: false,
            min_width: px(320.0),
            max_width: px(548.0),
            max_body_height: px(420.0),
            accessibility_label: None,
            accessibility_description: None,
            accessibility_id: None,
            on_primary: None,
            on_secondary: None,
            on_close: None,
            on_open_change: None,
        }
    }

    /// Controls whether the dialog is currently displayed.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the dialog title rendered in the Windows `Subtitle` (`20/28` SemiBold) type role.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the scrollable body content displayed below the title.
    pub fn body(mut self, body: impl IntoElement) -> Self {
        self.body = Some(body.into_any_element());
        self
    }

    /// Configures the Primary footer button text (e.g. `"Save"`, `"Delete"`).
    pub fn primary_button_text(mut self, text: impl Into<SharedString>) -> Self {
        self.primary_button_text = Some(text.into());
        self
    }

    /// Configures the Secondary footer button text (e.g. `"Don't Save"`).
    pub fn secondary_button_text(mut self, text: impl Into<SharedString>) -> Self {
        self.secondary_button_text = Some(text.into());
        self
    }

    /// Configures the Close footer button text (e.g. `"Cancel"`, `"Close"`).
    pub fn close_button_text(mut self, text: impl Into<SharedString>) -> Self {
        self.close_button_text = Some(text.into());
        self
    }

    /// Disables or enables the Primary footer button.
    pub fn primary_button_disabled(mut self, disabled: bool) -> Self {
        self.primary_button_disabled = disabled;
        self
    }

    /// Disables or enables the Secondary footer button.
    pub fn secondary_button_disabled(mut self, disabled: bool) -> Self {
        self.secondary_button_disabled = disabled;
        self
    }

    /// Disables or enables the Close footer button.
    pub fn close_button_disabled(mut self, disabled: bool) -> Self {
        self.close_button_disabled = disabled;
        self
    }

    /// Sets an explicit Windows UIA `AutomationId` on the Primary button.
    pub fn primary_button_accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.primary_button_accessibility_id = Some(id.into());
        self
    }

    /// Sets an explicit Windows UIA `AutomationId` on the Secondary button.
    pub fn secondary_button_accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.secondary_button_accessibility_id = Some(id.into());
        self
    }

    /// Sets an explicit Windows UIA `AutomationId` on the Close button.
    pub fn close_button_accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.close_button_accessibility_id = Some(id.into());
        self
    }

    /// Selects which footer button receives Accent highlight and handles `Enter` submission.
    pub fn default_button(mut self, button: ContentDialogButton) -> Self {
        self.default_button = button;
        self
    }

    /// Controls whether pressing `Escape` dismisses the dialog (defaults to `true`).
    pub fn close_on_escape(mut self, close: bool) -> Self {
        self.close_on_escape = close;
        self
    }

    /// Controls whether clicking the Smoke scrim behind the dialog dismisses it (defaults to `false`).
    pub fn close_on_backdrop_press(mut self, close: bool) -> Self {
        self.close_on_backdrop_press = close;
        self
    }

    /// Overrides the minimum dialog width (defaults to `320 epx`).
    pub fn min_width(mut self, width: impl Into<Pixels>) -> Self {
        self.min_width = width.into();
        self
    }

    /// Overrides the maximum dialog width (defaults to `548 epx`).
    pub fn max_width(mut self, width: impl Into<Pixels>) -> Self {
        self.max_width = width.into();
        self
    }

    /// Overrides the maximum scrollable body height (defaults to `420 epx`).
    pub fn max_body_height(mut self, height: impl Into<Pixels>) -> Self {
        self.max_body_height = height.into();
        self
    }

    /// Sets the accessible name exposed on the `Role::Dialog` container (defaults to [`Self::title`]).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the accessible description (`HelpText`) exposed on the `Role::Dialog` container.
    pub fn accessibility_description(mut self, description: impl Into<SharedString>) -> Self {
        self.accessibility_description = Some(description.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` exposed on the `Role::Dialog` container.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a callback invoked when the Primary button is activated or submitted via `Enter`.
    pub fn on_primary(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_primary = Some(Rc::new(handler));
        self
    }

    /// Registers a callback invoked when the Secondary button is activated or submitted via `Enter`.
    pub fn on_secondary(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_secondary = Some(Rc::new(handler));
        self
    }

    /// Registers a callback invoked when the Close button is activated or the dialog is cancelled.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// Registers a callback invoked whenever the dialog requests an open-state change (e.g. closing).
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    fn derived_child_a11y_id(base: Option<&SharedString>, suffix: &str) -> Option<SharedString> {
        base.map(|root| SharedString::from(format!("{root}.{suffix}")))
    }
}

impl RenderOnce for ContentDialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state =
            window.use_keyed_state((self.id.clone(), "winui-content-dialog"), cx, |_, cx| {
                ContentDialogState::new(cx)
            });

        let has_primary = self.primary_button_text.is_some();
        let has_secondary = self.secondary_button_text.is_some();
        let has_close = self.close_button_text.is_some();

        // Capture/restore focus across open <-> closed transitions.
        let current_focused = window.focused(cx);
        let focus_action = state.update(cx, |state, _| {
            if self.open && !state.was_open {
                state.was_open = true;
                state.previous_focus = current_focused;
                let target = match self.default_button {
                    ContentDialogButton::Primary
                        if has_primary && !self.primary_button_disabled =>
                    {
                        state.primary_focus.clone()
                    }
                    ContentDialogButton::Secondary
                        if has_secondary && !self.secondary_button_disabled =>
                    {
                        state.secondary_focus.clone()
                    }
                    ContentDialogButton::Close if has_close && !self.close_button_disabled => {
                        state.close_focus.clone()
                    }
                    _ => state.dialog_focus.clone(),
                };
                Some(Ok(target))
            } else if !self.open && state.was_open {
                state.was_open = false;
                let restore = state.previous_focus.take();
                Some(Err(restore))
            } else {
                None
            }
        });

        if let Some(action) = focus_action {
            match action {
                Ok(target) => target.focus(window, cx),
                Err(Some(previous)) => previous.focus(window, cx),
                Err(None) => window.blur(cx),
            }
        }

        let theme = (*current_winui_theme(window, cx)).clone();
        let reduced_motion = cx.reduce_motion() || theme.motion.reduced_motion;
        let now = cx.background_executor().now();
        let target_progress = if self.open { 1.0 } else { 0.0 };
        let curve = if self.open {
            EasingCurve::FastOutSlowIn
        } else {
            EasingCurve::SlowOutFastIn
        };
        let (progress, animating) = state.update(cx, |s, _| {
            if (s.open_transition.target() - target_progress).abs() > 1e-4 {
                s.open_transition.animate_curve(
                    target_progress,
                    MotionDuration::Normal,
                    curve,
                    now,
                    reduced_motion,
                );
            }
            s.open_transition.sample(now, reduced_motion)
        });
        if animating && window.is_visible() {
            window.request_animation_frame();
        }

        if !self.open && (!animating || progress <= 0.001) {
            return div().into_any_element();
        }

        let strings = (*current_winui_strings(window, cx)).clone();
        let viewport = window.viewport_size();
        let is_compact = theme.layout.density == gpui_winui_foundation::Density::Compact;
        let content_pad = px(if is_compact { 16.0 } else { 24.0 });
        let footer_pad_y = px(if is_compact { 12.0 } else { 24.0 });
        let footer_pad_x = content_pad;
        let overlay_radius = MaterialSurface::corner_radius_pixels(CornerRadiusRole::Overlay);
        let dialog_offset_y = content_dialog_offset_y(progress);
        let dialog_opacity = progress.clamp(0.0, 1.0);

        let top_bg = resolve_color_role(ColorRole::SolidBackgroundFillQuarternary, &theme);
        let footer_bg = resolve_color_role(ColorRole::SolidBackgroundFillBase, &theme);
        let divider = resolve_color_role(ColorRole::DividerStrokeDefault, &theme);
        let stroke = resolve_color_role(ColorRole::SurfaceStrokeDefault, &theme);
        let border_width = px(if theme.mode() == ThemeMode::HighContrast {
            2.0
        } else {
            1.0
        });
        let fg = resolve_color_role(ColorRole::TextFillPrimary, &theme);

        let dialog_focus = state.read(cx).dialog_focus.clone();
        let primary_focus = state.read(cx).primary_focus.clone();
        let secondary_focus = state.read(cx).secondary_focus.clone();
        let close_focus = state.read(cx).close_focus.clone();
        let scroll_handle = state.read(cx).scroll_handle.clone();

        let on_primary = self.on_primary;
        let on_secondary = self.on_secondary;
        let on_close = self.on_close;
        let on_open_change = self.on_open_change;

        let fire_primary: DialogActionCallback = Rc::new({
            let on_primary = on_primary.clone();
            let on_open_change = on_open_change.clone();
            move |window, cx| {
                if let Some(cb) = on_primary.as_ref() {
                    cb(window, cx);
                }
                if let Some(cb) = on_open_change.as_ref() {
                    cb(false, window, cx);
                }
            }
        });
        let fire_secondary: DialogActionCallback = Rc::new({
            let on_secondary = on_secondary.clone();
            let on_open_change = on_open_change.clone();
            move |window, cx| {
                if let Some(cb) = on_secondary.as_ref() {
                    cb(window, cx);
                }
                if let Some(cb) = on_open_change.as_ref() {
                    cb(false, window, cx);
                }
            }
        });
        let fire_close: DialogActionCallback = Rc::new({
            let on_close = on_close.clone();
            let on_open_change = on_open_change.clone();
            move |window, cx| {
                if let Some(cb) = on_close.as_ref() {
                    cb(window, cx);
                }
                if let Some(cb) = on_open_change.as_ref() {
                    cb(false, window, cx);
                }
            }
        });

        let mut scrim = Scrim::new((self.id.clone(), "scrim"))
            .opacity(dialog_opacity)
            .accessibility_label(SharedString::from(strings.dismiss.as_ref().to_owned()));
        if let Some(scrim_a11y_id) =
            Self::derived_child_a11y_id(self.accessibility_id.as_ref(), "scrim")
        {
            scrim = scrim.accessibility_id(scrim_a11y_id);
        }
        if self.open && self.close_on_backdrop_press {
            let fire_close = fire_close.clone();
            scrim = scrim.on_click(move |window, cx| {
                fire_close(window, cx);
            });
        }

        let mut footer_buttons: Vec<AnyElement> = Vec::new();
        if let Some(text) = self.primary_button_text {
            let fire = fire_primary.clone();
            let style = if self.default_button == ContentDialogButton::Primary {
                OverlayButtonStyle::Accent
            } else {
                OverlayButtonStyle::Standard
            };
            let a11y_id = self
                .primary_button_accessibility_id
                .or_else(|| Self::derived_child_a11y_id(self.accessibility_id.as_ref(), "primary"));
            let btn = overlay_button(
                (self.id.clone(), "primary").into(),
                text,
                None,
                a11y_id,
                style,
                self.primary_button_disabled,
                Some(&primary_focus),
                &theme,
                window,
                cx,
                move |_: &ClickEvent, window, cx| {
                    fire(window, cx);
                },
            );
            footer_buttons.push(div().flex_1().child(btn).into_any_element());
        }
        if let Some(text) = self.secondary_button_text {
            let fire = fire_secondary.clone();
            let style = if self.default_button == ContentDialogButton::Secondary {
                OverlayButtonStyle::Accent
            } else {
                OverlayButtonStyle::Standard
            };
            let a11y_id = self.secondary_button_accessibility_id.or_else(|| {
                Self::derived_child_a11y_id(self.accessibility_id.as_ref(), "secondary")
            });
            let btn = overlay_button(
                (self.id.clone(), "secondary").into(),
                text,
                None,
                a11y_id,
                style,
                self.secondary_button_disabled,
                Some(&secondary_focus),
                &theme,
                window,
                cx,
                move |_: &ClickEvent, window, cx| {
                    fire(window, cx);
                },
            );
            footer_buttons.push(div().flex_1().child(btn).into_any_element());
        }
        if let Some(text) = self.close_button_text {
            let fire = fire_close.clone();
            let style = if self.default_button == ContentDialogButton::Close {
                OverlayButtonStyle::Accent
            } else {
                OverlayButtonStyle::Standard
            };
            let a11y_id = self
                .close_button_accessibility_id
                .or_else(|| Self::derived_child_a11y_id(self.accessibility_id.as_ref(), "close"));
            let btn = overlay_button(
                (self.id.clone(), "close").into(),
                text,
                None,
                a11y_id,
                style,
                self.close_button_disabled,
                Some(&close_focus),
                &theme,
                window,
                cx,
                move |_: &ClickEvent, window, cx| {
                    fire(window, cx);
                },
            );
            footer_buttons.push(div().flex_1().child(btn).into_any_element());
        }

        let has_footer = !footer_buttons.is_empty();
        let mut top_area = div()
            .bg(top_bg)
            .p(content_pad)
            .flex()
            .flex_col()
            .gap(px(12.0))
            .text_color(fg)
            .children(self.title.clone().map(|title| {
                text_style(div().min_w_0(), TypeRole::Subtitle, window, cx)
                    .text_color(fg)
                    .child(title)
            }))
            .children(self.body.map(|body| {
                isolated_scroll((self.id.clone(), "body-scroll"), &scroll_handle)
                    .max_h(self.max_body_height)
                    .w_full()
                    .child(body)
            }));
        top_area = if has_footer {
            top_area.rounded_t(overlay_radius)
        } else {
            top_area.rounded(overlay_radius)
        };

        let mut surface = div()
            .id((self.id.clone(), "surface"))
            .relative()
            .top(dialog_offset_y)
            .min_w(self.min_width)
            .max_w(self.max_width)
            .opacity(dialog_opacity)
            .bg(top_bg)
            .rounded(overlay_radius)
            .overflow_hidden()
            .border(border_width)
            .border_color(stroke)
            .shadow(elevation_shadows(ElevationLevel::Dialog, theme.mode()))
            .flex()
            .flex_col()
            .child(top_area)
            .children(has_footer.then(|| {
                let mut footer = div()
                    .bg(footer_bg)
                    .rounded_b(overlay_radius)
                    .border_t_1()
                    .border_color(divider)
                    .px(footer_pad_x)
                    .py(footer_pad_y)
                    .flex()
                    .items_center()
                    .gap(px(8.0));
                if theme.layout.direction == Direction::Rtl {
                    footer = footer.flex_row_reverse();
                } else {
                    footer = footer.flex_row_dir(cx);
                }
                footer.children(footer_buttons)
            }));
        if self.open {
            surface = surface.occlude();
        }

        if !self.open {
            // Non-interactive visual exit transition (focus already restored & modal role removed).
            let exiting = div()
                .id((self.id, "exit-transition"))
                .absolute()
                .top_0()
                .left_0()
                .w(viewport.width)
                .h(viewport.height)
                .flex()
                .items_center()
                .justify_center()
                .child(scrim)
                .child(surface);
            let inherited = ThemeScope::inherit(exiting, window, cx);
            return deferred(
                anchored()
                    .position(point(px(0.0), px(0.0)))
                    .child(inherited),
            )
            .with_priority(50)
            .into_any_element();
        }

        let dialog_label = self
            .accessibility_label
            .or(self.title)
            .unwrap_or_else(|| SharedString::from("Dialog"));
        let default_button = self.default_button;
        let primary_enabled = has_primary && !self.primary_button_disabled;
        let secondary_enabled = has_secondary && !self.secondary_button_disabled;
        let close_enabled = has_close && !self.close_button_disabled;
        let close_on_escape = self.close_on_escape;

        let mut host = div()
            .id(self.id.clone())
            .test_support()
            .absolute()
            .top_0()
            .left_0()
            .w(viewport.width)
            .h(viewport.height)
            .flex()
            .items_center()
            .justify_center()
            .role(Role::Dialog)
            .aria_label(dialog_label)
            .a11y_synthetic_children(|builder| builder.parent_node().set_modal());

        if let Some(desc) = self.accessibility_description {
            host = host.aria_description(desc);
        }
        if let Some(a11y_id) = self.accessibility_id {
            host = host.accessibility_id(a11y_id);
        }

        let fire_cancel = fire_close.clone();
        let p_focus = primary_focus.clone();
        let s_focus = secondary_focus.clone();
        let c_focus = close_focus.clone();
        let trap = host
            .focus_trap(self.id.clone(), &dialog_focus)
            .key_context("Dialog")
            .on_action(move |_: &Cancel, window, cx| {
                if close_on_escape {
                    cx.stop_propagation();
                    fire_cancel(window, cx);
                }
            })
            .on_action(move |_: &Confirm, window, cx| {
                if p_focus.is_focused(window) && primary_enabled {
                    cx.stop_propagation();
                    fire_primary(window, cx);
                } else if s_focus.is_focused(window) && secondary_enabled {
                    cx.stop_propagation();
                    fire_secondary(window, cx);
                } else if c_focus.is_focused(window) && close_enabled {
                    cx.stop_propagation();
                    fire_close(window, cx);
                } else {
                    match default_button {
                        ContentDialogButton::Primary if primary_enabled => {
                            cx.stop_propagation();
                            fire_primary(window, cx);
                        }
                        ContentDialogButton::Secondary if secondary_enabled => {
                            cx.stop_propagation();
                            fire_secondary(window, cx);
                        }
                        ContentDialogButton::Close if close_enabled => {
                            cx.stop_propagation();
                            fire_close(window, cx);
                        }
                        _ => {}
                    }
                }
            })
            .child(scrim)
            .child(surface);

        let inherited = ThemeScope::inherit(trap, window, cx);
        deferred(
            anchored()
                .position(point(px(0.0), px(0.0)))
                .child(inherited),
        )
        .with_priority(50)
        .into_any_element()
    }
}
