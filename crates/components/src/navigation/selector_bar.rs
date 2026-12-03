use std::rc::Rc;

use gpui::{
    AccessibleAction, App, Axis, ElementId, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, StatefulInteractiveElement as _, Styled, Window,
    div, px,
};
use gpui_base::{LogicalStyledExt as _, Tab, Tabs};
use gpui_winui_foundation::{
    ColorRole, Density, Direction, EasingCurve, FocusVisual, MotionDuration, MotionSpec, ThemeMode,
    TypeRole, animate, current_winui_theme, resolve_color_role, text_style,
};
use gpui_winui_icons::IconName;

use crate::display::Icon;

type SelectorSelectCallback = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// A selectable segment inside a WinUI 3 [`SelectorBar`].
pub struct SelectorBarItem {
    key: SharedString,
    label: SharedString,
    icon: Option<IconName>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
}

impl SelectorBarItem {
    /// Creates a new [`SelectorBarItem`] identified by `key` with display `label`.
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

    /// Sets an optional leading Fluent [`IconName`].
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Disables or enables selecting this segment.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the accessible name exposed to assistive technology.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for this segment.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

/// WinUI 3 horizontal segmented view switcher with an animated bottom Accent underline pill
/// and roving `Left`/`Right`/`Home`/`End` keyboard focus backed by `gpui_base::Tabs`.
#[derive(IntoElement)]
pub struct SelectorBar {
    id: ElementId,
    items: Vec<SelectorBarItem>,
    selected_key: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_select: Option<SelectorSelectCallback>,
}

impl SelectorBar {
    /// Creates a new [`SelectorBar`] identified by `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            selected_key: None,
            accessibility_label: None,
            accessibility_id: None,
            on_select: None,
        }
    }

    /// Appends one [`SelectorBarItem`].
    pub fn item(mut self, item: SelectorBarItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple [`SelectorBarItem`] items.
    pub fn items(mut self, items: impl IntoIterator<Item = SelectorBarItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Sets the currently selected segment key.
    pub fn selected_key(mut self, key: impl Into<SharedString>) -> Self {
        self.selected_key = Some(key.into());
        self
    }

    /// Sets the accessible name exposed on the `Role::TabList` container.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` exposed on the `Role::TabList` container.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a callback invoked with the activated segment's key.
    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SelectorBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let is_compact = theme.layout.density == Density::Compact;
        let is_rtl = theme.layout.direction == Direction::Rtl;
        let item_height = px(if is_compact { 30.0 } else { 36.0 });

        let accent = resolve_color_role(ColorRole::AccentFillDefault, &theme);
        let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, &theme);
        let pressed_bg = resolve_color_role(ColorRole::SubtleFillTertiary, &theme);
        let fg = resolve_color_role(ColorRole::TextFillPrimary, &theme);
        let secondary_fg = resolve_color_role(ColorRole::TextFillSecondary, &theme);
        let disabled_fg = resolve_color_role(ColorRole::TextFillDisabled, &theme);
        let hc_border = (theme.mode() == ThemeMode::HighContrast)
            .then(|| resolve_color_role(ColorRole::ControlStrokeDefault, &theme));
        let focus_visual = FocusVisual::from_theme(&theme);
        let pill_spec = MotionSpec::resolve(
            MotionDuration::Fast,
            EasingCurve::FastOutSlowIn,
            theme.motion.reduced_motion,
        );

        let total = self.items.len();
        let mut tabs = Tabs::new(self.id.clone())
            .axis(Axis::Horizontal)
            .flex()
            .items_center()
            .gap(px(4.0));
        if is_rtl {
            tabs = tabs.flex_row_reverse();
        } else {
            tabs = tabs.flex_row_dir(cx);
        }
        if let Some(label) = self.accessibility_label {
            tabs = tabs.aria_label(label);
        }
        if let Some(a11y_id) = self.accessibility_id {
            tabs = tabs.accessibility_id(a11y_id);
        }

        for (index, item) in self.items.into_iter().enumerate() {
            let key = item.key.clone();
            let is_selected = self
                .selected_key
                .as_ref()
                .is_some_and(|sel| sel.as_ref() == key.as_ref());
            let disabled = item.disabled;
            let a11y_label = item
                .accessibility_label
                .unwrap_or_else(|| item.label.clone());
            let on_select = self.on_select.clone();
            let key_click = key.clone();

            let pill_progress = animate(
                (
                    ElementId::from((self.id.clone(), "selector-pill")),
                    key.clone(),
                ),
                if is_selected { 1.0 } else { 0.0 },
                pill_spec,
                window,
                cx,
            );

            let text_color = if disabled {
                disabled_fg
            } else if is_selected {
                fg
            } else {
                secondary_fg
            };

            let mut tab = Tab::new((ElementId::from((self.id.clone(), "item")), key.clone()))
                .selected(is_selected)
                .disabled(disabled)
                .accessibility_label(a11y_label)
                .set_position(index + 1, total)
                .relative()
                .h(item_height)
                .px(px(12.0))
                .rounded(px(4.0))
                .text_color(text_color)
                .flex()
                .items_center()
                .gap(px(8.0))
                .focus_visible(move |s| s.border_2().border_color(focus_visual.outer));

            if is_rtl {
                tab = tab.flex_row_reverse();
            } else {
                tab = tab.flex_row_dir(cx);
            }
            if let Some(border) = hc_border
                && is_selected
            {
                tab = tab.border_1().border_color(border);
            }
            if !disabled {
                tab = tab
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover_bg).text_color(fg))
                    .active(move |s| s.bg(pressed_bg));
            }
            if let Some(a11y_id) = item.accessibility_id {
                tab = tab.accessibility_id(a11y_id);
            }
            if let Some(cb) = on_select {
                let cb_a11y = cb.clone();
                let key_a11y = key_click.clone();
                tab = tab.on_click(move |_, window, cx| {
                    cb(&key_click, window, cx);
                });
                if !disabled {
                    tab = tab.on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        cb_a11y(&key_a11y, window, cx);
                        window.refresh();
                    });
                }
            }

            if let Some(icon) = item.icon {
                tab = tab.child(
                    Icon::new(icon)
                        .filled(is_selected)
                        .size(px(16.0))
                        .color(text_color),
                );
            }

            tab = tab.child(
                text_style(
                    div(),
                    if is_selected {
                        TypeRole::BodyStrong
                    } else {
                        TypeRole::Body
                    },
                    window,
                    cx,
                )
                .child(item.label),
            );

            if pill_progress > 0.01 {
                let pill_w = px(20.0 * pill_progress);
                tab = tab.child(
                    div()
                        .absolute()
                        .bottom_0()
                        .left_0()
                        .right_0()
                        .flex()
                        .justify_center()
                        .child(div().w(pill_w).h(px(3.0)).rounded(px(2.0)).bg(accent)),
                );
            }

            tabs = tabs.child(tab);
        }

        tabs.into_any_element()
    }
}
