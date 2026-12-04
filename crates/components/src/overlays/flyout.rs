use std::rc::Rc;

use gpui::{
    AccessibleAction, Anchor, AnyElement, App, ElementId, FocusHandle, InteractiveElement as _,
    IntoElement, ParentElement, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement,
    Styled, Window, div, px,
};
use gpui_base::{Popover, PopoverState, TestSupportExt as _};
use gpui_winui_foundation::{
    ColorRole, Density, MaterialSurface, PopupThemeTransition, ThemeScope,
    a11y::A11yDisabledExt as _, current_winui_theme, resolve_color_role, with_popup_transition,
};

use crate::popup_scope::{
    FlyoutTriggerScope, PopupDismissCallback, clear_active_transient_popup,
    register_active_transient_popup, sync_active_transient_popup,
};

use super::{flyout_to_tooltip_placement, resolve_popup_anchor};

type FlyoutTriggerBuilder = Box<dyn FnOnce(bool, OpenChangeCallback, &Window, &App) -> AnyElement>;
type FlyoutContentBuilder =
    Box<dyn FnOnce(&mut PopoverState, &mut Window, &mut gpui::Context<PopoverState>) -> AnyElement>;
type OpenChangeCallback = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Logical placement of a WinUI 3 [`Flyout`] or [`super::MenuFlyout`] relative to its anchor.
///
/// Horizontal placements (`Start`, `End`, `*Start`, `*End`) mirror automatically in RTL layouts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FlyoutPlacement {
    /// Centered above the anchor.
    Top,
    /// Above the anchor, aligned to its logical start edge.
    TopStart,
    /// Above the anchor, aligned to its logical end edge.
    TopEnd,
    /// Centered below the anchor.
    Bottom,
    /// Below the anchor, aligned to its logical start edge (default).
    #[default]
    BottomStart,
    /// Below the anchor, aligned to its logical end edge.
    BottomEnd,
    /// Adjacent to the anchor's logical start edge, vertically centered.
    Start,
    /// Adjacent to the anchor's logical end edge, vertically centered.
    End,
}

impl FlyoutPlacement {
    /// Converts this logical placement into the corresponding LTR `gpui::Anchor`
    /// expected by `gpui_base::Popover` / `Popup`.
    pub const fn to_anchor(self) -> Anchor {
        match self {
            Self::Top => Anchor::BottomCenter,
            Self::TopStart => Anchor::BottomLeft,
            Self::TopEnd => Anchor::BottomRight,
            Self::Bottom => Anchor::TopCenter,
            Self::BottomStart => Anchor::TopLeft,
            Self::BottomEnd => Anchor::TopRight,
            Self::Start => Anchor::RightCenter,
            Self::End => Anchor::LeftCenter,
        }
    }
}

/// WinUI 3 light-dismiss Acrylic/elevated transient container anchored to a trigger element
/// via `gpui_base::Popover`, with smart viewport clamping, `Escape` dismissal, and `ThemeScope`
/// inheritance.
#[derive(IntoElement)]
pub struct Flyout {
    id: ElementId,
    placement: FlyoutPlacement,
    offset: Pixels,
    open: Option<bool>,
    default_open: bool,
    light_dismiss: bool,
    disabled: bool,
    min_width: Option<Pixels>,
    max_width: Option<Pixels>,
    padding: Option<Pixels>,
    focus_handle: Option<FocusHandle>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    trigger: Option<FlyoutTriggerBuilder>,
    content: Option<FlyoutContentBuilder>,
    children: Vec<AnyElement>,
    on_open_change: Option<OpenChangeCallback>,
}

