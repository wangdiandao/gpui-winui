//! `CommandBar`.
//!
//! Port of `DefaultCommandBarStyle`, `DefaultCommandBarOverflowPresenterStyle`,
//! and `EllipsisButton` in `controls/dev/CommonStyles/CommandBar_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`). Behavior follows
//! `CommandBar_Partial.cpp`: the "See more" button toggles `IsOpen`; a closed
//! `Compact` bar clips its commands to `AppBarThemeCompactHeight` and hides
//! bottom labels, an open bar shows them and draws `CommandBarBackgroundOpen`
//! with the `OpenBorder`; secondary commands, and primary commands that do not
//! fit when `IsDynamicOverflowEnabled` is set, live in the overflow popup under
//! the bar, aligned to its right edge; invoking a command closes the bar; a
//! press outside closes it unless `IsSticky` is set; Left and Right move focus
//! along the bar, and Up and Down move it through the overflow menu.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui::{
    AnyElement, App, Bounds, ElementId, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled,
    Window, canvas, div, px,
};
use gpui_winui_core::{
    focus::paint_focus_visual,
    paint::{BackgroundSizing, Chrome, hsla, inset},
    text::TextSpec,
    theme,
};
use gpui_winui_icons::glyphs;
use gpui_winui_theme::{Brush, Theme, Thickness, keys, styles};

use super::{
    app_bar::{CommandBarDefaultLabelPosition, Presentation},
    app_bar_button::{Action, AppBarButton},
    app_bar_separator::{AppBarSeparator, SeparatorState},
    app_bar_toggle_button::AppBarToggleButton,
};
use crate::common::{
    accelerator::{self, KeyboardAccelerator},
    notify_after_draw,
    overlay::{
        FlyoutHandle, FlyoutHost, FlyoutPlacementMode, HostPresenter, OverlayMotion,
        PresenterChrome,
    },
    pointer::{expand_actions, keyboard_focused, pointer_state, track_pointer},
    style::StyleExt,
};

/// `EllipsisIcon` `FontSize="20"`.
const ELLIPSIS_FONT_SIZE: f32 = 20.0;
/// `OverflowContentTransform` slides the whole overflow height (from
/// `OverflowContentHeight` to 0) on `ControlFastOutSlowInKeySpline`.
const OVERFLOW_CLOSED_RATIO: f32 = 1.0;

/// `CommandBar.ClosedDisplayMode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AppBarClosedDisplayMode {
    /// Icons without labels.
    #[default]
    Compact,
    /// A thin bar with only the "See more" button.
    Minimal,
    /// Not shown.
    Hidden,
}

/// `CommandBar.OverflowButtonVisibility`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CommandBarOverflowButtonVisibility {
    /// Shown when opening the bar reveals something.
    #[default]
    Auto,
    /// Always shown.
    Visible,
    /// Never shown.
    Collapsed,
}

/// A command of a `CommandBar` (`ICommandBarElement`).
pub enum CommandBarElement {
    /// `AppBarButton`.
    Button(Box<AppBarButton>),
    /// `AppBarToggleButton`.
    Toggle(Box<AppBarToggleButton>),
    /// `AppBarSeparator`.
    Separator(AppBarSeparator),
}

impl From<AppBarButton> for CommandBarElement {
    fn from(button: AppBarButton) -> Self {
        Self::Button(Box::new(button))
    }
}

impl From<AppBarToggleButton> for CommandBarElement {
    fn from(button: AppBarToggleButton) -> Self {
        Self::Toggle(Box::new(button))
    }
}

impl From<AppBarSeparator> for CommandBarElement {
    fn from(separator: AppBarSeparator) -> Self {
        Self::Separator(separator)
    }
}

impl CommandBarElement {
    pub(crate) fn has_icon(&self) -> bool {
        match self {
            Self::Button(button) => button.has_icon(),
            Self::Toggle(button) => button.has_icon(),
            Self::Separator(_) => false,
        }
    }

    fn has_label(&self) -> bool {
        match self {
            Self::Button(button) => !button.label.is_empty(),
            Self::Toggle(button) => !button.label.is_empty(),
            Self::Separator(_) => false,
        }
    }

    /// Whether keyboard focus can move to the command.
    pub(crate) fn is_focusable(&self) -> bool {
        match self {
            Self::Button(button) => !button.disabled,
            Self::Toggle(button) => !button.disabled,
            Self::Separator(_) => false,
        }
    }

    pub(crate) fn is_toggle(&self) -> bool {
        matches!(self, Self::Toggle(_))
    }

