use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyElement, App, Corners, ElementId, FocusHandle, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, Window, canvas, div, prelude::FluentBuilder as _, px,
};
use gpui_base::{Collapsible, LogicalStyledExt as _, TestSupportExt as _};
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, CornerRadiusRole, Direction, EasingCurve, FocusVisual,
    MaterialSurface, MotionDuration, MotionSpec, animate, animate_with_status,
    current_winui_strings, current_winui_theme, resolve_color_role,
};
use gpui_winui_icons::IconName;

use crate::{
    chrome::{PointerState, attach_pointer_tracking, faster_motion_spec, lerp_hsla},
    display::{Icon, TextBlock},
};

/// Direction in which a WinUI 3 [`Expander`] reveals its content panel relative to its header.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ExpandDirection {
    /// Expands downward below the header (default).
    #[default]
    Down,
    /// Expands upward above the header.
    Up,
}

type ExpandChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// WinUI 3 collapsible header card + expandable content panel backed by `gpui_base::Collapsible`.
///
/// Features smooth 250 ms reveal animation (`MotionDuration::Normal`, `EasingCurve::FastOutSlowIn`),
/// animated chevron rotation, accessible `aria_expanded` state, keyboard `Enter`/`Space` toggling,
/// and two-layer keyboard [`FocusVisual`].
#[derive(IntoElement)]
pub struct Expander {
    id: ElementId,
    direction: ExpandDirection,
    expanded: bool,
    disabled: bool,
    icon: Option<IconName>,
    title: Option<SharedString>,
    subtitle: Option<SharedString>,
    header: Option<AnyElement>,
    content: Vec<AnyElement>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
    on_change: Option<ExpandChangeHandler>,
    corner_radii: Option<Corners<Pixels>>,
    attached_bottom_only: bool,
    header_background: Option<ColorRole>,
}

impl Expander {
    /// Creates a controlled [`Expander`] with a stable [`ElementId`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            direction: ExpandDirection::Down,
            expanded: false,
            disabled: false,
            icon: None,
            title: None,
            subtitle: None,
            header: None,
            content: Vec::new(),
            accessibility_label: None,
            accessibility_id: None,
            focus_handle: None,
            on_change: None,
            corner_radii: None,
            attached_bottom_only: false,
            header_background: None,
        }
    }

    /// Sets whether the expander opens downward (`Down`) or upward (`Up`).
    pub fn expand_direction(mut self, direction: ExpandDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Sets the controlled expanded state (`true` shows content body).
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    /// Disables header toggling and projects AccessKit disabled state.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets an optional leading icon in the default title/subtitle header.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the primary header title text.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets optional secondary caption text under the header title.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Supplies a custom header content element (overrides `title`/`subtitle`).
    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    /// Sets the collapsible body content (alternatively append via `.child(...)`).
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content.push(content.into_any_element());
        self
    }

    /// Sets the accessible name of the expander header button.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` on the expander header toggle button.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Associates a caller-owned [`FocusHandle`] with the expander header button.
    pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.focus_handle = Some(handle.clone());
        self
    }

    /// Callback invoked with the requested next expanded state (`!expanded`) on activation.
    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Overrides the outer corner radius uniformly (defaults to `ControlCornerRadius`, `4 epx`).
    pub fn corner_radius(mut self, radius: Pixels) -> Self {
        self.corner_radii = Some(Corners::all(radius));
        self
    }

    /// Overrides individual outer corner radii (e.g. `CornerRadius(0, 0, 8, 8)` when attached
    /// flush beneath a card such as `ControlExample`).
    pub fn corner_radii(mut self, radii: Corners<Pixels>) -> Self {
        self.corner_radii = Some(radii);
        self
    }

    /// Configures this [`Expander`] to attach flush underneath another card: sets outer corners
    /// to `CornerRadius(0, 0, 8, 8)` (unless overridden via [`Self::corner_radii`]) and omits the
    /// top `1px` border to avoid a doubled seam.
    pub fn attached_bottom_only(mut self, attached: bool) -> Self {
        self.attached_bottom_only = attached;
        self
    }

    /// Overrides the header background [`ColorRole`] (defaults to `CardBackgroundFillDefault`).
    pub fn header_background(mut self, role: ColorRole) -> Self {
        self.header_background = Some(role);
        self
    }
}

impl ParentElement for Expander {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

impl RenderOnce for Expander {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let strings = current_winui_strings(window, cx);
        let metrics = theme.layout.metrics();
        let disabled = self.disabled;
        let expanded = self.expanded;
        let direction = self.direction;

