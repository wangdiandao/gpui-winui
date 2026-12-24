//! `SplitButton` and `ToggleSplitButton`.
//!
//! Port of `SplitButtonStyle` in `controls/dev/SplitButton/SplitButton.xaml`
//! and the behavior in `controls/dev/SplitButton/SplitButton.cpp` and
//! `ToggleSplitButton.cpp` (microsoft-ui-xaml `winui3/release/2.5.4-experimental`).
//!
//! The template lays out a primary part, a 1 px divider column, and a
//! secondary part of `SplitButtonSecondaryButtonSize`. Backgrounds sit in
//! `PrimaryBackgroundGrid` (spanning the primary part and the divider) and
//! `SecondaryBackgroundGrid`; the borders are `PrimaryButtonBorder`
//! (`BorderThickness="1,1,0,1" CornerRadius="4,0,0,4"`) and
//! `SecondaryButtonBorder` (`BorderThickness="0,1,1,1" CornerRadius="0,4,4,0"`).
//! The control is one tab stop: Space and Enter click the primary part on key
//! up (showing `TouchPressed` while down), and Alt+Down and F4 open the flyout,
//! which `OpenFlyout` always shows at `BottomEdgeAlignedLeft`.

use std::rc::Rc;

use gpui::{
    AccessibleAction, App, Bounds, ElementId, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled,
    Toggled, Window, canvas, div, point, px, size,
};
use gpui_base::TestSupportExt;
use gpui_winui_core::{
    focus::paint_focus_visual,
    paint::{BackgroundSizing, hsla, paint_background, paint_border},
    text::TextSpec,
    theme,
};
use gpui_winui_theme::{CornerRadius, ResourceKey, Theme, Thickness, keys, styles};

use super::accessible_name;
use crate::{
    common::{
        animated_visual::{icon, state_name},
        animated_visuals::CHEVRON_DOWN_SMALL,
        overlay::{FlyoutHandle, FlyoutPlacementMode},
        pointer::{flyout_actions, keyboard_focused, pointer_state, retained_focus, track_pointer},
        presenter::Content,
        style::StyleExt,
    },
    dialogs_flyouts::ButtonFlyout,
};

/// `PrimaryButtonBorder`/`SecondaryButtonBorder` literal `CornerRadius` (4).
const BORDER_RADIUS: f32 = 4.0;
/// `PrimaryButtonBorder`/`SecondaryButtonBorder` literal `BorderThickness` (1).
const BORDER_WIDTH: f32 = 1.0;
/// The `Separator` column `Width="1"`.
const DIVIDER_WIDTH: f32 = 1.0;
/// The secondary button's `AnimatedIcon` `Width`/`Height`.
const CHEVRON_SIZE: f32 = 12.0;
/// The secondary button's `Padding="0,0,12,0"`.
const CHEVRON_PADDING: f32 = 12.0;

/// The `CommonStates` of `SplitButton` (`SplitButton::UpdateVisualStates`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SplitButtonState {
    /// `Normal`.
    Normal,
    /// `PrimaryPointerOver`.
    PrimaryPointerOver,
    /// `PrimaryPressed`.
    PrimaryPressed,
    /// `SecondaryPointerOver`.
    SecondaryPointerOver,
    /// `SecondaryPressed`.
    SecondaryPressed,
    /// `FlyoutOpen`.
    FlyoutOpen,
    /// `TouchPressed` (also shown while Space or Enter is down).
    TouchPressed,
    /// `Disabled`.
    Disabled,
    /// `Checked`.
    Checked,
    /// `CheckedPrimaryPointerOver`.
    CheckedPrimaryPointerOver,
    /// `CheckedPrimaryPressed`.
    CheckedPrimaryPressed,
    /// `CheckedSecondaryPointerOver`.
    CheckedSecondaryPointerOver,
    /// `CheckedSecondaryPressed`.
    CheckedSecondaryPressed,
    /// `CheckedFlyoutOpen`.
    CheckedFlyoutOpen,
    /// `CheckedTouchPressed`.
    CheckedTouchPressed,
}

