//! `CommandBarFlyout` and `TextCommandBarFlyout`.
//!
//! Port of `DefaultCommandBarFlyoutCommandBarStyle`,
//! `CommandBarFlyoutAppBarButtonStyle`, `CommandBarFlyoutEllipsisButtonStyle`,
//! and `CommandBarFlyoutCommandBarOverflowPresenterStyle` in
//! `controls/dev/CommandBarFlyout/CommandBarFlyout_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`). Behavior follows
//! `CommandBarFlyout.cpp` and `CommandBarFlyoutCommandBar.cpp`: the flyout
//! shows its primary commands as icon buttons in a bar; shown with
//! `ShowMode="Standard"` (as a context menu) it opens expanded, showing the
//! secondary commands under the bar, and shown `Transient` it opens collapsed
//! with the "See more" button expanding it; invoking a command hides the flyout.
//! The bar and the overflow presenter share the wider of their widths and the
//! corners facing each other are square
//! (`ExpandedDownWithPrimaryCommands`/`ExpandedUpWithPrimaryCommands`).

use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, ElementId, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled,
    Window, canvas, div, px,
};
use gpui_base::Placement;
use gpui_winui_core::{
    focus::paint_focus_visual,
    paint::{BackgroundSizing, Chrome, hsla, inset},
    shadow::{elevation_depth, paint_theme_shadow},
    text::TextSpec,
    theme,
};
use gpui_winui_icons::glyphs;
use gpui_winui_theme::{CornerRadius, Thickness, keys, styles};

use super::{
    app_bar::Presentation,
    app_bar_button::{Action, AppBarButton},
    app_bar_separator::SeparatorState,
    app_bar_toggle_button::AppBarToggleButton,
    command_bar::CommandBarElement,
    ui_command::{StandardUICommand, StandardUICommandKind},
};
use crate::common::{
    accelerator,
    overlay::{
        FlyoutHandle, FlyoutHost, FlyoutPlacementMode, FlyoutShowMode, HostPresenter, OverlayMotion,
    },
    pointer::{expand_actions, keyboard_focused, pointer_state, track_pointer},
    style::StyleExt,
};

/// `CommandBarFlyoutEllipsisButtonStyle`: `Width="44"`, `MinHeight="40"`, and
/// the `EllipsisIcon` `FontSize="16"`.
const ELLIPSIS_WIDTH: f32 = 44.0;
const ELLIPSIS_MIN_HEIGHT: f32 = 40.0;
const ELLIPSIS_FONT_SIZE: f32 = 16.0;
/// `PrimaryItemsControl` `Height="40" Margin="3,3,0,3"`, and the `MoreButton`
/// column's `MinWidth="3"`.
const PRIMARY_HEIGHT: f32 = 40.0;
const PRIMARY_MARGIN: Thickness = Thickness::new(3.0, 3.0, 0.0, 3.0);
const MORE_COLUMN_MIN_WIDTH: f32 = 3.0;
/// The `CommandBarFlyoutCommandBarOverflowPresenterStyle` `ItemsPresenter`
/// `Margin="3"`.
const OVERFLOW_ITEMS_MARGIN: f32 = 3.0;

/// Retained state of a command bar flyout.
struct FlyoutState {
    open: bool,
    mode: FlyoutShowMode,
    expanded: bool,
    primary_focus: Vec<FocusHandle>,
    overflow_focus: Vec<FocusHandle>,
    more_focus: FocusHandle,
}

/// A handle to a [`CommandBarFlyout`]: `ShowAt` and `Hide`.
#[derive(Clone)]
pub struct CommandBarFlyoutHandle {
    flyout: FlyoutHandle,
    state: gpui::Entity<FlyoutState>,
}

