//! WinUI 3 `SemanticZoom` dual-view (`ZoomedInView` / `ZoomedOutView`) switcher with smooth
//! scale/opacity transitions (respecting reduced motion), `Ctrl+-` / `Ctrl++` keyboard shortcuts,
//! header click toggle, and group jump callbacks.

use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyElement, App, ElementId, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement,
    Styled, Window, div, px,
};
use gpui_base::TestSupportExt as _;
use gpui_winui_components::display::{Icon, TextBlock};
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, ControlColors, EasingCurve, MotionDuration, TypeRole,
    animate_with_status, current_winui_theme, resolve_color_role,
};
use gpui_winui_icons::IconName;

use crate::{
    collections::helpers::control_radius,
    support::{
        PointerState, animated_control_colors, animated_hsla, apply_a11y, attach_pointer_tracking,
        focus_visual_overlay, is_activation_key, is_keyboard_focused,
        is_primary_shortcut_modifier, row_for_direction,
    },
};

type ViewChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;
type JumpToGroupHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type BoolSetter = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// One jump-list group tile shown in [`SemanticZoom`]'s default `ZoomedOutView`.
#[derive(Clone, Debug)]
pub struct SemanticZoomGroup {
    /// Stable group identifier reported in [`SemanticZoom::on_jump_to_group`].
    pub id: SharedString,
    /// Primary group label (e.g. `"A"`, `"B"`, or `"Favorites"`).
    pub label: SharedString,
    /// Optional secondary count or description caption.
    pub subtitle: Option<SharedString>,
    /// Disables jumping to this group (e.g. empty section).
    pub disabled: bool,
}

impl SemanticZoomGroup {
    /// Creates an enabled [`SemanticZoomGroup`].
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            subtitle: None,
            disabled: false,
        }
    }

    /// Sets optional secondary caption text (e.g. item count).
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Disables this group tile (e.g. for empty jump sections).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// WinUI 3 `SemanticZoom` dual-view zoom switcher toggling between `ZoomedInView` and
/// `ZoomedOutView` via header toggle, `Ctrl+-` / `Ctrl++` shortcuts, or jump-to-group tiles,
/// with smooth scale + opacity transitions that honor `reduced_motion`.
#[derive(IntoElement)]
pub struct SemanticZoom {
    id: ElementId,
    zoomed_in_view: Option<AnyElement>,
    zoomed_out_view: Option<AnyElement>,
    groups: Vec<SemanticZoomGroup>,
    header_title: Option<SharedString>,
    is_zoomed_in_view_active: Option<bool>,
    default_zoomed_in_view_active: bool,
    can_change_views: bool,
    disabled: bool,
    focus_handle: Option<FocusHandle>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_view_change_started: Option<ViewChangeHandler>,
    on_view_change_completed: Option<ViewChangeHandler>,
    on_jump_to_group: Option<JumpToGroupHandler>,
}

impl SemanticZoom {
    /// Creates a new [`SemanticZoom`] defaulting to `ZoomedInView` active with view switching enabled.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            zoomed_in_view: None,
            zoomed_out_view: None,
            groups: Vec::new(),
            header_title: None,
            is_zoomed_in_view_active: None,
            default_zoomed_in_view_active: true,
            can_change_views: true,
            disabled: false,
            focus_handle: None,
            accessibility_label: None,
            accessibility_id: None,
            on_view_change_started: None,
            on_view_change_completed: None,
            on_jump_to_group: None,
        }
    }

    /// Sets the detailed `ZoomedInView` content.
    pub fn zoomed_in_view(mut self, view: impl IntoElement) -> Self {
        self.zoomed_in_view = Some(view.into_any_element());
        self
    }

    /// Sets a custom `ZoomedOutView` overview content (overrides default [`Self::groups`] grid).
    pub fn zoomed_out_view(mut self, view: impl IntoElement) -> Self {
        self.zoomed_out_view = Some(view.into_any_element());
        self
    }

    /// Appends one jump-list [`SemanticZoomGroup`] rendered in the built-in `ZoomedOutView`.
    pub fn group(mut self, group: SemanticZoomGroup) -> Self {
        self.groups.push(group);
        self
    }

    /// Appends multiple jump-list [`SemanticZoomGroup`]s for the built-in `ZoomedOutView`.
    pub fn groups(mut self, groups: impl IntoIterator<Item = SemanticZoomGroup>) -> Self {
        self.groups.extend(groups);
        self
    }

    /// Sets the clickable header title that toggles between zoomed-in and zoomed-out views.
    pub fn header_title(mut self, title: impl Into<SharedString>) -> Self {
        self.header_title = Some(title.into());
        self
    }

    /// Controls whether `ZoomedInView` (`true`) or `ZoomedOutView` (`false`) is active.
    ///
    /// When omitted, [`SemanticZoom`] manages active view state internally.
    pub fn is_zoomed_in_view_active(mut self, zoomed_in: bool) -> Self {
        self.is_zoomed_in_view_active = Some(zoomed_in);
        self
    }

    /// Sets the initial active view for uncontrolled usage (defaults to `true`).
    pub fn default_zoomed_in_view_active(mut self, zoomed_in: bool) -> Self {
        self.default_zoomed_in_view_active = zoomed_in;
        self
    }

    /// Controls whether users can toggle between views (`SemanticZoom.CanChangeViews`, default `true`).
    pub fn can_change_views(mut self, can_change: bool) -> Self {
        self.can_change_views = can_change;
        self
    }

    /// Disables zoom switching and group jump interactions.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Associates a caller-owned [`FocusHandle`] with the container for `Ctrl+-` / `Ctrl++` shortcuts.
    pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.focus_handle = Some(handle.clone());
        self
    }

    /// Sets the accessible label for the semantic zoom region.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` prefix for the container and header toggle.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a callback invoked with the target `is_zoomed_in_view_active` boolean when a view switch begins.
    pub fn on_view_change_started(
        mut self,
        callback: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_view_change_started = Some(Rc::new(callback));
        self
    }

    /// Registers a callback invoked with the new `is_zoomed_in_view_active` boolean once a view switch finishes.
    pub fn on_view_change_completed(
        mut self,
        callback: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_view_change_completed = Some(Rc::new(callback));
        self
    }

    /// Registers a callback invoked when the user activates a [`SemanticZoomGroup`] in `ZoomedOutView`.
    pub fn on_jump_to_group(
        mut self,
        callback: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_jump_to_group = Some(Rc::new(callback));
        self
    }
}

