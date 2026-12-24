//! `ContentDialog`.
//!
//! Port of `DefaultContentDialogStyle` in
//! `controls/dev/CommonStyles/ContentDialog_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`), with the behavior of
//! `dxaml/xcp/dxaml/lib/ContentDialog_Partial.cpp`: a smoke layer over the window,
//! the `BackgroundElement` centered with its size limits, the command buttons laid
//! out by `ButtonsVisibilityStates`, the default button in `AccentButtonStyle`,
//! Escape running the close action, Enter clicking the default button, focus moved
//! into the dialog when it opens, kept there, and restored when it closes.
//!
//! The `DialogShowingStates` transitions animate `ScaleTransform` and `Opacity`;
//! GPUI cannot scale an element tree, so only the opacity is animated.

use std::{rc::Rc, time::Instant};

use gpui::{
    AnyElement, App, ElementId, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Window,
    canvas, deferred, div, point, prelude::FluentBuilder as _, px,
};
use gpui_base::{FocusTrapElement, Positioner, TestSupportExt as _};
use gpui_winui_core::{
    paint::{BackgroundSizing, Chrome, hsla},
    shadow::{CONTENT_DIALOG_DEPTH, paint_theme_shadow},
    text::TextSpec,
    theme,
};
use gpui_winui_theme::{Brush, CornerRadius, ResourceValue, Thickness, keys, styles};

use crate::{
    basic_input::{Button, ButtonStyle},
    common::{motion::progress, style::StyleExt},
};

/// Deferred draw priority of dialogs (`10 + layer`), below popups.
const DIALOG_PRIORITY: usize = 10;
/// `Title` `FontSize="20"` and `FontWeight="SemiBold"` in the template.
const TITLE_FONT_SIZE: f32 = 20.0;
const TITLE_FONT_WEIGHT: f32 = 600.0;
/// `ContentDialogButtonSpacing` (`<GridLength>8</GridLength>`).
const CONTENT_DIALOG_BUTTON_SPACING: f32 = 8.0;

/// `ContentDialogButton`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ContentDialogButton {
    /// No default button.
    #[default]
    None,
    /// The primary button.
    Primary,
    /// The secondary button.
    Secondary,
    /// The close button.
    Close,
}

/// `ContentDialogResult`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContentDialogResult {
    /// Closed with the close button, Escape, or no button.
    None,
    /// The primary button was clicked.
    Primary,
    /// The secondary button was clicked.
    Secondary,
}

type ResultHandler = Rc<dyn Fn(ContentDialogResult, &mut Window, &mut App)>;

/// Retained state of a dialog between frames.
struct DialogState {
    shown: bool,
    changed_at: Option<Instant>,
    previous_focus: Option<FocusHandle>,
    container: FocusHandle,
    buttons: [FocusHandle; 3],
}

/// A WinUI `ContentDialog`. The app controls `open` and closes the dialog from
/// [`ContentDialog::on_result`].
///
/// # Examples
///
/// ```
/// use gpui_winui_controls::dialogs_flyouts::{
///     ContentDialog, ContentDialogButton, ContentDialogResult,
/// };
///
/// fn confirm(open: bool, on_result: impl Fn(bool) + 'static) -> ContentDialog {
///     ContentDialog::new("confirm")
///         .open(open)
///         .title("Delete this file?")
///         .primary_button_text("Delete")
///         .close_button_text("Cancel")
///         .default_button(ContentDialogButton::Primary)
///         // Set the `open` state to false here.
///         .on_result(move |result, _window, _cx| on_result(result == ContentDialogResult::Primary))
/// }
/// ```
#[derive(IntoElement)]
pub struct ContentDialog {
    id: ElementId,
    open: bool,
    title: Option<SharedString>,
    content: Option<AnyElement>,
    primary: Option<SharedString>,
    secondary: Option<SharedString>,
    close: Option<SharedString>,
    primary_enabled: bool,
    secondary_enabled: bool,
    default_button: ContentDialogButton,
    on_result: Option<ResultHandler>,
}

