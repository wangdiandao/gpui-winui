//! WinUI 3 `FlipView` paged content viewer and `PipsPager` animated dot pager.

use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyElement, App, Axis, ElementId, FocusHandle, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_base::TestSupportExt as _;
use gpui_winui_components::display::Icon;
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, Direction, EasingCurve, MotionDuration, ThemeMode, animate,
    animate_with_status, current_winui_theme, move_roving_focus, resolve_color_role,
};
use gpui_winui_icons::IconName;

use crate::{
    collections::helpers::control_radius,
    support::{
        PointerState, animated_hsla, apply_a11y, attach_pointer_tracking, focus_visual_overlay,
        is_activation_key, is_keyboard_focused, row_for_direction,
    },
};

type PageChangeHandler = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// WinUI 3 `PipsPager` rendering an animated sliding window of page dots with optional
/// Previous/Next buttons and keyboard page switching.
#[derive(IntoElement)]
pub struct PipsPager {
    id: ElementId,
    number_of_pages: usize,
    selected_page_index: usize,
    max_visible_pips: usize,
    orientation: Axis,
    show_navigation_buttons: bool,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_selected_index_changed: Option<PageChangeHandler>,
}

impl PipsPager {
    /// Creates a new [`PipsPager`] for `number_of_pages` pages (default `max_visible_pips = 5`).
    pub fn new(id: impl Into<ElementId>, number_of_pages: usize) -> Self {
        Self {
            id: id.into(),
            number_of_pages,
            selected_page_index: 0,
            max_visible_pips: 5,
            orientation: Axis::Horizontal,
            show_navigation_buttons: false,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            on_selected_index_changed: None,
        }
    }

    /// Sets the controlled active zero-based page index.
    pub fn selected_page_index(mut self, index: usize) -> Self {
        self.selected_page_index = index;
        self
    }

    /// Sets the maximum number of pips shown simultaneously (defaults to `5`).
    pub fn max_visible_pips(mut self, count: usize) -> Self {
        self.max_visible_pips = count.max(1);
        self
    }

    /// Sets the pager layout orientation (`Axis::Horizontal` or `Axis::Vertical`).
    pub fn orientation(mut self, orientation: Axis) -> Self {
        self.orientation = orientation;
        self
    }

    /// Shows or hides flanking Previous / Next chevron buttons.
    pub fn show_navigation_buttons(mut self, show: bool) -> Self {
        self.show_navigation_buttons = show;
        self
    }

    /// Disables all interaction on the pager.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the accessible label for the pager container.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` prefix for the pager and its pips.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a callback invoked with the newly selected zero-based page index.
    pub fn on_selected_index_changed(
        mut self,
        callback: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selected_index_changed = Some(Rc::new(callback));
        self
    }

    fn visible_window(&self) -> (usize, usize) {
        if self.number_of_pages == 0 {
            return (0, 0);
        }
        let max_vis = self.max_visible_pips.min(self.number_of_pages);
        let selected = self.selected_page_index.min(self.number_of_pages - 1);
        let half = max_vis / 2;
        let mut start = selected.saturating_sub(half);
        if start + max_vis > self.number_of_pages {
            start = self.number_of_pages - max_vis;
        }
        (start, start + max_vis)
    }
}

impl RenderOnce for PipsPager {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let direction = theme.layout.direction;
        let selected = if self.number_of_pages == 0 {
            0
        } else {
            self.selected_page_index.min(self.number_of_pages - 1)
        };
        let (start, end) = self.visible_window();
        let visible_count = end.saturating_sub(start);

        let handles_entity = window.use_keyed_state(
            ElementId::Name(format!("{}-pips-focus", self.id).into()),
            cx,
            |_, _| Vec::<FocusHandle>::new(),
        );
        handles_entity.update(cx, |handles, cx| {
            while handles.len() < visible_count {
                handles.push(cx.focus_handle());
            }
            handles.truncate(visible_count);
        });
        let focus_handles = handles_entity.read(cx).clone();

        let dot_default = resolve_color_role(ColorRole::ControlStrongFillDefault, &theme);
        let dot_hover = resolve_color_role(ColorRole::TextFillSecondary, &theme);
        let disabled_dot = resolve_color_role(ColorRole::ControlStrongFillDisabled, &theme);
        let subtle_hover = resolve_color_role(ColorRole::SubtleFillSecondary, &theme);
        let id_prefix = self
            .accessibility_id
            .clone()
            .unwrap_or_else(|| SharedString::from(format!("{}", self.id)));

