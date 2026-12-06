use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyElement, App, Axis, Corners, ElementId, FocusHandle,
    InteractiveElement as _, IntoElement, KeyDownEvent, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use gpui_base::{Button as BaseButton, LogicalStyledExt as _, TestSupportExt as _};
use gpui_winui_foundation::{
    ColorRole, ControlColors, CornerRadiusRole, Density, Direction, FocusVisual, MaterialSurface,
    TypeRole, current_winui_strings, current_winui_theme, move_roving_focus, resolve_color_role,
    text_style,
};
use gpui_winui_icons::IconName;

use crate::{
    chrome::{PointerState, animated_control_colors, attach_pointer_tracking},
    display::Icon,
    overlays::{FlyoutPlacement, MenuFlyout, MenuFlyoutItem, focus_visual_overlay},
};

type BreadcrumbClickCallback = Rc<dyn Fn(usize, &SharedString, &mut Window, &mut App)>;

/// A single path segment inside a [`BreadcrumbBar`].
pub struct BreadcrumbItem {
    key: SharedString,
    label: SharedString,
    icon: Option<IconName>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
}

impl BreadcrumbItem {
    /// Creates a new breadcrumb segment identified by `key` with display `label`.
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            icon: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
        }
    }

    /// Adds a leading Fluent [`IconName`] to this breadcrumb segment.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Disables or enables activation of this breadcrumb segment.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the accessible name exposed to assistive technology.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for this breadcrumb segment.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

/// WinUI 3 horizontal path trail separated by logical chevrons (`IconName::ChevronRight`,
/// automatically mirrored in RTL). When `items` exceeds [`Self::max_visible_items`], leading
/// segments collapse into an ellipsis (`...`) button opening a [`MenuFlyout`].
#[derive(IntoElement)]
pub struct BreadcrumbBar {
    id: ElementId,
    items: Vec<BreadcrumbItem>,
    max_visible_items: Option<usize>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    overflow_accessibility_label: Option<SharedString>,
    overflow_accessibility_id: Option<SharedString>,
    on_item_click: Option<BreadcrumbClickCallback>,
}