impl Flyout {
    /// Creates a new [`Flyout`] identified by `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            placement: FlyoutPlacement::BottomStart,
            offset: px(4.0),
            open: None,
            default_open: false,
            light_dismiss: true,
            disabled: false,
            min_width: None,
            max_width: None,
            padding: None,
            focus_handle: None,
            accessibility_label: None,
            accessibility_id: None,
            trigger: None,
            content: None,
            children: Vec::new(),
            on_open_change: None,
        }
    }

    /// Sets the logical [`FlyoutPlacement`] relative to the trigger (defaults to `BottomStart`).
    pub fn placement(mut self, placement: FlyoutPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Sets the pixel gap between the trigger and the flyout surface (defaults to `4 epx`).
    pub fn offset(mut self, offset: impl Into<Pixels>) -> Self {
        self.offset = offset.into();
        self
    }

    /// Controls whether the flyout is open (controlled mode).
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Sets the initial open state for uncontrolled flyouts.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Controls whether clicking outside the flyout dismisses it (defaults to `true`).
    pub fn light_dismiss(mut self, enabled: bool) -> Self {
        self.light_dismiss = enabled;
        self
    }

    /// Disables opening the flyout from its trigger and marks the surface disabled for UIA.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the minimum width of the flyout panel.
    pub fn min_width(mut self, width: impl Into<Pixels>) -> Self {
        self.min_width = Some(width.into());
        self
    }

    /// Sets the maximum width of the flyout panel.
    pub fn max_width(mut self, width: impl Into<Pixels>) -> Self {
        self.max_width = Some(width.into());
        self
    }

    /// Overrides the internal padding of the flyout panel (defaults to `12 epx` Standard / `8 epx` Compact).
    pub fn padding(mut self, padding: impl Into<Pixels>) -> Self {
        self.padding = Some(padding.into());
        self
    }

    /// Uses a caller-owned [`FocusHandle`] when the flyout opens.
    pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.focus_handle = Some(handle.clone());
        self
    }

    /// Sets the accessible name exposed on the flyout panel.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` exposed on the flyout panel.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Sets the trigger element anchored to this flyout.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        let trigger = trigger.into_any_element();
        self.trigger = Some(Box::new(move |_, _, _, _| trigger));
        self
    }

    /// Sets an interactive trigger element and automatically wires `aria_expanded` plus
    /// `AccessibleAction::{Click, Expand, Collapse}` so headless UIA clients can toggle this flyout.
    pub fn trigger_interactive<T>(mut self, trigger: T) -> Self
    where
        T: StatefulInteractiveElement + IntoElement + 'static,
    {
        self.trigger = Some(Box::new(move |is_open, set_open, _, _| {
            let on_click = set_open.clone();
            let on_expand = set_open.clone();
            let on_collapse = set_open;
            trigger
                .aria_expanded(is_open)
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    on_click(!is_open, window, cx);
                })
                .on_a11y_action(AccessibleAction::Expand, move |_, window, cx| {
                    if !is_open {
                        on_expand(true, window, cx);
                    }
                })
                .on_a11y_action(AccessibleAction::Collapse, move |_, window, cx| {
                    if is_open {
                        on_collapse(false, window, cx);
                    }
                })
                .into_any_element()
        }));
        self
    }

    /// Sets a dynamic trigger builder receiving `(is_open, window, cx)`.
    pub fn trigger_with(
        mut self,
        trigger: impl FnOnce(bool, &Window, &App) -> AnyElement + 'static,
    ) -> Self {
        self.trigger = Some(Box::new(move |is_open, _, window, cx| {
            trigger(is_open, window, cx)
        }));
        self
    }

    /// Sets a dynamic content builder receiving `(&mut PopoverState, &mut Window, &mut Context<PopoverState>)`
    /// so inner actions can call `state.dismiss(window, cx)`.
    pub fn content<F, E>(mut self, content: F) -> Self
    where
        E: IntoElement,
        F: FnOnce(&mut PopoverState, &mut Window, &mut gpui::Context<PopoverState>) -> E + 'static,
    {
        self.content = Some(Box::new(move |state, window, cx| {
            content(state, window, cx).into_any_element()
        }));
        self
    }

    /// Registers a callback invoked whenever the flyout opens or closes.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for Flyout {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Flyout {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let Some(trigger) = self.trigger else {
            return div().id(self.id).into_any_element();
        };

        let noop_open: OpenChangeCallback = Rc::new(|_, _, _| {});
        if self.disabled {
            return div()
                .id(self.id)
                .test_support()
                .child(trigger(false, noop_open, window, cx))
                .a11y_disabled(true)
                .into_any_element();
        }

        let open_state =
            window.use_keyed_state((self.id.clone(), "winui-flyout-open"), cx, |_, _| {
                self.default_open
            });
        let controlled_open = self.open;
        let effective_open = controlled_open.unwrap_or_else(|| *open_state.read(cx));

        let popup_owner = ElementId::NamedChild(self.id.clone().into(), "transient-popup".into());
        let light_dismiss = self.light_dismiss;
        let dismiss_self: PopupDismissCallback = Rc::new({
            let open_state = open_state.clone();
            let on_open_change = self.on_open_change.clone();
            let popup_owner = popup_owner.clone();
            move |window, cx| {
                clear_active_transient_popup(&popup_owner, window, cx);
                let was_open = controlled_open.unwrap_or_else(|| *open_state.read(cx));
                if controlled_open.is_none() {
                    open_state.update(cx, |open, _| *open = false);
                }
                if was_open && let Some(cb) = &on_open_change {
                    cb(false, window, cx);
                }
                window.refresh();
            }
        });
        if light_dismiss {
            sync_active_transient_popup(
                popup_owner.clone(),
                effective_open,
                dismiss_self.clone(),
                window,
                cx,
            );
        }

        let set_open: OpenChangeCallback = Rc::new({
            let open_state = open_state.clone();
            let on_open_change = self.on_open_change;
            let popup_owner = popup_owner.clone();
            let dismiss_self = dismiss_self.clone();
            move |next_open, window, cx| {
                if light_dismiss {
                    if next_open {
                        register_active_transient_popup(
                            popup_owner.clone(),
                            dismiss_self.clone(),
                            window,
                            cx,
                        );
                    } else {
                        clear_active_transient_popup(&popup_owner, window, cx);
                    }
                }
                if controlled_open.is_none() {
                    open_state.update(cx, |open, _| *open = next_open);
                }
                if let Some(cb) = &on_open_change {
                    cb(next_open, window, cx);
                }
                window.refresh();
            }
        });

        let anchor = resolve_popup_anchor(self.placement.to_anchor(), &theme, cx);
        let default_padding = px(if theme.layout.density == Density::Compact {
            8.0
        } else {
            12.0
        });
        let padding = self.padding.unwrap_or(default_padding);
        let fg = resolve_color_role(ColorRole::TextFillPrimary, &theme);

        let content_id = (self.id.clone(), "surface");
        let popup_transition_id = (self.id.clone(), "popup-transition");
        let popup_transition =
            PopupThemeTransition::from_placement(flyout_to_tooltip_placement(self.placement));
        let a11y_label = self.accessibility_label;
        let a11y_id = self.accessibility_id;
        let min_width = self.min_width;
        let max_width = self.max_width;
        let content_builder = self.content;
        let static_children = self.children;

        let trigger_set_open = set_open.clone();
        let popover_set_open = set_open;
        let mut popover = Popover::new(self.id)
            .anchor(anchor)
            .offset(self.offset)
            .open(effective_open)
            .overlay_closable(self.light_dismiss)
            .trigger_with(move |is_open, window, cx| {
                let scope_open = trigger_set_open.clone();
                let child = trigger(is_open, trigger_set_open, window, cx);
                FlyoutTriggerScope::new(is_open, scope_open, child).into_any_element()
            })
            .on_open_change(move |open, window, cx| {
                popover_set_open(*open, window, cx);
            });

        if let Some(handle) = self.focus_handle.as_ref() {
            popover = popover.track_focus(handle);
        }

        // Capture any active ThemeScope so deferred flyout rendering inherits subtree theme/strings.
        let surface_builder =
            move |state: &mut PopoverState,
                  window: &mut Window,
                  cx: &mut gpui::Context<PopoverState>| {
                let mut panel = MaterialSurface::flyout(
                    div().id(content_id).test_support().text_color(fg),
                    &theme,
                    window,
                )
                .p(padding)
                .flex()
                .flex_col()
                .gap(px(theme.layout.metrics().item_spacing));

                if let Some(w) = min_width {
                    panel = panel.min_w(w);
                }
                if let Some(w) = max_width {
                    panel = panel.max_w(w);
                }
                if let Some(label) = a11y_label {
                    panel = panel.role(Role::Group).aria_label(label);
                }
                if let Some(id) = a11y_id {
                    panel = panel.accessibility_id(id);
                }
                if let Some(builder) = content_builder {
                    panel = panel.child(builder(state, window, cx));
                }
                panel = panel.children(static_children);
                panel.into_any_element()
            };

        // Inherit ThemeScope around Popover content via wrapper built in current scope.
        let inherited_popover = {
            let scoped_theme = (*current_winui_theme(window, cx)).clone();
            let scoped_strings =
                (*gpui_winui_foundation::current_winui_strings(window, cx)).clone();
            popover.content(move |state, window, cx| {
                let animated = with_popup_transition(
                    popup_transition_id,
                    popup_transition,
                    surface_builder(state, window, cx),
                );
                ThemeScope::new(animated)
                    .theme(scoped_theme)
                    .strings(scoped_strings)
            })
        };

        inherited_popover.into_any_element()
    }
}
