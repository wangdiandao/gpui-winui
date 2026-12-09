use std::rc::Rc;

use gpui::{
    AccessibleAction, Anchor, AnyElement, App, ClickEvent, Corners, ElementId, FocusHandle,
    InteractiveElement as _, IntoElement, KeyDownEvent, ParentElement, PathBuilder, Pixels,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled, Window, anchored,
    canvas, deferred, div, point, px,
};
use gpui_base::{Button as BaseButton, LogicalStyledExt as _, Popup, TestSupportExt as _};
use gpui_winui_foundation::{
    Backdrop, ColorRole, ControlColors, CornerRadiusRole, Density, Direction, EasingCurve,
    FocusVisual, MaterialContext, MaterialSurface, MotionDuration, RetargetTransition, ThemeMode,
    ThemeScope, TypeRole, WinUiTheme, current_winui_strings, current_winui_theme,
    resolve_color_role, system_transparency_enabled, text_style,
};
use gpui_winui_icons::IconName;

use crate::{
    chrome::{PointerState, animated_control_colors, attach_pointer_tracking},
    display::Icon,
};

use super::{OverlayButtonStyle, focus_visual_overlay, overlay_button, resolve_popup_anchor};

type TeachingTipActionCallback = Rc<dyn Fn(&mut Window, &mut App)>;
type OpenChangeCallback = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Logical placement of a WinUI 3 [`TeachingTip`] relative to its target (or viewport when non-targeted).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TeachingTipPlacement {
    /// Automatically places above the target (`Top`) or at the viewport bottom-end when non-targeted.
    #[default]
    Auto,
    /// Above the target with a downward-pointing beak.
    Top,
    /// Below the target with an upward-pointing beak.
    Bottom,
    /// Leading inline side of the target (left in LTR, right in RTL) with an end-pointing beak.
    Start,
    /// Trailing inline side of the target (right in LTR, left in RTL) with a start-pointing beak.
    End,
}

impl TeachingTipPlacement {
    const fn to_anchor(self) -> Anchor {
        match self {
            Self::Auto | Self::Top => Anchor::BottomCenter,
            Self::Bottom => Anchor::TopCenter,
            Self::Start => Anchor::RightCenter,
            Self::End => Anchor::LeftCenter,
        }
    }
}

/// WinUI 3 targeted (with directional beak/tail) or non-targeted callout surface supporting
/// a hero content slot, icon, title, subtitle, action and close buttons, and optional light-dismiss.
#[derive(IntoElement)]
pub struct TeachingTip {
    id: ElementId,
    open: bool,
    target: Option<AnyElement>,
    placement: TeachingTipPlacement,
    hero_content: Option<AnyElement>,
    icon: Option<IconName>,
    title: Option<SharedString>,
    subtitle: Option<SharedString>,
    action_button_text: Option<SharedString>,
    close_button_text: Option<SharedString>,
    action_button_accessibility_id: Option<SharedString>,
    close_button_accessibility_id: Option<SharedString>,
    dismiss_button_accessibility_id: Option<SharedString>,
    is_light_dismiss_enabled: bool,
    max_width: Pixels,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    children: Vec<AnyElement>,
    on_action: Option<TeachingTipActionCallback>,
    on_close: Option<TeachingTipActionCallback>,
    on_open_change: Option<OpenChangeCallback>,
}