/// Inputs of `SplitButton::UpdateVisualStates`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct SplitButtonFlags {
    /// `IsEnabled` is false.
    disabled: bool,
    /// The flyout is open.
    flyout_open: bool,
    /// `IsChecked` (toggle split buttons only).
    checked: bool,
    /// Space or Enter is held.
    key_down: bool,
    /// The primary part is pressed / under the pointer.
    primary_pressed: bool,
    /// The pointer is over the primary part.
    primary_over: bool,
    /// The secondary part is pressed.
    secondary_pressed: bool,
    /// The pointer is over the secondary part.
    secondary_over: bool,
}

impl SplitButtonState {
    /// The state `UpdateVisualStates` chooses.
    fn from_flags(f: SplitButtonFlags) -> Self {
        use SplitButtonState::*;
        if f.disabled {
            Disabled
        } else if f.flyout_open {
            if f.checked {
                CheckedFlyoutOpen
            } else {
                FlyoutOpen
            }
        } else if f.checked {
            if f.key_down {
                CheckedTouchPressed
            } else if f.primary_pressed {
                CheckedPrimaryPressed
            } else if f.primary_over {
                CheckedPrimaryPointerOver
            } else if f.secondary_pressed {
                CheckedSecondaryPressed
            } else if f.secondary_over {
                CheckedSecondaryPointerOver
            } else {
                Checked
            }
        } else if f.key_down {
            TouchPressed
        } else if f.primary_pressed {
            PrimaryPressed
        } else if f.primary_over {
            PrimaryPointerOver
        } else if f.secondary_pressed {
            SecondaryPressed
        } else if f.secondary_over {
            SecondaryPointerOver
        } else {
            Normal
        }
    }
}

/// The resources one visual state sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SplitButtonKeys {
    /// `PrimaryBackgroundGrid.Background`.
    primary_background: ResourceKey,
    /// `SecondaryBackgroundGrid.Background`.
    secondary_background: ResourceKey,
    /// `PrimaryButtonBorder.BorderBrush`.
    primary_border: ResourceKey,
    /// `SecondaryButtonBorder.BorderBrush`.
    secondary_border: ResourceKey,
    /// `PrimaryButton.Foreground`.
    primary_foreground: ResourceKey,
    /// `SecondaryButton.Foreground`.
    secondary_foreground: ResourceKey,
    /// `DividerBackgroundGrid.Background`.
    divider: ResourceKey,
}