        let reduced_motion = cx.reduce_motion() || theme.motion.reduced_motion;
        let is_rtl = theme.layout.direction == Direction::Rtl;
        let spec = MotionSpec::resolve(
            MotionDuration::Normal,
            EasingCurve::FastOutSlowIn,
            reduced_motion,
        );
        let progress = animate_with_status(
            (self.id.clone(), "winui-expander-progress"),
            if expanded { 1.0 } else { 0.0 },
            spec,
            window,
            cx,
        );

        let focus_handle = self.focus_handle.unwrap_or_else(|| {
            window
                .use_keyed_state((self.id.clone(), "winui-expander-focus"), cx, |_, cx| {
                    cx.focus_handle()
                })
                .read(cx)
                .clone()
        });
        let focus_visible =
            !disabled && focus_handle.is_focused(window) && window.last_input_was_keyboard();

        let header_bg = resolve_color_role(
            if disabled {
                ColorRole::ControlFillDisabled
            } else {
                self.header_background
                    .unwrap_or(ColorRole::CardBackgroundFillDefault)
            },
            &theme,
        );
        let content_bg = resolve_color_role(ColorRole::CardBackgroundFillSecondary, &theme);
        let border_color = resolve_color_role(ColorRole::CardStrokeDefault, &theme);
        let divider_color = resolve_color_role(ColorRole::DividerStrokeDefault, &theme);
        let fg = resolve_color_role(
            if disabled {
                ColorRole::TextFillDisabled
            } else {
                ColorRole::TextFillPrimary
            },
            &theme,
        );
        let chevron_rest_bg = resolve_color_role(ColorRole::SubtleFillTransparent, &theme);
        let chevron_hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, &theme);
        let chevron_press_bg = resolve_color_role(ColorRole::SubtleFillTertiary, &theme);
        let focus_visual = FocusVisual::from_theme(&theme);

        let header_min_h = px(metrics.expander_header_height);
        let control_radius = MaterialSurface::corner_radius_pixels(CornerRadiusRole::Control);
        let overlay_radius = MaterialSurface::corner_radius_pixels(CornerRadiusRole::Overlay);
        let outer_corners = self.corner_radii.unwrap_or_else(|| {
            if self.attached_bottom_only {
                Corners {
                    top_left: px(0.0),
                    top_right: px(0.0),
                    bottom_right: overlay_radius,
                    bottom_left: overlay_radius,
                }
            } else {
                Corners::all(control_radius)
            }
        });
        let is_open_or_animating = expanded || progress.is_running();

        let effective_label = self
            .accessibility_label
            .or_else(|| self.title.clone())
            .unwrap_or_else(|| {
                SharedString::from(
                    if expanded {
                        strings.collapse.as_ref()
                    } else {
                        strings.expand.as_ref()
                    }
                    .to_owned(),
                )
            });

        let header_content = if let Some(custom) = self.header {
            custom
        } else {
            let mut row = div().flex().items_center().gap(px(12.0)).flex_1().min_w_0();
            row = if is_rtl {
                row.flex_row_reverse()
            } else {
                row.flex_row_dir(cx)
            };
            if let Some(icon) = self.icon {
                row = row.child(Icon::new(icon).size(px(18.0)).color(fg));
            }
            let mut text_col = div().flex().flex_col().gap(px(2.0)).flex_1().min_w_0();
            if let Some(title) = self.title {
                let mut t = TextBlock::body(title);
                if disabled {
                    t = t.color(ColorRole::TextFillDisabled);
                }
                text_col = text_col.child(t);
            }
            if let Some(subtitle) = self.subtitle {
                let mut s = TextBlock::caption(subtitle).wrap(true);
                if disabled {
                    s = s.color(ColorRole::TextFillDisabled);
                }
                text_col = text_col.child(s);
            }
            row.child(text_col).into_any_element()
        };

        let is_interactive = self.on_change.is_some() && !disabled;
        let pointer_state = PointerState::use_state(&self.id, window, cx);
        let (hovered, pressed) = PointerState::snapshot(&pointer_state, !is_interactive, cx);
        let pointer_spec = if is_interactive {
            faster_motion_spec(&theme)
        } else {
            MotionSpec::Instant
        };
        let hover_t = animate(
            ElementId::NamedChild(self.id.clone().into(), "hover-mix".into()),
            if is_interactive && (hovered || pressed) {
                1.0
            } else {
                0.0
            },
            pointer_spec,
            window,
            cx,
        );
        let press_t = animate(
            ElementId::NamedChild(self.id.clone().into(), "press-mix".into()),
            if is_interactive && pressed { 1.0 } else { 0.0 },
            pointer_spec,
            window,
            cx,
        );
        let animated_chevron_bg = if is_interactive {
            lerp_hsla(
                lerp_hsla(chevron_rest_bg, chevron_hover_bg, hover_t),
                chevron_press_bg,
                press_t,
            )
        } else {
            chevron_rest_bg
        };

