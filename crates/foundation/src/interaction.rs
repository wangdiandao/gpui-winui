use std::{cell::Cell, collections::HashMap};

use gpui::{App, ElementId, Entity, EntityId, EventEmitter, WeakEntity, Window, WindowId};

/// Three-state checkbox value owned by GPUI WinUI.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CheckboxState {
    /// Checkbox is unchecked (default).
    #[default]
    Unchecked,
    /// Checkbox is checked.
    Checked,
    /// Checkbox is in an indeterminate / mixed state.
    Indeterminate,
}

impl CheckboxState {
    /// Converts this state to `gpui_base::CheckboxState`.
    pub const fn to_base(self) -> gpui_base::CheckboxState {
        match self {
            Self::Unchecked => gpui_base::CheckboxState::Unchecked,
            Self::Checked => gpui_base::CheckboxState::Checked,
            Self::Indeterminate => gpui_base::CheckboxState::Indeterminate,
        }
    }

    /// Converts from `gpui_base::CheckboxState`.
    pub const fn from_base(state: gpui_base::CheckboxState) -> Self {
        match state {
            gpui_base::CheckboxState::Unchecked => Self::Unchecked,
            gpui_base::CheckboxState::Checked => Self::Checked,
            gpui_base::CheckboxState::Indeterminate => Self::Indeterminate,
        }
    }

    /// Converts this state to `gpui::Toggled` for AccessKit / Windows UIA reporting.
    pub const fn to_toggled(self) -> gpui::Toggled {
        match self {
            Self::Unchecked => gpui::Toggled::False,
            Self::Checked => gpui::Toggled::True,
            Self::Indeterminate => gpui::Toggled::Mixed,
        }
    }
}

impl From<bool> for CheckboxState {
    fn from(checked: bool) -> Self {
        if checked {
            Self::Checked
        } else {
            Self::Unchecked
        }
    }
}

/// Logical placement of a WinUI `ToolTip` or `TeachingTip` relative to its anchor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TooltipPlacement {
    /// Above the target (default).
    #[default]
    Top,
    /// Below the target.
    Bottom,
    /// Leading inline edge (left in LTR, right in RTL).
    Start,
    /// Trailing inline edge (right in LTR, left in RTL).
    End,
}

impl TooltipPlacement {
    /// Maps this logical placement to a physical `gpui_base::Placement` for `direction`.
    pub const fn resolve(self, direction: gpui_winui_theme::Direction) -> gpui_base::Placement {
        match (self, direction) {
            (Self::Top, _) => gpui_base::Placement::Top,
            (Self::Bottom, _) => gpui_base::Placement::Bottom,
            (Self::Start, gpui_winui_theme::Direction::Ltr)
            | (Self::End, gpui_winui_theme::Direction::Rtl) => gpui_base::Placement::Left,
            (Self::End, gpui_winui_theme::Direction::Ltr)
            | (Self::Start, gpui_winui_theme::Direction::Rtl) => gpui_base::Placement::Right,
        }
    }
}

/// Snapshot of a WinUI control's current visual interaction state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct InteractionState {
    /// Whether the pointer is hovering over the control.
    pub hovered: bool,
    /// Whether the control is actively pressed (pointer or keyboard).
    pub pressed: bool,
    /// Whether the control holds visible keyboard focus (never set on mouse click).
    pub focused: bool,
    /// Whether the control is disabled.
    pub disabled: bool,
    /// Whether the control is actively being dragged.
    pub dragged: bool,
}

impl InteractionState {
    /// Returns `true` when hover styling should render (`hovered && !disabled`).
    pub const fn is_hovered(self) -> bool {
        self.hovered && !self.disabled
    }

    /// Returns `true` when pressed styling should render (`pressed && !disabled`).
    pub const fn is_pressed(self) -> bool {
        self.pressed && !self.disabled
    }

    /// Returns `true` when the two-layer WinUI keyboard focus visual should paint.
    pub const fn is_focus_visible(self) -> bool {
        self.focused && !self.disabled
    }
}

