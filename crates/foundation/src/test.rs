//! Headless UI integration testing helpers for GPUI WinUI components and applications.
//!
//! Enable the `test-support` feature under `[dev-dependencies]` so production builds carry
//! zero observation overhead.

use std::future::Future;
use std::time::Duration;

use gpui::{
    AnyWindowHandle, App, AppContext as _, Corners, Edges, ElementId, InputEvent, KeyDownEvent,
    KeyUpEvent, Keystroke, Modifiers, ModifiersChangedEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, Point, Quad, Role, ScrollDelta, ScrollEvent,
    TestAppContext, Window, point,
};
use gpui_base::test_support as observation;

pub use gpui_base::TestSupportExt;
pub use gpui_base::test_support::{ElementSnapshot, TextSnapshot};

/// Returns painted quads from the last frame, merging split slices with identical bounds and paint properties.
pub fn painted_quads(window: &Window) -> Vec<Quad> {
    let mut merged: Vec<Quad> = Vec::new();
    for quad in window.painted_quads() {
        if let Some(last) = merged.last_mut()
            && last.bounds == quad.bounds
            && last.background == quad.background
            && last.border_color == quad.border_color
            && last.border_style == quad.border_style
        {
            if last.corner_radii == Corners::default() {
                last.corner_radii = quad.corner_radii;
            }
            if last.border_widths == Edges::default() {
                last.border_widths = quad.border_widths;
            }
            last.content_mask.bounds = last.content_mask.bounds.union(&quad.content_mask.bounds);
            continue;
        }
        merged.push(quad);
    }
    merged
}

/// Configuration for [`TestWindowExt::click_with_options`].
#[derive(Clone, Copy, Debug)]
pub struct ClickOptions {
    offset: Option<Point<Pixels>>,
    button: MouseButton,
    count: usize,
    modifiers: Modifiers,
}

impl Default for ClickOptions {
    fn default() -> Self {
        Self {
            offset: None,
            button: MouseButton::Left,
            count: 1,
            modifiers: Modifiers::default(),
        }
    }
}

impl ClickOptions {
    /// Creates options for a single centered left click without modifiers.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets an offset relative to the target's top-left corner.
    pub fn with_offset(mut self, offset: Point<Pixels>) -> Self {
        self.offset = Some(offset);
        self
    }

    /// Sets the mouse button used for the click.
    pub fn with_button(mut self, button: MouseButton) -> Self {
        self.button = button;
        self
    }

    /// Sets the click count (must be positive).
    pub fn with_count(mut self, count: usize) -> Self {
        assert!(count > 0, "click count must be positive");
        self.count = count;
        self
    }

    /// Sets temporary keyboard modifiers applied for the duration of the click.
    pub fn with_modifiers(mut self, modifiers: Modifiers) -> Self {
        self.modifiers = modifiers;
        self
    }
}

/// High-level query and native input dispatch operations on a GPUI [`Window`].
pub trait TestWindowExt {
    /// Returns the uniquely matching observed element from the last frame; panics if absent or ambiguous.
    fn find(&self, id: impl Into<ElementId>) -> ElementSnapshot;
    /// Returns the uniquely matching observed element if present, or `None`.
    fn try_find(&self, id: impl Into<ElementId>) -> Option<ElementSnapshot>;
    /// Returns all observed matches for `id` ordered by `(y, x)`.
    fn find_all(&self, id: impl Into<ElementId>) -> Vec<ElementSnapshot>;
    /// Narrows subsequent queries and interactions to a GPUI [`ElementId`] subtree.
    fn within(&mut self, id: impl Into<ElementId>) -> ScopedWindow<'_>;
    /// Refreshes and draws one frame so snapshots reflect updated state.
    fn render_frame(&mut self, cx: &mut App);
    /// Moves pointer to the center of `id` and dispatches a left click.
    fn click(&mut self, id: impl Into<ElementId>, cx: &mut App);
    /// Clicks at a local pixel offset relative to `id`'s top-left corner.
    fn click_at(&mut self, id: impl Into<ElementId>, offset: Point<Pixels>, cx: &mut App);
    /// Dispatches a click with custom [`ClickOptions`].
    fn click_with_options(&mut self, id: impl Into<ElementId>, options: ClickOptions, cx: &mut App);
    /// Dispatches a centered right click on `id`.
    fn right_click(&mut self, id: impl Into<ElementId>, cx: &mut App);
    /// Dispatches a centered left double-click on `id`.
    fn double_click(&mut self, id: impl Into<ElementId>, cx: &mut App);
    /// Moves the pointer to the center of `id` without pressing a mouse button.
    fn hover(&mut self, id: impl Into<ElementId>, cx: &mut App);
    /// Moves the pointer to `id` and dispatches a scroll wheel event.
    fn scroll(&mut self, id: impl Into<ElementId>, delta: ScrollDelta, cx: &mut App);
    /// Drags with the left button between two window-local coordinates.
    fn drag(&mut self, from: Point<Pixels>, to: Point<Pixels>, cx: &mut App);
    /// Drags from the center of `from` to the center of `to`.
    fn drag_to(&mut self, from: impl Into<ElementId>, to: impl Into<ElementId>, cx: &mut App);
    /// Dispatches key-down and key-up for a GPUI keystroke string (`"enter"`, `"tab"`, `"escape"`, etc.).
    fn press(&mut self, key: &str, cx: &mut App);
    /// Types Unicode text character-by-character into the currently focused element.
    fn input(&mut self, text: &str, cx: &mut App);
}