impl SplitButtonState {
    /// The template's setters for this state over the style's defaults.
    fn keys(self) -> SplitButtonKeys {
        use SplitButtonState::*;
        use keys::*;
        let mut k = SplitButtonKeys {
            primary_background: SPLIT_BUTTON_BACKGROUND,
            secondary_background: SPLIT_BUTTON_BACKGROUND,
            primary_border: SPLIT_BUTTON_BORDER_BRUSH,
            secondary_border: SPLIT_BUTTON_BORDER_BRUSH,
            primary_foreground: SPLIT_BUTTON_FOREGROUND,
            secondary_foreground: SPLIT_BUTTON_FOREGROUND_SECONDARY,
            divider: SPLIT_BUTTON_BORDER_BRUSH_DIVIDER,
        };
        let pressed_all = |k: &mut SplitButtonKeys| {
            k.primary_background = SPLIT_BUTTON_BACKGROUND_PRESSED;
            k.secondary_background = SPLIT_BUTTON_BACKGROUND_PRESSED;
            k.primary_border = SPLIT_BUTTON_BORDER_BRUSH_PRESSED;
            k.secondary_border = SPLIT_BUTTON_BORDER_BRUSH_PRESSED;
            k.primary_foreground = SPLIT_BUTTON_FOREGROUND_PRESSED;
            k.secondary_foreground = SPLIT_BUTTON_FOREGROUND_SECONDARY_PRESSED;
        };
        let checked = |k: &mut SplitButtonKeys| {
            k.primary_background = SPLIT_BUTTON_BACKGROUND_CHECKED;
            k.secondary_background = SPLIT_BUTTON_BACKGROUND_CHECKED;
            k.primary_border = SPLIT_BUTTON_BORDER_BRUSH_CHECKED;
            k.secondary_border = SPLIT_BUTTON_BORDER_BRUSH_CHECKED;
            k.primary_foreground = SPLIT_BUTTON_FOREGROUND_CHECKED;
            k.secondary_foreground = SPLIT_BUTTON_FOREGROUND_CHECKED;
            k.divider = SPLIT_BUTTON_BORDER_BRUSH_CHECKED_DIVIDER;
        };
        match self {
            Normal => {}
            Disabled => {
                // The inner buttons' `Disabled` state paints their `RootGrid`.
                k.primary_background = SPLIT_BUTTON_BACKGROUND_DISABLED;
                k.secondary_background = SPLIT_BUTTON_BACKGROUND_DISABLED;
                k.primary_border = SPLIT_BUTTON_BORDER_BRUSH_DISABLED;
                k.secondary_border = SPLIT_BUTTON_BORDER_BRUSH_DISABLED;
                k.primary_foreground = SPLIT_BUTTON_FOREGROUND_DISABLED;
                k.secondary_foreground = SPLIT_BUTTON_FOREGROUND_DISABLED;
            }
            FlyoutOpen | TouchPressed => pressed_all(&mut k),
            PrimaryPointerOver => {
                k.primary_background = SPLIT_BUTTON_BACKGROUND_POINTER_OVER;
                k.primary_foreground = SPLIT_BUTTON_FOREGROUND_POINTER_OVER;
            }
            PrimaryPressed => {
                k.primary_background = SPLIT_BUTTON_BACKGROUND_PRESSED;
                k.primary_foreground = SPLIT_BUTTON_FOREGROUND_PRESSED;
                k.primary_border = SPLIT_BUTTON_BORDER_BRUSH_PRESSED;
            }
            SecondaryPointerOver => {
                k.secondary_background = SPLIT_BUTTON_BACKGROUND_POINTER_OVER;
                k.secondary_foreground = SPLIT_BUTTON_FOREGROUND_POINTER_OVER;
            }
            SecondaryPressed => {
                k.secondary_background = SPLIT_BUTTON_BACKGROUND_PRESSED;
                k.secondary_foreground = SPLIT_BUTTON_FOREGROUND_SECONDARY_PRESSED;
                k.secondary_border = SPLIT_BUTTON_BORDER_BRUSH_PRESSED;
            }
            Checked => checked(&mut k),
            CheckedFlyoutOpen | CheckedTouchPressed => {
                checked(&mut k);
                k.primary_background = SPLIT_BUTTON_BACKGROUND_CHECKED_PRESSED;
                k.secondary_background = SPLIT_BUTTON_BACKGROUND_CHECKED_PRESSED;
                k.primary_border = SPLIT_BUTTON_BORDER_BRUSH_CHECKED_PRESSED;
                k.secondary_border = SPLIT_BUTTON_BORDER_BRUSH_CHECKED_PRESSED;
                k.primary_foreground = SPLIT_BUTTON_FOREGROUND_CHECKED_PRESSED;
                k.secondary_foreground = SPLIT_BUTTON_FOREGROUND_CHECKED_PRESSED;
            }
            CheckedPrimaryPointerOver => {
                checked(&mut k);
                k.primary_background = SPLIT_BUTTON_BACKGROUND_CHECKED_POINTER_OVER;
                k.primary_foreground = SPLIT_BUTTON_FOREGROUND_CHECKED_POINTER_OVER;
            }
            CheckedPrimaryPressed => {
                checked(&mut k);
                k.primary_background = SPLIT_BUTTON_BACKGROUND_CHECKED_PRESSED;
                k.primary_foreground = SPLIT_BUTTON_FOREGROUND_CHECKED_PRESSED;
            }
            CheckedSecondaryPointerOver => {
                checked(&mut k);
                k.secondary_background = SPLIT_BUTTON_BACKGROUND_CHECKED_POINTER_OVER;
                k.secondary_foreground = SPLIT_BUTTON_FOREGROUND_CHECKED_POINTER_OVER;
            }
            CheckedSecondaryPressed => {
                checked(&mut k);
                k.secondary_background = SPLIT_BUTTON_BACKGROUND_CHECKED_PRESSED;
                k.secondary_foreground = SPLIT_BUTTON_FOREGROUND_CHECKED_PRESSED;
            }
        }
        k
    }
}

type ClickHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type CheckedHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

struct Parts {
    id: ElementId,
    content: Option<Content>,
    disabled: bool,
    padding: Option<Thickness>,
    accessibility_label: Option<SharedString>,
    on_click: Option<ClickHandler>,
    /// `Some(IsChecked)` for a `ToggleSplitButton`.
    checked: Option<bool>,
    on_checked_change: Option<CheckedHandler>,
}

/// Retained key-down state (`m_isKeyDown`).
#[derive(Default)]
struct KeyState {
    down: bool,
}

fn chrome_rects(bounds: Bounds<Pixels>, secondary: f32) -> [Bounds<Pixels>; 4] {
    let x = bounds.origin.x;
    let width = f32::from(bounds.size.width);
    let height = bounds.size.height;
    let primary = (width - DIVIDER_WIDTH - secondary).max(0.0);
    let rect = |left: f32, w: f32| Bounds {
        origin: point(x + px(left), bounds.origin.y),
        size: size(px(w), height),
    };
    [
        // PrimaryBackgroundGrid (Grid.ColumnSpan="2"), PrimaryButtonBorder,
        // DividerBackgroundGrid, SecondaryBackgroundGrid/SecondaryButtonBorder.
        rect(0.0, primary + DIVIDER_WIDTH),
        rect(0.0, primary),
        rect(primary, DIVIDER_WIDTH),
        rect(primary + DIVIDER_WIDTH, secondary),
    ]
}