/// Passive observer for interactive WinUI controls backed by a caller-owned GPUI entity.
#[derive(Default)]
pub struct InteractionSource {
    windows: HashMap<WindowId, HashMap<ElementId, (EntityId, InteractionState)>>,
}

/// One deferred state change emitted by [`InteractionSource`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct InteractionUpdate {
    /// Window containing the observed control.
    pub window: WindowId,
    /// Element identifier of the observed control within [`Self::window`].
    pub id: ElementId,
    /// `None` means the control was detached from this source.
    pub state: Option<InteractionState>,
}

impl EventEmitter<InteractionUpdate> for InteractionSource {}

impl InteractionSource {
    /// Creates an empty source for use inside `cx.new(|_| InteractionSource::new())`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Reads the latest recorded [`InteractionState`] for `id` in `window`.
    pub fn state(&self, window: WindowId, id: &ElementId) -> Option<InteractionState> {
        self.windows.get(&window)?.get(id).map(|(_, state)| *state)
    }

    /// Binds a control's render cycle to `source`, returning a lightweight [`InteractionTracker`].
    pub fn track(
        source: &Entity<Self>,
        id: &ElementId,
        window: &mut Window,
        cx: &mut App,
    ) -> InteractionTracker {
        let window_id = window.window_handle().window_id();
        let source_id = source.entity_id();
        let attachment = window.with_id((id.clone(), "winui-interaction-source"), |window| {
            window.use_keyed_state(("source", source_id), cx, |_, cx| {
                cx.on_release(|this: &mut Attachment, cx| {
                    let source = this.source.clone();
                    let window = this.window;
                    let id = this.id.clone();
                    let owner = this.owner;
                    cx.defer(move |cx| {
                        source
                            .update(cx, |source, cx| {
                                if source.detach(window, &id, owner) {
                                    cx.emit(InteractionUpdate {
                                        window,
                                        id,
                                        state: None,
                                    });
                                    cx.notify();
                                }
                            })
                            .ok();
                    });
                })
                .detach();
                Attachment {
                    source: source.downgrade(),
                    window: window_id,
                    id: id.clone(),
                    owner: cx.entity_id(),
                    last: Cell::new(None),
                }
            })
        });
        InteractionTracker(attachment.downgrade())
    }

    fn detach(&mut self, window: WindowId, id: &ElementId, owner: EntityId) -> bool {
        let Some(controls) = self.windows.get_mut(&window) else {
            return false;
        };
        if controls
            .get(id)
            .is_none_or(|(current, _)| *current != owner)
        {
            return false;
        }
        controls.remove(id);
        if controls.is_empty() {
            self.windows.remove(&window);
        }
        true
    }
}

struct Attachment {
    source: WeakEntity<InteractionSource>,
    window: WindowId,
    id: ElementId,
    owner: EntityId,
    last: Cell<Option<InteractionState>>,
}

/// Control-side handle bound to an [`InteractionSource`].
#[derive(Clone)]
pub struct InteractionTracker(WeakEntity<Attachment>);

impl InteractionTracker {
    /// Records one changed [`InteractionState`] snapshot, delivering updates via `cx.defer`.
    pub fn record(&self, state: InteractionState, cx: &mut App) {
        let Some(attachment) = self.0.upgrade() else {
            return;
        };
        if attachment.read(cx).last.replace(Some(state)) == Some(state) {
            return;
        }
        let attachment = self.0.clone();
        cx.defer(move |cx| {
            let Some(attachment) = attachment.upgrade() else {
                return;
            };
            let attachment = attachment.read(cx);
            let source = attachment.source.clone();
            let window = attachment.window;
            let id = attachment.id.clone();
            let owner = attachment.owner;
            source
                .update(cx, |source, cx| {
                    source
                        .windows
                        .entry(window)
                        .or_default()
                        .insert(id.clone(), (owner, state));
                    cx.emit(InteractionUpdate {
                        window,
                        id,
                        state: Some(state),
                    });
                    cx.notify();
                })
                .ok();
        });
    }
}