/// Accessibility-oriented observation queries over a [`Window`] or [`ScopedWindow`].
pub trait TestQueryExt {
    /// Returns all observed elements in the current scope ordered by `(y, x, path)`.
    fn elements(&self) -> Vec<ElementSnapshot>;
    /// Returns observed text runs painted in the current scope during the last frame.
    fn texts(&self) -> Vec<TextSnapshot>;
    /// Returns the uniquely matching element with exact accessibility label `label`.
    fn find_by_label(&self, label: &str) -> ElementSnapshot;
    /// Returns the uniquely matching element with exact accessibility label `label`, or `None`.
    fn try_find_by_label(&self, label: &str) -> Option<ElementSnapshot>;
    /// Returns all elements with exact accessibility label `label`.
    fn find_all_by_label(&self, label: &str) -> Vec<ElementSnapshot>;
    /// Returns all elements with native AccessKit [`Role`] `role`.
    fn find_all_by_role(&self, role: Role) -> Vec<ElementSnapshot>;
}

/// A borrowed GPUI [`ElementId`] scope returned by [`TestWindowExt::within`].
pub struct ScopedWindow<'a> {
    window: &'a mut Window,
    scope: Vec<ElementId>,
}

impl ScopedWindow<'_> {
    /// Returns the uniquely matching observed descendant in this scope.
    pub fn find(&self, id: impl Into<ElementId>) -> ElementSnapshot {
        require(self.window, &self.scope, &id.into())
    }

    /// Returns the uniquely matching observed descendant in this scope, if present.
    pub fn try_find(&self, id: impl Into<ElementId>) -> Option<ElementSnapshot> {
        observation::find(self.window, &self.scope, &id.into())
    }

    /// Returns all observed descendants matching `id` in this scope.
    pub fn find_all(&self, id: impl Into<ElementId>) -> Vec<ElementSnapshot> {
        observation::find_all(self.window, &self.scope, &id.into())
    }

    /// Narrows further to a nested [`ElementId`] scope.
    pub fn within(&mut self, id: impl Into<ElementId>) -> ScopedWindow<'_> {
        let scope = observation::scope(self.window, &self.scope, &id.into());
        ScopedWindow {
            window: self.window,
            scope,
        }
    }

    /// Clicks a descendant in this scope.
    pub fn click(&mut self, id: impl Into<ElementId>, cx: &mut App) {
        click_target(self.window, &self.scope, id.into(), ClickOptions::new(), cx);
    }

    /// Moves the pointer to a descendant in this scope.
    pub fn hover(&mut self, id: impl Into<ElementId>, cx: &mut App) {
        hover_target(self.window, &self.scope, id.into(), cx);
    }

    /// Dispatches a keystroke to focus inside this scope.
    pub fn press(&mut self, key: &str, cx: &mut App) {
        let key = Keystroke::parse_with_os(key, cx.platform_info().os)
            .unwrap_or_else(|error| panic!("invalid test keystroke: {error}"));
        self.window.render_frame(cx);
        require_scope_focus(self.window, &self.scope);
        press_key(self.window, key, cx);
        self.window.render_frame(cx);
    }

    /// Types text into focus inside this scope.
    pub fn input(&mut self, text: &str, cx: &mut App) {
        input_text(self.window, text, Some(&self.scope), cx);
    }
}

fn require(window: &Window, scope: &[ElementId], id: &ElementId) -> ElementSnapshot {
    observation::find(window, scope, id).unwrap_or_else(|| {
        panic!(
            "missing ElementId {id:?} in scope {scope:?}. Registered paths: {}",
            observation::registered_paths(window)
        )
    })
}