fn render_split(
    parts: Parts,
    handle: Option<&FlyoutHandle>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme: Theme = theme(cx).clone();
    let style = theme.control_style(
        if parts.checked.is_some() {
            "ToggleSplitButton"
        } else {
            "SplitButton"
        },
        Some(styles::SPLIT_BUTTON_STYLE),
    );
    let id = parts.id.clone();
    let focus = retained_focus((id.clone(), "focus"), window, cx);
    let primary_pointer = pointer_state((id.clone(), "primary-pointer"), window, cx);
    let secondary_pointer = pointer_state((id.clone(), "secondary-pointer"), window, cx);
    let key_state = window.use_keyed_state((id.clone(), "keys"), cx, |_, _| KeyState::default());
    let open = handle.is_some_and(|handle| handle.is_open(cx));
    if key_state.read(cx).down && (parts.disabled || !focus.is_focused(window)) {
        // The key is released elsewhere: do not stay pressed.
        key_state.update(cx, |state, _| state.down = false);
    }
    let primary = *primary_pointer.read(cx);
    let secondary = *secondary_pointer.read(cx);
    let state = SplitButtonState::from_flags(SplitButtonFlags {
        disabled: parts.disabled,
        flyout_open: open,
        checked: parts.checked.unwrap_or(false),
        key_down: key_state.read(cx).down,
        primary_pressed: primary.pressed(),
        primary_over: primary.hovered,
        secondary_pressed: secondary.pressed(),
        secondary_over: secondary.hovered,
    });
    let k = state.keys();
    let label = accessible_name(parts.accessibility_label, parts.content.as_ref());
    let radius = style
        .corner_radius("CornerRadius")
        .unwrap_or_default()
        .top_left;
    let padding = parts
        .padding
        .or_else(|| style.thickness("Padding"))
        .unwrap_or_default();
    let primary_size = theme.double(keys::SPLIT_BUTTON_PRIMARY_BUTTON_SIZE) as f32;
    let secondary_size = theme.double(keys::SPLIT_BUTTON_SECONDARY_BUTTON_SIZE) as f32;
    let text = TextSpec::control(&theme);
    let focus_margin = keyboard_focused(&focus, window).then(|| {
        style
            .thickness("FocusVisualMargin")
            .unwrap_or(Thickness::uniform(-1.0))
    });

    let brushes = (
        theme.brush(k.primary_background),
        theme.brush(k.secondary_background),
        theme.brush(k.primary_border),
        theme.brush(k.secondary_border),
        theme.brush(k.divider),
    );
    let focus_theme = theme.clone();
    let chrome = canvas(
        |bounds, _, _| bounds,
        move |bounds, _, window, _| {
            let (primary_bg, secondary_bg, primary_border, secondary_border, divider) = &brushes;
            let [primary_area, primary_rect, divider_rect, secondary_rect] =
                chrome_rects(bounds, secondary_size);
            // `RootGrid` clips the backgrounds to its corner radius.
            let left = CornerRadius::new(radius, 0.0, 0.0, radius);
            let right = CornerRadius::new(0.0, radius, radius, 0.0);
            let none = Thickness::default();
            paint_background(
                primary_area,
                primary_bg,
                BackgroundSizing::OuterBorderEdge,
                none,
                left,
                window,
            );
            paint_background(
                divider_rect,
                divider,
                BackgroundSizing::OuterBorderEdge,
                none,
                CornerRadius::default(),
                window,
            );
            paint_background(
                secondary_rect,
                secondary_bg,
                BackgroundSizing::OuterBorderEdge,
                none,
                right,
                window,
            );
            paint_border(
                primary_rect,
                primary_border,
                Thickness::new(BORDER_WIDTH, BORDER_WIDTH, 0.0, BORDER_WIDTH),
                CornerRadius::new(BORDER_RADIUS, 0.0, 0.0, BORDER_RADIUS),
                window,
            );
            paint_border(
                secondary_rect,
                secondary_border,
                Thickness::new(0.0, BORDER_WIDTH, BORDER_WIDTH, BORDER_WIDTH),
                CornerRadius::new(0.0, BORDER_RADIUS, BORDER_RADIUS, 0.0),
                window,
            );
            if let Some(margin) = focus_margin {
                paint_focus_visual(
                    bounds,
                    CornerRadius::uniform(radius),
                    margin,
                    &focus_theme,
                    window,
                );
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full();

    let toggle = parts
        .checked
        .map(|checked| (checked, parts.on_checked_change.clone()));
    let on_click = parts.on_click.clone();
    // `OnClickPrimary`; `ToggleSplitButton` toggles first.
    let click_primary: ClickHandler = Rc::new(move |window, cx| {
        if let Some((checked, Some(on_change))) = &toggle {
            on_change(!checked, window, cx);
        }
        if let Some(on_click) = &on_click {
            on_click(window, cx);
        }
    });
    let open_flyout: ClickHandler = {
        let handle = handle.cloned();
        Rc::new(move |window, cx| {
            if let Some(handle) = &handle {
                handle.show(window, cx);
            }
        })
    };

    let primary_click = click_primary.clone();
    let primary_button = track_pointer(
        gpui_base::Button::new("primary")
            .focusable(false)
            .role(gpui_base::RoleOverride::Presentational)
            .disabled(parts.disabled)
            .on_click(move |_, window, cx| primary_click(window, cx)),
        &primary_pointer,
    )
    .flex_1()
    .min_w(px(primary_size))
    .pl(px(padding.left))
    .pr(px(padding.right))
    .pt(px(padding.top))
    .pb(px(padding.bottom))
    .text_color(hsla(theme.color(k.primary_foreground)))
    .children(parts.content.map(Content::into_any));

    let chevron = icon(
        (id.clone(), "chevron"),
        &CHEVRON_DOWN_SMALL,
        state_name(secondary.common_state(parts.disabled)),
        CHEVRON_SIZE,
        window,
        cx,
    )
    .text_color(hsla(theme.color(k.secondary_foreground)));
    let secondary_open = open_flyout.clone();
    let secondary_button = track_pointer(
        gpui_base::Button::new("secondary")
            .focusable(false)
            .role(gpui_base::RoleOverride::Presentational)
            .disabled(parts.disabled)
            .on_click(move |_, window, cx| secondary_open(window, cx)),
        &secondary_pointer,
    )
    .flex_none()
    .w(px(secondary_size))
    .self_stretch()
    .justify_end()
    .pr(px(CHEVRON_PADDING))
    .child(chevron);

    let disabled = parts.disabled;
    let keys_down = key_state.clone();
    let keys_up = key_state.clone();
    let key_click = click_primary.clone();
    let key_open = open_flyout.clone();
    let mouse_focus = focus.clone();
    let mut root = div()
        .id(id.clone())
        .test_support()
        .role(Role::Button)
        .track_focus(&focus.clone().tab_stop(!disabled))
        .relative()
        .flex_none()
        .flex()
        .flex_row()
        .items_stretch()
        .font(text.font())
        .text_size(text.size)
        .line_height(text.line_height(window))
        .aria_expanded(open)
        .child(chrome)
        .child(primary_button)
        .child(div().flex_none().w(px(DIVIDER_WIDTH)))
        .child(secondary_button)
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            if !disabled {
                mouse_focus.focus(window, cx);
            }
        })
        .on_key_down(move |event, _, cx| {
            if disabled {
                return;
            }
            if matches!(event.keystroke.key.as_str(), "space" | "enter")
                && !event.keystroke.modifiers.modified()
            {
                keys_down.update(cx, |state, cx| {
                    state.down = true;
                    cx.notify();
                });
                cx.stop_propagation();
            }
        })
        .on_key_up(move |event, window, cx| {
            if disabled {
                return;
            }
            let key = event.keystroke.key.as_str();
            let alt = event.keystroke.modifiers.alt;
            if matches!(key, "space" | "enter") {
                let was_down = keys_up.update(cx, |state, cx| {
                    let was = state.down;
                    state.down = false;
                    cx.notify();
                    was
                });
                if was_down {
                    key_click(window, cx);
                    cx.stop_propagation();
                }
            } else if (key == "down" && alt) || key == "f4" {
                key_open(window, cx);
                cx.stop_propagation();
            }
        });
    if !disabled {
        // The center of the control, which GPUI clicks by default, is not in the
        // primary part.
        root = root.on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
            click_primary(window, cx)
        });
        if let Some(handle) = handle {
            root = flyout_actions(root, handle.clone());
        }
    }
    if let Some(label) = label {
        root = root.aria_label(label);
    }
    if let Some(checked) = parts.checked {
        root = root.aria_toggled(if checked {
            Toggled::True
        } else {
            Toggled::False
        });
    }
    gpui_base::A11yDisabledExt::a11y_disabled(root, disabled)
}

