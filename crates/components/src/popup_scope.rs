#![allow(dead_code)]

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, Global, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, Pixels, Window, WindowId,
};

/// Callback invoked to toggle or set an enclosing flyout's open state.
pub(crate) type FlyoutOpenCallback = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Callback invoked to dismiss an active transient popup.
pub(crate) type PopupDismissCallback = Rc<dyn Fn(&mut Window, &mut App)>;

/// Active flyout trigger context inherited by trigger controls (such as [`crate::Button`])
/// rendered inside [`crate::Flyout`] or [`crate::MenuFlyout`].
#[derive(Clone)]
pub(crate) struct FlyoutTriggerBinding {
    pub(crate) is_open: bool,
    pub(crate) set_open: FlyoutOpenCallback,
}

thread_local! {
    static FLYOUT_TRIGGER_STACK: RefCell<Vec<FlyoutTriggerBinding>> = const { RefCell::new(Vec::new()) };
    static FLYOUT_DISMISS_STACK: RefCell<Vec<PopupDismissCallback>> = const { RefCell::new(Vec::new()) };
    static NAV_SEARCH_FOCUS_PENDING: Cell<bool> = const { Cell::new(false) };
}

/// Returns the nearest enclosing [`FlyoutTriggerBinding`], if any.
pub(crate) fn current_flyout_trigger() -> Option<FlyoutTriggerBinding> {
    FLYOUT_TRIGGER_STACK.with(|stack| stack.borrow().last().cloned())
}

/// Returns the nearest enclosing flyout dismiss callback, if any.
pub(crate) fn current_flyout_dismiss() -> Option<PopupDismissCallback> {
    FLYOUT_DISMISS_STACK.with(|stack| stack.borrow().last().cloned())
}

/// Consumes a pending search-focus request propagated from [`crate::NavigationView`] when
/// expanding from compact mode via its compact search icon button.
pub(crate) fn take_pending_nav_search_focus() -> bool {
    NAV_SEARCH_FOCUS_PENDING.with(|pending| pending.replace(false))
}

/// Transparent element wrapper that exposes an enclosing flyout's `(is_open, set_open)` binding
/// during child `request_layout` so standard trigger elements like [`crate::Button`] automatically
/// wire `aria_expanded` and `AccessibleAction::{Click, Expand, Collapse}`.
pub(crate) struct FlyoutTriggerScope {
    binding: FlyoutTriggerBinding,
    inner: AnyElement,
}

impl FlyoutTriggerScope {
    pub(crate) fn new(
        is_open: bool,
        set_open: FlyoutOpenCallback,
        inner: impl IntoElement,
    ) -> Self {
        Self {
            binding: FlyoutTriggerBinding { is_open, set_open },
            inner: inner.into_any_element(),
        }
    }
}

impl Element for FlyoutTriggerScope {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        FLYOUT_TRIGGER_STACK.with(|stack| stack.borrow_mut().push(self.binding.clone()));
        let layout_id = self.inner.request_layout(window, cx);
        FLYOUT_TRIGGER_STACK.with(|stack| stack.borrow_mut().pop());
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.inner.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.inner.paint(window, cx);
    }
}

/// Transparent element wrapper that exposes an enclosing flyout dismiss callback to menu-like
/// action buttons rendered inside [`crate::DropDownButton`], [`crate::SplitButton`], or
/// [`crate::ToggleSplitButton`] flyout surfaces.
pub(crate) struct FlyoutDismissScope {
    dismiss: PopupDismissCallback,
    inner: AnyElement,
}

impl FlyoutDismissScope {
    pub(crate) fn new(dismiss: PopupDismissCallback, inner: impl IntoElement) -> Self {
        Self {
            dismiss,
            inner: inner.into_any_element(),
        }
    }
}

impl Element for FlyoutDismissScope {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        FLYOUT_DISMISS_STACK.with(|stack| stack.borrow_mut().push(self.dismiss.clone()));
        let layout_id = self.inner.request_layout(window, cx);
        FLYOUT_DISMISS_STACK.with(|stack| stack.borrow_mut().pop());
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.inner.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.inner.paint(window, cx);
    }
}

