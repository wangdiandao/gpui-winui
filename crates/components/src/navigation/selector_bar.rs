use std::{collections::HashMap, rc::Rc};

use gpui::{
    AccessibleAction, App, Axis, BorderStyle, Bounds, Corners, Edges, ElementId, IntoElement,
    ParentElement as _, Pixels, RenderOnce, SharedString, StatefulInteractiveElement as _, Styled,
    Window, canvas, div, point, px, quad, size, transparent_black,
};
use gpui_base::{LogicalStyledExt as _, Tab, Tabs};
use gpui_winui_foundation::{
    ColorRole, CornerRadiusRole, Density, Direction, EasingCurve, FocusVisual, MaterialSurface,
    MotionDuration, MotionSpec, RetargetTransition, ThemeMode, TypeRole, animate,
    current_winui_theme, resolve_color_role, text_style,
};
use gpui_winui_icons::IconName;

use crate::{
    chrome::{PointerState, attach_pointer_tracking, faster_motion_spec, lerp_hsla},
    display::Icon,
    overlays::focus_visual_overlay,
};

type SelectorSelectCallback = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

struct SelectorPillState {
    item_bounds: HashMap<SharedString, Bounds<Pixels>>,
    active_key: Option<SharedString>,
    center_x: RetargetTransition,
    initialized: bool,
}

impl Default for SelectorPillState {
    fn default() -> Self {
        Self {
            item_bounds: HashMap::new(),
            active_key: None,
            center_x: RetargetTransition::settled(0.0),
            initialized: false,
        }
    }
}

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
        let disabled_accent = resolve_color_role(ColorRole::AccentFillDisabled, &theme);
        let fg = resolve_color_role(ColorRole::TextFillPrimary, &theme);
        let secondary_fg = resolve_color_role(ColorRole::TextFillSecondary, &theme);
        let tertiary_fg = resolve_color_role(ColorRole::TextFillTertiary, &theme);
        let disabled_fg = resolve_color_role(ColorRole::TextFillDisabled, &theme);
        let hc_border = (theme.mode() == ThemeMode::HighContrast)
            .then(|| resolve_color_role(ColorRole::ControlStrokeDefault, &theme));
        let focus_visual = FocusVisual::from_theme(&theme);
        let control_radius = MaterialSurface::corner_radius_pixels(CornerRadiusRole::Control);
        let reduced_motion = cx.reduce_motion() || theme.motion.reduced_motion;
        let pill_state = window.use_keyed_state(
            (self.id.clone(), "winui-selector-pill-state"),
            cx,
            |_, _| SelectorPillState::default(),
        );

        let total = self.items.len();
        let mut tabs = Tabs::new(self.id.clone())
            .axis(Axis::Horizontal)
            .py(px(4.0))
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

        let selected_disabled = self.selected_key.as_ref().is_some_and(|sel| {
            self.items
                .iter()
                .any(|item| item.key == *sel && item.disabled)
        });
        let pill_fill = if selected_disabled {
            disabled_accent
        } else {
            accent
        };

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
            let pill_state_item = pill_state.clone();
            let key_bounds = key.clone();

            let tab_id: ElementId =
                (ElementId::from((self.id.clone(), "item")), key.clone()).into();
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
                if !disabled && (hovered || pressed) {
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
                if !disabled && pressed { 1.0 } else { 0.0 },
                motion_spec,
                window,
                cx,
            );
            let tab_bg = transparent_black();
            let text_color = if disabled {
                disabled_fg
            } else {
                lerp_hsla(lerp_hsla(fg, secondary_fg, hover_t), tertiary_fg, press_t)
            };

            let mut tab = Tab::new(tab_id)
                .selected(is_selected)
                .disabled(disabled)
                .accessibility_label(a11y_label)
                .set_position(index + 1, total)
                .relative()
                .h(item_height)
                .px(px(12.0))
                .rounded(control_radius)
                .bg(tab_bg)
                .text_color(text_color)
                .flex()
                .items_center()
                .gap(px(8.0));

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
                tab = attach_pointer_tracking(tab, pointer_state, false);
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

            tab = tab
                .child(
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
                )
                .child(
                    canvas(
                        move |bounds, _, cx| {
                            pill_state_item.update(cx, |st, _| {
                                st.item_bounds.insert(key_bounds.clone(), bounds);
                            });
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .inset_0(),
                )
                .child(focus_visual_overlay(
                    tab_focus,
                    Corners::all(control_radius),
                    focus_visual,
                    disabled,
                ));

            tabs = tabs.child(tab);
        }

        let selected_key = self.selected_key;
        let pill_overlay = canvas(
            |bounds, _, _| bounds,
            move |container_bounds, _, window, cx| {
                let Some(active_key) = selected_key.as_ref() else {
                    return;
                };
                let now = cx.background_executor().now();
                let paint_rect = pill_state.update(cx, |st, _| {
                    let target_bounds = *st.item_bounds.get(active_key)?;
                    let target_x =
                        f32::from(target_bounds.origin.x + target_bounds.size.width * 0.5);
                    if !st.initialized {
                        st.initialized = true;
                        st.active_key = Some(active_key.clone());
                        st.center_x.snap_to(target_x);
                    } else if st.active_key.as_ref() != Some(active_key) {
                        st.active_key = Some(active_key.clone());
                        st.center_x.animate_curve(
                            target_x,
                            MotionDuration::Normal,
                            EasingCurve::PointToPoint,
                            now,
                            reduced_motion,
                        );
                    } else if !st.center_x.is_animating() {
                        st.center_x.snap_to(target_x);
                    } else if (st.center_x.target() - target_x).abs() > 0.5 {
                        st.center_x.animate_curve(
                            target_x,
                            MotionDuration::Normal,
                            EasingCurve::PointToPoint,
                            now,
                            reduced_motion,
                        );
                    }
                    let (current_x, animating) = st.center_x.sample(now, reduced_motion);
                    let pill_w = 20.0_f32;
                    let rect = Bounds::new(
                        point(
                            px(current_x - pill_w * 0.5),
                            target_bounds.origin.y + target_bounds.size.height - px(3.0),
                        ),
                        size(px(pill_w), px(3.0)),
                    );
                    Some((rect, animating))
                });
                if let Some((rect, animating)) = paint_rect {
                    if animating && window.is_visible() {
                        window.request_animation_frame();
                    }
                    let clipped = rect.intersect(&container_bounds);
                    if clipped.size.width > px(0.0) && clipped.size.height > px(0.0) {
                        window.paint_quad(quad(
                            clipped,
                            Corners::all(px(1.5)),
                            pill_fill,
                            Edges::all(px(0.0)),
                            transparent_black(),
                            BorderStyle::Solid,
                        ));
                    }
                }
            },
        )
        .absolute()
        .inset_0();

        div()
            .relative()
            .flex()
            .items_center()
            .child(tabs)
            .child(pill_overlay)
            .into_any_element()
    }
}