fn target_position(
    window: &Window,
    scope: &[ElementId],
    id: &ElementId,
    offset: Option<Point<Pixels>>,
) -> Point<Pixels> {
    let target = require(window, scope, id);
    assert!(
        target.visible(),
        "ElementId {id:?} is not visible (path {:?})",
        target.path()
    );
    if let Some(offset) = offset {
        target.bounds().origin + offset
    } else {
        target.bounds().center()
    }
}

fn move_pointer(
    window: &mut Window,
    position: Point<Pixels>,
    pressed_button: Option<MouseButton>,
    modifiers: Modifiers,
    cx: &mut App,
) {
    window.dispatch_event(
        MouseMoveEvent {
            position,
            pressed_button,
            modifiers,
        }
        .to_platform_input(),
        cx,
    );
    window.render_frame(cx);
}

fn mouse_down(
    window: &mut Window,
    position: Point<Pixels>,
    button: MouseButton,
    click_count: usize,
    modifiers: Modifiers,
    cx: &mut App,
) {
    window.dispatch_event(
        MouseDownEvent {
            button,
            position,
            modifiers,
            click_count,
            first_mouse: false,
        }
        .to_platform_input(),
        cx,
    );
    window.render_frame(cx);
}

fn mouse_up(
    window: &mut Window,
    position: Point<Pixels>,
    button: MouseButton,
    click_count: usize,
    modifiers: Modifiers,
    cx: &mut App,
) {
    window.dispatch_event(
        MouseUpEvent {
            button,
            position,
            modifiers,
            click_count,
        }
        .to_platform_input(),
        cx,
    );
    window.render_frame(cx);
}

fn change_modifiers(window: &mut Window, modifiers: Modifiers, cx: &mut App) {
    if window.modifiers() != modifiers {
        window.dispatch_event(
            ModifiersChangedEvent {
                modifiers,
                capslock: window.capslock(),
            }
            .to_platform_input(),
            cx,
        );
        window.render_frame(cx);
    }
}

fn click_target(
    window: &mut Window,
    scope: &[ElementId],
    id: ElementId,
    options: ClickOptions,
    cx: &mut App,
) {
    window.render_frame(cx);
    let previous = window.modifiers();
    change_modifiers(window, options.modifiers, cx);
    let modifiers = window.modifiers();
    let position = target_position(window, scope, &id, options.offset);
    move_pointer(window, position, None, modifiers, cx);
    for click_count in 1..=options.count {
        mouse_down(window, position, options.button, click_count, modifiers, cx);
        mouse_up(window, position, options.button, click_count, modifiers, cx);
    }
    change_modifiers(window, previous, cx);
}

fn hover_target(window: &mut Window, scope: &[ElementId], id: ElementId, cx: &mut App) {
    window.render_frame(cx);
    let position = target_position(window, scope, &id, None);
    move_pointer(window, position, None, window.modifiers(), cx);
}

fn scroll_target(
    window: &mut Window,
    scope: &[ElementId],
    id: ElementId,
    delta: ScrollDelta,
    cx: &mut App,
) {
    window.render_frame(cx);
    let position = target_position(window, scope, &id, None);
    move_pointer(window, position, None, window.modifiers(), cx);
    window.dispatch_event(
        ScrollEvent {
            position,
            delta,
            modifiers: window.modifiers(),
            ..Default::default()
        }
        .to_platform_input(),
        cx,
    );
    window.render_frame(cx);
}

fn require_scope_focus(window: &Window, scope: &[ElementId]) {
    assert!(
        observation::has_observed_focus(window, scope),
        "no observed keyboard focus inside scope {scope:?}"
    );
}

fn press_key(window: &mut Window, key: Keystroke, cx: &mut App) {
    let key = if matches!(key.key.as_str(), "enter" | "tab") {
        window.dispatch_event(
            KeyDownEvent {
                keystroke: key.clone(),
                is_held: false,
                prefer_character_input: false,
            }
            .to_platform_input(),
            cx,
        );
        key
    } else {
        let key = key.with_simulated_ime();
        window.dispatch_keystroke(key.clone(), cx);
        key
    };
    window.dispatch_event(KeyUpEvent { keystroke: key }.to_platform_input(), cx);
}