        let chevron_icon = match (direction, progress.value >= 0.5) {
            (ExpandDirection::Down, false) | (ExpandDirection::Up, true) => IconName::ChevronDown,
            (ExpandDirection::Down, true) | (ExpandDirection::Up, false) => IconName::ChevronUp,
        };
        let chevron_badge = div()
            .flex()
            .items_center()
            .justify_center()
            .size(px(32.0))
            .rounded(control_radius)
            .bg(animated_chevron_bg)
            .flex_shrink_0()
            .child(Icon::new(chevron_icon).size(px(12.0)).color(fg));

        let header_corners = match (direction, is_open_or_animating) {
            (_, false) => outer_corners,
            (ExpandDirection::Down, true) => Corners {
                top_left: outer_corners.top_left,
                top_right: outer_corners.top_right,
                bottom_right: px(0.0),
                bottom_left: px(0.0),
            },
            (ExpandDirection::Up, true) => Corners {
                top_left: px(0.0),
                top_right: px(0.0),
                bottom_right: outer_corners.bottom_right,
                bottom_left: outer_corners.bottom_left,
            },
        };

        let mut header_btn = div()
            .id(self.id.clone())
            .test_support()
            .relative()
            .role(Role::Button)
            .aria_label(effective_label)
            .aria_expanded(expanded)
            .w_full()
            .min_h(header_min_h)
            .px(px(16.0))
            .py(px(if metrics.control_height <= 26.0 {
                4.0
            } else {
                8.0
            }))
            .bg(header_bg)
            .text_color(fg)
            .rounded_tl(header_corners.top_left)
            .rounded_tr(header_corners.top_right)
            .rounded_br(header_corners.bottom_right)
            .rounded_bl(header_corners.bottom_left)
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.0));
        header_btn = if is_rtl {
            header_btn.flex_row_reverse()
        } else {
            header_btn.flex_row_dir(cx)
        };

        if let Some(a11y_id) = self.accessibility_id {
            header_btn = header_btn.accessibility_id(a11y_id);
        }
        if !disabled {
            header_btn = header_btn.track_focus(&focus_handle);
        }

        if let Some(on_change) = self.on_change
            && !disabled
        {
            let next = !expanded;
            let on_key = on_change.clone();
            let on_a11y_click = on_change.clone();
            let on_a11y_expand = on_change.clone();
            let on_a11y_collapse = on_change.clone();
            header_btn = attach_pointer_tracking(header_btn, pointer_state, false)
                .on_click(move |_, window, cx| {
                    on_change(next, window, cx);
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                        cx.stop_propagation();
                        on_key(next, window, cx);
                    }
                })
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    on_a11y_click(next, window, cx);
                })
                .on_a11y_action(AccessibleAction::Expand, move |_, window, cx| {
                    if !expanded {
                        on_a11y_expand(true, window, cx);
                    }
                })
                .on_a11y_action(AccessibleAction::Collapse, move |_, window, cx| {
                    if expanded {
                        on_a11y_collapse(false, window, cx);
                    }
                });
        }

        header_btn = header_btn.child(header_content).child(chevron_badge);

        if focus_visible {
            header_btn = header_btn.child(
                canvas(
                    |bounds, _, _| bounds,
                    move |bounds, _, window, _| {
                        focus_visual.paint(bounds, header_corners, window);
                    },
                )
                .absolute()
                .inset_0(),
            );
        }

        let header_el = header_btn.a11y_disabled(disabled);

        let body_panel = {
            let mut body = div()
                .w_full()
                .p(px(16.0))
                .bg(content_bg)
                .text_color(fg)
                .children(self.content);
            body = match direction {
                ExpandDirection::Down => body.border_t_1().border_color(divider_color),
                ExpandDirection::Up => body.border_b_1().border_color(divider_color),
            };
            body
        };

        let mut collapsible = Collapsible::new()
            .open(expanded)
            .w_full()
            .flex()
            .flex_col()
            .when(self.attached_bottom_only, |this| {
                this.border_l_1().border_r_1().border_b_1()
            })
            .when(!self.attached_bottom_only, |this| this.border_1())
            .border_color(border_color)
            .rounded_tl(outer_corners.top_left)
            .rounded_tr(outer_corners.top_right)
            .rounded_br(outer_corners.bottom_right)
            .rounded_bl(outer_corners.bottom_left)
            .overflow_hidden();

        if is_open_or_animating {
            collapsible = collapsible.reveal((self.id, "winui-expander-reveal"), progress.value);
        }

        match direction {
            ExpandDirection::Down => collapsible.child(header_el).content(body_panel),
            ExpandDirection::Up => collapsible.content(body_panel).child(header_el),
        }
    }
}
