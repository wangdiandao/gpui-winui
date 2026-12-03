use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyElement, App, Axis, ElementId, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, StatefulInteractiveElement as _, Styled, Window,
    div, px,
};
use gpui_base::{LogicalStyledExt as _, Tab, Tabs, TestSupportExt as _};
use gpui_winui_foundation::{
    ColorRole, Density, Direction, EasingCurve, FocusVisual, MotionDuration, MotionSpec, ThemeMode,
    TypeRole, animate, current_winui_theme, resolve_color_role, text_style,
};
use gpui_winui_icons::IconName;

use crate::display::Icon;

type PivotSelectCallback = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// A section header inside a WinUI 3 [`Pivot`] control.
pub struct PivotItem {
    key: SharedString,
    header: SharedString,
    icon: Option<IconName>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
}

impl PivotItem {
    /// Creates a new [`PivotItem`] identified by `key` with section `header`.
    pub fn new(key: impl Into<SharedString>, header: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            header: header.into(),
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

    /// Disables or enables selecting this pivot section.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the accessible name exposed to assistive technology.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for this pivot header tab.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

/// WinUI 3 tabbed section header switcher with emphasized active header typography,
/// animated bottom Accent bar, optional title/header slots, and `Left`/`Right`/`Home`/`End`
/// roving keyboard focus backed by `gpui_base::Tabs`.
#[derive(IntoElement)]
pub struct Pivot {
    id: ElementId,
    title: Option<SharedString>,
    items: Vec<PivotItem>,
    selected_key: Option<SharedString>,
    left_header: Option<AnyElement>,
    right_header: Option<AnyElement>,
    content: Option<AnyElement>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_select: Option<PivotSelectCallback>,
}

impl Pivot {
    /// Creates a new [`Pivot`] identified by `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            title: None,
            items: Vec::new(),
            selected_key: None,
            left_header: None,
            right_header: None,
            content: None,
            accessibility_label: None,
            accessibility_id: None,
            on_select: None,
        }
    }

    /// Sets an optional section title rendered above the pivot header strip.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Appends one [`PivotItem`] section header.
    pub fn item(mut self, item: PivotItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple [`PivotItem`] section headers.
    pub fn items(mut self, items: impl IntoIterator<Item = PivotItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Sets the currently active pivot section key.
    pub fn selected_key(mut self, key: impl Into<SharedString>) -> Self {
        self.selected_key = Some(key.into());
        self
    }

    /// Sets an optional leading element before the pivot headers.
    pub fn left_header(mut self, element: impl IntoElement) -> Self {
        self.left_header = Some(element.into_any_element());
        self
    }

    /// Sets an optional trailing element after the pivot headers.
    pub fn right_header(mut self, element: impl IntoElement) -> Self {
        self.right_header = Some(element.into_any_element());
        self
    }

    /// Sets the content view rendered below the pivot header strip.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Sets the accessible name exposed on the `Role::TabList` header strip.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` exposed on the `Pivot` container.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a callback invoked with the activated pivot header's key.
    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Pivot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let is_compact = theme.layout.density == Density::Compact;
        let is_rtl = theme.layout.direction == Direction::Rtl;
        let header_height = px(if is_compact { 34.0 } else { 42.0 });

        let accent = resolve_color_role(ColorRole::AccentFillDefault, &theme);
        let divider = resolve_color_role(ColorRole::DividerStrokeDefault, &theme);
        let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, &theme);
        let fg = resolve_color_role(ColorRole::TextFillPrimary, &theme);
        let secondary_fg = resolve_color_role(ColorRole::TextFillSecondary, &theme);
        let disabled_fg = resolve_color_role(ColorRole::TextFillDisabled, &theme);
        let hc_border = (theme.mode() == ThemeMode::HighContrast)
            .then(|| resolve_color_role(ColorRole::ControlStrokeDefault, &theme));
        let focus_visual = FocusVisual::from_theme(&theme);
        let bar_spec = MotionSpec::resolve(
            MotionDuration::Fast,
            EasingCurve::FastOutSlowIn,
            theme.motion.reduced_motion,
        );

        let total = self.items.len();
        let mut tabs = Tabs::new((self.id.clone(), "headers"))
            .axis(Axis::Horizontal)
            .flex()
            .items_center()
            .gap(px(16.0));
        if is_rtl {
            tabs = tabs.flex_row_reverse();
        } else {
            tabs = tabs.flex_row_dir(cx);
        }
        if let Some(label) = self.accessibility_label {
            tabs = tabs.aria_label(label);
        } else if let Some(title) = self.title.as_ref() {
            tabs = tabs.aria_label(title.clone());
        }
        if let Some(a11y_id) = self.accessibility_id.as_ref() {
            tabs = tabs.accessibility_id(SharedString::from(format!("{a11y_id}.tablist")));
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
                .unwrap_or_else(|| item.header.clone());
            let on_select = self.on_select.clone();
            let key_click = key.clone();

            let bar_progress = animate(
                (ElementId::from((self.id.clone(), "pivot-bar")), key.clone()),
                if is_selected { 1.0 } else { 0.0 },
                bar_spec,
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

            let mut tab = Tab::new((ElementId::from((self.id.clone(), "header")), key.clone()))
                .selected(is_selected)
                .disabled(disabled)
                .accessibility_label(a11y_label)
                .set_position(index + 1, total)
                .relative()
                .h(header_height)
                .px(px(6.0))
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
                    .hover(move |s| s.bg(hover_bg).text_color(fg));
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
                        TypeRole::BodyLargeStrong
                    } else {
                        TypeRole::BodyLarge
                    },
                    window,
                    cx,
                )
                .child(item.header),
            );

            if bar_progress > 0.01 {
                tab = tab.child(
                    div()
                        .absolute()
                        .bottom_0()
                        .left_0()
                        .right_0()
                        .h(px(3.0))
                        .rounded(px(2.0))
                        .bg(accent.opacity(bar_progress)),
                );
            }

            tabs = tabs.child(tab);
        }

        let mut header_bar = div()
            .w_full()
            .border_b_1()
            .border_color(divider)
            .flex()
            .items_center()
            .gap(px(12.0))
            .children(self.left_header)
            .child(div().flex_1().min_w_0().child(tabs))
            .children(self.right_header);

        if is_rtl {
            header_bar = header_bar.flex_row_reverse();
        } else {
            header_bar = header_bar.flex_row_dir(cx);
        }

        let mut root = div()
            .id(self.id)
            .test_support()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .children(self.title.map(|title| {
                text_style(div(), TypeRole::Subtitle, window, cx)
                    .text_color(fg)
                    .child(title)
            }))
            .child(header_bar)
            .children(self.content);

        if let Some(a11y_id) = self.accessibility_id {
            root = root.accessibility_id(a11y_id);
        }

        root.into_any_element()
    }
}