impl CommandBarFlyoutHandle {
    /// `ShowAt(target, { ShowMode })`: `Standard` opens expanded and takes
    /// focus; `Transient` opens collapsed and leaves focus where it is.
    pub fn show(&self, mode: FlyoutShowMode, window: &mut Window, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            state.open = true;
            state.mode = mode;
            state.expanded = matches!(mode, FlyoutShowMode::Standard | FlyoutShowMode::Auto);
            cx.notify();
        });
        window.refresh();
    }

    /// `Hide()`.
    pub fn hide(&self, window: &mut Window, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            state.open = false;
            cx.notify();
        });
        self.flyout.hide(window, cx);
    }

    /// Whether the flyout is open.
    pub fn is_open(&self, cx: &App) -> bool {
        self.state.read(cx).open
    }

    /// Whether the secondary commands are shown.
    pub fn is_expanded(&self, cx: &App) -> bool {
        self.state.read(cx).expanded
    }
}

type OpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type CommandHandler = Rc<dyn Fn(TextCommand, &mut Window, &mut App)>;
type TargetBuilder = Box<dyn FnOnce(&CommandBarFlyoutHandle, &mut Window, &mut App) -> AnyElement>;

/// A WinUI `CommandBarFlyout`: a flyout with a small toolbar and a menu below it, for
/// commands on a selection or an object.
///
/// # Examples
///
/// ```
/// use gpui_winui_controls::{
///     basic_input::Button,
///     dialogs_flyouts::FlyoutShowMode,
///     menus_toolbars::{AppBarButton, CommandBarFlyout},
/// };
///
/// fn commands() -> CommandBarFlyout {
///     CommandBarFlyout::new("photo-commands")
///         .primary(AppBarButton::new("share").label("Share"))
///         .secondary(AppBarButton::new("resize").label("Resize"))
///         .target(|flyout, _window, _cx| {
///             let flyout = flyout.clone();
///             Button::new("photo")
///                 .content("Photo")
///                 .on_click(move |_, window, cx| flyout.show(FlyoutShowMode::Standard, window, cx))
///         })
/// }
/// ```
#[derive(IntoElement)]
pub struct CommandBarFlyout {
    id: ElementId,
    primary: Vec<CommandBarElement>,
    secondary: Vec<CommandBarElement>,
    placement: FlyoutPlacementMode,
    always_expanded: bool,
    target: Option<TargetBuilder>,
    on_open_change: Option<OpenChange>,
}