fn input_text(window: &mut Window, text: &str, scope: Option<&[ElementId]>, cx: &mut App) {
    window.render_frame(cx);
    for character in text.chars() {
        if let Some(scope) = scope {
            require_scope_focus(window, scope);
        }
        let text = character.to_string();
        let mut key = Keystroke::parse_with_os(&text, cx.platform_info().os)
            .expect("Unicode character is a valid GPUI keystroke");
        key.key_char = Some(text);
        window.dispatch_keystroke(key, cx);
        window.render_frame(cx);
    }
}

impl TestWindowExt for Window {
    fn find(&self, id: impl Into<ElementId>) -> ElementSnapshot {
        require(self, &[], &id.into())
    }

    fn try_find(&self, id: impl Into<ElementId>) -> Option<ElementSnapshot> {
        observation::find(self, &[], &id.into())
    }

    fn find_all(&self, id: impl Into<ElementId>) -> Vec<ElementSnapshot> {
        observation::find_all(self, &[], &id.into())
    }

    fn within(&mut self, id: impl Into<ElementId>) -> ScopedWindow<'_> {
        let scope = observation::scope(self, &[], &id.into());
        ScopedWindow {
            window: self,
            scope,
        }
    }

    fn render_frame(&mut self, cx: &mut App) {
        self.refresh();
        self.draw(cx).clear(cx);
    }

    fn click(&mut self, id: impl Into<ElementId>, cx: &mut App) {
        click_target(self, &[], id.into(), ClickOptions::new(), cx);
    }

    fn click_at(&mut self, id: impl Into<ElementId>, offset: Point<Pixels>, cx: &mut App) {
        click_target(
            self,
            &[],
            id.into(),
            ClickOptions::new().with_offset(offset),
            cx,
        );
    }

    fn click_with_options(
        &mut self,
        id: impl Into<ElementId>,
        options: ClickOptions,
        cx: &mut App,
    ) {
        click_target(self, &[], id.into(), options, cx);
    }

    fn right_click(&mut self, id: impl Into<ElementId>, cx: &mut App) {
        click_target(
            self,
            &[],
            id.into(),
            ClickOptions::new().with_button(MouseButton::Right),
            cx,
        );
    }

    fn double_click(&mut self, id: impl Into<ElementId>, cx: &mut App) {
        click_target(self, &[], id.into(), ClickOptions::new().with_count(2), cx);
    }

    fn hover(&mut self, id: impl Into<ElementId>, cx: &mut App) {
        hover_target(self, &[], id.into(), cx);
    }

    fn scroll(&mut self, id: impl Into<ElementId>, delta: ScrollDelta, cx: &mut App) {
        scroll_target(self, &[], id.into(), delta, cx);
    }

    fn drag(&mut self, from: Point<Pixels>, to: Point<Pixels>, cx: &mut App) {
        self.render_frame(cx);
        let modifiers = self.modifiers();
        move_pointer(self, from, None, modifiers, cx);
        mouse_down(self, from, MouseButton::Left, 1, modifiers, cx);
        for step in 1..=8 {
            let fraction = step as f32 / 8.0;
            move_pointer(
                self,
                point(
                    from.x + (to.x - from.x) * fraction,
                    from.y + (to.y - from.y) * fraction,
                ),
                Some(MouseButton::Left),
                modifiers,
                cx,
            );
        }
        mouse_up(self, to, MouseButton::Left, 1, modifiers, cx);
    }

    fn drag_to(&mut self, from: impl Into<ElementId>, to: impl Into<ElementId>, cx: &mut App) {
        self.render_frame(cx);
        let from = target_position(self, &[], &from.into(), None);
        let to = target_position(self, &[], &to.into(), None);
        self.drag(from, to, cx);
    }

    fn press(&mut self, key: &str, cx: &mut App) {
        let key = Keystroke::parse_with_os(key, cx.platform_info().os)
            .unwrap_or_else(|error| panic!("invalid test keystroke: {error}"));
        self.render_frame(cx);
        press_key(self, key, cx);
        self.render_frame(cx);
    }

    fn input(&mut self, text: &str, cx: &mut App) {
        input_text(self, text, None, cx);
    }
}

fn collect_elements(window: &Window, scope: &[ElementId]) -> Vec<ElementSnapshot> {
    let mut items: Vec<_> = observation::snapshots(window)
        .into_iter()
        .filter(|item| item.path().len() > scope.len() && item.path().starts_with(scope))
        .collect();
    items.sort_by(|a, b| {
        (a.bounds().origin.y, a.bounds().origin.x)
            .cmp(&(b.bounds().origin.y, b.bounds().origin.x))
            .then_with(|| format!("{:?}", a.path()).cmp(&format!("{:?}", b.path())))
    });
    items
}