impl BreadcrumbBar {
    /// Creates a new [`BreadcrumbBar`] identified by `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            max_visible_items: None,
            accessibility_label: None,
            accessibility_id: None,
            overflow_accessibility_label: None,
            overflow_accessibility_id: None,
            on_item_click: None,
        }
    }

    /// Appends one [`BreadcrumbItem`] segment.
    pub fn item(mut self, item: BreadcrumbItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple [`BreadcrumbItem`] segments in path order.
    pub fn items(mut self, items: impl IntoIterator<Item = BreadcrumbItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Limits the number of trailing segments displayed inline; earlier segments collapse
    /// into an overflow ellipsis (`...`) [`MenuFlyout`].
    pub fn max_visible_items(mut self, max_visible: usize) -> Self {
        self.max_visible_items = Some(max_visible.max(1));
        self
    }

    /// Sets the accessible name exposed on the `Role::Navigation` breadcrumb landmark.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` exposed on the breadcrumb bar container.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Overrides the accessible name of the overflow ellipsis (`...`) trigger button.
    pub fn overflow_accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.overflow_accessibility_label = Some(label.into());
        self
    }

    /// Overrides the Windows UIA `AutomationId` of the overflow ellipsis (`...`) trigger button.
    pub fn overflow_accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.overflow_accessibility_id = Some(id.into());
        self
    }

    /// Registers a callback invoked with `(item_index, item_key)` when a breadcrumb is clicked.
    pub fn on_item_click(
        mut self,
        handler: impl Fn(usize, &SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_item_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for BreadcrumbBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let strings = (*current_winui_strings(window, cx)).clone();
        let is_compact = theme.layout.density == Density::Compact;
        let is_rtl = theme.layout.direction == Direction::Rtl;
        let item_height = px(if is_compact { 24.0 } else { 32.0 });
        let chevron_color = resolve_color_role(ColorRole::TextFillSecondary, &theme);
        let focus_visual = FocusVisual::from_theme(&theme);
        let control_radius = MaterialSurface::corner_radius_pixels(CornerRadiusRole::Control);
        let corners = Corners::all(control_radius);

        let total = self.items.len();
        let split_at = match self.max_visible_items {
            Some(max_vis) if total > max_vis => total - max_vis,
            _ => 0,
        };

        let mut all_items = self.items;
        let visible_items = all_items.split_off(split_at);
        let overflow_items = all_items;

        let mut children: Vec<AnyElement> = Vec::new();
        let mut focus_handles: Vec<(FocusHandle, bool)> = Vec::new();

        if !overflow_items.is_empty() {
            let overflow_focus = window
                .use_keyed_state((self.id.clone(), "overflow-focus"), cx, |_, cx| {
                    cx.focus_handle()
                })
                .read(cx)
                .clone();
            focus_handles.push((overflow_focus.clone(), true));

            let overflow_label = self.overflow_accessibility_label.unwrap_or_else(|| {
                SharedString::from(strings.more_breadcrumbs.as_ref().to_owned())
            });
            let overflow_a11y_id = self.overflow_accessibility_id.or_else(|| {
                self.accessibility_id
                    .as_ref()
                    .map(|id| SharedString::from(format!("{id}.overflow")))
            });
            let menu_a11y_id = overflow_a11y_id
                .as_ref()
                .map(|id| SharedString::from(format!("{id}.menu")));

            let trigger_id: ElementId = (self.id.clone(), "overflow-trigger").into();
            let trigger_pointer = PointerState::use_state(&trigger_id, window, cx);
            let (trigger_hovered, trigger_pressed) =
                PointerState::snapshot(&trigger_pointer, false, cx);
            let rest = ControlColors::subtle(&theme, false, false, false);
            let hover = ControlColors::subtle(&theme, true, false, false);
            let pressed = ControlColors::subtle(&theme, false, true, false);
            let disabled_colors = ControlColors::subtle(&theme, false, false, true);
            let trigger_colors = animated_control_colors(
                &trigger_id,
                rest,
                hover,
                pressed,
                disabled_colors,
                trigger_hovered,
                trigger_pressed,
                false,
                &theme,
                window,
                cx,
            );

            let mut trigger_btn = BaseButton::new(trigger_id)
                .accessibility_label(overflow_label.clone())
                .track_focus(&overflow_focus)
                .relative()
                .h(item_height)
                .px(px(8.0))
                .rounded(control_radius)
                .bg(trigger_colors.background)
                .text_color(trigger_colors.foreground)
                .child(
                    Icon::new(IconName::MoreHorizontal)
                        .size(px(16.0))
                        .color(trigger_colors.foreground),
                )
                .child(focus_visual_overlay(
                    overflow_focus,
                    corners,
                    focus_visual,
                    false,
                ));
            trigger_btn = attach_pointer_tracking(trigger_btn, trigger_pointer, false);
            if let Some(a11y_id) = overflow_a11y_id {
                trigger_btn = trigger_btn.accessibility_id(a11y_id);
            }

            let mut menu = MenuFlyout::new((self.id.clone(), "overflow-menu"))
                .placement(FlyoutPlacement::BottomStart)
                .accessibility_label(overflow_label)
                .trigger_interactive(trigger_btn);
            if let Some(id) = menu_a11y_id {
                menu = menu.accessibility_id(id);
            }

            for (idx, item) in overflow_items.into_iter().enumerate() {
                let on_click = self.on_item_click.clone();
                let key = item.key.clone();
                let mut entry = MenuFlyoutItem::new(
                    (
                        self.id.clone(),
                        SharedString::from(format!("overflow-item-{idx}")),
                    ),
                    item.label,
                )
                .disabled(item.disabled);
                if let Some(icon) = item.icon {
                    entry = entry.icon(icon);
                }
                if let Some(label) = item.accessibility_label {
                    entry = entry.accessibility_label(label);
                }
                if let Some(a11y_id) = item.accessibility_id {
                    entry = entry.accessibility_id(a11y_id);
                }
                if let Some(cb) = on_click {
                    entry = entry.on_click(move |window, cx| {
                        cb(idx, &key, window, cx);
                    });
                }
                menu = menu.item(entry);
            }

            children.push(menu.into_any_element());
            if !visible_items.is_empty() {
                children.push(
                    div()
                        .px(px(2.0))
                        .flex()
                        .items_center()
                        .child(
                            Icon::new(IconName::ChevronRight)
                                .size(px(12.0))
                                .color(chevron_color),
                        )
                        .into_any_element(),
                );
            }
        }

        let visible_len = visible_items.len();
        for (offset, item) in visible_items.into_iter().enumerate() {
            let index = split_at + offset;
            let is_last = offset + 1 == visible_len;
            let disabled = item.disabled;
            let key = item.key.clone();
            let a11y_label = item
                .accessibility_label
                .unwrap_or_else(|| item.label.clone());

            let focus = window
                .use_keyed_state(
                    (
                        self.id.clone(),
                        SharedString::from(format!("item-focus-{index}")),
                    ),
                    cx,
                    |_, cx| cx.focus_handle(),
                )
                .read(cx)
                .clone();
            focus_handles.push((focus.clone(), !disabled));

            let item_id: ElementId = (
                self.id.clone(),
                SharedString::from(format!("item-{index}")),
            )
                .into();
            let item_pointer = PointerState::use_state(&item_id, window, cx);
            let (item_hovered, item_pressed) = PointerState::snapshot(&item_pointer, disabled, cx);
            let mut rest = ControlColors::subtle(&theme, false, false, false);
            rest.foreground = if is_last {
                resolve_color_role(ColorRole::TextFillPrimary, &theme)
            } else {
                resolve_color_role(ColorRole::TextFillSecondary, &theme)
            };
            let hover = ControlColors::subtle(&theme, true, false, false);
            let pressed = ControlColors::subtle(&theme, false, true, false);
            let disabled_colors = ControlColors::subtle(&theme, false, false, true);
            let item_colors = animated_control_colors(
                &item_id,
                rest,
                hover,
                pressed,
                disabled_colors,
                item_hovered,
                item_pressed,
                disabled,
                &theme,
                window,
                cx,
            );
            let fg = item_colors.foreground;
            let on_click = self.on_item_click.clone();
            let on_a11y_click = self.on_item_click.clone();
            let key_a11y = key.clone();

            let mut btn = BaseButton::new(item_id)
                .disabled(disabled)
                .track_focus(&focus)
                .accessibility_label(a11y_label)
                .relative()
                .h(item_height)
                .px(px(8.0))
                .rounded(control_radius)
                .bg(item_colors.background)
                .text_color(fg)
                .flex()
                .items_center()
                .gap(px(6.0))
                .when(!disabled, |this| {
                    this.on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        if let Some(cb) = on_a11y_click.as_ref() {
                            cb(index, &key_a11y, window, cx);
                        }
                    })
                })
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    if let Some(cb) = on_click.as_ref() {
                        cb(index, &key, window, cx);
                    }
                })
                .children(
                    item.icon
                        .map(|icon| Icon::new(icon).size(px(14.0)).color(fg)),
                )
                .child(
                    text_style(
                        div(),
                        if is_last {
                            TypeRole::BodyStrong
                        } else {
                            TypeRole::Body
                        },
                        window,
                        cx,
                    )
                    .child(item.label),
                )
                .child(focus_visual_overlay(focus, corners, focus_visual, disabled));
            btn = attach_pointer_tracking(btn, item_pointer, disabled);

            if let Some(a11y_id) = item.accessibility_id {
                btn = btn.accessibility_id(a11y_id);
            }

            children.push(btn.into_any_element());

            if !is_last {
                children.push(
                    div()
                        .px(px(2.0))
                        .flex()
                        .items_center()
                        .child(
                            Icon::new(IconName::ChevronRight)
                                .size(px(12.0))
                                .color(chevron_color),
                        )
                        .into_any_element(),
                );
            }
        }

        let landmark_label = self
            .accessibility_label
            .unwrap_or_else(|| SharedString::from(strings.breadcrumb.as_ref().to_owned()));
        let direction = theme.layout.direction;

        let mut bar = div()
            .id(self.id)
            .test_support()
            .role(Role::Navigation)
            .aria_label(landmark_label)
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(2.0))
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let pairs: Vec<(&FocusHandle, bool)> =
                    focus_handles.iter().map(|(h, e)| (h, *e)).collect();
                if move_roving_focus(
                    &pairs,
                    event.keystroke.key.as_str(),
                    Axis::Horizontal,
                    direction,
                    window,
                    cx,
                )
                .is_some()
                {
                    cx.stop_propagation();
                }
            })
            .children(children);

        if is_rtl {
            bar = bar.flex_row_reverse();
        } else {
            bar = bar.flex_row_dir(cx);
        }
        if let Some(a11y_id) = self.accessibility_id {
            bar = bar.accessibility_id(a11y_id);
        }

        bar.into_any_element()
    }
}