        let mut container = apply_a11y(
            div().id(self.id.clone()).test_support(),
            Role::TabList,
            self.accessibility_label
                .clone()
                .or_else(|| Some(SharedString::from("Page indicator"))),
            None,
            self.accessibility_id.clone(),
        )
        .items_center()
        .gap(px(4.0));

        container = match self.orientation {
            Axis::Horizontal => row_for_direction(container, direction),
            Axis::Vertical => container.flex().flex_col(),
        };

        let make_nav_btn = |is_prev: bool, window: &mut Window, cx: &mut App| {
            let can_step = !self.disabled
                && if is_prev {
                    selected > 0
                } else {
                    selected + 1 < self.number_of_pages
                };
            let target = if is_prev {
                selected.saturating_sub(1)
            } else {
                (selected + 1).min(self.number_of_pages.saturating_sub(1))
            };
            let icon = match (self.orientation, is_prev) {
                (Axis::Horizontal, true) => IconName::ChevronLeft,
                (Axis::Horizontal, false) => IconName::ChevronRight,
                (Axis::Vertical, true) => IconName::ChevronUp,
                (Axis::Vertical, false) => IconName::ChevronDown,
            };
            let suffix = if is_prev { "prev" } else { "next" };
            // WinUI `PipsPager` names its navigation buttons "Previous page" / "Next page";
            // the derived `{id_prefix}.prev` / `.next` AutomationIds disambiguate multiple
            // pagers, so the accessible name never leaks the internal GPUI element id.
            let btn_label = SharedString::from(if is_prev {
                "Previous page"
            } else {
                "Next page"
            });
            let btn_id = ElementId::Name(format!("{}-{suffix}", self.id).into());
            let pointer = PointerState::use_state(&btn_id, window, cx);
            let (hovered, pressed) = PointerState::snapshot(&pointer, !can_step, cx);
            let nav_fg = animated_hsla(
                &btn_id,
                dot_default,
                dot_hover,
                dot_hover,
                disabled_dot,
                hovered,
                pressed,
                !can_step,
                &theme,
                window,
                cx,
            );
            let on_change = self.on_selected_index_changed.clone();

            let mut btn = apply_a11y(
                div().id(btn_id).test_support(),
                Role::Button,
                Some(btn_label),
                None,
                Some(SharedString::from(format!("{id_prefix}.{suffix}"))),
            )
            .size(px(24.0))
            .flex_shrink_0()
            .rounded(control_radius())
            .bg(resolve_color_role(
                ColorRole::ControlFillTransparent,
                &theme,
            ))
            .text_color(nav_fg)
            .flex()
            .items_center()
            .justify_center()
            .child(Icon::new(icon).size(px(10.0)).color(nav_fg));

            if can_step {
                let on_change_a11y = on_change.clone();
                btn = attach_pointer_tracking(btn, pointer, false)
                    .focusable()
                    .on_click(move |_, window, cx| {
                        if let Some(cb) = on_change.as_ref() {
                            cb(&target, window, cx);
                        }
                        window.refresh();
                    })
                    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        if let Some(cb) = on_change_a11y.as_ref() {
                            cb(&target, window, cx);
                        }
                        window.refresh();
                    });
            }
            btn.a11y_disabled(!can_step)
        };

        if self.show_navigation_buttons {
            container = container.child(make_nav_btn(true, window, cx));
        }

        let radius = control_radius();
        let motion_spec = theme
            .motion
            .resolve(MotionDuration::Fast, EasingCurve::FastOutSlowIn);
        let enabled_flags = vec![!self.disabled; visible_count];

        for (local_ix, page_ix) in (start..end).enumerate() {
            let is_selected = page_ix == selected;
            let is_edge_shrunk = (page_ix == start && start > 0)
                || (page_ix + 1 == end && end < self.number_of_pages);
            let target_diameter = if is_selected {
                6.0
            } else if is_edge_shrunk {
                3.0
            } else {
                4.0
            };
            let animated_diameter = animate(
                ElementId::Name(format!("{}-pip-anim-{page_ix}", self.id).into()),
                target_diameter,
                motion_spec,
                window,
                cx,
            );
            let handle = focus_handles[local_ix].clone();
            let focus_visible = !self.disabled && is_keyboard_focused(&handle, window);

            let pip_label = SharedString::from(format!(
                "{} Page {}",
                self.accessibility_label.as_deref().unwrap_or("Pager"),
                page_ix + 1
            ));
            let pip_a11y_id = SharedString::from(format!("{id_prefix}.pip.{}", page_ix + 1));
            let pip_id = ElementId::Name(format!("{}-pip-{}", self.id, page_ix).into());
            let pip_ptr = PointerState::use_state(&pip_id, window, cx);
            let (pip_hovered, pip_pressed) = PointerState::snapshot(&pip_ptr, self.disabled, cx);
            let pip_rest = resolve_color_role(ColorRole::SubtleFillTransparent, &theme);
            let pip_pressed_bg = resolve_color_role(ColorRole::SubtleFillTertiary, &theme);
            let pip_bg = animated_hsla(
                &pip_id,
                pip_rest,
                subtle_hover,
                pip_pressed_bg,
                pip_rest,
                pip_hovered,
                pip_pressed,
                self.disabled,
                &theme,
                window,
                cx,
            );

            let mut pip = apply_a11y(
                div().id(pip_id).test_support(),
                Role::Tab,
                Some(pip_label),
                None,
                Some(pip_a11y_id),
            )
            .aria_selected(is_selected)
            .aria_position_in_set(page_ix + 1)
            .aria_size_of_set(self.number_of_pages)
            .relative()
            .size(px(20.0))
            .flex_shrink_0()
            .rounded(radius)
            .bg(pip_bg)
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .size(px(animated_diameter))
                    .rounded(px(animated_diameter * 0.5))
                    .bg(if self.disabled {
                        disabled_dot
                    } else if pip_hovered || pip_pressed {
                        dot_hover
                    } else {
                        dot_default
                    }),
            );

            if !self.disabled {
                let on_change = self.on_selected_index_changed.clone();
                let on_change_a11y = on_change.clone();
                let on_change_key = on_change.clone();
                let handles_clone = focus_handles.clone();
                let flags_clone = enabled_flags.clone();
                let orientation = self.orientation;
                let total = self.number_of_pages;

                pip = attach_pointer_tracking(pip, pip_ptr, false)
                    .track_focus(&handle)
                    .on_click(move |_, window, cx| {
                        if let Some(cb) = on_change.as_ref() {
                            cb(&page_ix, window, cx);
                        }
                        window.refresh();
                    })
                    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        if let Some(cb) = on_change_a11y.as_ref() {
                            cb(&page_ix, window, cx);
                        }
                        window.refresh();
                    })
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        let key = event.keystroke.key.as_str();
                        if is_activation_key(key) {
                            if let Some(cb) = on_change_key.as_ref() {
                                cb(&page_ix, window, cx);
                            }
                            cx.stop_propagation();
                            return;
                        }
                        let pairs: Vec<(&FocusHandle, bool)> = handles_clone
                            .iter()
                            .zip(flags_clone.iter().copied())
                            .collect();
                        if let Some(next_local) =
                            move_roving_focus(&pairs, key, orientation, direction, window, cx)
                        {
                            let next_page = (start + next_local).min(total.saturating_sub(1));
                            if let Some(cb) = on_change_key.as_ref() {
                                cb(&next_page, window, cx);
                            }
                            cx.stop_propagation();
                        }
                    });
            }

            if let Some(overlay) = focus_visual_overlay(focus_visible, radius, &theme) {
                pip = pip.child(overlay);
            }

            container = container.child(pip.a11y_disabled(self.disabled));
        }

        if self.show_navigation_buttons {
            container = container.child(make_nav_btn(false, window, cx));
        }

        container.a11y_disabled(self.disabled)
    }
}