/// Transparent element wrapper that signals the first descendant search input (`AutoSuggestBox`
/// or `TextBox`) to focus itself when [`crate::NavigationView`] expands via its compact search
/// button.
pub(crate) struct NavSearchFocusScope {
    should_focus: bool,
    inner: AnyElement,
}

impl NavSearchFocusScope {
    pub(crate) fn new(should_focus: bool, inner: impl IntoElement) -> Self {
        Self {
            should_focus,
            inner: inner.into_any_element(),
        }
    }
}

impl Element for NavSearchFocusScope {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let prev = NAV_SEARCH_FOCUS_PENDING.with(|pending| pending.replace(self.should_focus));
        let layout_id = self.inner.request_layout(window, cx);
        NAV_SEARCH_FOCUS_PENDING.with(|pending| pending.set(prev));
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.inner.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.inner.paint(window, cx);
    }
}

struct ActiveTransientPopup {
    owner: ElementId,
    dismiss: PopupDismissCallback,
}

#[derive(Default)]
struct TransientPopupRegistry {
    active_by_window: HashMap<WindowId, ActiveTransientPopup>,
}

impl Global for TransientPopupRegistry {}

fn ensure_registry(cx: &mut App) -> &mut TransientPopupRegistry {
    if !cx.has_global::<TransientPopupRegistry>() {
        cx.set_global(TransientPopupRegistry::default());
    }
    cx.global_mut::<TransientPopupRegistry>()
}

/// Registers `owner` as the sole active light-dismiss transient popup in `window`, immediately
/// dismissing any previously open transient popup owned by a different control.
pub(crate) fn register_active_transient_popup(
    owner: ElementId,
    dismiss: PopupDismissCallback,
    window: &mut Window,
    cx: &mut App,
) {
    let window_id = window.window_handle().window_id();
    let previous = {
        let registry = ensure_registry(cx);
        let prev = registry.active_by_window.remove(&window_id);
        registry.active_by_window.insert(
            window_id,
            ActiveTransientPopup {
                owner: owner.clone(),
                dismiss,
            },
        );
        prev.filter(|entry| entry.owner != owner)
    };
    if let Some(prev) = previous {
        (prev.dismiss)(window, cx);
    }
}

/// Synchronizes a transient popup's open state during `render`, deferring dismissal of any
/// superseded popup so render never mutates unrelated entities synchronously.
pub(crate) fn sync_active_transient_popup(
    owner: ElementId,
    is_open: bool,
    dismiss: PopupDismissCallback,
    window: &mut Window,
    cx: &mut App,
) {
    let window_id = window.window_handle().window_id();
    if is_open {
        let previous = {
            let registry = ensure_registry(cx);
            let same_owner = registry
                .active_by_window
                .get(&window_id)
                .is_some_and(|entry| entry.owner == owner);
            if same_owner {
                if let Some(entry) = registry.active_by_window.get_mut(&window_id) {
                    entry.dismiss = dismiss;
                }
                None
            } else {
                let prev = registry.active_by_window.remove(&window_id);
                registry
                    .active_by_window
                    .insert(window_id, ActiveTransientPopup { owner, dismiss });
                prev
            }
        };
        if let Some(prev) = previous {
            window.defer(cx, move |window, cx| {
                (prev.dismiss)(window, cx);
            });
        }
    } else if cx.has_global::<TransientPopupRegistry>() {
        let registry = cx.global_mut::<TransientPopupRegistry>();
        if registry
            .active_by_window
            .get(&window_id)
            .is_some_and(|entry| entry.owner == owner)
        {
            registry.active_by_window.remove(&window_id);
        }
    }
}

/// Clears `owner` from the active transient popup registry if it is still the active owner for
/// `window`.
pub(crate) fn clear_active_transient_popup(owner: &ElementId, window: &Window, cx: &mut App) {
    if !cx.has_global::<TransientPopupRegistry>() {
        return;
    }
    let window_id = window.window_handle().window_id();
    let registry = cx.global_mut::<TransientPopupRegistry>();
    if registry
        .active_by_window
        .get(&window_id)
        .is_some_and(|entry| &entry.owner == owner)
    {
        registry.active_by_window.remove(&window_id);
    }
}