impl ContentDialog {
    /// A closed dialog keyed by `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: false,
            title: None,
            content: None,
            primary: None,
            secondary: None,
            close: None,
            primary_enabled: true,
            secondary_enabled: true,
            default_button: ContentDialogButton::None,
            on_result: None,
        }
    }

    /// Whether the dialog is shown (`ShowAsync`/`Hide`).
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// `Title`.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// `Content`.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// `PrimaryButtonText`.
    pub fn primary_button_text(mut self, text: impl Into<SharedString>) -> Self {
        self.primary = Some(text.into());
        self
    }

    /// `SecondaryButtonText`.
    pub fn secondary_button_text(mut self, text: impl Into<SharedString>) -> Self {
        self.secondary = Some(text.into());
        self
    }

    /// `CloseButtonText`.
    pub fn close_button_text(mut self, text: impl Into<SharedString>) -> Self {
        self.close = Some(text.into());
        self
    }

    /// `IsPrimaryButtonEnabled`.
    pub fn primary_button_enabled(mut self, enabled: bool) -> Self {
        self.primary_enabled = enabled;
        self
    }

    /// `IsSecondaryButtonEnabled`.
    pub fn secondary_button_enabled(mut self, enabled: bool) -> Self {
        self.secondary_enabled = enabled;
        self
    }

    /// `DefaultButton`.
    pub fn default_button(mut self, button: ContentDialogButton) -> Self {
        self.default_button = button;
        self
    }

    /// Called with the result when a button, Escape, or Enter closes the dialog.
    pub fn on_result(
        mut self,
        handler: impl Fn(ContentDialogResult, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_result = Some(Rc::new(handler));
        self
    }
}

/// The buttons of `CommandSpace`, in column order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Command {
    Primary,
    Secondary,
    Close,
}

impl Command {
    fn index(self) -> usize {
        self as usize
    }

    fn result(self) -> ContentDialogResult {
        match self {
            Self::Primary => ContentDialogResult::Primary,
            Self::Secondary => ContentDialogResult::Secondary,
            Self::Close => ContentDialogResult::None,
        }
    }

    fn is_default(self, default: ContentDialogButton) -> bool {
        matches!(
            (self, default),
            (Self::Primary, ContentDialogButton::Primary)
                | (Self::Secondary, ContentDialogButton::Secondary)
                | (Self::Close, ContentDialogButton::Close)
        )
    }
}