impl CommandBarFlyout {
    /// A flyout keyed by `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            primary: Vec::new(),
            secondary: Vec::new(),
            placement: FlyoutPlacementMode::Top,
            always_expanded: false,
            target: None,
            on_open_change: None,
        }
    }

    /// Adds a primary command.
    pub fn primary(mut self, command: impl Into<CommandBarElement>) -> Self {
        self.primary.push(command.into());
        self
    }

    /// Adds a secondary command.
    pub fn secondary(mut self, command: impl Into<CommandBarElement>) -> Self {
        self.secondary.push(command.into());
        self
    }

    /// `Placement` (`FlyoutShowOptions.Placement`).
    pub fn placement(mut self, placement: FlyoutPlacementMode) -> Self {
        self.placement = placement;
        self
    }

    /// `AlwaysExpanded`: the secondary commands are always shown and there is
    /// no "See more" button.
    pub fn always_expanded(mut self, always_expanded: bool) -> Self {
        self.always_expanded = always_expanded;
        self
    }

    /// The placement target, built with the flyout's handle so that it can show it.
    pub fn target<E: IntoElement>(
        mut self,
        target: impl FnOnce(&CommandBarFlyoutHandle, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.target = Some(Box::new(move |handle, window, cx| {
            target(handle, window, cx).into_any_element()
        }));
        self
    }

    /// `Opened`/`Closed`.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

/// The "See more" button of the flyout's bar.
fn more_button(
    id: ElementId,
    focus: &FocusHandle,
    expanded: bool,
    set_expanded: impl Fn(bool, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = theme(cx).clone();
    let style = theme.control_style(
        "Button",
        Some(styles::COMMAND_BAR_FLYOUT_ELLIPSIS_BUTTON_STYLE),
    );
    let pointer = pointer_state((id.clone(), "pointer"), window, cx);
    let i = match pointer.read(cx).common_state(false) {
        gpui_winui_core::visual_state::CommonState::Normal => 0,
        gpui_winui_core::visual_state::CommonState::PointerOver => 1,
        gpui_winui_core::visual_state::CommonState::Pressed => 2,
        gpui_winui_core::visual_state::CommonState::Disabled => 3,
    };
    let background = [
        keys::COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_BACKGROUND,
        keys::COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_BACKGROUND_POINTER_OVER,
        keys::COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_BACKGROUND_PRESSED,
        keys::COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_BACKGROUND_DISABLED,
    ][i];
    let foreground = [
        keys::COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_FOREGROUND,
        keys::COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_FOREGROUND_POINTER_OVER,
        keys::COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_FOREGROUND_PRESSED,
        keys::COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_FOREGROUND_DISABLED,
    ][i];
    let chrome = Chrome {
        background: theme.brush(background),
        background_sizing: BackgroundSizing::InnerBorderEdge,
        border_brush: theme.brush(keys::COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_BORDER_BRUSH),
        border_thickness: Thickness::default(),
        corner_radius: theme.corner_radius(keys::CONTROL_CORNER_RADIUS),
    };
    let margin =
        theme.thickness(keys::COMMAND_BAR_FLYOUT_APP_BAR_ELLIPSIS_BUTTON_INNER_BORDER_MARGIN);
    let focus_margin = style.thickness("FocusVisualMargin").unwrap_or_default();
    let show_focus = keyboard_focused(focus, window);
    let radius = chrome.corner_radius;
    let focus_theme = theme.clone();
    let symbol = TextSpec::symbol(&theme, ELLIPSIS_FONT_SIZE);
    let set_expanded = Rc::new(set_expanded);
    let on_click = set_expanded.clone();
    let button = gpui_base::Button::new(id)
        .track_focus(focus)
        .tab_stop(false)
        .accessibility_label("See more")
        .aria_expanded(expanded)
        .on_click(move |_, window, cx| on_click(!expanded, window, cx));
    let button = expand_actions(button, move |expanded, window, cx| {
        set_expanded(expanded, window, cx)
    });
    track_pointer(button, &pointer)
        .relative()
        .flex_none()
        .w(px(ELLIPSIS_WIDTH))
        .min_h(px(ELLIPSIS_MIN_HEIGHT))
        .child(
            canvas(
                |bounds, _, _| bounds,
                move |bounds, _, window, _| {
                    let (inner, _) = inset(bounds, margin, Default::default());
                    chrome.paint(inner, window);
                    if show_focus {
                        paint_focus_visual(inner, radius, focus_margin, &focus_theme, window);
                    }
                },
            )
            .absolute()
            .inset_0()
            .size_full(),
        )
        .font(symbol.font())
        .text_size(symbol.size)
        .line_height(symbol.size)
        .text_color(hsla(theme.color(foreground)))
        .child(glyphs::MORE.char().to_string())
        .into_any_element()
}

/// Paints a `Border` with `CommandBarFlyout` chrome.
fn chrome_layer(chrome: Chrome) -> impl IntoElement {
    canvas(
        |bounds, _, _| bounds,
        move |bounds, _, window, _| chrome.paint(bounds, window),
    )
    .absolute()
    .inset_0()
    .size_full()
}

/// The stop that an arrow key moves to from `current`, or none at an end without `wrap`.
fn next_stop(count: usize, current: Option<usize>, forward: bool, wrap: bool) -> Option<usize> {
    let last = count.checked_sub(1)?;
    match current {
        None => Some(if forward { 0 } else { last }),
        Some(i) if forward && i < last => Some(i + 1),
        Some(i) if !forward && i > 0 => Some(i - 1),
        Some(_) if wrap => Some(if forward { 0 } else { last }),
        Some(_) => None,
    }
}

impl RenderOnce for CommandBarFlyout {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let flyout = FlyoutHandle::keyed(self.id.clone(), window, cx);
        let state =
            window.use_keyed_state((self.id.clone(), "command-bar"), cx, |_, cx| FlyoutState {
                open: false,
                mode: FlyoutShowMode::Transient,
                expanded: false,
                primary_focus: Vec::new(),
                overflow_focus: Vec::new(),
                more_focus: cx.focus_handle(),
            });
        let primary_count = self.primary.len();
        let secondary_count = self.secondary.len();
        state.update(cx, |state, cx| {
            state.primary_focus.truncate(primary_count);
            state.overflow_focus.truncate(secondary_count);
            while state.primary_focus.len() < primary_count {
                state.primary_focus.push(cx.focus_handle());
            }
            while state.overflow_focus.len() < secondary_count {
                state.overflow_focus.push(cx.focus_handle());
            }
        });
        let handle = CommandBarFlyoutHandle {
            flyout: flyout.clone(),
            state: state.clone(),
        };
        for command in self.primary.iter_mut().chain(self.secondary.iter_mut()) {
            command.apply_command();
        }

        // Invoking a command hides the flyout.
        let hide: Action = {
            let handle = handle.clone();
            Rc::new(move |window, cx| handle.hide(window, cx))
        };
        for (index, command) in self.primary.iter().chain(self.secondary.iter()).enumerate() {
            if let Some((accelerators, enabled, action)) = command.accelerators(Some(hide.clone()))
            {
                accelerator::register(
                    (
                        self.id.clone(),
                        SharedString::from(format!("accelerator-{index}")),
                    ),
                    &accelerators,
                    enabled,
                    move |window, cx| action(window, cx),
                    window,
                    cx,
                );
            }
        }

        let (open, mode, expanded) = {
            let s = state.read(cx);
            (s.open, s.mode, s.expanded || self.always_expanded)
        };
        if open
            && !flyout.is_open(cx)
            && let Some(callback) = self.on_open_change.clone()
        {
            window.defer(cx, move |window, cx| callback(true, window, cx));
        }
        // `OpeningOpacityStoryboard`/`ClosingOpacityStoryboard`: a linear fade
        // over `ControlFasterAnimationDuration`.
        let fade = gpui_winui_core::visual_state::duration(
            &theme,
            keys::CONTROL_FASTER_ANIMATION_DURATION,
        );
        // `DoubleAnimation` without an easing function: linear.
        let motion = OverlayMotion::Fade {
            open: fade,
            close: fade,
            spline: (0.0, 0.0, 1.0, 1.0),
        };

        let target = self.target.take();
        let target_handle = handle.clone();
        let close_state = state.clone();
        let on_open_change = self.on_open_change.clone();
        let content_state = state.clone();
        let content_handle = handle.clone();
        let always_expanded = self.always_expanded;
        let id = self.id.clone();
        let primary = self.primary;
        let secondary = self.secondary;
        let key_state = state.clone();
        // The commands that keyboard focus can move to.
        let (primary_stops, overflow_stops) = {
            let state = state.read(cx);
            let stops = |commands: &[CommandBarElement], focus: &[FocusHandle]| {
                commands
                    .iter()
                    .zip(focus)
                    .filter(|(command, _)| command.is_focusable())
                    .map(|(_, focus)| focus.clone())
                    .collect::<Vec<_>>()
            };
            (
                stops(&primary, &state.primary_focus),
                stops(&secondary, &state.overflow_focus),
            )
        };
        let shows_more = !primary.is_empty() && !secondary.is_empty() && !always_expanded;
        FlyoutHost::new(self.id.clone())
            .handle(flyout.clone())
            .target(move |_, window, cx| match target {
                Some(target) => target(&target_handle, window, cx),
                None => div().into_any_element(),
            })
            .presenter(HostPresenter::None)
            .placement(self.placement)
            .show_mode(mode)
            .motion(motion)
            .role(Role::Menu)
            .open(open)
            .on_open_change(move |is_open, window, cx| {
                if !is_open {
                    close_state.update(cx, |state, cx| {
                        state.open = false;
                        cx.notify();
                    });
                }
                if let Some(callback) = &on_open_change {
                    callback(is_open, window, cx);
                }
            })
            .on_key_down(move |event, window, cx| {
                if event.keystroke.modifiers.modified() {
                    return false;
                }
                // `CommandBarFlyoutCommandBar::OnKeyDown`: Left and Right move along the
                // bar, Up and Down through every command, expanding the bar when needed.
                let mut stops = primary_stops.clone();
                if shows_more {
                    stops.push(key_state.read(cx).more_focus.clone());
                }
                let in_overflow = overflow_stops.iter().any(|f| f.is_focused(window));
                let (forward, wrap) = match event.keystroke.key.as_str() {
                    "left" | "right" if in_overflow => return false,
                    "left" => (false, false),
                    "right" => (true, false),
                    "up" => (false, true),
                    "down" => (true, true),
                    _ => return false,
                };
                let bar_count = stops.len();
                if wrap {
                    stops.extend(overflow_stops.iter().cloned());
                }
                let current = stops.iter().position(|f| f.is_focused(window));
                let Some(next) = next_stop(stops.len(), current, forward, wrap) else {
                    return !stops.is_empty();
                };
                if next >= bar_count && !key_state.read(cx).expanded {
                    key_state.update(cx, |state, cx| {
                        state.expanded = true;
                        cx.notify();
                    });
                }
                stops[next].focus(window, cx);
                true
            })
            .content(move |host, window, cx| {
                let theme = gpui_winui_core::theme(cx).clone();
                let s = content_state.read(cx);
                let (primary_focus, overflow_focus, more_focus) = (
                    s.primary_focus.clone(),
                    s.overflow_focus.clone(),
                    s.more_focus.clone(),
                );
                let style = theme.control_style(
                    "CommandBarFlyoutCommandBar",
                    Some(styles::DEFAULT_COMMAND_BAR_FLYOUT_COMMAND_BAR_STYLE),
                );
                // `CommandBarFlyoutSystemBackdrop` (`AcrylicBackgroundFillColorDefaultBackdrop`)
                // draws behind the transparent `CommandBarFlyoutBackground`.
                let background = theme.brush(keys::ACRYLIC_BACKGROUND_FILL_COLOR_DEFAULT_BRUSH);
                let border_brush = style
                    .brush("BorderBrush")
                    .unwrap_or_else(|| theme.brush(keys::COMMAND_BAR_FLYOUT_BORDER_BRUSH));
                let border = theme.thickness(keys::COMMAND_BAR_FLYOUT_BORDER_THEME_THICKNESS);
                let radius = style
                    .corner_radius("CornerRadius")
                    .unwrap_or_else(|| theme.corner_radius(keys::OVERLAY_CORNER_RADIUS));
                let foreground = style.brush("Foreground").map_or_else(
                    || theme.color(keys::COMMAND_BAR_FLYOUT_FOREGROUND),
                    |b| b.representative_color(),
                );
                let has_primary = !primary.is_empty();
                let show_overflow = expanded && !secondary.is_empty();
                let up = host.resolved_placement(cx) == Some(Placement::Top);
                let top = CornerRadius::new(radius.top_left, radius.top_right, 0.0, 0.0);
                let bottom = CornerRadius::new(0.0, 0.0, radius.bottom_right, radius.bottom_left);
                let (primary_radius, overflow_radius, overflow_border) =
                    match (show_overflow && has_primary, up) {
                        (false, _) => (radius, radius, border),
                        (true, false) => (
                            top,
                            bottom,
                            theme.thickness(keys::COMMAND_BAR_FLYOUT_BORDER_DOWN_THEME_THICKNESS),
                        ),
                        (true, true) => (
                            bottom,
                            top,
                            theme.thickness(keys::COMMAND_BAR_FLYOUT_BORDER_UP_THEME_THICKNESS),
                        ),
                    };

                let hide_for_items = {
                    let handle = content_handle.clone();
                    Rc::new(move |window: &mut Window, cx: &mut App| handle.hide(window, cx))
                        as Action
                };
                let mut bar = None;
                if has_primary {
                    let mut items = div()
                        .flex()
                        .flex_row()
                        .h(px(PRIMARY_HEIGHT))
                        .ml(px(PRIMARY_MARGIN.left))
                        .mt(px(PRIMARY_MARGIN.top))
                        .mr(px(PRIMARY_MARGIN.right))
                        .mb(px(PRIMARY_MARGIN.bottom));
                    for (index, command) in primary.into_iter().enumerate() {
                        items = items.child(command.place(
                            Presentation::FlyoutPrimary,
                            SeparatorState::FullSize,
                            primary_focus.get(index),
                            Some(hide_for_items.clone()),
                            host,
                        ));
                    }
                    let mut row = div()
                        .relative()
                        .flex()
                        .flex_row()
                        .justify_between()
                        .pl(px(border.left))
                        .pt(px(border.top))
                        .pr(px(border.right))
                        .pb(px(border.bottom))
                        .child(chrome_layer(Chrome {
                            background: background.clone(),
                            background_sizing: BackgroundSizing::OuterBorderEdge,
                            border_brush: border_brush.clone(),
                            border_thickness: border,
                            corner_radius: primary_radius,
                        }))
                        .child(items);
                    if !secondary.is_empty() && !always_expanded {
                        let toggle_state = content_state.clone();
                        row = row.child(more_button(
                            "MoreButton".into(),
                            &more_focus,
                            expanded,
                            move |expanded, _, cx| {
                                toggle_state.update(cx, |state, cx| {
                                    state.expanded = expanded;
                                    cx.notify();
                                })
                            },
                            window,
                            cx,
                        ));
                    } else {
                        row = row.child(div().flex_none().w(px(MORE_COLUMN_MIN_WIDTH)));
                    }
                    bar = Some(row);
                }
                let overflow = show_overflow.then(|| {
                    let toggles = secondary.iter().any(CommandBarElement::is_toggle);
                    let icons = secondary.iter().any(CommandBarElement::has_icon);
                    let presenter = theme.control_style(
                        "CommandBarOverflowPresenter",
                        Some(styles::COMMAND_BAR_FLYOUT_COMMAND_BAR_OVERFLOW_PRESENTER_STYLE),
                    );
                    let number = |name: &str| presenter.number(name).map(|v| v as f32);
                    let mut list = div()
                        .id((id.clone(), "SecondaryItemsControl"))
                        .relative()
                        .flex()
                        .flex_col()
                        .overflow_y_scroll()
                        .pl(px(overflow_border.left + OVERFLOW_ITEMS_MARGIN))
                        .pt(px(overflow_border.top + OVERFLOW_ITEMS_MARGIN))
                        .pr(px(overflow_border.right + OVERFLOW_ITEMS_MARGIN))
                        .pb(px(overflow_border.bottom + OVERFLOW_ITEMS_MARGIN))
                        .child(chrome_layer(Chrome {
                            background: background.clone(),
                            background_sizing: BackgroundSizing::OuterBorderEdge,
                            border_brush: border_brush.clone(),
                            border_thickness: overflow_border,
                            corner_radius: overflow_radius,
                        }));
                    if let Some(min) = number("MinWidth") {
                        list = list.min_w(px(min));
                    }
                    if let Some(max) = number("MaxWidth") {
                        list = list.max_w(px(max));
                    }
                    if let Some(max) = number("MaxHeight") {
                        list = list.max_h(px(max));
                    }
                    list.children(secondary.into_iter().enumerate().map(|(index, command)| {
                        command.place(
                            Presentation::FlyoutOverflow { toggles, icons },
                            SeparatorState::Overflow,
                            overflow_focus.get(index),
                            Some(hide_for_items.clone()),
                            host,
                        )
                    }))
                });

                // One shadow behind the bar and the overflow presenter.
                let variant = theme.variant();
                let shadow_radius = radius;
                let shadow = canvas(
                    |bounds: Bounds<Pixels>, _, _| bounds,
                    move |bounds, _, window, _| {
                        paint_theme_shadow(
                            bounds,
                            shadow_radius,
                            elevation_depth(0),
                            variant,
                            window,
                        )
                    },
                )
                .absolute()
                .inset_0()
                .size_full();
                let mut column = div()
                    .relative()
                    .flex()
                    .flex_col()
                    .text_color(hsla(foreground))
                    .child(shadow);
                let style_max = style.number("MaxWidth").map(|v| v as f32);
                if let Some(max) = style_max {
                    column = column.max_w(px(max));
                }
                if up {
                    column = column.children(overflow).children(bar);
                } else {
                    column = column.children(bar).children(overflow);
                }
                column
            })
    }
}

/// A command of a [`TextCommandBarFlyout`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextCommand {
    /// `Cut`.
    Cut,
    /// `Copy`.
    Copy,
    /// `Paste`.
    Paste,
    /// `Bold`.
    Bold,
    /// `Italic`.
    Italic,
    /// `Underline`.
    Underline,
    /// `Undo`.
    Undo,
    /// `Redo`.
    Redo,
    /// `Select All`.
    SelectAll,
}