impl TeachingTip {
    /// Creates a new [`TeachingTip`] identified by `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: false,
            target: None,
            placement: TeachingTipPlacement::Auto,
            hero_content: None,
            icon: None,
            title: None,
            subtitle: None,
            action_button_text: None,
            close_button_text: None,
            action_button_accessibility_id: None,
            close_button_accessibility_id: None,
            dismiss_button_accessibility_id: None,
            is_light_dismiss_enabled: false,
            max_width: px(336.0),
            accessibility_label: None,
            accessibility_id: None,
            children: Vec::new(),
            on_action: None,
            on_close: None,
            on_open_change: None,
        }
    }

    /// Controls whether the teaching tip callout is currently open.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Anchors this teaching tip to `target` and renders a directional beak pointing toward it.
    ///
    /// Omit this call for a non-targeted floating callout anchored at the viewport edge.
    pub fn target(mut self, target: impl IntoElement) -> Self {
        self.target = Some(target.into_any_element());
        self
    }

    /// Sets the preferred logical [`TeachingTipPlacement`].
    pub fn placement(mut self, placement: TeachingTipPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Sets a full-bleed hero banner element rendered at the top of the callout.
    pub fn hero_content(mut self, hero: impl IntoElement) -> Self {
        self.hero_content = Some(hero.into_any_element());
        self
    }

    /// Sets an optional Fluent [`IconName`] displayed next to the title.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the callout title (`BodyStrong`).
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the callout subtitle (`Body`, wrapped).
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Configures the primary Accent action button and its activation callback.
    pub fn action_button(
        mut self,
        label: impl Into<SharedString>,
        on_action: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.action_button_text = Some(label.into());
        self.on_action = Some(Rc::new(on_action));
        self
    }

    /// Configures the secondary close button label and optional callback.
    pub fn close_button(
        mut self,
        label: impl Into<SharedString>,
        on_close: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.close_button_text = Some(label.into());
        self.on_close = Some(Rc::new(on_close));
        self
    }

    /// Sets the close button label while routing dismissal to [`Self::on_close`] / [`Self::on_open_change`].
    pub fn close_button_text(mut self, label: impl Into<SharedString>) -> Self {
        self.close_button_text = Some(label.into());
        self
    }

    /// Sets an explicit Windows UIA `AutomationId` on the action button.
    pub fn action_button_accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.action_button_accessibility_id = Some(id.into());
        self
    }

    /// Sets an explicit Windows UIA `AutomationId` on the footer close button.
    pub fn close_button_accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.close_button_accessibility_id = Some(id.into());
        self
    }

    /// Sets an explicit Windows UIA `AutomationId` on the top-end dismiss (`×`) button.
    pub fn dismiss_button_accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.dismiss_button_accessibility_id = Some(id.into());
        self
    }

    /// Enables or disables light-dismiss behavior (click outside or `Escape` dismisses the tip).
    pub fn is_light_dismiss_enabled(mut self, enabled: bool) -> Self {
        self.is_light_dismiss_enabled = enabled;
        self
    }

    /// Overrides the maximum callout width (defaults to `336 epx`).
    pub fn max_width(mut self, width: impl Into<Pixels>) -> Self {
        self.max_width = width.into();
        self
    }

    /// Sets the accessible name exposed on the teaching tip container (defaults to [`Self::title`]).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` exposed on the teaching tip container.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a callback invoked when the action button is clicked.
    pub fn on_action(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_action = Some(Rc::new(handler));
        self
    }

    /// Registers a callback invoked when the teaching tip is closed.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// Registers a callback invoked when the teaching tip requests an open-state change.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    fn derived_id(base: Option<&SharedString>, suffix: &str) -> Option<SharedString> {
        base.map(|root| SharedString::from(format!("{root}.{suffix}")))
    }
}