impl RenderOnce for ContentDialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| DialogState {
            shown: false,
            changed_at: None,
            previous_focus: None,
            container: cx.focus_handle().tab_stop(false),
            buttons: [cx.focus_handle(), cx.focus_handle(), cx.focus_handle()],
        });
        // `ControlFasterAnimationDuration`: the `LayoutRoot` opacity key frames.
        let fade = gpui_winui_core::visual_state::duration(
            &theme,
            keys::CONTROL_FASTER_ANIMATION_DURATION,
        );
        let now = Instant::now();

        let commands: Vec<(Command, SharedString, bool)> = [
            (Command::Primary, self.primary.clone(), self.primary_enabled),
            (
                Command::Secondary,
                self.secondary.clone(),
                self.secondary_enabled,
            ),
            (Command::Close, self.close.clone(), true),
        ]
        .into_iter()
        .filter_map(|(command, text, enabled)| text.map(|text| (command, text, enabled)))
        .collect();
        let default = commands
            .iter()
            .find(|(command, _, enabled)| *enabled && command.is_default(self.default_button))
            .map(|(command, _, _)| *command);

        // Show and hide transitions, with focus moved in and restored.
        let shown = state.read(cx).shown;
        if self.open != shown {
            let reduce = cx.reduce_motion();
            state.update(cx, |state, _| {
                state.shown = self.open;
                state.changed_at = (!reduce).then_some(now);
            });
            if self.open {
                let initial = default
                    .or_else(|| {
                        commands
                            .iter()
                            .find(|(_, _, enabled)| *enabled)
                            .map(|(command, _, _)| *command)
                    })
                    .map(|command| state.read(cx).buttons[command.index()].clone());
                let state = state.clone();
                // Deferred twice: a dialog that closes in the same frame restores focus first.
                window.defer(cx, move |window, cx| {
                    window.defer(cx, move |window, cx| {
                        set_initial_focus(&state, initial, window, cx)
                    });
                });
            } else {
                let previous = state.update(cx, |state, _| state.previous_focus.take());
                let focused = window.focused(cx);
                let inside = state
                    .read(cx)
                    .container
                    .clone()
                    .contains_focused(window, cx);
                window.defer(cx, move |window, cx| {
                    // Focus that the application has moved elsewhere stays there.
                    let current = window.focused(cx);
                    if current.is_none() || (inside && current == focused) {
                        match previous {
                            Some(previous) => previous.focus(window, cx),
                            None => window.blur(cx),
                        }
                    }
                });
            }
        }
        let changed_at = state.read(cx).changed_at;
        let t = changed_at.map_or(1.0, |start| {
            progress(start, std::time::Duration::ZERO, fade, now)
        });
        if t < 1.0 {
            window.request_animation_frame();
        }
        if !self.open && t >= 1.0 {
            return div().into_any_element();
        }
        let opacity = if self.open { t } else { 1.0 - t };

        let style =
            theme.control_style("ContentDialog", Some(styles::DEFAULT_CONTENT_DIALOG_STYLE));
        let background = style
            .brush("Background")
            .unwrap_or_else(|| theme.brush(keys::CONTENT_DIALOG_BACKGROUND));
        let border = style.thickness("BorderThickness").unwrap_or_default();
        let radius = style.corner_radius("CornerRadius").unwrap_or_default();
        let foreground = style.brush("Foreground").map_or_else(
            || theme.color(keys::CONTENT_DIALOG_FOREGROUND),
            |b| b.representative_color(),
        );
        let padding = theme.thickness(keys::CONTENT_DIALOG_PADDING);
        let title_margin = theme.thickness(keys::CONTENT_DIALOG_TITLE_MARGIN);
        let separator = theme.thickness(keys::CONTENT_DIALOG_SEPARATOR_THICKNESS);
        let family = match theme.resolve(keys::CONTENT_CONTROL_THEME_FONT_FAMILY) {
            ResourceValue::FontFamily(family) => family,
            _ => "XamlAutoFontFamily",
        };
        let title_spec = TextSpec::new(family, TITLE_FONT_SIZE, TITLE_FONT_WEIGHT);
        let body_spec = TextSpec::control(&theme);
        // `ContentDialogButtonSpacing` is a `GridLength`, which the resource import skips.
        let spacing = CONTENT_DIALOG_BUTTON_SPACING;

        // The buttons stay on screen while the dialog fades out, but it has its result.
        let on_result = self.on_result.clone().filter(|_| self.open);
        let finish = move |command: Command, window: &mut Window, cx: &mut App| {
            if let Some(on_result) = &on_result {
                on_result(command.result(), window, cx);
            }
        };

        // Top area: `ContentDialogTopOverlay`, separator, padding, title, and content.
        let top_chrome = Chrome {
            background: theme.brush(keys::CONTENT_DIALOG_TOP_OVERLAY),
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: theme.brush(keys::CONTENT_DIALOG_SEPARATOR_BORDER_BRUSH),
            border_thickness: separator,
            // `BackgroundElement` clips its children to its rounded inner edge.
            corner_radius: top_radius(radius, border, commands.is_empty()),
        };
        let mut top = div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(chrome_layer(top_chrome))
            .pl(px(padding.left + separator.left))
            .pt(px(padding.top + separator.top))
            .pr(px(padding.right + separator.right))
            .pb(px(padding.bottom + separator.bottom));
        if let Some(title) = self.title.clone() {
            top = top.child(
                div()
                    .mb(px(title_margin.bottom))
                    .mt(px(title_margin.top))
                    .font(title_spec.font())
                    .text_size(title_spec.size)
                    .line_height(title_spec.line_height(window))
                    .line_clamp(2)
                    .child(title),
            );
        }
        if let Some(content) = self.content {
            top = top.child(
                div()
                    .font(body_spec.font())
                    .text_size(body_spec.size)
                    .line_height(body_spec.line_height(window))
                    .whitespace_normal()
                    .child(content),
            );
        }

        // `CommandSpace` with `ButtonsVisibilityStates`.
        let buttons = state.read(cx).buttons.clone();
        let mut command_space = div()
            .id((self.id.clone(), "commands"))
            .flex()
            .flex_row()
            .gap(px(spacing))
            .pl(px(padding.left))
            .pt(px(padding.top))
            .pr(px(padding.right))
            .pb(px(padding.bottom));
        if commands.len() == 1 {
            // A single button sits in `CloseColumn`, the right half.
            command_space = command_space.child(div().flex_1());
        }
        for (command, text, enabled) in &commands {
            let finish = finish.clone();
            let command = *command;
            let button_id: SharedString = match command {
                Command::Primary => "PrimaryButton".into(),
                Command::Secondary => "SecondaryButton".into(),
                Command::Close => "CloseButton".into(),
            };
            command_space = command_space.child(
                div().flex_1().flex().child(
                    Button::new(button_id)
                        .content(text.clone())
                        .style(if Some(command) == default {
                            ButtonStyle::Accent
                        } else {
                            ButtonStyle::Standard
                        })
                        .disabled(!*enabled)
                        .stretch(true)
                        .track_focus(&buttons[command.index()])
                        .on_click(move |_, window, cx| finish(command, window, cx)),
                ),
            );
        }

        let min_width = theme.double(keys::CONTENT_DIALOG_MIN_WIDTH) as f32;
        let max_width = theme.double(keys::CONTENT_DIALOG_MAX_WIDTH) as f32;
        let min_height = theme.double(keys::CONTENT_DIALOG_MIN_HEIGHT) as f32;
        let max_height = theme.double(keys::CONTENT_DIALOG_MAX_HEIGHT) as f32;
        let variant = theme.variant();
        let dialog_chrome = Chrome {
            background: background.clone(),
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: style
                .brush("BorderBrush")
                .unwrap_or(Brush::Solid(Default::default())),
            border_thickness: border,
            corner_radius: radius,
        };
        let command_background = Chrome {
            background,
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: Brush::Solid(Default::default()),
            border_thickness: Thickness::default(),
            corner_radius: CornerRadius::new(
                0.0,
                0.0,
                (radius.bottom_right - border.bottom).max(0.0),
                (radius.bottom_left - border.bottom).max(0.0),
            ),
        };
        let container = state.read(cx).container.clone();
        let key_finish = finish.clone();
        let dialog = div()
            .id((self.id.clone(), "BackgroundElement"))
            .test_support()
            .role(Role::Dialog)
            .when_some(self.title.clone(), |dialog, title| dialog.aria_label(title))
            .relative()
            .flex()
            .flex_col()
            .min_w(px(min_width))
            .max_w(px(max_width))
            .min_h(px(min_height))
            .max_h(px(max_height))
            .text_color(hsla(foreground))
            .track_focus(&container)
            .on_key_down(move |event, window, cx| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                match event.keystroke.key.as_str() {
                    // `ExecuteCloseAction`.
                    "escape" => {
                        key_finish(Command::Close, window, cx);
                        cx.stop_propagation();
                    }
                    "enter" => {
                        // A focused command button handles the key itself.
                        if let Some(command) = default
                            && !buttons.iter().any(|button| button.is_focused(window))
                        {
                            key_finish(command, window, cx);
                            cx.stop_propagation();
                        }
                    }
                    _ => {}
                }
            })
            .child(
                canvas(
                    |bounds, _, _| bounds,
                    move |bounds, _, window, _| {
                        paint_theme_shadow(bounds, radius, CONTENT_DIALOG_DEPTH, variant, window);
                        dialog_chrome.paint(bounds, window);
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .pl(px(border.left))
            .pt(px(border.top))
            .pr(px(border.right))
            .pb(px(border.bottom))
            .child(top)
            .when_some((!commands.is_empty()).then_some(()), |dialog, _| {
                dialog.child(
                    div()
                        .relative()
                        .child(chrome_layer(command_background))
                        .child(command_space),
                )
            })
            .focus_trap((self.id.clone(), "trap"), &container);

        let viewport = window.viewport_size();
        let smoke = theme.color(keys::CONTENT_DIALOG_SMOKE_FILL);
        let layer = div()
            .id((self.id.clone(), "LayoutRoot"))
            .w(viewport.width)
            .h(viewport.height)
            .flex()
            .items_center()
            .justify_center()
            .opacity(opacity)
            .bg(hsla(smoke))
            .child(dialog);
        deferred(
            Positioner::corner(gpui::Anchor::TopLeft, point(px(0.0), px(0.0)))
                .margin(px(0.0))
                .occlude()
                .child(layer),
        )
        .with_priority(DIALOG_PRIORITY)
        .into_any_element()
    }
}

/// `ContentDialog::SetInitialFocusElement`: the first focusable element of the
/// content, else `button`, else the dialog itself. The focus it replaces is
/// restored when the dialog closes.
fn set_initial_focus(
    state: &Entity<DialogState>,
    button: Option<FocusHandle>,
    window: &mut Window,
    cx: &mut App,
) {
    let previous = window.focused(cx);
    let (container, buttons) = state.update(cx, |state, _| {
        state.previous_focus = previous;
        (state.container.clone(), state.buttons.clone())
    });
    container.focus(window, cx);
    window.focus_next(cx);
    let in_content = container.contains_focused(window, cx)
        && !container.is_focused(window)
        && !buttons.iter().any(|button| button.is_focused(window));
    if !in_content {
        button.unwrap_or(container).focus(window, cx);
    }
}

/// The corners of the top area inside the dialog's `border`; without buttons it also
/// has the bottom ones.
fn top_radius(radius: CornerRadius, border: Thickness, bottom: bool) -> CornerRadius {
    let inner = |radius: f32, border: f32| (radius - border).max(0.0);
    let bottom = |radius: f32| {
        if bottom {
            inner(radius, border.bottom)
        } else {
            0.0
        }
    };
    CornerRadius::new(
        inner(radius.top_left, border.top),
        inner(radius.top_right, border.top),
        bottom(radius.bottom_right),
        bottom(radius.bottom_left),
    )
}

fn chrome_layer(chrome: Chrome) -> impl IntoElement {
    canvas(
        |bounds, _, _| bounds,
        move |bounds, _, window, _| chrome.paint(bounds, window),
    )
    .absolute()
    .inset_0()
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_top_area_has_the_corners_of_the_dialog() {
        let radius = CornerRadius::uniform(8.0);
        let border = Thickness::uniform(1.0);
        assert_eq!(
            top_radius(radius, border, false),
            CornerRadius::new(7.0, 7.0, 0.0, 0.0)
        );
        assert_eq!(top_radius(radius, border, true), CornerRadius::uniform(7.0));
    }
}