fn collect_texts(window: &Window, scope: &[ElementId]) -> Vec<TextSnapshot> {
    observation::texts(window)
        .into_iter()
        .filter(|item| scope.is_empty() || item.path().starts_with(scope))
        .collect()
}

fn find_all_by_label_in(window: &Window, scope: &[ElementId], label: &str) -> Vec<ElementSnapshot> {
    collect_elements(window, scope)
        .into_iter()
        .filter(|item| item.label() == Some(label))
        .collect()
}

fn try_find_by_label_in(
    window: &Window,
    scope: &[ElementId],
    label: &str,
) -> Option<ElementSnapshot> {
    let mut matches = find_all_by_label_in(window, scope, label);
    assert!(
        matches.len() <= 1,
        "ambiguous accessibility label {label:?} in scope {scope:?}"
    );
    matches.pop()
}

fn find_by_label_in(window: &Window, scope: &[ElementId], label: &str) -> ElementSnapshot {
    try_find_by_label_in(window, scope, label).unwrap_or_else(|| {
        panic!(
            "missing accessibility label {label:?} in scope {scope:?}. Registered paths: {}",
            observation::registered_paths(window)
        )
    })
}

impl TestQueryExt for Window {
    fn elements(&self) -> Vec<ElementSnapshot> {
        collect_elements(self, &[])
    }

    fn texts(&self) -> Vec<TextSnapshot> {
        collect_texts(self, &[])
    }

    fn find_by_label(&self, label: &str) -> ElementSnapshot {
        find_by_label_in(self, &[], label)
    }

    fn try_find_by_label(&self, label: &str) -> Option<ElementSnapshot> {
        try_find_by_label_in(self, &[], label)
    }

    fn find_all_by_label(&self, label: &str) -> Vec<ElementSnapshot> {
        find_all_by_label_in(self, &[], label)
    }

    fn find_all_by_role(&self, role: Role) -> Vec<ElementSnapshot> {
        collect_elements(self, &[])
            .into_iter()
            .filter(|item| item.role() == Some(role))
            .collect()
    }
}

impl TestQueryExt for ScopedWindow<'_> {
    fn elements(&self) -> Vec<ElementSnapshot> {
        collect_elements(self.window, &self.scope)
    }

    fn texts(&self) -> Vec<TextSnapshot> {
        collect_texts(self.window, &self.scope)
    }

    fn find_by_label(&self, label: &str) -> ElementSnapshot {
        find_by_label_in(self.window, &self.scope, label)
    }

    fn try_find_by_label(&self, label: &str) -> Option<ElementSnapshot> {
        try_find_by_label_in(self.window, &self.scope, label)
    }

    fn find_all_by_label(&self, label: &str) -> Vec<ElementSnapshot> {
        find_all_by_label_in(self.window, &self.scope, label)
    }

    fn find_all_by_role(&self, role: Role) -> Vec<ElementSnapshot> {
        collect_elements(self.window, &self.scope)
            .into_iter()
            .filter(|item| item.role() == Some(role))
            .collect()
    }
}

/// Executor-aware asynchronous waiting helpers on [`TestAppContext`].
pub trait TestAppContextExt {
    /// Repeatedly renders frames on the GPUI test clock until `predicate` returns `true` or `timeout` elapses.
    fn wait_for(
        &mut self,
        window: AnyWindowHandle,
        timeout: Duration,
        predicate: impl FnMut(&mut Window, &mut App) -> bool,
    ) -> impl Future<Output = ()>;
}

impl TestAppContextExt for TestAppContext {
    async fn wait_for(
        &mut self,
        handle: AnyWindowHandle,
        timeout: Duration,
        mut predicate: impl FnMut(&mut Window, &mut App) -> bool,
    ) {
        let mut elapsed = Duration::ZERO;
        loop {
            let (ready, paths) = self
                .update_window(handle, |_, window, cx| {
                    window.render_frame(cx);
                    let ready = predicate(window, cx);
                    let paths = if !ready && elapsed >= timeout {
                        observation::registered_paths(window)
                    } else {
                        String::new()
                    };
                    (ready, paths)
                })
                .expect("test window closed while waiting");
            if ready {
                return;
            }
            assert!(
                elapsed < timeout,
                "UI condition timed out after {timeout:?}. Registered paths: {paths}"
            );
            let interval = Duration::from_millis(10).min(timeout - elapsed);
            self.executor().timer(interval).await;
            elapsed += interval;
        }
    }
}