/// WinUI 3 `FlipView` paged content viewer with Previous/Next Fluent navigation buttons,
/// keyboard arrow/Home/End navigation, and optional integrated [`PipsPager`].
#[derive(IntoElement)]
pub struct FlipView {
    id: ElementId,
    pages: Vec<AnyElement>,
    selected_index: usize,
    orientation: Axis,
    height: Pixels,
    show_pips_pager: bool,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_selection_change: Option<PageChangeHandler>,
}

impl FlipView {
    /// Creates a new empty [`FlipView`] (default `height = 180 epx`, horizontal orientation).
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            pages: Vec::new(),
            selected_index: 0,
            orientation: Axis::Horizontal,
            height: px(180.0),
            show_pips_pager: false,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            on_selection_change: None,
        }
    }

    /// Appends one page element.
    pub fn page(mut self, page: impl IntoElement) -> Self {
        self.pages.push(page.into_any_element());
        self
    }

    /// Appends multiple page elements.
    pub fn pages(mut self, pages: impl IntoIterator<Item = AnyElement>) -> Self {
        self.pages.extend(pages);
        self
    }

    /// Sets the controlled zero-based active page index.
    pub fn selected_index(mut self, index: usize) -> Self {
        self.selected_index = index;
        self
    }

    /// Sets the flip orientation (`Axis::Horizontal` or `Axis::Vertical`).
    pub fn orientation(mut self, orientation: Axis) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets the viewport height of the flip area (defaults to `180 epx`).
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = height.into();
        self
    }

    /// Renders an integrated [`PipsPager`] beneath the active page.
    pub fn show_pips_pager(mut self, show: bool) -> Self {
        self.show_pips_pager = show;
        self
    }

    /// Disables page switching.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the accessible label for the flip view container.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` prefix for the flip view and its navigation buttons.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a callback invoked with the next zero-based page index.
    pub fn on_selection_change(
        mut self,
        callback: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_change = Some(Rc::new(callback));
        self
    }
}

