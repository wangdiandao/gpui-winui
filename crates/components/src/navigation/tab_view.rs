use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyElement, App, Axis, Corners, ElementId, InteractiveElement as _,
    IntoElement, KeyDownEvent, ParentElement as _, RenderOnce, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled, Window, canvas, div, point,
    prelude::FluentBuilder as _, px,
};
use gpui_base::{Button as BaseButton, LogicalStyledExt as _, Tab, Tabs, TestSupportExt as _};
#[cfg(feature = "feedback")]
use gpui_winui_foundation::TooltipPlacement;
use gpui_winui_foundation::{
    ColorRole, ControlColors, CornerRadiusRole, Density, Direction, FocusVisual, MaterialSurface,
    MotionSpec, ThemeMode, TypeRole, a11y::A11yDisabledExt as _, animate, current_winui_strings,
    current_winui_theme, resolve_color_role, text_style,
};
use gpui_winui_icons::IconName;

use crate::chrome::{
    PointerState, animated_control_colors, attach_pointer_tracking, faster_motion_spec, lerp_hsla,
};
#[cfg(feature = "feedback")]
use crate::feedback::ToolTip;
use crate::{display::Icon, overlays::focus_visual_overlay};

const TAB_SCROLL_STEP: f32 = 160.0;

struct TabViewScrollState {
    scroll_handle: ScrollHandle,
    viewport_width: f32,
    content_width: f32,
}

impl Default for TabViewScrollState {
    fn default() -> Self {
        Self {
            scroll_handle: ScrollHandle::new(),
            viewport_width: 0.0,
            content_width: 0.0,
        }
    }
}

type TabSelectCallback = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type TabCloseCallback = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type TabAddCallback = Rc<dyn Fn(&mut Window, &mut App)>;

/// Tab sizing behavior for [`TabView`], matching WinUI 3 `TabViewWidthMode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabWidthMode {
    /// All tabs share equal width up to a comfortable maximum (WinUI default).
    #[default]
    Equal,
    /// Each tab sizes to fit its icon, title, and close button.
    SizeToContent,
    /// Inactive tabs collapse to icon-only compact width while the selected tab stays expanded.
    Compact,
}

/// A document tab rendered inside a [`TabView`].
pub struct TabViewItem {
    key: SharedString,
    title: SharedString,
    icon: Option<IconName>,
    closable: bool,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    close_accessibility_label: Option<SharedString>,
    close_accessibility_id: Option<SharedString>,
}