fn render(
    parts: Parts,
    flyout: Option<ButtonFlyout>,
    window: &mut Window,
    cx: &mut App,
) -> gpui::AnyElement {
    match flyout {
        Some(flyout) => flyout
            .placement(FlyoutPlacementMode::BottomEdgeAlignedLeft)
            .attach(move |handle, window, cx| render_split(parts, Some(handle), window, cx)),
        None => render_split(parts, None, window, cx).into_any_element(),
    }
}

macro_rules! common_builders {
    () => {
        /// Sets the content of the primary part: a string or any element.
        pub fn content(mut self, content: impl Into<Content>) -> Self {
            self.parts.content = Some(content.into());
            self
        }

        /// `Flyout`, opened by the secondary part.
        pub fn flyout(mut self, flyout: impl Into<ButtonFlyout>) -> Self {
            self.flyout = Some(flyout.into());
            self
        }

        /// Sets `IsEnabled` to the opposite of `disabled`.
        pub fn disabled(mut self, disabled: bool) -> Self {
            self.parts.disabled = disabled;
            self
        }

        /// Overrides `Padding`.
        pub fn padding(mut self, padding: Thickness) -> Self {
            self.parts.padding = Some(padding);
            self
        }

        /// Sets the accessible name (`AutomationProperties.Name`).
        pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
            self.parts.accessibility_label = Some(label.into());
            self
        }

        /// Handles `Click` (the primary part, or Space/Enter).
        pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
            self.parts.on_click = Some(Rc::new(handler));
            self
        }
    };
}