impl RenderOnce for SemanticZoom {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let direction = theme.layout.direction;
        let radius = control_radius();
        let card_bg = resolve_color_role(ColorRole::CardBackgroundFillDefault, &theme);
        let card_border = resolve_color_role(ColorRole::CardStrokeDefault, &theme);
        let divider = resolve_color_role(ColorRole::DividerStrokeDefault, &theme);
        let tile_bg = resolve_color_role(ColorRole::ControlFillDefault, &theme);
        let tile_hover = resolve_color_role(ColorRole::ControlFillSecondary, &theme);
        let tile_active = resolve_color_role(ColorRole::ControlFillTertiary, &theme);
        let tile_disabled = resolve_color_role(ColorRole::ControlFillDisabled, &theme);
        let tile_border = resolve_color_role(ColorRole::ControlStrokeDefault, &theme);

        let internal_state = window.use_keyed_state(
            ElementId::Name(format!("{}-sz-active", self.id).into()),
            cx,
            |_, _| self.default_zoomed_in_view_active,
        );
        let controlled = self.is_zoomed_in_view_active.is_some();
        let zoomed_in = self
            .is_zoomed_in_view_active
            .unwrap_or_else(|| *internal_state.read(cx));
        let interactive = !self.disabled && self.can_change_views;

        let focus_handle = self.focus_handle.unwrap_or_else(|| {
            window
                .use_keyed_state(
                    ElementId::Name(format!("{}-sz-focus", self.id).into()),
                    cx,
                    |_, cx| cx.focus_handle(),
                )
                .read(cx)
                .clone()
        });
        let focus_visible = !self.disabled && is_keyboard_focused(&focus_handle, window);