impl TabViewItem {
    /// Creates a new closable [`TabViewItem`] identified by `key` with display `title`.
    pub fn new(key: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            icon: None,
            closable: true,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            close_accessibility_label: None,
            close_accessibility_id: None,
        }
    }

    /// Sets the leading Fluent [`IconName`] for this tab.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Controls whether this tab displays a close (`×`) button and responds to `Ctrl+W`.
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// Disables or enables selecting and closing this tab.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the accessible name exposed on the `Role::Tab` element.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` on the `Role::Tab` element.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Overrides the accessible name on this tab's close (`×`) button.
    pub fn close_accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.close_accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` on this tab's close (`×`) button.
    pub fn close_accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.close_accessibility_id = Some(id.into());
        self
    }
}

/// WinUI 3 document tab strip supporting [`TabWidthMode`] (`Equal`, `SizeToContent`, `Compact`),
/// per-tab icon/title/close button, add (`+`) button, header/footer slots, `Ctrl+Tab`/`Ctrl+W`
/// shortcuts, and `gpui_base::Tabs` roving keyboard navigation.
#[derive(IntoElement)]
pub struct TabView {
    id: ElementId,
    tabs: Vec<TabViewItem>,
    selected_key: Option<SharedString>,
    tab_width_mode: TabWidthMode,
    is_add_tab_button_visible: bool,
    add_tab_accessibility_label: Option<SharedString>,
    add_tab_accessibility_id: Option<SharedString>,
    header: Option<AnyElement>,
    footer: Option<AnyElement>,
    content: Option<AnyElement>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_select: Option<TabSelectCallback>,
    on_close_tab: Option<TabCloseCallback>,
    on_add_tab: Option<TabAddCallback>,
}

impl TabView {
    /// Creates a new [`TabView`] identified by `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            tabs: Vec::new(),
            selected_key: None,
            tab_width_mode: TabWidthMode::Equal,
            is_add_tab_button_visible: true,
            add_tab_accessibility_label: None,
            add_tab_accessibility_id: None,
            header: None,
            footer: None,
            content: None,
            accessibility_label: None,
            accessibility_id: None,
            on_select: None,
            on_close_tab: None,
            on_add_tab: None,
        }
    }

    /// Appends one [`TabViewItem`] to the tab strip.
    pub fn tab(mut self, tab: TabViewItem) -> Self {
        self.tabs.push(tab);
        self
    }

    /// Appends multiple [`TabViewItem`] tabs.
    pub fn tabs(mut self, tabs: impl IntoIterator<Item = TabViewItem>) -> Self {
        self.tabs.extend(tabs);
        self
    }

    /// Sets the currently active tab key.
    pub fn selected_key(mut self, key: impl Into<SharedString>) -> Self {
        self.selected_key = Some(key.into());
        self
    }

    /// Configures [`TabWidthMode`] (`Equal`, `SizeToContent`, or `Compact`).
    pub fn tab_width_mode(mut self, mode: TabWidthMode) -> Self {
        self.tab_width_mode = mode;
        self
    }

    /// Controls whether the trailing add (`+`) button is displayed (defaults to `true`).
    pub fn is_add_tab_button_visible(mut self, visible: bool) -> Self {
        self.is_add_tab_button_visible = visible;
        self
    }

    /// Overrides the accessible name of the add (`+`) tab button.
    pub fn add_tab_accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.add_tab_accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` of the add (`+`) tab button.
    pub fn add_tab_accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.add_tab_accessibility_id = Some(id.into());
        self
    }

    /// Sets an optional leading slot before the tabs in the tab strip.
    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    /// Sets an optional trailing slot after the tabs and add button in the tab strip.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Sets the active document panel content rendered beneath the tab strip.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Sets the accessible name exposed on the `Role::TabList` container.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` exposed on the `TabView` root.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a callback invoked when a tab is selected (click, keyboard, or `Ctrl+Tab`).
    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Registers a callback invoked when a tab's close button or `Ctrl+W` is triggered.
    pub fn on_close_tab(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close_tab = Some(Rc::new(handler));
        self
    }

    /// Registers a callback invoked when the add (`+`) button is clicked.
    pub fn on_add_tab(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_add_tab = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for TabView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let strings = (*current_winui_strings(window, cx)).clone();
        let is_compact = theme.layout.density == Density::Compact;
        let is_rtl = theme.layout.direction == Direction::Rtl;
        let tab_height = px(if is_compact { 30.0 } else { 36.0 });

        let strip_bg = resolve_color_role(ColorRole::SolidBackgroundFillBaseAlt, &theme);
        let active_bg = resolve_color_role(ColorRole::LayerFillDefault, &theme);
        let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, &theme);
        let pressed_bg = resolve_color_role(ColorRole::SubtleFillTertiary, &theme);
        let card_stroke = resolve_color_role(ColorRole::CardStrokeDefault, &theme);
        let divider = resolve_color_role(ColorRole::DividerStrokeDefault, &theme);
        let fg = resolve_color_role(ColorRole::TextFillPrimary, &theme);
        let secondary_fg = resolve_color_role(ColorRole::TextFillSecondary, &theme);
        let disabled_fg = resolve_color_role(ColorRole::TextFillDisabled, &theme);
        let hc_border = (theme.mode() == ThemeMode::HighContrast)
            .then(|| resolve_color_role(ColorRole::ControlStrokeDefault, theme_ref(&theme)));
        let focus_visual = FocusVisual::from_theme(&theme);
        let overlay_radius = MaterialSurface::corner_radius_pixels(CornerRadiusRole::Overlay);
        let control_radius = MaterialSurface::corner_radius_pixels(CornerRadiusRole::Control);

        let scroll_state =
            window.use_keyed_state((self.id.clone(), "winui-tabview-scroll"), cx, |_, _| {
                TabViewScrollState::default()
            });
        let scroll_handle = scroll_state.read(cx).scroll_handle.clone();
        let (viewport_w, content_w) = {
            let st = scroll_state.read(cx);
            (st.viewport_width, st.content_width)
        };
        let max_scroll_x = (content_w - viewport_w)
            .max(f32::from(scroll_handle.max_offset().x))
            .max(0.0);
        let is_overflowing = max_scroll_x > 1.0;
        let current_scroll_x = (-f32::from(scroll_handle.offset().x)).clamp(0.0, max_scroll_x);

        // Snapshot tab metadata for Ctrl+Tab / Ctrl+W shortcuts.
        let shortcut_tabs: Vec<(SharedString, bool, bool)> = self
            .tabs
            .iter()
            .map(|t| (t.key.clone(), t.closable, t.disabled))
            .collect();
        let active_key_for_keys = self.selected_key.clone();
        let on_select_keys = self.on_select.clone();
        let on_close_keys = self.on_close_tab.clone();

        let total_tabs = self.tabs.len();
        let mut tab_list = Tabs::new((self.id.clone(), "tab-list"))
            .axis(Axis::Horizontal)
            .relative()
            .flex()
            .items_end()
            .gap(px(2.0));
        if self.tab_width_mode == TabWidthMode::Equal {
            tab_list = tab_list.min_w_full();
        }
        if is_rtl {
            tab_list = tab_list.flex_row_reverse();
        } else {
            tab_list = tab_list.flex_row_dir(cx);
        }
        if let Some(label) = self.accessibility_label {
            tab_list = tab_list.aria_label(label);
        }
        if let Some(id) = self.accessibility_id.as_ref() {
            tab_list = tab_list.accessibility_id(SharedString::from(format!("{id}.tablist")));
        }

        for (index, item) in self.tabs.into_iter().enumerate() {
            let key = item.key.clone();
            let is_selected = self
                .selected_key
                .as_ref()
                .is_some_and(|sel| sel.as_ref() == key.as_ref());
            let disabled = item.disabled;
            let collapsed_compact = self.tab_width_mode == TabWidthMode::Compact && !is_selected;
            let a11y_label = item
                .accessibility_label
                .unwrap_or_else(|| item.title.clone());
            let on_select = self.on_select.clone();
            let key_select = key.clone();

            let tab_id: ElementId = (ElementId::from((self.id.clone(), "tab")), key.clone()).into();
            let tab_focus = window
                .use_keyed_state(tab_id.clone(), cx, |_, cx| {
                    cx.focus_handle().tab_stop(false)
                })
                .read(cx)
                .clone();
            let pointer_state = PointerState::use_state(&tab_id, window, cx);
            let (hovered, pressed) = PointerState::snapshot(&pointer_state, disabled, cx);
            let motion_spec = if disabled {
                MotionSpec::Instant
            } else {
                faster_motion_spec(&theme)
            };
            let hover_t = animate(
                ElementId::NamedChild(tab_id.clone().into(), "hover-mix".into()),
                if !disabled && !is_selected && (hovered || pressed) {
                    1.0
                } else {
                    0.0
                },
                motion_spec,
                window,
                cx,
            );
            let press_t = animate(
                ElementId::NamedChild(tab_id.clone().into(), "press-mix".into()),
                if !disabled && !is_selected && pressed {
                    1.0
                } else {
                    0.0
                },
                motion_spec,
                window,
                cx,
            );
            let tab_bg = if is_selected {
                active_bg
            } else if disabled {
                gpui::transparent_black()
            } else {
                lerp_hsla(
                    lerp_hsla(gpui::transparent_black(), hover_bg, hover_t),
                    pressed_bg,
                    press_t,
                )
            };
            let tab_fg = if disabled {
                disabled_fg
            } else if is_selected {
                fg
            } else {
                lerp_hsla(secondary_fg, fg, hover_t)
            };
            let tab_corners = Corners {
                top_left: overlay_radius,
                top_right: overlay_radius,
                bottom_right: px(0.0),
                bottom_left: px(0.0),
            };

            let mut tab = Tab::new(tab_id)
                .selected(is_selected)
                .disabled(disabled)
                .accessibility_label(a11y_label)
                .set_position(index + 1, total_tabs)
                .relative()
                .h(tab_height)
                .rounded_t(overlay_radius)
                .px(px(if collapsed_compact { 8.0 } else { 10.0 }))
                .flex()
                .items_center()
                .gap(px(8.0))
                .bg(tab_bg)
                .text_color(tab_fg);

            match self.tab_width_mode {
                TabWidthMode::Equal => {
                    tab = tab.flex_1().min_w(px(96.0)).max_w(px(220.0));
                }
                TabWidthMode::SizeToContent => {
                    tab = tab.flex_shrink_0().min_w(px(72.0)).max_w(px(240.0));
                }
                TabWidthMode::Compact => {
                    if collapsed_compact {
                        tab = tab.flex_shrink_0().w(px(40.0)).justify_center();
                    } else {
                        tab = tab.flex_shrink_0().min_w(px(120.0)).max_w(px(220.0));
                    }
                }
            }

            if is_rtl {
                tab = tab.flex_row_reverse();
            } else {
                tab = tab.flex_row_dir(cx);
            }
            if is_selected {
                tab = tab
                    .border_t_1()
                    .border_l_1()
                    .border_r_1()
                    .border_color(hc_border.unwrap_or(card_stroke));
            } else if !disabled {
                tab = attach_pointer_tracking(tab, pointer_state, false);
            }
            if let Some(a11y_id) = item.accessibility_id {
                tab = tab.accessibility_id(a11y_id);
            }
            if let Some(cb) = on_select {
                let cb_a11y = cb.clone();
                let key_a11y = key_select.clone();
                tab = tab.on_click(move |_, window, cx| {
                    cb(&key_select, window, cx);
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
                        .size(px(14.0))
                        .color(tab_fg),
                );
            }

            if !collapsed_compact {
                tab = tab.child(
                    text_style(
                        div().flex_1().min_w_0(),
                        if is_selected {
                            TypeRole::BodyStrong
                        } else {
                            TypeRole::Body
                        },
                        window,
                        cx,
                    )
                    .truncate()
                    .child(item.title.clone()),
                );
            }

            if item.closable && !collapsed_compact && !disabled {
                #[cfg(feature = "feedback")]
                let close_tooltip = SharedString::from(strings.close_tab.as_ref().to_owned());
                let close_label = item.close_accessibility_label.unwrap_or_else(|| {
                    SharedString::from(format!("{} {}", strings.close_tab, item.title))
                });
                let close_a11y_id = item.close_accessibility_id.or_else(|| {
                    self.accessibility_id
                        .as_ref()
                        .map(|root| SharedString::from(format!("{root}.close.{key}")))
                });
                let close_focus = window
                    .use_keyed_state(
                        (
                            ElementId::from((self.id.clone(), "tab-close-focus")),
                            key.clone(),
                        ),
                        cx,
                        |_, cx| cx.focus_handle(),
                    )
                    .read(cx)
                    .clone();
                let close_id: ElementId =
                    (ElementId::from((self.id.clone(), "close")), key.clone()).into();
                let close_pointer = PointerState::use_state(&close_id, window, cx);
                let (close_hovered, close_pressed) =
                    PointerState::snapshot(&close_pointer, false, cx);
                let mut subtle_rest = ControlColors::subtle(&theme, false, false, false);
                subtle_rest.foreground = secondary_fg;
                let mut subtle_hover = ControlColors::subtle(&theme, true, false, false);
                subtle_hover.foreground = fg;
                let subtle_press = ControlColors::subtle(&theme, false, true, false);
                let subtle_disabled = ControlColors::subtle(&theme, false, false, true);
                let close_colors = animated_control_colors(
                    &close_id,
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
                let on_close = self.on_close_tab.clone();
                let on_close_a11y = self.on_close_tab.clone();
                let key_close = key.clone();
                let key_close_a11y = key.clone();

                let mut close_btn = BaseButton::new(close_id)
                    .accessibility_label(close_label)
                    .track_focus(&close_focus)
                    .tab_stop(false)
                    .relative()
                    .size(px(22.0))
                    .rounded(control_radius)
                    .bg(close_colors.background)
                    .text_color(close_colors.foreground)
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        if let Some(cb) = on_close.as_ref() {
                            cb(&key_close, window, cx);
                        }
                    })
                    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        if let Some(cb) = on_close_a11y.as_ref() {
                            cb(&key_close_a11y, window, cx);
                        }
                        window.refresh();
                    })
                    .child(
                        Icon::new(IconName::Dismiss)
                            .size(px(10.0))
                            .color(close_colors.foreground),
                    )
                    .child(focus_visual_overlay(
                        close_focus.clone(),
                        Corners::all(control_radius),
                        focus_visual,
                        false,
                    ));
                close_btn = attach_pointer_tracking(close_btn, close_pointer, false);
                if let Some(a11y_id) = close_a11y_id {
                    close_btn = close_btn.accessibility_id(a11y_id);
                }
                #[cfg(feature = "feedback")]
                let close_el = ToolTip::new(
                    (ElementId::from((self.id.clone(), "close-tip")), key.clone()),
                    close_btn,
                )
                .text(close_tooltip)
                .placement(TooltipPlacement::Bottom)
                .track_focus(&close_focus)
                .into_any_element();
                #[cfg(not(feature = "feedback"))]
                let close_el = close_btn.into_any_element();
                tab = tab.child(close_el);
            }

            tab = tab.child(focus_visual_overlay(
                tab_focus,
                tab_corners,
                focus_visual,
                disabled,
            ));

            tab_list = tab_list.child(tab);
        }

        // Measure total tab strip content width to drive overflow scroll buttons.
        let scroll_state_content = scroll_state.clone();
        let mut tab_list_host = div().relative().flex().flex_shrink_0().items_end();
        if self.tab_width_mode == TabWidthMode::Equal {
            tab_list_host = tab_list_host.min_w_full();
        }
        tab_list_host = tab_list_host.child(tab_list).child(
            canvas(
                move |bounds, window, cx| {
                    let w = f32::from(bounds.size.width);
                    let changed = scroll_state_content.update(cx, |st, _| {
                        let was_over = st.content_width - st.viewport_width > 1.0;
                        let diff = (st.content_width - w).abs() > 1.0;
                        if diff {
                            st.content_width = w;
                        }
                        let is_over = st.content_width - st.viewport_width > 1.0;
                        diff && (was_over != is_over || is_over)
                    });
                    if changed {
                        window.request_animation_frame();
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0(),
        );

        let scroll_state_viewport = scroll_state.clone();
        let tab_scroll_container = div()
            .relative()
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .id((self.id.clone(), "tab-scroll"))
                    .w_full()
                    .min_w_0()
                    .flex()
                    .flex_row()
                    .overflow_x_scroll()
                    .track_scroll(&scroll_handle)
                    .child(tab_list_host),
            )
            .child(
                canvas(
                    move |bounds, window, cx| {
                        let w = f32::from(bounds.size.width);
                        let changed = scroll_state_viewport.update(cx, |st, _| {
                            let was_over = st.content_width - st.viewport_width > 1.0;
                            let diff = (st.viewport_width - w).abs() > 1.0;
                            if diff {
                                st.viewport_width = w;
                            }
                            let is_over = st.content_width - st.viewport_width > 1.0;
                            diff && (was_over != is_over || is_over)
                        });
                        if changed {
                            window.request_animation_frame();
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            );

        let scroll_btn_size = px(if is_compact { 26.0 } else { 30.0 });
        let scroll_left_btn = is_overflowing.then(|| {
            let disabled = current_scroll_x <= 0.5;
            let focus = window
                .use_keyed_state((self.id.clone(), "scroll-left-focus"), cx, |_, cx| {
                    cx.focus_handle()
                })
                .read(cx)
                .clone();
            let btn_id: ElementId = (self.id.clone(), "scroll-left").into();
            let pointer_state = PointerState::use_state(&btn_id, window, cx);
            let (hovered, pressed) = PointerState::snapshot(&pointer_state, disabled, cx);
            let rest = ControlColors::subtle(&theme, false, false, false);
            let hover = ControlColors::subtle(&theme, true, false, false);
            let press = ControlColors::subtle(&theme, false, true, false);
            let disabled_colors = ControlColors::subtle(&theme, false, false, true);
            let colors = animated_control_colors(
                &btn_id,
                rest,
                hover,
                press,
                disabled_colors,
                hovered,
                pressed,
                disabled,
                &theme,
                window,
                cx,
            );
            let label = SharedString::from(strings.backward.as_ref().to_owned());
            let a11y_id = self
                .accessibility_id
                .as_ref()
                .map(|root| SharedString::from(format!("{root}.scroll-backward")));
            let handle_click = scroll_handle.clone();
            let handle_a11y = scroll_handle.clone();
            let icon = if is_rtl {
                IconName::ChevronRight
            } else {
                IconName::ChevronLeft
            };

            let mut btn = BaseButton::new(btn_id)
                .disabled(disabled)
                .accessibility_label(label)
                .track_focus(&focus)
                .relative()
                .size(scroll_btn_size)
                .mb(px(2.0))
                .flex_shrink_0()
                .rounded(control_radius)
                .bg(colors.background)
                .text_color(colors.foreground)
                .when(!disabled, |this| {
                    this.on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        let next = (current_scroll_x - TAB_SCROLL_STEP).max(0.0);
                        handle_click.set_offset(point(px(-next), px(0.0)));
                        window.refresh();
                    })
                    .on_a11y_action(
                        AccessibleAction::Click,
                        move |_, window, _| {
                            let next = (current_scroll_x - TAB_SCROLL_STEP).max(0.0);
                            handle_a11y.set_offset(point(px(-next), px(0.0)));
                            window.refresh();
                        },
                    )
                })
                .child(Icon::new(icon).size(px(12.0)).color(colors.foreground))
                .child(focus_visual_overlay(
                    focus,
                    Corners::all(control_radius),
                    focus_visual,
                    disabled,
                ));
            btn = attach_pointer_tracking(btn, pointer_state, disabled);
            if let Some(id) = a11y_id {
                btn = btn.accessibility_id(id);
            }
            btn.into_any_element()
        });

        let scroll_right_btn = is_overflowing.then(|| {
            let disabled = current_scroll_x >= max_scroll_x - 0.5;
            let focus = window
                .use_keyed_state((self.id.clone(), "scroll-right-focus"), cx, |_, cx| {
                    cx.focus_handle()
                })
                .read(cx)
                .clone();
            let btn_id: ElementId = (self.id.clone(), "scroll-right").into();
            let pointer_state = PointerState::use_state(&btn_id, window, cx);
            let (hovered, pressed) = PointerState::snapshot(&pointer_state, disabled, cx);
            let rest = ControlColors::subtle(&theme, false, false, false);
            let hover = ControlColors::subtle(&theme, true, false, false);
            let press = ControlColors::subtle(&theme, false, true, false);
            let disabled_colors = ControlColors::subtle(&theme, false, false, true);
            let colors = animated_control_colors(
                &btn_id,
                rest,
                hover,
                press,
                disabled_colors,
                hovered,
                pressed,
                disabled,
                &theme,
                window,
                cx,
            );
            let label = SharedString::from(strings.forward.as_ref().to_owned());
            let a11y_id = self
                .accessibility_id
                .as_ref()
                .map(|root| SharedString::from(format!("{root}.scroll-forward")));
            let handle_click = scroll_handle.clone();
            let handle_a11y = scroll_handle.clone();
            let icon = if is_rtl {
                IconName::ChevronLeft
            } else {
                IconName::ChevronRight
            };

            let mut btn = BaseButton::new(btn_id)
                .disabled(disabled)
                .accessibility_label(label)
                .track_focus(&focus)
                .relative()
                .size(scroll_btn_size)
                .mb(px(2.0))
                .flex_shrink_0()
                .rounded(control_radius)
                .bg(colors.background)
                .text_color(colors.foreground)
                .when(!disabled, |this| {
                    this.on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        let next = (current_scroll_x + TAB_SCROLL_STEP).min(max_scroll_x);
                        handle_click.set_offset(point(px(-next), px(0.0)));
                        window.refresh();
                    })
                    .on_a11y_action(
                        AccessibleAction::Click,
                        move |_, window, _| {
                            let next = (current_scroll_x + TAB_SCROLL_STEP).min(max_scroll_x);
                            handle_a11y.set_offset(point(px(-next), px(0.0)));
                            window.refresh();
                        },
                    )
                })
                .child(Icon::new(icon).size(px(12.0)).color(colors.foreground))
                .child(focus_visual_overlay(
                    focus,
                    Corners::all(control_radius),
                    focus_visual,
                    disabled,
                ));
            btn = attach_pointer_tracking(btn, pointer_state, disabled);
            if let Some(id) = a11y_id {
                btn = btn.accessibility_id(id);
            }
            btn.into_any_element()
        });

        let add_btn = self.is_add_tab_button_visible.then(|| {
            let add_focus = window
                .use_keyed_state((self.id.clone(), "add-tab-focus"), cx, |_, cx| {
                    cx.focus_handle()
                })
                .read(cx)
                .clone();
            let add_label = self
                .add_tab_accessibility_label
                .unwrap_or_else(|| SharedString::from(strings.add_tab.as_ref().to_owned()));
            #[cfg(feature = "feedback")]
            let add_tooltip = add_label.clone();
            let add_a11y_id = self.add_tab_accessibility_id.or_else(|| {
                self.accessibility_id
                    .as_ref()
                    .map(|root| SharedString::from(format!("{root}.add")))
            });
            let btn_id: ElementId = (self.id.clone(), "add-tab").into();
            let pointer_state = PointerState::use_state(&btn_id, window, cx);
            let (hovered, pressed) = PointerState::snapshot(&pointer_state, false, cx);
            let subtle_rest = ControlColors::subtle(&theme, false, false, false);
            let subtle_hover = ControlColors::subtle(&theme, true, false, false);
            let subtle_press = ControlColors::subtle(&theme, false, true, false);
            let subtle_disabled = ControlColors::subtle(&theme, false, false, true);
            let colors = animated_control_colors(
                &btn_id,
                subtle_rest,
                subtle_hover,
                subtle_press,
                subtle_disabled,
                hovered,
                pressed,
                false,
                &theme,
                window,
                cx,
            );
            let on_add = self.on_add_tab;
            let on_add_a11y = on_add.clone();

            let mut btn = BaseButton::new(btn_id)
                .accessibility_label(add_label)
                .track_focus(&add_focus)
                .relative()
                .size(scroll_btn_size)
                .mb(px(2.0))
                .flex_shrink_0()
                .rounded(control_radius)
                .bg(colors.background)
                .text_color(colors.foreground)
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    if let Some(cb) = on_add.as_ref() {
                        cb(window, cx);
                    }
                })
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    if let Some(cb) = on_add_a11y.as_ref() {
                        cb(window, cx);
                    }
                    window.refresh();
                })
                .child(
                    Icon::new(IconName::Add)
                        .size(px(14.0))
                        .color(colors.foreground),
                )
                .child(focus_visual_overlay(
                    add_focus.clone(),
                    Corners::all(control_radius),
                    focus_visual,
                    false,
                ));
            btn = attach_pointer_tracking(btn, pointer_state, false);
            if let Some(id) = add_a11y_id {
                btn = btn.accessibility_id(id);
            }
            #[cfg(feature = "feedback")]
            {
                ToolTip::new((self.id.clone(), "add-tab-tip"), btn)
                    .text(add_tooltip)
                    .placement(TooltipPlacement::Bottom)
                    .track_focus(&add_focus)
                    .into_any_element()
            }
            #[cfg(not(feature = "feedback"))]
            {
                btn.into_any_element()
            }
        });

        let mut strip = div()
            .w_full()
            .bg(strip_bg)
            .px(px(6.0))
            .pt(px(6.0))
            .border_b_1()
            .border_color(divider)
            .flex()
            .items_end()
            .gap(px(4.0))
            .children(self.header)
            .children(scroll_left_btn)
            .child(tab_scroll_container)
            .children(scroll_right_btn)
            .children(add_btn)
            .children(self.footer);

        if is_rtl {
            strip = strip.flex_row_reverse();
        } else {
            strip = strip.flex_row_dir(cx);
        }

        let mut root = div()
            .id(self.id)
            .test_support()
            .w_full()
            .rounded(overlay_radius)
            .overflow_hidden()
            .border_1()
            .border_color(card_stroke)
            .flex()
            .flex_col()
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let mods = event.keystroke.modifiers;
                let key = event.keystroke.key.as_str();
                if (mods.control || mods.platform) && key == "tab" {
                    let enabled: Vec<&SharedString> = shortcut_tabs
                        .iter()
                        .filter(|(_, _, disabled)| !*disabled)
                        .map(|(k, _, _)| k)
                        .collect();
                    if !enabled.is_empty()
                        && let Some(cb) = on_select_keys.as_ref()
                    {
                        let cur = active_key_for_keys
                            .as_ref()
                            .and_then(|sel| enabled.iter().position(|k| *k == sel))
                            .unwrap_or(0);
                        let next = if mods.shift {
                            (cur + enabled.len() - 1) % enabled.len()
                        } else {
                            (cur + 1) % enabled.len()
                        };
                        cx.stop_propagation();
                        cb(enabled[next], window, cx);
                    }
                } else if (mods.control || mods.platform)
                    && key == "w"
                    && let Some(sel) = active_key_for_keys.as_ref()
                    && shortcut_tabs
                        .iter()
                        .any(|(k, closable, disabled)| k == sel && *closable && !*disabled)
                    && let Some(cb) = on_close_keys.as_ref()
                {
                    cx.stop_propagation();
                    cb(sel, window, cx);
                }
            })
            .child(strip)
            .children(self.content.map(|panel| {
                div()
                    .w_full()
                    .bg(active_bg)
                    .p(px(16.0))
                    .text_color(fg)
                    .child(panel)
            }));

        if let Some(a11y_id) = self.accessibility_id {
            root = root.accessibility_id(a11y_id);
        }

        root.a11y_disabled(false).into_any_element()
    }
}

fn theme_ref(theme: &gpui_winui_foundation::WinUiTheme) -> &gpui_winui_foundation::WinUiTheme {
    theme
}