impl TextCommand {
    const PRIMARY: [TextCommand; 6] = [
        Self::Cut,
        Self::Copy,
        Self::Paste,
        Self::Bold,
        Self::Italic,
        Self::Underline,
    ];
    const SECONDARY: [TextCommand; 3] = [Self::Undo, Self::Redo, Self::SelectAll];

    fn is_toggle(self) -> bool {
        matches!(self, Self::Bold | Self::Italic | Self::Underline)
    }
}

/// A WinUI `TextCommandBarFlyout`: the commands a text control offers on its
/// selection (`TextCommandBarFlyout.cpp`). Cut, Copy, Paste, and the Bold,
/// Italic, and Underline toggles are primary commands; Undo, Redo, and Select
/// All are secondary. Only the commands the text control reports as available
/// are shown.
pub struct TextCommandBarFlyout {
    id: ElementId,
    available: Vec<TextCommand>,
    checked: Vec<TextCommand>,
    on_command: Option<CommandHandler>,
}

impl TextCommandBarFlyout {
    /// A flyout keyed by `id` that offers `available` commands.
    pub fn new(id: impl Into<ElementId>, available: impl IntoIterator<Item = TextCommand>) -> Self {
        Self {
            id: id.into(),
            available: available.into_iter().collect(),
            checked: Vec::new(),
            on_command: None,
        }
    }