    fn is_separator(&self) -> bool {
        matches!(self, Self::Separator(_))
    }

    /// Resolves a button's `Command`.
    pub(crate) fn apply_command(&mut self) {
        if let Self::Button(button) = self {
            button.apply_command();
        }
    }

    /// Prepares the element for a bar or an overflow menu: its visual state,
    /// focus, and the action that runs after it is invoked.
    pub(crate) fn place(
        self,
        presentation: Presentation,
        separator: SeparatorState,
        focus: Option<&FocusHandle>,
        on_invoked: Option<Action>,
        owner: &FlyoutHandle,
    ) -> AnyElement {
        match self {
            Self::Button(button) => {
                let mut button = *button;
                button.presentation = Some(presentation);
                button.on_invoked = on_invoked;
                button.owner = Some(owner.clone());
                button.register_accelerators = false;
                if let Some(focus) = focus {
                    button = button.track_focus(focus);
                }
                button.into_any_element()
            }
            Self::Toggle(button) => {
                let mut button = *button;
                button.presentation = Some(presentation);
                button.on_invoked = on_invoked;
                button.register_accelerators = false;
                if let Some(focus) = focus {
                    button = button.track_focus(focus);
                }
                button.into_any_element()
            }
            Self::Separator(mut item) => {
                item.state = separator;
                item.into_any_element()
            }
        }
    }

    /// The accelerators, enabled state, and action of a command.
    pub(crate) fn accelerators(
        &self,
        on_invoked: Option<Action>,
    ) -> Option<(Vec<KeyboardAccelerator>, bool, Action)> {
        let on_invoked =
            on_invoked.filter(|_| !matches!(self, Self::Button(button) if button.has_flyout()));
        let (accelerators, enabled, action) = match self {
            Self::Button(button) => (
                button.accelerators.clone(),
                !button.disabled,
                button.action(),
            ),
            Self::Toggle(button) => (
                button.accelerators.clone(),
                !button.disabled,
                button.action(),
            ),
            Self::Separator(_) => return None,
        };
        let action: Action = Rc::new(move |window, cx| {
            action(window, cx);
            if let Some(invoked) = &on_invoked {
                invoked(window, cx);
            }
        });
        Some((accelerators, enabled, action))
    }
}

type OpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Retained state of a command bar.
struct BarState {
    open: bool,
    /// Widths of the primary commands, measured while they were in the bar.
    widths: Rc<RefCell<Vec<Option<Pixels>>>>,
    /// Width available to the bar, and widths of its content and "See more" button.
    available: Rc<RefCell<Option<Pixels>>>,
    content_width: Rc<Cell<Pixels>>,
    /// Primary commands moved to the overflow menu.
    overflowed: usize,
    primary_focus: Vec<FocusHandle>,
    overflow_focus: Vec<FocusHandle>,
    more_focus: FocusHandle,
    overflow_initial_focus: Option<OverflowInitialFocus>,
}

/// `OverflowInitialFocusItem`: the command that takes focus when the overflow opens.
#[derive(Clone, Copy, PartialEq, Eq)]
enum OverflowInitialFocus {
    First,
    Last,
}

impl OverflowInitialFocus {
    fn of(self, stops: &[FocusHandle]) -> Option<&FocusHandle> {
        match self {
            Self::First => stops.first(),
            Self::Last => stops.last(),
        }
    }
}

/// A WinUI `CommandBar`: a toolbar whose commands move to an overflow menu when they
/// do not fit.
///
/// # Examples
///
/// ```
/// use gpui_winui_controls::menus_toolbars::{AppBarButton, CommandBar};
///
/// fn toolbar() -> CommandBar {
///     CommandBar::new("toolbar")
///         .primary(
///             AppBarButton::new("save")
///                 .label("Save")
///                 .on_click(|_window, _cx| println!("saved")),
///         )
///         .secondary(AppBarButton::new("settings").label("Settings"))
/// }
/// ```
#[derive(IntoElement)]
pub struct CommandBar {
    id: ElementId,
    content: Option<AnyElement>,
    primary: Vec<CommandBarElement>,
    secondary: Vec<CommandBarElement>,
    label_position: CommandBarDefaultLabelPosition,
    closed_display_mode: AppBarClosedDisplayMode,
    overflow_button: CommandBarOverflowButtonVisibility,
    open: Option<bool>,
    sticky: bool,
    dynamic_overflow: bool,
    stretch: bool,
    on_open_change: Option<OpenChange>,
    accessibility_label: Option<SharedString>,
}