impl ParentElement for TeachingTip {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Subtle entrance/exit travel distance (`8 epx`) matching WinUI 3 `PopupThemeTransition`.
const TEACHING_TIP_SLIDE_PX: f32 = 8.0;

struct TeachingTipMotionState {
    open_transition: RetargetTransition,
}

impl TeachingTipMotionState {
    fn new(initially_open: bool) -> Self {
        Self {
            open_transition: RetargetTransition::settled(if initially_open { 1.0 } else { 0.0 }),
        }
    }
}

/// Paints a directional WinUI 3 beak/tail triangle pointing toward the anchored target.
fn paint_beak(
    placement: TeachingTipPlacement,
    direction: Direction,
    theme: &WinUiTheme,
    window: &Window,
) -> AnyElement {
    let context = MaterialContext {
        active_window: window.is_window_active(),
        transparency_enabled: system_transparency_enabled(),
        native_backdrop_supported: cfg!(target_os = "windows"),
    };
    let resolved = Backdrop::resolve_desktop_acrylic(theme, context);
    let fill = resolved.fill;
    let stroke = resolved
        .border
        .unwrap_or_else(|| resolve_color_role(ColorRole::SurfaceStrokeFlyout, theme));
    let physical = match (placement, direction) {
        (TeachingTipPlacement::Auto | TeachingTipPlacement::Top, _) => 0u8, // beak at bottom pointing down
        (TeachingTipPlacement::Bottom, _) => 1u8, // beak at top pointing up
        (TeachingTipPlacement::Start, Direction::Ltr)
        | (TeachingTipPlacement::End, Direction::Rtl) => 2u8, // beak at right pointing right
        (TeachingTipPlacement::End, Direction::Ltr)
        | (TeachingTipPlacement::Start, Direction::Rtl) => 3u8, // beak at left pointing left
    };

    let (w, h) = match physical {
        0 | 1 => (px(16.0), px(8.0)),
        _ => (px(8.0), px(16.0)),
    };

    canvas(
        |bounds, _, _| bounds,
        move |bounds, _, window, _| {
            let x0 = bounds.origin.x;
            let y0 = bounds.origin.y;
            let x1 = bounds.origin.x + bounds.size.width;
            let y1 = bounds.origin.y + bounds.size.height;
            let cx = x0 + bounds.size.width * 0.5;
            let cy = y0 + bounds.size.height * 0.5;

            let (p0, tip, p2) = match physical {
                0 => (point(x0, y0), point(cx, y1), point(x1, y0)),
                1 => (point(x0, y1), point(cx, y0), point(x1, y1)),
                2 => (point(x0, y0), point(x1, cy), point(x0, y1)),
                _ => (point(x1, y0), point(x0, cy), point(x1, y1)),
            };

            let mut fill_builder = PathBuilder::fill();
            fill_builder.move_to(p0);
            fill_builder.line_to(tip);
            fill_builder.line_to(p2);
            fill_builder.close();
            if let Ok(path) = fill_builder.build() {
                window.paint_path(path, fill);
            }

            let mut stroke_builder = PathBuilder::stroke(px(1.0));
            stroke_builder.move_to(p0);
            stroke_builder.line_to(tip);
            stroke_builder.line_to(p2);
            if let Ok(path) = stroke_builder.build() {
                window.paint_path(path, stroke);
            }
        },
    )
    .w(w)
    .h(h)
    .flex_shrink_0()
    .into_any_element()
}

impl RenderOnce for TeachingTip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let strings = (*current_winui_strings(window, cx)).clone();
        let reduced_motion = cx.reduce_motion() || theme.motion.reduced_motion;