    /// Marks the formatting toggles that apply to the selection.
    pub fn checked(mut self, checked: impl IntoIterator<Item = TextCommand>) -> Self {
        self.checked = checked.into_iter().collect();
        self
    }

    /// Called when a command is invoked.
    pub fn on_command(
        mut self,
        handler: impl Fn(TextCommand, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_command = Some(Rc::new(handler));
        self
    }

    fn element(&self, command: TextCommand) -> CommandBarElement {
        let (label, icon, accelerator) = match command {
            TextCommand::Bold => ("Bold", glyphs::BOLD, Some("B")),
            TextCommand::Italic => ("Italic", glyphs::ITALIC, Some("I")),
            TextCommand::Underline => ("Underline", glyphs::UNDERLINE, Some("U")),
            _ => ("", glyphs::MORE, None),
        };
        let id = (self.id.clone(), SharedString::from(format!("{command:?}")));
        let handler = self.on_command.clone();
        let invoke = move |window: &mut Window, cx: &mut App| {
            if let Some(handler) = &handler {
                handler(command, window, cx);
            }
        };
        if command.is_toggle() {
            let mut button = AppBarToggleButton::new(id)
                .label(label)
                .icon(icon)
                .checked(self.checked.contains(&command))
                .on_change(move |_, window, cx| invoke(window, cx));
            if let Some(key) = accelerator {
                button =
                    button.keyboard_accelerator(accelerator::KeyboardAccelerator::control(key));
            }
            return button.into();
        }
        let kind = match command {
            TextCommand::Cut => StandardUICommandKind::Cut,
            TextCommand::Copy => StandardUICommandKind::Copy,
            TextCommand::Paste => StandardUICommandKind::Paste,
            TextCommand::Undo => StandardUICommandKind::Undo,
            TextCommand::Redo => StandardUICommandKind::Redo,
            _ => StandardUICommandKind::SelectAll,
        };
        let standard = StandardUICommand::new(kind);
        AppBarButton::new(id)
            .command(&standard)
            .on_click(move |window, cx| invoke(window, cx))
            .into()
    }

    /// The `CommandBarFlyout` with the available commands.
    pub fn into_flyout(self) -> CommandBarFlyout {
        let mut flyout = CommandBarFlyout::new(self.id.clone());
        for command in TextCommand::PRIMARY {
            if self.available.contains(&command) {
                flyout = flyout.primary(self.element(command));
            }
        }
        for command in TextCommand::SECONDARY {
            if self.available.contains(&command) {
                flyout = flyout.secondary(self.element(command));
            }
        }
        flyout
    }
}