        let toggle_focus = window
            .use_keyed_state(
                ElementId::Name(format!("{}-sz-toggle-focus", self.id).into()),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone();
        let toggle_focus_visible = interactive && is_keyboard_focused(&toggle_focus, window);

        let set_zoomed_in: BoolSetter = {
            let internal_state = internal_state;
            let on_started = self.on_view_change_started;
            let on_completed = self.on_view_change_completed;
            Rc::new(move |next: bool, window: &mut Window, cx: &mut App| {
                if !interactive {
                    return;
                }
                if let Some(cb) = on_started.as_ref() {
                    cb(&next, window, cx);
                }
                if !controlled {
                    internal_state.update(cx, |s, cx| {
                        *s = next;
                        cx.notify();
                    });
                }
                if let Some(cb) = on_completed.as_ref() {
                    cb(&next, window, cx);
                }
                window.refresh();
            })
        };

        let zoom_spec = theme
            .motion
            .resolve(MotionDuration::Normal, EasingCurve::FastOutSlowIn);
        let zoom_sample = animate_with_status(
            ElementId::Name(format!("{}-sz-transition", self.id).into()),
            if zoomed_in { 1.0 } else { 0.0 },
            zoom_spec,
            window,
            cx,
        );
        let t = zoom_sample.value.clamp(0.0, 1.0);
        let animating = zoom_sample.is_running();

        let id_prefix = self
            .accessibility_id
            .clone()
            .unwrap_or_else(|| SharedString::from(format!("{}", self.id)));

        let header_label = self.header_title.unwrap_or_else(|| {
            if zoomed_in {
                SharedString::from("Zoom out")
            } else {
                SharedString::from("Zoom in")
            }
        });
        let toggle_icon = if zoomed_in {
            IconName::ZoomOut
        } else {
            IconName::ZoomIn
        };
        let toggle_id = ElementId::Name(format!("{}-toggle-btn", self.id).into());
        let toggle_pointer = PointerState::use_state(&toggle_id, window, cx);
        let (toggle_hovered, toggle_pressed) =
            PointerState::snapshot(&toggle_pointer, !interactive, cx);
        let btn_colors = animated_control_colors(
            &toggle_id,
            ControlColors::subtle(&theme, false, false, false),
            ControlColors::subtle(&theme, true, false, false),
            ControlColors::subtle(&theme, false, true, false),
            ControlColors::subtle(&theme, false, false, true),
            toggle_hovered,
            toggle_pressed,
            !interactive,
            &theme,
            window,
            cx,
        );

        let mut toggle_btn = apply_a11y(
            div().id(toggle_id).test_support(),
            Role::Button,
            Some(header_label.clone()),
            None,
            Some(SharedString::from(format!("{id_prefix}.toggle"))),
        )
        .aria_expanded(!zoomed_in)
        .relative()
        .h(px(theme.layout.metrics().control_height))
        .px(px(10.0))
        .rounded(radius)
        .bg(btn_colors.background)
        .text_color(btn_colors.foreground)
        .items_center()
        .gap(px(6.0));

        toggle_btn = row_for_direction(toggle_btn, direction)
            .child(Icon::new(toggle_icon).size(px(14.0)))
            .child(
                TextBlock::new(header_label)
                    .type_role(TypeRole::BodyStrong)
                    .color(if !interactive {
                        ColorRole::TextFillDisabled
                    } else {
                        ColorRole::AccentTextFillPrimary
                    }),
            );

        if interactive {
            let set_click = set_zoomed_in.clone();
            let set_a11y = set_zoomed_in.clone();
            let set_key = set_zoomed_in.clone();
            toggle_btn = attach_pointer_tracking(toggle_btn, toggle_pointer, false)
                .track_focus(&toggle_focus)
                .on_click(move |event, window, cx| {
                    if matches!(event, gpui::ClickEvent::Keyboard(_)) {
                        return;
                    }
                    set_click(!zoomed_in, window, cx);
                })
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    set_a11y(!zoomed_in, window, cx);
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if is_activation_key(event.keystroke.key.as_str()) {
                        set_key(!zoomed_in, window, cx);
                        cx.stop_propagation();
                    }
                });
        }
        if let Some(overlay) = focus_visual_overlay(toggle_focus_visible, radius, &theme) {
            toggle_btn = toggle_btn.child(overlay);
        }

        let header_bar = row_for_direction(
            div()
                .w_full()
                .px(px(10.0))
                .py(px(6.0))
                .border_b_1()
                .border_color(divider)
                .items_center()
                .justify_between()
                .gap(px(8.0)),
            direction,
        )
        .child(toggle_btn.a11y_disabled(!interactive))
        .child(
            TextBlock::new(if zoomed_in { "Zoomed in" } else { "Zoomed out" })
                .type_role(TypeRole::Caption)
                .color(ColorRole::TextFillSecondary),
        );

        let zoomed_out_content = if let Some(custom) = self.zoomed_out_view {
            Some(custom)
        } else if !self.groups.is_empty() {
            let mut tiles = Vec::with_capacity(self.groups.len());
            for group in self.groups {
                let g_disabled = self.disabled || group.disabled;
                let g_id = group.id.clone();
                let tile_id = ElementId::Name(format!("{}-group-{}", self.id, group.id).into());
                let tile_pointer = PointerState::use_state(&tile_id, window, cx);
                let (tile_hovered, tile_pressed) =
                    PointerState::snapshot(&tile_pointer, g_disabled, cx);
                let animated_tile_bg = animated_hsla(
                    &tile_id,
                    tile_bg,
                    tile_hover,
                    tile_active,
                    tile_disabled,
                    tile_hovered,
                    tile_pressed,
                    g_disabled,
                    &theme,
                    window,
                    cx,
                );
                let mut tile = apply_a11y(
                    div().id(tile_id).test_support(),
                    Role::Button,
                    Some(group.label.clone()),
                    group.subtitle.clone(),
                    Some(SharedString::from(format!(
                        "{id_prefix}.group.{}",
                        group.id
                    ))),
                )
                .min_w(px(76.0))
                .min_h(px(56.0))
                .px(px(10.0))
                .py(px(8.0))
                .rounded(radius)
                .bg(animated_tile_bg)
                .border_1()
                .border_color(tile_border)
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(2.0))
                .child(
                    TextBlock::new(group.label)
                        .type_role(TypeRole::Subtitle)
                        .color(if g_disabled {
                            ColorRole::TextFillDisabled
                        } else {
                            ColorRole::TextFillPrimary
                        }),
                );

                if let Some(sub) = group.subtitle {
                    tile = tile.child(TextBlock::new(sub).type_role(TypeRole::Caption).color(
                        if g_disabled {
                            ColorRole::TextFillDisabled
                        } else {
                            ColorRole::TextFillSecondary
                        },
                    ));
                }

                if !g_disabled {
                    let on_jump = self.on_jump_to_group.clone();
                    let on_jump_a11y = on_jump.clone();
                    let on_jump_key = on_jump.clone();
                    let set_in = set_zoomed_in.clone();
                    let set_in_a11y = set_zoomed_in.clone();
                    let set_in_key = set_zoomed_in.clone();
                    let gid_a11y = g_id.clone();
                    let gid_key = g_id.clone();
                    tile = attach_pointer_tracking(tile, tile_pointer, false)
                        .focusable()
                        .on_click(move |_, window, cx| {
                            if let Some(cb) = on_jump.as_ref() {
                                cb(&g_id, window, cx);
                            }
                            set_in(true, window, cx);
                        })
                        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                            if let Some(cb) = on_jump_a11y.as_ref() {
                                cb(&gid_a11y, window, cx);
                            }
                            set_in_a11y(true, window, cx);
                        })
                        .on_key_down(move |event: &KeyDownEvent, window, cx| {
                            if is_activation_key(event.keystroke.key.as_str()) {
                                if let Some(cb) = on_jump_key.as_ref() {
                                    cb(&gid_key, window, cx);
                                }
                                set_in_key(true, window, cx);
                                cx.stop_propagation();
                            }
                        });
                }

                tiles.push(tile.a11y_disabled(g_disabled));
            }
            Some(
                row_for_direction(div().w_full().flex_wrap().gap(px(8.0)), direction)
                    .children(tiles)
                    .into_any_element(),
            )
        } else {
            None
        };

        let show_zoomed_in = zoomed_in || (animating && t > 0.05);
        let show_zoomed_out = !zoomed_in || (animating && t < 0.95);

        let mut viewport = div().relative().w_full().p(px(10.0)).overflow_hidden();

        if show_zoomed_in && let Some(in_view) = self.zoomed_in_view {
            let inset = px((1.0 - t) * 10.0);
            let mut layer = div()
                .id(ElementId::Name(format!("{}-zoomed-in", self.id).into()))
                .test_support()
                .w_full()
                .p(inset)
                .opacity(t.clamp(0.0, 1.0))
                .child(in_view);
            if !zoomed_in {
                layer = layer.absolute().inset_0();
            }
            viewport = viewport.child(layer);
        }

        if show_zoomed_out && let Some(out_view) = zoomed_out_content {
            let out_t = (1.0 - t).clamp(0.0, 1.0);
            let inset = px(t * 10.0);
            let mut layer = div()
                .id(ElementId::Name(format!("{}-zoomed-out", self.id).into()))
                .test_support()
                .w_full()
                .p(inset)
                .opacity(out_t)
                .child(out_view);
            if zoomed_in {
                layer = layer.absolute().inset_0();
            }
            viewport = viewport.child(layer);
        }

        // A `Role::Region` without a name is anonymous in UIA; fall back to the WinUI
        // `SemanticZoomAutomationPeer` class name so the container is always discoverable.
        let mut root = apply_a11y(
            div().id(self.id).test_support(),
            Role::Region,
            self.accessibility_label
                .or_else(|| Some(SharedString::from("SemanticZoom"))),
            None,
            self.accessibility_id,
        )
        .relative()
        .w_full()
        .rounded(radius)
        .bg(card_bg)
        .border_1()
        .border_color(card_border)
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(header_bar)
        .child(viewport);

        if !self.disabled {
            let set_shortcut = set_zoomed_in;
            root = root.track_focus(&focus_handle).on_key_down(
                move |event: &KeyDownEvent, window, cx| {
                    if !interactive {
                        return;
                    }
                    if is_primary_shortcut_modifier(event.keystroke.modifiers, cx) {
                        match event.keystroke.key.as_str() {
                            "-" | "_" if zoomed_in => {
                                set_shortcut(false, window, cx);
                                cx.stop_propagation();
                            }
                            "+" | "=" if !zoomed_in => {
                                set_shortcut(true, window, cx);
                                cx.stop_propagation();
                            }
                            _ => {}
                        }
                    }
                },
            );
        }

        if let Some(overlay) = focus_visual_overlay(focus_visible, radius, &theme) {
            root = root.child(overlay);
        }

        root.a11y_disabled(self.disabled)
    }
}