        let motion_state = window.use_keyed_state(
            (self.id.clone(), "winui-teaching-tip-motion"),
            cx,
            |_, _| TeachingTipMotionState::new(self.open),
        );
        let now = cx.background_executor().now();
        let target_progress = if self.open { 1.0 } else { 0.0 };
        let curve = if self.open {
            EasingCurve::FastOutSlowIn
        } else {
            EasingCurve::SlowOutFastIn
        };
        let (progress, animating) = motion_state.update(cx, |s, _| {
            if (s.open_transition.target() - target_progress).abs() > 1e-4 {
                s.open_transition.animate_curve(
                    target_progress,
                    MotionDuration::Fast,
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
            return match self.target {
                Some(target) => div().id(self.id).child(target).into_any_element(),
                None => div().into_any_element(),
            };
        }

        let tip_opacity = progress.clamp(0.0, 1.0);
        let slide_distance = TEACHING_TIP_SLIDE_PX * (1.0 - tip_opacity);
        let (slide_x, slide_y) = match (self.placement, theme.layout.direction) {
            (TeachingTipPlacement::Auto | TeachingTipPlacement::Top, _) => (0.0, slide_distance),
            (TeachingTipPlacement::Bottom, _) => (0.0, -slide_distance),
            (TeachingTipPlacement::Start, Direction::Ltr)
            | (TeachingTipPlacement::End, Direction::Rtl) => (slide_distance, 0.0),
            (TeachingTipPlacement::End, Direction::Ltr)
            | (TeachingTipPlacement::Start, Direction::Rtl) => (-slide_distance, 0.0),
        };

        let focus_handle: FocusHandle = window
            .use_keyed_state((self.id.clone(), "teaching-tip-focus"), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone();

        let is_compact = theme.layout.density == Density::Compact;
        let is_rtl = theme.layout.direction == Direction::Rtl;
        let pad = px(if is_compact { 10.0 } else { 12.0 });
        let overlay_radius = MaterialSurface::corner_radius_pixels(CornerRadiusRole::Overlay);
        let control_radius = MaterialSurface::corner_radius_pixels(CornerRadiusRole::Control);
        let fg = resolve_color_role(ColorRole::TextFillPrimary, &theme);
        let focus_visual = FocusVisual::from_theme(&theme);

        let on_action = self.on_action;
        let on_close = self.on_close;
        let on_open_change = self.on_open_change;
        let light_dismiss = self.is_light_dismiss_enabled;

        let fire_close: TeachingTipActionCallback = Rc::new({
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

        let fire_action: TeachingTipActionCallback = Rc::new({
            let on_action = on_action.clone();
            move |window, cx| {
                if let Some(cb) = on_action.as_ref() {
                    cb(window, cx);
                }
            }
        });

        // Header close glyph button (shown when non-light-dismiss or when no explicit footer close button).
        let show_top_close = !light_dismiss || self.close_button_text.is_none();
        let top_close_btn = show_top_close.then(|| {
            let close_focus = window
                .use_keyed_state((self.id.clone(), "tip-dismiss-focus"), cx, |_, cx| {
                    cx.focus_handle()
                })
                .read(cx)
                .clone();
            let dismiss_id: ElementId = (self.id.clone(), "dismiss").into();
            let close_pointer = PointerState::use_state(&dismiss_id, window, cx);
            let (close_hovered, close_pressed) = PointerState::snapshot(&close_pointer, false, cx);
            let subtle_rest = ControlColors::subtle(&theme, false, false, false);
            let subtle_hover = ControlColors::subtle(&theme, true, false, false);
            let subtle_press = ControlColors::subtle(&theme, false, true, false);
            let subtle_disabled = ControlColors::subtle(&theme, false, false, true);
            let close_colors = animated_control_colors(
                &dismiss_id,
                subtle_rest,
                subtle_hover,
                subtle_press,
                subtle_disabled,
                close_hovered,
                close_pressed,
                false,
                &theme,
                window,
                cx,
            );
            let fire = fire_close.clone();
            let fire_a11y = fire_close.clone();
            let dismiss_label = SharedString::from(format!(
                "{} {}",
                strings.close,
                self.title.as_deref().unwrap_or("teaching tip")
            ));
            let dismiss_a11y_id = self
                .dismiss_button_accessibility_id
                .clone()
                .or_else(|| Self::derived_id(self.accessibility_id.as_ref(), "dismiss"));

            let mut btn = BaseButton::new(dismiss_id)
                .accessibility_label(dismiss_label)
                .track_focus(&close_focus)
                .relative()
                .size(px(28.0))
                .rounded(control_radius)
                .bg(close_colors.background)
                .text_color(close_colors.foreground)
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    fire(window, cx);
                })
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    fire_a11y(window, cx);
                    window.refresh();
                })
                .child(
                    Icon::new(IconName::Dismiss)
                        .size(px(12.0))
                        .color(close_colors.foreground),
                )
                .child(focus_visual_overlay(
                    close_focus,
                    Corners::all(control_radius),
                    focus_visual,
                    false,
                ));
            btn = attach_pointer_tracking(btn, close_pointer, false);
            if let Some(id) = dismiss_a11y_id {
                btn = btn.accessibility_id(id);
            }
            btn.into_any_element()
        });

        let mut footer_buttons: Vec<AnyElement> = Vec::new();
        if let Some(action_label) = self.action_button_text {
            let fire = fire_action.clone();
            let a11y_id = self
                .action_button_accessibility_id
                .or_else(|| Self::derived_id(self.accessibility_id.as_ref(), "action"));
            let btn = overlay_button(
                (self.id.clone(), "action").into(),
                action_label,
                None,
                a11y_id,
                OverlayButtonStyle::Accent,
                false,
                None,
                &theme,
                window,
                cx,
                move |_: &ClickEvent, window, cx| {
                    cx.stop_propagation();
                    fire(window, cx);
                },
            );
            footer_buttons.push(div().flex_1().child(btn).into_any_element());
        }
        if let Some(close_label) = self.close_button_text {
            let fire = fire_close.clone();
            let a11y_id = self
                .close_button_accessibility_id
                .or_else(|| Self::derived_id(self.accessibility_id.as_ref(), "close"));
            let btn = overlay_button(
                (self.id.clone(), "close").into(),
                close_label,
                None,
                a11y_id,
                OverlayButtonStyle::Standard,
                false,
                None,
                &theme,
                window,
                cx,
                move |_: &ClickEvent, window, cx| {
                    cx.stop_propagation();
                    fire(window, cx);
                },
            );
            footer_buttons.push(div().flex_1().child(btn).into_any_element());
        }

        let mut header_row = div().flex().items_start().gap(px(10.0)).w_full();
        if is_rtl {
            header_row = header_row.flex_row_reverse();
        } else {
            header_row = header_row.flex_row_dir(cx);
        }
        if let Some(icon) = self.icon {
            header_row = header_row.child(
                div()
                    .pt(px(2.0))
                    .flex_shrink_0()
                    .child(Icon::new(icon).size(px(20.0)).color(fg)),
            );
        }
        header_row = header_row
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .children(self.title.clone().map(|title| {
                        text_style(div().min_w_0(), TypeRole::Subtitle, window, cx)
                            .text_color(fg)
                            .child(title)
                    }))
                    .children(self.subtitle.map(|sub| {
                        text_style(div().min_w_0(), TypeRole::Body, window, cx)
                            .whitespace_normal()
                            .text_color(fg)
                            .child(sub)
                    })),
            )
            .children(top_close_btn);

        let body_section = div()
            .p(pad)
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(header_row)
            .children(self.children)
            .children((!footer_buttons.is_empty()).then(|| {
                let mut row = div().flex().items_center().gap(px(8.0)).w_full();
                if is_rtl {
                    row = row.flex_row_reverse();
                } else {
                    row = row.flex_row_dir(cx);
                }
                row.children(footer_buttons)
            }));

        let card_label = self
            .accessibility_label
            .or(self.title)
            .unwrap_or_else(|| SharedString::from("Teaching tip"));
        let border_w = px(if theme.mode() == ThemeMode::HighContrast {
            2.0
        } else {
            1.0
        });
        let fire_escape = fire_close.clone();
        let fire_outside = fire_close;

        let base_card = if self.open {
            div()
                .id((self.id.clone(), "surface"))
                .test_support()
                .role(Role::Dialog)
                .aria_label(card_label)
                .track_focus(&focus_handle)
                .occlude()
        } else {
            div()
                .id((self.id.clone(), "exit-transition"))
                .test_support()
        };
        let mut card = MaterialSurface::desktop_acrylic(base_card, &theme, window)
            .text_color(fg)
            .rounded(overlay_radius)
            .min_w(px(320.0).min(self.max_width))
            .max_w(self.max_width)
            .overflow_hidden()
            .border(border_w)
            .flex()
            .flex_col()
            .children(self.hero_content.map(|hero| {
                div()
                    .w_full()
                    .rounded_t(overlay_radius)
                    .overflow_hidden()
                    .child(hero)
            }))
            .child(body_section);

        if self.open {
            card = card.on_key_down(move |event: &KeyDownEvent, window, cx| {
                if event.keystroke.key.as_str() == "escape" {
                    cx.stop_propagation();
                    fire_escape(window, cx);
                }
            });
            if let Some(a11y_id) = self.accessibility_id {
                card = card.accessibility_id(a11y_id);
            }
            if light_dismiss {
                card = card.on_mouse_down_out(move |_, window, cx| {
                    fire_outside(window, cx);
                });
            }
        }

        if let Some(target) = self.target {
            let beak = paint_beak(self.placement, theme.layout.direction, &theme, window);
            let combined = match (self.placement, theme.layout.direction) {
                (TeachingTipPlacement::Auto | TeachingTipPlacement::Top, _) => div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(card)
                    .child(div().mt(px(-1.0)).child(beak))
                    .into_any_element(),
                (TeachingTipPlacement::Bottom, _) => div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(div().mb(px(-1.0)).child(beak))
                    .child(card)
                    .into_any_element(),
                (TeachingTipPlacement::Start, Direction::Ltr)
                | (TeachingTipPlacement::End, Direction::Rtl) => div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .child(card)
                    .child(div().ml(px(-1.0)).child(beak))
                    .into_any_element(),
                (TeachingTipPlacement::End, Direction::Ltr)
                | (TeachingTipPlacement::Start, Direction::Rtl) => div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .child(div().mr(px(-1.0)).child(beak))
                    .child(card)
                    .into_any_element(),
            };

            let anchor = resolve_popup_anchor(self.placement.to_anchor(), &theme, cx);
            let animated = div()
                .relative()
                .left(px(slide_x))
                .top(px(slide_y))
                .opacity(tip_opacity)
                .child(combined);
            let inherited = ThemeScope::inherit(animated, window, cx);
            Popup::new(self.id, target)
                .anchor(anchor)
                .offset(px(8.0))
                .content(inherited)
                .into_any_element()
        } else {
            // Non-targeted floating callout positioned at viewport edge (respecting RTL).
            let viewport = window.viewport_size();
            let margin = px(20.0);
            let (anchor, pos) = match (self.placement, theme.layout.direction) {
                (TeachingTipPlacement::Top, _) => {
                    (Anchor::TopCenter, point(viewport.width * 0.5, margin))
                }
                (TeachingTipPlacement::Start, Direction::Ltr)
                | (TeachingTipPlacement::End, Direction::Rtl) => (
                    Anchor::BottomLeft,
                    point(margin, (viewport.height - margin).max(margin)),
                ),
                (
                    TeachingTipPlacement::Auto
                    | TeachingTipPlacement::Bottom
                    | TeachingTipPlacement::End,
                    Direction::Ltr,
                )
                | (
                    TeachingTipPlacement::Auto
                    | TeachingTipPlacement::Bottom
                    | TeachingTipPlacement::Start,
                    Direction::Rtl,
                ) => (
                    Anchor::BottomRight,
                    point(
                        (viewport.width - margin).max(margin),
                        (viewport.height - margin).max(margin),
                    ),
                ),
            };
            let animated = div()
                .relative()
                .left(px(slide_x))
                .top(px(slide_y))
                .opacity(tip_opacity)
                .child(card);
            let inherited = ThemeScope::inherit(animated, window, cx);
            deferred(anchored().anchor(anchor).position(pos).child(inherited))
                .with_priority(90)
                .into_any_element()
        }
    }
}