fn parts(id: ElementId, checked: Option<bool>) -> Parts {
    Parts {
        id,
        content: None,
        disabled: false,
        padding: None,
        accessibility_label: None,
        on_click: None,
        checked,
        on_checked_change: None,
    }
}

/// A WinUI `SplitButton`: a primary action next to a part that opens a flyout.
///
/// ```
/// use gpui_winui_controls::{
///     basic_input::SplitButton,
///     dialogs_flyouts::{MenuFlyout, MenuFlyoutItem},
/// };
///
/// let button = SplitButton::new("paste")
///     .content("Paste")
///     .on_click(|_, _| { /* paste */ })
///     .flyout(MenuFlyout::new("paste-menu").item(MenuFlyoutItem::new("Paste as text")));
/// ```
#[derive(IntoElement)]
pub struct SplitButton {
    parts: Parts,
    flyout: Option<ButtonFlyout>,
}

impl SplitButton {
    /// Creates a split button.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            parts: parts(id.into(), None),
            flyout: None,
        }
    }

    common_builders!();
}

impl RenderOnce for SplitButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        render(self.parts, self.flyout, window, cx)
    }
}

/// A WinUI `ToggleSplitButton`: a split button whose primary part toggles `IsChecked`.
///
/// The button is controlled: pass the current state to [`checked`](Self::checked) and
/// store the state that [`on_checked_change`](Self::on_checked_change) receives.
#[derive(IntoElement)]
pub struct ToggleSplitButton {
    parts: Parts,
    flyout: Option<ButtonFlyout>,
}

impl ToggleSplitButton {
    /// Creates an unchecked toggle split button.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            parts: parts(id.into(), Some(false)),
            flyout: None,
        }
    }

    common_builders!();

    /// `IsChecked`.
    pub fn checked(mut self, checked: bool) -> Self {
        self.parts.checked = Some(checked);
        self
    }

    /// `IsCheckedChanged`: called with the requested `IsChecked` when the primary
    /// part is clicked.
    pub fn on_checked_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.parts.on_checked_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ToggleSplitButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        render(self.parts, self.flyout, window, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visual_state_precedence_follows_update_visual_states() {
        let base = SplitButtonFlags::default();
        assert_eq!(SplitButtonState::from_flags(base), SplitButtonState::Normal);
        let open = SplitButtonFlags {
            flyout_open: true,
            primary_over: true,
            ..base
        };
        assert_eq!(
            SplitButtonState::from_flags(open),
            SplitButtonState::FlyoutOpen
        );
        let checked_over = SplitButtonFlags {
            checked: true,
            secondary_over: true,
            ..base
        };
        assert_eq!(
            SplitButtonState::from_flags(checked_over),
            SplitButtonState::CheckedSecondaryPointerOver
        );
        let disabled = SplitButtonFlags {
            disabled: true,
            flyout_open: true,
            ..base
        };
        assert_eq!(
            SplitButtonState::from_flags(disabled),
            SplitButtonState::Disabled
        );
    }

    #[test]
    fn checked_states_use_the_checked_divider() {
        assert_eq!(
            SplitButtonState::Checked.keys().divider,
            keys::SPLIT_BUTTON_BORDER_BRUSH_CHECKED_DIVIDER
        );
        assert_eq!(
            SplitButtonState::Normal.keys().divider,
            keys::SPLIT_BUTTON_BORDER_BRUSH_DIVIDER
        );
        assert_eq!(
            SplitButtonState::SecondaryPressed
                .keys()
                .secondary_foreground,
            keys::SPLIT_BUTTON_FOREGROUND_SECONDARY_PRESSED
        );
    }
}
