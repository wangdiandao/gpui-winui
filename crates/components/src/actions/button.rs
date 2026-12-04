//! WinUI 3 [`Button`] control and [`ButtonStyle`] variants.

use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyElement, App, ClickEvent, ElementId, Entity, FocusHandle, IntoElement,
    KeyboardClickEvent, ParentElement as _, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Styled, Window, div, px,
};
use gpui_winui_foundation::{
    ControlColors, Direction, FocusVisual, InteractionSource, ThemeMode, TypeRole,
    current_winui_theme, text_style,
};
use gpui_winui_icons::IconName;

use crate::{
    chrome::{
        PointerState, animated_control_colors, attach_pointer_tracking, control_corners,
        control_radius, interaction_state, is_keyboard_focus_visible, paint_control_chrome,
        record_interaction, resolve_focus_handle,
    },
    display::Icon,
    popup_scope::{current_flyout_dismiss, current_flyout_trigger},
};

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Visual style variant of a WinUI 3 [`Button`], [`super::RepeatButton`], or [`super::DropDownButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonStyle {
    /// Standard WinUI 3 button (`ControlFill*` + directional `ControlElevationBorder`).
    #[default]
    Standard,
    /// Emphasized primary action button (`AccentFill*` + `AccentControlElevationBorder`).
    Accent,
    /// Borderless subtle button (`SubtleFillTransparent` at rest, `SubtleFillSecondary` on hover).
    Subtle,
}

impl ButtonStyle {
    /// Resolves WinUI 3 fill, foreground, and directional elevation border colors for this style.
    pub(crate) fn colors(
        self,
        theme: &gpui_winui_foundation::WinUiTheme,
        hovered: bool,
        pressed: bool,
        disabled: bool,
    ) -> ControlColors {
        match self {
            Self::Standard => ControlColors::standard(theme, hovered, pressed, disabled),
            Self::Accent => ControlColors::accent(theme, hovered, pressed, disabled),
            Self::Subtle => ControlColors::subtle(theme, hovered, pressed, disabled),
        }
    }

    /// Resolves WinUI 3 fill, foreground, and directional elevation border colors with
    /// `83 ms` (`MotionDuration::Faster`) hover/press micro-interaction interpolation.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn animated_colors(
        self,
        id: &ElementId,
        theme: &gpui_winui_foundation::WinUiTheme,
        hovered: bool,
        pressed: bool,
        disabled: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> ControlColors {
        animated_control_colors(
            id,
            self.colors(theme, false, false, false),
            self.colors(theme, true, false, false),
            self.colors(theme, true, true, false),
            self.colors(theme, false, false, true),
            hovered,
            pressed,
            disabled,
            theme,
            window,
            cx,
        )
    }

    /// Returns whether this style paints a directional elevation border.
    pub(crate) fn paints_border(
        self,
        theme: &gpui_winui_foundation::WinUiTheme,
        hovered: bool,
        pressed: bool,
    ) -> bool {
        match self {
            Self::Standard | Self::Accent => true,
            Self::Subtle => theme.mode() == ThemeMode::HighContrast && (hovered || pressed),
        }
    }
}

/// WinUI 3 push button supporting [`ButtonStyle::Standard`], [`ButtonStyle::Accent`], and
/// [`ButtonStyle::Subtle`], optional leading/trailing Fluent icons, custom content, and a
/// width-preserving loading state.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: Option<SharedString>,
    style_variant: ButtonStyle,
    leading_icon: Option<IconName>,
    trailing_icon: Option<IconName>,
    content: Option<AnyElement>,
    loading: bool,
    disabled: bool,
    on_click: Option<ClickHandler>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
    interaction_source: Option<Entity<InteractionSource>>,
}

impl Button {
    /// Creates a new [`Button`] with [`ButtonStyle::Standard`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            style_variant: ButtonStyle::Standard,
            leading_icon: None,
            trailing_icon: None,
            content: None,
            loading: false,
            disabled: false,
            on_click: None,
            accessibility_label: None,
            accessibility_id: None,
            focus_handle: None,
            interaction_source: None,
        }
    }

    /// Sets the button's visible text label.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the visual [`ButtonStyle`] variant.
    pub fn style_variant(mut self, style: ButtonStyle) -> Self {
        self.style_variant = style;
        self
    }

    /// Applies [`ButtonStyle::Standard`].
    pub fn standard(self) -> Self {
        self.style_variant(ButtonStyle::Standard)
    }

    /// Applies [`ButtonStyle::Accent`].
    pub fn accent(self) -> Self {
        self.style_variant(ButtonStyle::Accent)
    }

    /// Applies [`ButtonStyle::Subtle`].
    pub fn subtle(self) -> Self {
        self.style_variant(ButtonStyle::Subtle)
    }

    /// Places a Fluent icon before the label (automatically mirrors in RTL).
    pub fn leading_icon(mut self, icon: IconName) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    /// Places a Fluent icon after the label (automatically mirrors in RTL).
    pub fn trailing_icon(mut self, icon: IconName) -> Self {
        self.trailing_icon = Some(icon);
        self
    }

    /// Replaces the default icon/label layout with arbitrary custom content.
    pub fn content(mut self, element: impl IntoElement) -> Self {
        self.content = Some(element.into_any_element());
        self
    }

    /// Enables controlled busy/loading presentation while preserving the button's resting width.
    ///
    /// While `loading` is `true`, activation is suppressed and an inline progress indicator
    /// overlays the hidden resting content.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Disables pointer and keyboard activation and applies disabled Fluent styling.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Registers a click handler invoked on pointer activation or Enter/Space.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Sets the accessible name exposed to Windows UIA and assistive technologies.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` (`author_id`) for unambiguous targeting.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Uses a caller-owned [`FocusHandle`] for keyboard focus and observation.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus_handle = Some(focus.clone());
        self
    }

    /// Connects a passive [`InteractionSource`] observer to this button.
    pub fn interaction_source(mut self, source: &Entity<InteractionSource>) -> Self {
        self.interaction_source = Some(source.clone());
        self
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let metrics = theme.layout.metrics();
        let effective_disabled = self.disabled || self.loading;

        let pointer_state = PointerState::use_state(&self.id, window, cx);
        let (hovered, pressed) = PointerState::snapshot(&pointer_state, effective_disabled, cx);
        let focus_handle = resolve_focus_handle(&self.id, self.focus_handle.as_ref(), window, cx);
        let focus_visible = is_keyboard_focus_visible(&focus_handle, effective_disabled, window);

        record_interaction(
            self.interaction_source.as_ref(),
            &self.id,
            interaction_state(hovered, pressed, focus_visible, effective_disabled, false),
            window,
            cx,
        );

        let colors = self.style_variant.animated_colors(
            &self.id,
            &theme,
            hovered,
            pressed,
            effective_disabled,
            window,
            cx,
        );
        let border = self
            .style_variant
            .paints_border(&theme, hovered, pressed)
            .then_some(colors.border);
        let focus_visual = focus_visible.then(|| FocusVisual::from_theme(&theme));

        let a11y_label = self.accessibility_label.or_else(|| self.label.clone());
        let is_rtl = theme.layout.direction == Direction::Rtl;
        let content_gap = px(metrics.item_spacing.min(6.0));

        let mut inner = div()
            .flex()
            .items_center()
            .justify_center()
            .gap(content_gap);
        if is_rtl {
            inner = inner.flex_row_reverse();
        } else {
            inner = inner.flex_row();
        }
        if let Some(custom) = self.content {
            inner = inner.child(custom);
        } else {
            if let Some(icon) = self.leading_icon {
                inner = inner.child(Icon::new(icon).size(px(16.0)).color(colors.foreground));
            }
            if let Some(label) = self.label {
                inner = inner.child(
                    text_style(div(), TypeRole::Body, window, cx)
                        .text_color(colors.foreground)
                        .child(label),
                );
            }
            if let Some(icon) = self.trailing_icon {
                inner = inner.child(Icon::new(icon).size(px(16.0)).color(colors.foreground));
            }
        }

        if self.loading {
            inner = inner.opacity(0.0);
        }

        let mut button = gpui_base::Button::new(self.id)
            .disabled(effective_disabled)
            .track_focus(&focus_handle)
            .relative()
            .min_h(px(metrics.control_height))
            .px(px(metrics.padding_horizontal))
            .py(px(metrics.padding_vertical))
            .rounded(control_radius())
            .bg(colors.background)
            .text_color(colors.foreground)
            .cursor(if effective_disabled {
                gpui::CursorStyle::Arrow
            } else {
                gpui::CursorStyle::PointingHand
            });

        let flyout_trigger = (!effective_disabled).then(current_flyout_trigger).flatten();
        let flyout_dismiss = (!effective_disabled && flyout_trigger.is_none())
            .then(current_flyout_dismiss)
            .flatten();

        if let Some(label) = a11y_label {
            button = button.accessibility_label(label);
        }
        if let Some(a11y_id) = self.accessibility_id {
            button = button.accessibility_id(a11y_id);
        }
        if let Some(binding) = flyout_trigger {
            let is_open = binding.is_open;
            let on_click = self.on_click;
            if let Some(pointer_click) = on_click.clone() {
                button = button.on_click(move |event, window, cx| pointer_click(event, window, cx));
            }
            let a11y_toggle = binding.set_open.clone();
            let a11y_expand = binding.set_open.clone();
            let a11y_collapse = binding.set_open;
            button = button
                .aria_expanded(is_open)
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    if let Some(cb) = &on_click {
                        let event = ClickEvent::Keyboard(KeyboardClickEvent::default());
                        cb(&event, window, cx);
                    }
                    a11y_toggle(!is_open, window, cx);
                })
                .on_a11y_action(AccessibleAction::Expand, move |_, window, cx| {
                    if !is_open {
                        a11y_expand(true, window, cx);
                    }
                })
                .on_a11y_action(AccessibleAction::Collapse, move |_, window, cx| {
                    if is_open {
                        a11y_collapse(false, window, cx);
                    }
                });
        } else if let Some(dismiss) = flyout_dismiss {
            let on_click = self.on_click;
            let pointer_click = on_click.clone();
            let pointer_dismiss = dismiss.clone();
            let a11y_click = on_click;
            let a11y_dismiss = dismiss;
            button = button
                .on_click(move |event, window, cx| {
                    if let Some(cb) = &pointer_click {
                        cb(event, window, cx);
                    }
                    pointer_dismiss(window, cx);
                })
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    if let Some(cb) = &a11y_click {
                        let event = ClickEvent::Keyboard(KeyboardClickEvent::default());
                        cb(&event, window, cx);
                    }
                    a11y_dismiss(window, cx);
                });
        } else if let Some(on_click) = self.on_click {
            let a11y_click = on_click.clone();
            let a11y_focus = focus_handle.clone();
            button = button.on_click(move |event, window, cx| on_click(event, window, cx));
            if !effective_disabled {
                button = button.on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    a11y_focus.focus(window, cx);
                    let event = ClickEvent::Keyboard(KeyboardClickEvent::default());
                    a11y_click(&event, window, cx);
                    window.refresh();
                });
            }
        } else if !effective_disabled {
            // Ensure enabled buttons without an explicit `on_click` callback still expose
            // Windows UIA `InvokePattern` and focus cleanly on activation.
            let a11y_focus = focus_handle.clone();
            button = button.on_click(|_, _, _| {}).on_a11y_action(
                AccessibleAction::Click,
                move |_, window, cx| {
                    a11y_focus.focus(window, cx);
                    window.refresh();
                },
            );
        }

        button = attach_pointer_tracking(button, pointer_state, effective_disabled);

        button = button.child(inner);
        if self.loading {
            let dot_color = colors.foreground;
            button = button.child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(4.0))
                    .child(div().size(px(4.0)).rounded_full().bg(dot_color))
                    .child(
                        div()
                            .size(px(4.0))
                            .rounded_full()
                            .bg(dot_color.opacity(0.65)),
                    )
                    .child(
                        div()
                            .size(px(4.0))
                            .rounded_full()
                            .bg(dot_color.opacity(0.35)),
                    ),
            );
        }
        button.child(paint_control_chrome(
            border,
            control_corners(),
            focus_visual,
        ))
    }
}