impl CommandBar {
    /// A command bar keyed by `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            content: None,
            primary: Vec::new(),
            secondary: Vec::new(),
            label_position: CommandBarDefaultLabelPosition::Bottom,
            closed_display_mode: AppBarClosedDisplayMode::Compact,
            overflow_button: CommandBarOverflowButtonVisibility::Auto,
            open: None,
            sticky: false,
            dynamic_overflow: true,
            stretch: false,
            on_open_change: None,
            accessibility_label: None,
        }
    }

    /// `Content`, shown left of the primary commands.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Adds a primary command.
    pub fn primary(mut self, command: impl Into<CommandBarElement>) -> Self {
        self.primary.push(command.into());
        self
    }

    /// Adds a secondary command, shown in the overflow menu.
    pub fn secondary(mut self, command: impl Into<CommandBarElement>) -> Self {
        self.secondary.push(command.into());
        self
    }

    /// `DefaultLabelPosition`.
    pub fn default_label_position(mut self, position: CommandBarDefaultLabelPosition) -> Self {
        self.label_position = position;
        self
    }

    /// `ClosedDisplayMode`.
    pub fn closed_display_mode(mut self, mode: AppBarClosedDisplayMode) -> Self {
        self.closed_display_mode = mode;
        self
    }

    /// `OverflowButtonVisibility`.
    pub fn overflow_button_visibility(
        mut self,
        visibility: CommandBarOverflowButtonVisibility,
    ) -> Self {
        self.overflow_button = visibility;
        self
    }

    /// Controls `IsOpen`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// `IsSticky`: an open bar ignores presses outside it.
    pub fn sticky(mut self, sticky: bool) -> Self {
        self.sticky = sticky;
        self
    }

    /// `IsDynamicOverflowEnabled` (on by default).
    pub fn dynamic_overflow(mut self, enabled: bool) -> Self {
        self.dynamic_overflow = enabled;
        self
    }

    /// `HorizontalAlignment="Stretch"` with the space given to the bar: the bar
    /// fills its parent's width. By default it sizes to its commands.
    pub fn stretch(mut self, stretch: bool) -> Self {
        self.stretch = stretch;
        self
    }

    /// `Opening`/`Closing`: called with the requested `IsOpen` when the "See
    /// more" button, a command, or a press outside opens or closes the bar.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Sets the accessible name.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

/// Sets the open state and reports the change.
fn set_open(
    state: &gpui::Entity<BarState>,
    callback: &Option<OpenChange>,
    open: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let changed = state.update(cx, |state, cx| {
        let changed = state.open != open;
        state.open = open;
        if !open {
            state.overflow_initial_focus = None;
        }
        cx.notify();
        changed
    });
    if changed && let Some(callback) = callback {
        callback(open, window, cx);
    }
    window.refresh();
}

/// How many primary commands fit in `available`, keeping their order (the
/// last ones move to the overflow menu first).
pub(crate) fn fitting_count(
    widths: &[Option<Pixels>],
    fixed: Pixels,
    more: Pixels,
    available: Pixels,
) -> usize {
    let total: Pixels = widths.iter().map(|w| w.unwrap_or_default()).sum();
    if fixed + total <= available {
        return widths.len();
    }
    // Overflowing commands need the "See more" button.
    let mut used = fixed + more;
    for (index, width) in widths.iter().enumerate() {
        let width = width.unwrap_or_default();
        if used + width > available {
            return index;
        }
        used += width;
    }
    widths.len()
}

