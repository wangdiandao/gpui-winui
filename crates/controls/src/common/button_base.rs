//! The visual of `ButtonBase` templates.
//!
//! `Button`, `HyperlinkButton`, `RepeatButton`, and `ToggleButton` share one
//! template shape in microsoft-ui-xaml: a single `ContentPresenter` whose
//! `Background`, `BorderBrush`, and `Foreground` follow the visual state, with a
//! `BrushTransition` of 0:0:0.083 on the background. [`ButtonChrome`] resolves
//! that presenter for one frame.

use std::time::Duration;

use gpui::{App, ElementId, Entity, FocusHandle, Window};
use gpui_winui_core::{
    paint::{BackgroundSizing, Chrome},
    text::TextSpec,
    theme,
    visual_state::{CommonState, transition_color},
};
use gpui_winui_theme::{Brush, StyleKey, Thickness};

use crate::common::{
    pointer::{PointerState, keyboard_focused, pointer_state, retained_focus},
    presenter::Presenter,
    style::{StateKeys, StyleExt},
};

/// The `ContentPresenter.BackgroundTransition` duration of the button templates.
pub const BACKGROUND_TRANSITION: Duration = Duration::from_millis(83);

/// The resources a button template's visual states apply to its `ContentPresenter`.
#[derive(Clone, Copy, Debug)]
pub struct ButtonKeys {
    /// The control's `TargetType` (its default style).
    pub target_type: &'static str,
    /// An explicit `Style`, applied on top of the default style.
    pub style: Option<StyleKey>,
    /// `Background` per state.
    pub background: StateKeys,
    /// `BorderBrush` per state.
    pub border: StateKeys,
    /// `Foreground` per state.
    pub foreground: StateKeys,
    /// A `BackgroundSizing` the current state sets, overriding the style setter.
    pub background_sizing: Option<BackgroundSizing>,
}

/// A resolved button presenter plus the retained interaction state behind it.
pub struct ButtonChrome {
    /// The presenter to apply to the interactive element.
    pub presenter: Presenter,
    /// Hover and press tracking; wire it with [`crate::common::pointer::track_pointer`].
    pub pointer: Entity<PointerState>,
    /// The focus handle the element must track.
    pub focus: FocusHandle,
    /// The `CommonStates` state of this frame.
    pub state: CommonState,
}

impl ButtonChrome {
    /// Resolves the presenter of the element `id` for `keys`.
    pub fn resolve(
        id: &ElementId,
        keys: &ButtonKeys,
        disabled: bool,
        padding: Option<Thickness>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        Self::resolve_with_focus(id, keys, disabled, padding, None, window, cx)
    }

    /// [`Self::resolve`] with a caller-owned focus handle.
    pub fn resolve_with_focus(
        id: &ElementId,
        keys: &ButtonKeys,
        disabled: bool,
        padding: Option<Thickness>,
        focus: Option<FocusHandle>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let theme = theme(cx).clone();
        let style = theme.control_style(keys.target_type, keys.style);
        let pointer = pointer_state((id.clone(), "pointer"), window, cx);
        let focus = match focus {
            Some(focus) => focus,
            None => retained_focus((id.clone(), "focus"), window, cx),
        };
        let state = pointer.read(cx).common_state(disabled);

        let background = match keys.background.brush(&theme, state) {
            Brush::Solid(target) => Brush::Solid(transition_color(
                (id.clone(), "background"),
                target,
                BACKGROUND_TRANSITION,
                window,
                cx,
            )),
            brush => brush,
        };
        let presenter = Presenter {
            chrome: Chrome {
                background,
                background_sizing: keys
                    .background_sizing
                    .unwrap_or_else(|| style.background_sizing()),
                border_brush: keys.border.brush(&theme, state),
                border_thickness: style.thickness("BorderThickness").unwrap_or_default(),
                corner_radius: style.corner_radius("CornerRadius").unwrap_or_default(),
            },
            padding: padding
                .or_else(|| style.thickness("Padding"))
                .unwrap_or_default(),
            foreground: keys.foreground.color(&theme, state),
            text: TextSpec::control(&theme),
            focus_visual: keyboard_focused(&focus, window).then(|| {
                style
                    .thickness("FocusVisualMargin")
                    .unwrap_or(Thickness::uniform(-3.0))
            }),
        };
        Self {
            presenter,
            pointer,
            focus,
            state,
        }
    }
}