impl RenderOnce for FlipView {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let direction = theme.layout.direction;
        let page_count = self.pages.len();
        let active_ix = if page_count == 0 {
            0
        } else {
            self.selected_index.min(page_count - 1)
        };
        let active_page = (active_ix < page_count).then(|| self.pages.swap_remove(active_ix));

        let focus_handle = window
            .use_keyed_state(
                ElementId::Name(format!("{}-flip-focus", self.id).into()),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone();
        let focus_visible = !self.disabled && is_keyboard_focused(&focus_handle, window);

        let radius = control_radius();
        let surface_bg = resolve_color_role(ColorRole::SolidBackgroundFillBase, &theme);
        let card_border = resolve_color_role(ColorRole::ControlStrokeDefault, &theme);
        let nav_acrylic_bg = resolve_color_role(ColorRole::AcrylicInAppFillDefault, &theme);
        let nav_arrow_rest = resolve_color_role(ColorRole::ControlStrongFillDefault, &theme);
        let nav_arrow_hover = resolve_color_role(ColorRole::TextFillSecondary, &theme);
        let nav_arrow_disabled = resolve_color_role(ColorRole::ControlStrongFillDisabled, &theme);
        let nav_border_hc = resolve_color_role(ColorRole::ControlStrokeDefault, &theme);
        let id_prefix = self
            .accessibility_id
            .clone()
            .unwrap_or_else(|| SharedString::from(format!("{}", self.id)));
        let label_base = self
            .accessibility_label
            .clone()
            .unwrap_or_else(|| SharedString::from("Flip view"));

        let can_prev = !self.disabled && active_ix > 0;
        let can_next = !self.disabled && active_ix + 1 < page_count;

        let build_nav = |is_prev: bool, enabled: bool, window: &mut Window, cx: &mut App| {
            let icon = match (self.orientation, is_prev) {
                (Axis::Horizontal, true) => IconName::ChevronLeft,
                (Axis::Horizontal, false) => IconName::ChevronRight,
                (Axis::Vertical, true) => IconName::ChevronUp,
                (Axis::Vertical, false) => IconName::ChevronDown,
            };
            let suffix = if is_prev { "prev" } else { "next" };
            let target = if is_prev {
                active_ix.saturating_sub(1)
            } else {
                (active_ix + 1).min(page_count.saturating_sub(1))
            };
            let btn_id = ElementId::Name(format!("{}-{suffix}", self.id).into());
            let pointer = PointerState::use_state(&btn_id, window, cx);
            let (hovered, pressed) = PointerState::snapshot(&pointer, !enabled, cx);
            let arrow_fg = animated_hsla(
                &btn_id,
                nav_arrow_rest,
                nav_arrow_hover,
                nav_arrow_hover,
                nav_arrow_disabled,
                hovered,
                pressed,
                !enabled,
                &theme,
                window,
                cx,
            );
            let on_change = self.on_selection_change.clone();

            let mut btn = apply_a11y(
                div().id(btn_id).test_support(),
                Role::Button,
                Some(SharedString::from(format!(
                    "{label_base} {}",
                    if is_prev { "Previous" } else { "Next" }
                ))),
                None,
                Some(SharedString::from(format!("{id_prefix}.{suffix}"))),
            )
            .w(px(20.0))
            .h(px(38.0))
            .flex_shrink_0()
            .rounded(radius)
            .bg(nav_acrylic_bg)
            .text_color(arrow_fg)
            .border(if theme.mode() == ThemeMode::HighContrast {
                px(1.0)
            } else {
                px(0.0)
            })
            .border_color(nav_border_hc)
            .flex()
            .items_center()
            .justify_center()
            .child(Icon::new(icon).size(px(10.0)).color(arrow_fg));

            if enabled {
                let on_change_a11y = on_change.clone();
                let on_change_key = on_change.clone();
                btn = attach_pointer_tracking(btn, pointer, false)
                    .focusable()
                    .on_click(move |_, window, cx| {
                        if let Some(cb) = on_change.as_ref() {
                            cb(&target, window, cx);
                        }
                        window.refresh();
                    })
                    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        if let Some(cb) = on_change_a11y.as_ref() {
                            cb(&target, window, cx);
                        }
                        window.refresh();
                    })
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        if is_activation_key(event.keystroke.key.as_str()) {
                            if let Some(cb) = on_change_key.as_ref() {
                                cb(&target, window, cx);
                            }
                            window.refresh();
                            cx.stop_propagation();
                        }
                    });
            }
            btn.a11y_disabled(!enabled)
        };

        let mut viewport = apply_a11y(
            div().id(self.id.clone()).test_support(),
            Role::Group,
            Some(label_base.clone()),
            None,
            self.accessibility_id.clone(),
        )
        .relative()
        .w_full()
        .h(self.height)
        .px(px(8.0))
        .py(px(8.0))
        .rounded(radius)
        .bg(surface_bg)
        .border_1()
        .border_color(card_border)
        .items_center()
        .justify_between()
        .gap(px(8.0));

        viewport = row_for_direction(viewport, direction);

        if !self.disabled && page_count > 0 {
            let on_change = self.on_selection_change.clone();
            let orientation = self.orientation;
            viewport = viewport.track_focus(&focus_handle).on_key_down(
                move |event: &KeyDownEvent, window, cx| {
                    let key = event.keystroke.key.as_str();
                    let next = match (orientation, direction, key) {
                        (Axis::Horizontal, Direction::Ltr, "left")
                        | (Axis::Horizontal, Direction::Rtl, "right")
                        | (Axis::Vertical, _, "up") => active_ix.checked_sub(1),
                        (Axis::Horizontal, Direction::Ltr, "right")
                        | (Axis::Horizontal, Direction::Rtl, "left")
                        | (Axis::Vertical, _, "down") => {
                            (active_ix + 1 < page_count).then_some(active_ix + 1)
                        }
                        (_, _, "home") => (active_ix > 0).then_some(0),
                        (_, _, "end") => {
                            let last = page_count - 1;
                            (active_ix != last).then_some(last)
                        }
                        _ => None,
                    };
                    if let Some(target) = next {
                        if let Some(cb) = on_change.as_ref() {
                            cb(&target, window, cx);
                        }
                        cx.stop_propagation();
                    }
                },
            );
        }

        let slide_spec = theme
            .motion
            .resolve(MotionDuration::Normal, EasingCurve::FastOutSlowIn);
        let slide_sample = animate_with_status(
            ElementId::Name(format!("{}-flip-slide", self.id).into()),
            active_ix as f32,
            slide_spec,
            window,
            cx,
        );
        let slide_delta = (active_ix as f32 - slide_sample.value).clamp(-1.0, 1.0);
        let slide_distance = 36.0;
        let dir_sign = match direction {
            Direction::Ltr => 1.0,
            Direction::Rtl => -1.0,
        };
        let mut animated_page = div()
            .relative()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .opacity((1.0 - slide_delta.abs() * 0.35).clamp(0.65, 1.0))
            .children(active_page);
        if slide_delta.abs() > 1e-4 {
            animated_page = match self.orientation {
                Axis::Horizontal => animated_page.left(px(slide_delta * slide_distance * dir_sign)),
                Axis::Vertical => animated_page.top(px(slide_delta * slide_distance)),
            };
        }

        let content_slot = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .overflow_hidden()
            .flex()
            .items_center()
            .justify_center()
            .child(animated_page);

        viewport = viewport
            .child(build_nav(true, can_prev, window, cx))
            .child(content_slot)
            .child(build_nav(false, can_next, window, cx));

        if let Some(overlay) = focus_visual_overlay(focus_visible, radius, &theme) {
            viewport = viewport.child(overlay);
        }

        let viewport = viewport.a11y_disabled(self.disabled);

        if self.show_pips_pager {
            let mut pager = PipsPager::new(
                ElementId::Name(format!("{}-pager", self.id).into()),
                page_count,
            )
            .selected_page_index(active_ix)
            .disabled(self.disabled)
            .accessibility_id(SharedString::from(format!("{id_prefix}.pager")));
            if let Some(cb) = self.on_selection_change {
                pager = pager.on_selected_index_changed(move |ix, window, cx| cb(ix, window, cx));
            }
            div()
                .w_full()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(8.0))
                .child(viewport)
                .child(pager)
                .into_any_element()
        } else {
            viewport.into_any_element()
        }
    }
}