/// The "See more" button (`MoreButton`, `EllipsisButton` style).
#[allow(clippy::too_many_arguments)]
fn more_button(
    id: ElementId,
    theme: &Theme,
    focus: &FocusHandle,
    open: bool,
    height: Option<f32>,
    set_open: impl Fn(bool, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let set_open = Rc::new(set_open);
    let on_click = set_open.clone();
    let pointer = pointer_state((id.clone(), "pointer"), window, cx);
    let state = pointer.read(cx).common_state(false);
    let i = match state {
        gpui_winui_core::visual_state::CommonState::Normal => 0,
        gpui_winui_core::visual_state::CommonState::PointerOver => 1,
        gpui_winui_core::visual_state::CommonState::Pressed => 2,
        gpui_winui_core::visual_state::CommonState::Disabled => 3,
    };
    let background = [
        keys::APP_BAR_BUTTON_BACKGROUND,
        keys::APP_BAR_BUTTON_BACKGROUND_POINTER_OVER,
        keys::APP_BAR_BUTTON_BACKGROUND_PRESSED,
        keys::APP_BAR_BUTTON_BACKGROUND_DISABLED,
    ][i];
    let foreground = [
        keys::APP_BAR_BUTTON_FOREGROUND,
        keys::APP_BAR_BUTTON_FOREGROUND_POINTER_OVER,
        keys::APP_BAR_BUTTON_FOREGROUND_PRESSED,
        keys::APP_BAR_BUTTON_FOREGROUND_DISABLED,
    ][i];
    let chrome = Chrome {
        background: theme.brush(background),
        background_sizing: BackgroundSizing::InnerBorderEdge,
        border_brush: theme.brush(keys::APP_BAR_BUTTON_BORDER_BRUSH),
        border_thickness: Thickness::default(),
        corner_radius: theme.corner_radius(keys::CONTROL_CORNER_RADIUS),
    };
    let margin = theme.thickness(keys::APP_BAR_ELLIPSIS_BUTTON_INNER_BORDER_MARGIN);
    let show_focus = keyboard_focused(focus, window);
    let focus_theme = theme.clone();
    let radius = chrome.corner_radius;
    let paint = canvas(
        |bounds, _, _| bounds,
        move |bounds, _, window, _| {
            let (inner, _) = inset(bounds, margin, Default::default());
            chrome.paint(inner, window);
            if show_focus {
                paint_focus_visual(
                    inner,
                    radius,
                    Thickness::uniform(-3.0),
                    &focus_theme,
                    window,
                );
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full();
    let symbol = TextSpec::symbol(theme, ELLIPSIS_FONT_SIZE);
    let diameter = theme.double(keys::APP_BAR_EXPAND_BUTTON_CIRCLE_DIAMETER) as f32;
    let width = theme.double(keys::APP_BAR_EXPAND_BUTTON_THEME_WIDTH) as f32;
    let min_height = theme.double(keys::APP_BAR_THEME_COMPACT_HEIGHT) as f32;
    let button = gpui_base::Button::new(id)
        .track_focus(focus)
        .accessibility_label("See more")
        .aria_expanded(open)
        .on_click(move |_, window, cx| on_click(!open, window, cx));
    let button = expand_actions(button, move |open, window, cx| set_open(open, window, cx));
    let mut button = track_pointer(button, &pointer)
        .relative()
        .flex_none()
        .w(px(width))
        .child(paint)
        .child(
            // The `ContentPresenter` fills the margin box and centers the icon.
            div()
                .absolute()
                .left(px(margin.left))
                .top(px(margin.top))
                .right(px(margin.right))
                .bottom(px(margin.bottom))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .h(px(diameter))
                        .flex()
                        .items_center()
                        .font(symbol.font())
                        .text_size(symbol.size)
                        .line_height(px(diameter))
                        .text_color(hsla(theme.color(foreground)))
                        .child(glyphs::MORE.char().to_string()),
                ),
        );
    button = match height {
        Some(height) => button.h(px(height)),
        None => button.h(px(min_height)),
    };
    button.into_any_element()
}

impl RenderOnce for CommandBar {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let style = theme.control_style("CommandBar", Some(styles::DEFAULT_COMMAND_BAR_STYLE));
        let state = window.use_keyed_state((self.id.clone(), "bar"), cx, |_, cx| BarState {
            open: false,
            widths: Rc::default(),
            available: Rc::default(),
            content_width: Rc::default(),
            overflowed: 0,
            primary_focus: Vec::new(),
            overflow_focus: Vec::new(),
            more_focus: cx.focus_handle(),
            overflow_initial_focus: None,
        });
        if let Some(open) = self.open
            && open != state.read(cx).open
        {
            state.update(cx, |state, _| state.open = open);
        }
        for command in self.primary.iter_mut().chain(self.secondary.iter_mut()) {
            command.apply_command();
        }

        let open = state.read(cx).open;
        let callback = self.on_open_change.clone();
        let close: Action = {
            let state = state.clone();
            let callback = callback.clone();
            Rc::new(move |window, cx| set_open(&state, &callback, false, window, cx))
        };

        // Accelerators of every command work while the bar is rendered.
        for (index, command) in self.primary.iter().chain(self.secondary.iter()).enumerate() {
            if let Some((accelerators, enabled, action)) = command.accelerators(Some(close.clone()))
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

        // Dynamic overflow: keep the primary commands that fit.
        let primary_count = self.primary.len();
        let (widths, available, content_width) = {
            let s = state.read(cx);
            (
                s.widths.clone(),
                s.available.clone(),
                s.content_width.clone(),
            )
        };
        let mode = self.closed_display_mode;
        let labels_hidden_when_closed = self.label_position
            == CommandBarDefaultLabelPosition::Bottom
            && self.primary.iter().any(CommandBarElement::has_label);
        // Whether the "See more" button shows even if every primary command fits.
        let always_more = match self.overflow_button {
            CommandBarOverflowButtonVisibility::Visible => true,
            CommandBarOverflowButtonVisibility::Collapsed => false,
            CommandBarOverflowButtonVisibility::Auto => {
                !self.secondary.is_empty()
                    || mode != AppBarClosedDisplayMode::Compact
                    || labels_hidden_when_closed
            }
        };
        {
            let mut widths = widths.borrow_mut();
            widths.resize(primary_count, None);
        }
        let mut visible = primary_count;
        if self.dynamic_overflow
            && let Some(available) = *available.borrow()
        {
            let more = match self.overflow_button {
                CommandBarOverflowButtonVisibility::Collapsed => 0.0,
                _ => theme.double(keys::APP_BAR_EXPAND_BUTTON_THEME_WIDTH) as f32,
            };
            let padding = style.thickness("Padding").unwrap_or_default();
            // A stretched bar without content gives that column only its spare width.
            let content = if self.stretch && self.content.is_none() {
                px(0.0)
            } else {
                content_width.get()
            };
            let fixed = content + px(padding.left + padding.right);
            visible = if always_more {
                fitting_count(&widths.borrow(), fixed + px(more), px(0.0), available)
            } else {
                fitting_count(&widths.borrow(), fixed, px(more), available)
            };
        }
        state.update(cx, |state, cx| {
            state.overflowed = primary_count - visible;
            state.primary_focus.truncate(primary_count);
            while state.primary_focus.len() < primary_count {
                state.primary_focus.push(cx.focus_handle());
            }
        });

        let mut overflow_items: Vec<CommandBarElement> = Vec::new();
        let mut primary_items = Vec::new();
        let focusable: Vec<usize> = self
            .primary
            .iter()
            .enumerate()
            .filter(|(index, command)| *index < visible && command.is_focusable())
            .map(|(index, _)| index)
            .collect();
        for (index, command) in self.primary.into_iter().enumerate() {
            if index < visible {
                primary_items.push(command);
            } else {
                overflow_items.push(command);
            }
        }
        // Drop separators left at the end of the bar.
        while primary_items
            .last()
            .is_some_and(CommandBarElement::is_separator)
            && visible < primary_count
        {
            overflow_items.insert(0, primary_items.pop().expect("checked"));
        }
        if !overflow_items.is_empty() && !self.secondary.is_empty() {
            overflow_items
                .push(AppBarSeparator::new((self.id.clone(), "overflow-separator")).into());
        }
        overflow_items.extend(self.secondary);

        let hidden = !open && mode == AppBarClosedDisplayMode::Hidden;
        let show_more = !hidden
            && (always_more
                || (self.overflow_button == CommandBarOverflowButtonVisibility::Auto
                    && !overflow_items.is_empty()));

        let compact_height = theme.double(keys::APP_BAR_THEME_COMPACT_HEIGHT) as f32;
        let full_height = theme.double(keys::APP_BAR_THEME_MIN_HEIGHT) as f32;
        let minimal_height = theme.double(keys::APP_BAR_THEME_MINIMAL_HEIGHT) as f32;
        let (presentation, separator, bar_height) = match (self.label_position, open) {
            (CommandBarDefaultLabelPosition::Right, _) => (
                Presentation::LabelOnRight,
                SeparatorState::FullSize,
                compact_height,
            ),
            (CommandBarDefaultLabelPosition::Collapsed, _) => (
                Presentation::LabelCollapsed,
                SeparatorState::FullSize,
                compact_height,
            ),
            (CommandBarDefaultLabelPosition::Bottom, false) => (
                Presentation::Compact,
                SeparatorState::Compact,
                compact_height,
            ),
            (CommandBarDefaultLabelPosition::Bottom, true) => (
                Presentation::FullSize,
                SeparatorState::FullSize,
                if primary_items.iter().any(CommandBarElement::has_label) {
                    full_height
                } else {
                    compact_height
                },
            ),
        };
        // The height the bar occupies in layout; an open bar overlays what follows.
        let layout_height = match (open, mode) {
            (false, AppBarClosedDisplayMode::Minimal) => minimal_height,
            (false, AppBarClosedDisplayMode::Hidden) => 0.0,
            (_, AppBarClosedDisplayMode::Compact) => compact_height,
            (true, AppBarClosedDisplayMode::Minimal) => minimal_height,
            (true, AppBarClosedDisplayMode::Hidden) => 0.0,
        };
        let visible_height = if open {
            bar_height.max(layout_height)
        } else {
            layout_height
        };
        let show_primary = open || mode == AppBarClosedDisplayMode::Compact;

        let handle = FlyoutHandle::keyed((self.id.clone(), "overflow"), window, cx);

        // The bar: content, primary commands, and the "See more" button.
        let padding = style.thickness("Padding").unwrap_or_default();
        let focus_list = state.read(cx).primary_focus.clone();
        let more_focus = state.read(cx).more_focus.clone();
        let mut row = div()
            .flex()
            .flex_row()
            .h(px(visible_height))
            .overflow_hidden();
        {
            let measure_state = state.clone();
            let mut content = div()
                .relative()
                .flex()
                .pl(px(padding.left))
                .pt(px(padding.top))
                .pr(px(padding.right))
                .pb(px(padding.bottom))
                .child(
                    canvas(
                        move |bounds: Bounds<Pixels>, window, cx| {
                            let width = bounds.size.width - px(padding.left + padding.right);
                            if content_width.replace(width) != width {
                                notify_after_draw(&measure_state, window, cx);
                            }
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .inset_0()
                    .size_full(),
                );
            if self.stretch {
                content = content.flex_1();
            }
            if show_primary {
                content = content.children(self.content.take());
            }
            row = row.child(content);
        }
        if show_primary {
            let mut items = div().flex().flex_row().flex_none();
            for (index, command) in primary_items.into_iter().enumerate() {
                let widths = widths.clone();
                let measure_state = state.clone();
                let measure = canvas(
                    move |bounds: Bounds<Pixels>, window, cx| {
                        let width = Some(bounds.size.width);
                        if let Some(slot) = widths.borrow_mut().get_mut(index)
                            && *slot != width
                        {
                            *slot = width;
                            notify_after_draw(&measure_state, window, cx);
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0()
                .size_full();
                items = items.child(div().relative().flex().child(measure).child(command.place(
                    presentation,
                    separator,
                    focus_list.get(index),
                    Some(close.clone()),
                    &handle,
                )));
            }
            row = row.child(items);
        }
        if show_more {
            let toggle_state = state.clone();
            let toggle_callback = callback.clone();
            let has_overflow = !overflow_items.is_empty();
            row = row.child(more_button(
                "MoreButton".into(),
                &theme,
                &more_focus,
                open,
                open.then_some(visible_height),
                move |open, window, cx| {
                    let keyboard = window.last_input_was_keyboard();
                    toggle_state.update(cx, |state, _| {
                        state.overflow_initial_focus = (open && keyboard && has_overflow)
                            .then_some(OverflowInitialFocus::First)
                    });
                    set_open(&toggle_state, &toggle_callback, open, window, cx);
                },
                window,
                cx,
            ));
        } else {
            // `AppBarMoreButtonColumnMinWidth`.
            row = row.child(div().flex_none().w(px(
                theme.double(keys::APP_BAR_MORE_BUTTON_COLUMN_MIN_WIDTH) as f32,
            )));
        }

        // Closed: `CommandBarBackground`. Open: `CommandBarBackgroundOpen`, the
        // `ContentRoot` takes the bar's `CornerRadius`, and the `OpenBorder` shows.
        let corner_radius = style.corner_radius("CornerRadius").unwrap_or_default();
        let chrome = if open {
            Chrome {
                background: theme.brush(keys::COMMAND_BAR_BACKGROUND_OPEN),
                background_sizing: BackgroundSizing::InnerBorderEdge,
                border_brush: theme.brush(keys::COMMAND_BAR_BORDER_BRUSH_OPEN),
                border_thickness: theme.thickness(keys::COMMAND_BAR_BORDER_THICKNESS_OPEN),
                corner_radius,
            }
        } else {
            Chrome {
                background: style
                    .brush("Background")
                    .unwrap_or_else(|| theme.brush(keys::COMMAND_BAR_BACKGROUND)),
                background_sizing: BackgroundSizing::OuterBorderEdge,
                border_brush: Brush::Solid(Default::default()),
                border_thickness: Thickness::default(),
                corner_radius: Default::default(),
            }
        };
        let paint = canvas(
            |bounds, _, _| bounds,
            move |bounds, _, window, _| chrome.paint(bounds, window),
        )
        .absolute()
        .inset_0()
        .size_full();
        let foreground = style.brush("Foreground").map_or_else(
            || theme.color(keys::COMMAND_BAR_FOREGROUND),
            |b| b.representative_color(),
        );

        // Left and Right move focus along the bar.
        let mut stops: Vec<FocusHandle> = focusable
            .iter()
            .filter(|_| show_primary)
            .filter_map(|index| focus_list.get(*index).cloned())
            .collect();
        if show_more {
            stops.push(more_focus.clone());
        }
        // The overflow commands that take focus, in order.
        let overflow_count = overflow_items.len();
        state.update(cx, |state, cx| {
            state.overflow_focus.truncate(overflow_count);
            while state.overflow_focus.len() < overflow_count {
                state.overflow_focus.push(cx.focus_handle());
            }
        });
        let overflow_focus = state.read(cx).overflow_focus.clone();
        let overflow_stops: Rc<Vec<FocusHandle>> = Rc::new(
            overflow_items
                .iter()
                .zip(&overflow_focus)
                .filter(|(command, _)| command.is_focusable())
                .map(|(_, focus)| focus.clone())
                .collect(),
        );
        let key_state = state.clone();
        let key_callback = callback.clone();
        let key_more = show_more.then(|| more_focus.clone());
        let key_stops = overflow_stops.clone();
        let sticky = self.sticky;
        let bar_id = self.id.clone();
        let owned = handle.owned_bounds(cx);
        let bar = div()
            .id((self.id.clone(), "ContentRoot"))
            .role(Role::Toolbar)
            .relative()
            .flex()
            .flex_col()
            .when_stretch(self.stretch)
            .text_color(hsla(foreground))
            .child(paint)
            .child(
                canvas(
                    move |bounds, _, _| owned.borrow_mut().push(bounds),
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .child(row)
            .on_key_down(move |event, window, cx| {
                let key = event.keystroke.key.as_str();
                if event.keystroke.modifiers.modified() {
                    return;
                }
                match key {
                    "left" | "right" => {
                        let Some(current) = stops.iter().position(|f| f.is_focused(window)) else {
                            return;
                        };
                        let next = if key == "right" {
                            (current + 1).min(stops.len() - 1)
                        } else {
                            current.saturating_sub(1)
                        };
                        stops[next].focus(window, cx);
                        cx.stop_propagation();
                    }
                    // `OnUpDownKeyDown`: into the overflow, opening it if needed.
                    "up" | "down"
                        if overflow_count > 0
                            && key_more
                                .as_ref()
                                .is_some_and(|more| more.is_focused(window)) =>
                    {
                        let item = if key == "up" {
                            OverflowInitialFocus::Last
                        } else {
                            OverflowInitialFocus::First
                        };
                        if !key_state.read(cx).open {
                            key_state.update(cx, |state, _| {
                                state.overflow_initial_focus = Some(item);
                            });
                            set_open(&key_state, &key_callback, true, window, cx);
                        } else if let Some(focus) = item.of(&key_stops) {
                            focus.focus(window, cx);
                        }
                        cx.stop_propagation();
                    }
                    // A sticky bar closes only when the application closes it.
                    "escape" if key_state.read(cx).open && !sticky => {
                        set_open(&key_state, &key_callback, false, window, cx);
                        cx.stop_propagation();
                    }
                    _ => {}
                }
            });
        let bar = match self.accessibility_label.clone() {
            Some(label) => bar.aria_label(label),
            None => bar,
        };

        // The overflow menu.
        let toggles = overflow_items.iter().any(CommandBarElement::is_toggle);
        let icons = overflow_items.iter().any(CommandBarElement::has_icon);
        let mut chrome = PresenterChrome::from_style(
            &theme,
            "CommandBarOverflowPresenter",
            Some(styles::DEFAULT_COMMAND_BAR_OVERFLOW_PRESENTER_STYLE),
        );
        chrome.chrome.border_thickness =
            theme.thickness(keys::COMMAND_BAR_OVERFLOW_PRESENTER_BORDER_THICKNESS);
        let items_margin = theme.thickness(keys::COMMAND_BAR_OVERFLOW_PRESENTER_MARGIN);
        chrome.padding = Thickness::new(
            chrome.padding.left + items_margin.left,
            chrome.padding.top + items_margin.top,
            chrome.padding.right + items_margin.right,
            chrome.padding.bottom + items_margin.bottom,
        );
        chrome.min_width = Some(theme.double(keys::COMMAND_BAR_OVERFLOW_MIN_WIDTH) as f32);
        chrome.max_height = Some(theme.double(keys::COMMAND_BAR_OVERFLOW_MAX_HEIGHT) as f32);

        let dismiss_state = state.clone();
        let dismiss_callback = callback.clone();
        let content_state = state.clone();
        let nav_stops = overflow_stops.clone();
        let nav_more = show_more.then_some(more_focus);
        let host = FlyoutHost::new((self.id.clone(), "overflow"))
            .handle(handle)
            .target(move |_, _, _| bar)
            .presenter(HostPresenter::Surface(Box::new(chrome)))
            .placement(FlyoutPlacementMode::BottomEdgeAlignedRight)
            .placement_margin(0.0)
            .motion(OverlayMotion::Menu {
                closed_ratio: OVERFLOW_CLOSED_RATIO,
            })
            .light_dismiss(!self.sticky)
            .open(open && overflow_count > 0)
            .role(Role::Menu)
            .on_open_change(move |is_open, window, cx| {
                if !is_open {
                    set_open(&dismiss_state, &dismiss_callback, false, window, cx);
                }
            })
            .on_key_down(move |event, window, cx| {
                let key = event.keystroke.key.as_str();
                if event.keystroke.modifiers.modified() {
                    return false;
                }
                let last = nav_stops.len().checked_sub(1);
                let current = nav_stops.iter().position(|f| f.is_focused(window));
                // `ShiftFocusVerticallyInOverflow`: past either end is the expand button.
                let next = match (key, current) {
                    ("down", Some(i)) => nav_stops.get(i + 1).or(nav_more.as_ref()),
                    ("up", Some(0)) => nav_more.as_ref(),
                    ("up", Some(i)) => nav_stops.get(i - 1),
                    ("down", None) | ("home", _) => nav_stops.first(),
                    ("up", None) | ("end", _) => last.and_then(|last| nav_stops.get(last)),
                    ("escape", _) if sticky => nav_more.as_ref(),
                    _ => return false,
                };
                if let Some(next) = next {
                    next.focus(window, cx);
                }
                true
            })
            .content(move |owner, window, cx| {
                let initial =
                    content_state.update(cx, |state, _| state.overflow_initial_focus.take());
                if let Some(focus) = initial.and_then(|item| item.of(&overflow_stops)).cloned() {
                    window.defer(cx, move |window, cx| focus.focus(window, cx));
                }
                div()
                    .id((bar_id.clone(), "SecondaryItemsControl"))
                    .flex()
                    .flex_col()
                    .children(
                        overflow_items
                            .into_iter()
                            .enumerate()
                            .map(|(index, command)| {
                                command.place(
                                    Presentation::Overflow { toggles, icons },
                                    SeparatorState::Overflow,
                                    overflow_focus.get(index),
                                    Some(close.clone()),
                                    owner,
                                )
                            }),
                    )
            });

        // The bar occupies `layout_height`; an open bar's extra height overlaps
        // what follows, as the template's `ContentRoot` does.
        let available_cell = available.clone();
        let measure_state = state.clone();
        let mut root = div()
            .relative()
            .flex()
            .flex_row()
            .w_full()
            .h(px(layout_height))
            .child(
                canvas(
                    move |bounds: Bounds<Pixels>, window, cx| {
                        let width = Some(bounds.size.width);
                        if available_cell.replace(width) != width {
                            notify_after_draw(&measure_state, window, cx);
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0()
                .size_full(),
            );
        let host = div().flex().flex_none().h(px(visible_height)).child(host);
        root = root.child(if self.stretch { host.flex_1() } else { host });
        root
    }
}

trait WhenStretch {
    fn when_stretch(self, stretch: bool) -> Self;
}

impl<E: Styled> WhenStretch for E {
    fn when_stretch(self, stretch: bool) -> Self {
        if stretch {
            self.flex_1()
        } else {
            self.flex_none()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dynamic_overflow_keeps_leading_commands() {
        let w = |v: f32| Some(px(v));
        let widths = [w(68.0), w(68.0), w(68.0)];
        assert_eq!(fitting_count(&widths, px(4.0), px(48.0), px(300.0)), 3);
        // 4 + 48 + 68 * 2 = 188 fits; a third does not.
        assert_eq!(fitting_count(&widths, px(4.0), px(48.0), px(200.0)), 2);
        assert_eq!(fitting_count(&widths, px(4.0), px(48.0), px(60.0)), 0);
    }
}
