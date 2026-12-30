//! `MenuFlyout` and its items.
//!
//! Port of `DefaultMenuFlyoutPresenterStyle`, `DefaultMenuFlyoutItemStyle`,
//! `DefaultToggleMenuFlyoutItemStyle`, `DefaultMenuFlyoutSubItemStyle`, and the
//! `MenuFlyoutSeparator` style in
//! `controls/dev/CommonStyles/MenuFlyout_themeresources.xaml`, and
//! `DefaultRadioMenuFlyoutItemStyle` in
//! `controls/dev/RadioMenuFlyoutItem/RadioMenuFlyoutItem_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`). Behavior follows
//! `MenuFlyout_Partial.cpp`, `MenuFlyoutPresenter_Partial.cpp`,
//! `MenuFlyoutItem_Partial.cpp`, and `CascadingMenuHelper.cpp`: items take the
//! `NarrowPadding` state (mouse, pen, and keyboard), the check and icon
//! placeholders line up text across the menu, the keyboard moves through
//! enabled items and wraps, and a submenu opens after the menu show delay, or
//! with Enter, Space, or Right, overlapping its owner by 4 px.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, Bounds, ElementId, InteractiveElement, IntoElement, KeyDownEvent, MouseButton,
    ParentElement, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled,
    Toggled, Window, canvas, deferred, div, point, prelude::FluentBuilder as _, px,
};
use gpui_base::{POPUP_PRIORITY, Positioner};
use gpui_winui_core::{
    focus::paint_focus_visual,
    paint::{BackgroundSizing, Chrome, hsla},
    shadow::elevation_depth,
    text::{TextSpec, TypeRamp},
    theme,
    visual_state::CommonState,
};
use gpui_winui_icons::Glyph;
use gpui_winui_theme::{Brush, ResourceKey, Style, Theme, Thickness, keys, styles};

pub use crate::common::accelerator::KeyboardAccelerator;
use crate::common::{
    accelerator,
    overlay::{
        FlyoutHandle, FlyoutHost, FlyoutPlacementMode, FlyoutShowMode, HostPresenter,
        OverlayMotion, OverlaySurface, PresenterChrome, menu_closing, menu_opening,
    },
    pointer::{expand_actions, pointer_state, track_pointer_with_hover},
    style::StyleExt,
};

/// `DefaultMenuShowDelay`: the Windows default of the `MenuShowDelay` setting
/// that `CascadingMenuHelper` waits before opening a submenu under the pointer.
const MENU_SHOW_DELAY: Duration = Duration::from_millis(400);
/// `CascadingMenuHelper::m_subMenuOverlapPixels`.
const SUB_MENU_OVERLAP: f32 = 4.0;
/// `ClosedRatio` that `MenuFlyout::PreparePopupTheme` gives its transition.
const MENU_CLOSED_RATIO: f32 = 0.5;
/// `ClosedRatio` of the transition of a submenu.
const SUB_MENU_CLOSED_RATIO: f32 = 0.67;
/// Glyph sizes in the item templates (`CheckGlyph`/`SubItemChevron` `FontSize="12"`,
/// `IconRoot` `Width="16" Height="16"`, check `Margin="0,0,16,0"`).
const CHECK_GLYPH_SIZE: f32 = 12.0;
const CHECK_GLYPH_MARGIN: f32 = 16.0;
const ICON_SIZE: f32 = 16.0;
/// `KeyboardAcceleratorTextBlock` `Margin="24,4,0,0"` (`24,0,0,0` in toggle and radio items).
const ACCELERATOR_MARGIN: f32 = 24.0;
/// `RadioMenuFlyoutItem` `CheckGlyph` (`&#xE915;`).
const RADIO_GLYPH: Glyph = Glyph::new('\u{E915}');
/// `ToggleMenuFlyoutItem` `CheckGlyph` (`&#xE73E;`).
const CHECK_GLYPH: Glyph = gpui_winui_icons::glyphs::CHECK_MARK;
/// `SubItemChevron` (`&#xE974;`).
const CHEVRON_GLYPH: Glyph = gpui_winui_icons::glyphs::CHEVRON_RIGHT_MED;

type Action = Rc<dyn Fn(&mut Window, &mut App)>;
type Navigate = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type ToggleAction = Rc<dyn Fn(bool, &mut Window, &mut App)>;

#[derive(Clone, Default)]
struct Common {
    text: SharedString,
    icon: Option<Glyph>,
    accelerator: Option<SharedString>,
    accelerator_keys: Vec<KeyboardAccelerator>,
    disabled: bool,
}

macro_rules! common_builders {
    () => {
        /// `Icon` (a `FontIcon`/`SymbolIcon` glyph).
        pub fn icon(mut self, glyph: Glyph) -> Self {
            self.common.icon = Some(glyph);
            self
        }

        /// A `KeyboardAccelerator`: shown as accelerator text, and invoking the
        /// item while the menu's owner is rendered.
        pub fn keyboard_accelerator(mut self, accelerator: KeyboardAccelerator) -> Self {
            if self.common.accelerator.is_none() {
                self.common.accelerator = Some(accelerator.text());
            }
            self.common.accelerator_keys.push(accelerator);
            self
        }

        /// `KeyboardAcceleratorTextOverride`.
        pub fn keyboard_accelerator_text(mut self, text: impl Into<SharedString>) -> Self {
            self.common.accelerator = Some(text.into());
            self
        }

        /// Sets `IsEnabled` to the opposite of `disabled`.
        pub fn disabled(mut self, disabled: bool) -> Self {
            self.common.disabled = disabled;
            self
        }
    };
}

/// `MenuFlyoutItem`.
#[derive(Clone)]
pub struct MenuFlyoutItem {
    common: Common,
    on_click: Option<Action>,
}

impl MenuFlyoutItem {
    /// An item with `Text`.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            common: Common {
                text: text.into(),
                ..Common::default()
            },
            on_click: None,
        }
    }

    common_builders!();

    /// `Click`.
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

/// `ToggleMenuFlyoutItem`.
#[derive(Clone)]
pub struct ToggleMenuFlyoutItem {
    common: Common,
    checked: bool,
    on_change: Option<ToggleAction>,
}

impl ToggleMenuFlyoutItem {
    /// An unchecked item with `Text`.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            common: Common {
                text: text.into(),
                ..Common::default()
            },
            checked: false,
            on_change: None,
        }
    }

    common_builders!();

    /// `IsChecked`.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Called with the requested `IsChecked` when the item is invoked.
    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

/// `RadioMenuFlyoutItem`.
#[derive(Clone)]
pub struct RadioMenuFlyoutItem {
    common: Common,
    group: SharedString,
    checked: bool,
    on_check: Option<Action>,
}

impl RadioMenuFlyoutItem {
    /// An unchecked item with `Text`.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            common: Common {
                text: text.into(),
                ..Common::default()
            },
            group: SharedString::default(),
            checked: false,
            on_check: None,
        }
    }

    common_builders!();

    /// `GroupName`.
    pub fn group(mut self, group: impl Into<SharedString>) -> Self {
        self.group = group.into();
        self
    }

    /// `IsChecked`.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Called when the item is invoked; the app checks it and unchecks the
    /// other items of its group.
    pub fn on_check(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_check = Some(Rc::new(handler));
        self
    }

    /// The item's `GroupName`.
    pub fn group_name(&self) -> &SharedString {
        &self.group
    }
}

/// `MenuFlyoutSubItem`: an item that opens a cascading submenu.
#[derive(Clone)]
pub struct MenuFlyoutSubItem {
    common: Common,
    items: Vec<MenuFlyoutItemBase>,
}

impl MenuFlyoutSubItem {
    /// A submenu owner with `Text`.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            common: Common {
                text: text.into(),
                ..Common::default()
            },
            items: Vec::new(),
        }
    }

    /// `Icon`.
    pub fn icon(mut self, glyph: Glyph) -> Self {
        self.common.icon = Some(glyph);
        self
    }

    /// Sets `IsEnabled` to the opposite of `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.common.disabled = disabled;
        self
    }

    /// Adds an item to the submenu.
    pub fn item(mut self, item: impl Into<MenuFlyoutItemBase>) -> Self {
        self.items.push(item.into());
        self
    }

    /// Adds items to the submenu.
    pub fn items(mut self, items: impl IntoIterator<Item = MenuFlyoutItemBase>) -> Self {
        self.items.extend(items);
        self
    }
}

/// `MenuFlyoutSeparator`.
#[derive(Clone, Copy, Debug, Default)]
pub struct MenuFlyoutSeparator;

/// An entry of a menu (`MenuFlyoutItemBase`).
#[derive(Clone)]
pub enum MenuFlyoutItemBase {
    /// `MenuFlyoutItem`.
    Item(MenuFlyoutItem),
    /// `ToggleMenuFlyoutItem`.
    Toggle(ToggleMenuFlyoutItem),
    /// `RadioMenuFlyoutItem`.
    Radio(RadioMenuFlyoutItem),
    /// `MenuFlyoutSubItem`.
    SubItem(MenuFlyoutSubItem),
    /// `MenuFlyoutSeparator`.
    Separator,
}

impl From<MenuFlyoutItem> for MenuFlyoutItemBase {
    fn from(item: MenuFlyoutItem) -> Self {
        Self::Item(item)
    }
}

impl From<ToggleMenuFlyoutItem> for MenuFlyoutItemBase {
    fn from(item: ToggleMenuFlyoutItem) -> Self {
        Self::Toggle(item)
    }
}

impl From<RadioMenuFlyoutItem> for MenuFlyoutItemBase {
    fn from(item: RadioMenuFlyoutItem) -> Self {
        Self::Radio(item)
    }
}

impl From<MenuFlyoutSubItem> for MenuFlyoutItemBase {
    fn from(item: MenuFlyoutSubItem) -> Self {
        Self::SubItem(item)
    }
}

impl From<MenuFlyoutSeparator> for MenuFlyoutItemBase {
    fn from(_: MenuFlyoutSeparator) -> Self {
        Self::Separator
    }
}

impl MenuFlyoutItemBase {
    fn common(&self) -> Option<&Common> {
        match self {
            Self::Item(item) => Some(&item.common),
            Self::Toggle(item) => Some(&item.common),
            Self::Radio(item) => Some(&item.common),
            Self::SubItem(item) => Some(&item.common),
            Self::Separator => None,
        }
    }

    fn focusable(&self) -> bool {
        self.common().is_some_and(|common| !common.disabled)
    }

    fn children(&self) -> Option<&[MenuFlyoutItemBase]> {
        match self {
            Self::SubItem(item) => Some(&item.items),
            _ => None,
        }
    }
}

/// `CheckPlaceholderStates` for one menu level: whether any item shows a check
/// glyph and whether any item has an icon.
fn placeholders(items: &[MenuFlyoutItemBase]) -> (bool, bool) {
    let check = items.iter().any(|item| {
        matches!(
            item,
            MenuFlyoutItemBase::Toggle(_) | MenuFlyoutItemBase::Radio(_)
        )
    });
    let icon = items
        .iter()
        .any(|item| item.common().is_some_and(|common| common.icon.is_some()));
    (check, icon)
}

#[derive(Default)]
struct Level {
    focused: Option<usize>,
    keyboard: bool,
    open_sub: Option<usize>,
    /// When `open_sub` opened.
    opened_at: Option<Instant>,
    /// The submenu that closed last, which fades out, and when it did.
    closing: Option<(usize, Instant)>,
    /// The height of the submenu in the last frame.
    sub_height: Rc<Cell<Pixels>>,
    hover: Option<(usize, Instant)>,
    rows: Rc<RefCell<Vec<Option<Bounds<Pixels>>>>>,
}

#[derive(Default)]
struct MenuState {
    levels: Vec<Level>,
    initialized: bool,
}

impl MenuState {
    fn level(&mut self, index: usize) -> &mut Level {
        while self.levels.len() <= index {
            self.levels.push(Level::default());
        }
        &mut self.levels[index]
    }

    /// The deepest open level, and the item path leading to it.
    fn path(&self) -> Vec<usize> {
        let mut path = Vec::new();
        for level in &self.levels {
            match level.open_sub {
                Some(index) => path.push(index),
                None => break,
            }
        }
        path
    }

    /// The level keyboard input applies to: the deepest open level with a focused item.
    fn active_level(&self) -> usize {
        let open = self.path().len();
        (0..=open)
            .rev()
            .find(|level| self.levels.get(*level).is_some_and(|l| l.focused.is_some()))
            .unwrap_or(0)
    }

    fn close_from(&mut self, level: usize) {
        if let Some(l) = self.levels.get_mut(level)
            && let Some(index) = l.open_sub.take()
        {
            l.closing = Some((index, Instant::now()));
        }
        for l in self.levels.iter_mut().skip(level + 1) {
            *l = Level {
                rows: l.rows.clone(),
                ..Level::default()
            };
        }
    }
}

fn level_items<'a>(
    items: &'a [MenuFlyoutItemBase],
    path: &[usize],
) -> Option<&'a [MenuFlyoutItemBase]> {
    let mut current = items;
    for index in path {
        current = current.get(*index)?.children()?;
    }
    Some(current)
}

fn step(items: &[MenuFlyoutItemBase], from: Option<usize>, forward: bool) -> Option<usize> {
    let count = items.len();
    if count == 0 {
        return None;
    }
    let mut index = match (from, forward) {
        (Some(i), true) => (i + 1) % count,
        (Some(i), false) => (i + count - 1) % count,
        (None, true) => 0,
        (None, false) => count - 1,
    };
    for _ in 0..count {
        if items[index].focusable() {
            return Some(index);
        }
        index = if forward {
            (index + 1) % count
        } else {
            (index + count - 1) % count
        };
    }
    None
}

/// Invokes an item: raises its event and closes the whole menu.
fn invoke(item: &MenuFlyoutItemBase, handle: &FlyoutHandle, window: &mut Window, cx: &mut App) {
    handle.hide(window, cx);
    match item {
        MenuFlyoutItemBase::Item(item) => {
            if let Some(on_click) = &item.on_click {
                on_click(window, cx);
            }
        }
        MenuFlyoutItemBase::Toggle(item) => {
            if let Some(on_change) = &item.on_change {
                on_change(!item.checked, window, cx);
            }
        }
        MenuFlyoutItemBase::Radio(item) => {
            if let Some(on_check) = &item.on_check {
                on_check(window, cx);
            }
        }
        MenuFlyoutItemBase::SubItem(_) | MenuFlyoutItemBase::Separator => {}
    }
}

/// Opens the submenu of `index` at `level`, focusing its first item from the keyboard.
fn open_sub(
    state: &gpui::Entity<MenuState>,
    items: &[MenuFlyoutItemBase],
    level: usize,
    index: usize,
    keyboard: bool,
    cx: &mut App,
) {
    let path = state.read(cx).path();
    let Some(level_items) = level_items(items, &path[..level.min(path.len())]) else {
        return;
    };
    let first = level_items
        .get(index)
        .and_then(|item| item.children())
        .and_then(|children| step(children, None, true));
    state.update(cx, |state, cx| {
        state.close_from(level);
        let l = state.level(level);
        l.open_sub = Some(index);
        l.opened_at = Some(Instant::now());
        l.focused = Some(index);
        l.hover = None;
        let sub = state.level(level + 1);
        sub.focused = if keyboard { first } else { None };
        sub.keyboard = keyboard;
        cx.notify();
    });
}

fn handle_key(
    event: &KeyDownEvent,
    state: &gpui::Entity<MenuState>,
    items: &[MenuFlyoutItemBase],
    handle: &FlyoutHandle,
    navigate: Option<&Navigate>,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    if event.keystroke.modifiers.modified() {
        return false;
    }
    let level = state.read(cx).active_level();
    let path = state.read(cx).path();
    let Some(current) = level_items(items, &path[..level.min(path.len())]) else {
        return false;
    };
    let focused = state.read(cx).levels.get(level).and_then(|l| l.focused);
    // `MenuBarItem::OnPresenterKeyDown`: Left, and Right on anything but a
    // submenu owner, move to the adjacent menu of a `MenuBar`.
    if let Some(navigate) = navigate
        && level == 0
    {
        let key = event.keystroke.key.as_str();
        let on_sub_item = focused
            .and_then(|i| current.get(i))
            .is_some_and(|item| matches!(item, MenuFlyoutItemBase::SubItem(_)) && item.focusable());
        if key == "left" || (key == "right" && !on_sub_item) {
            navigate(key == "right", window, cx);
            return true;
        }
    }
    let move_to = |index: Option<usize>, cx: &mut App| {
        state.update(cx, |state, cx| {
            state.close_from(level);
            let l = state.level(level);
            l.focused = index;
            l.keyboard = true;
            cx.notify();
        });
    };
    match event.keystroke.key.as_str() {
        "down" => move_to(step(current, focused, true), cx),
        "up" => move_to(step(current, focused, false), cx),
        "home" => move_to(step(current, None, true), cx),
        "end" => move_to(step(current, None, false), cx),
        "enter" | "space" | "right" => {
            let Some(index) = focused else {
                return event.keystroke.key != "right";
            };
            match current.get(index) {
                Some(item @ MenuFlyoutItemBase::SubItem(_)) if item.focusable() => {
                    open_sub(state, items, level, index, true, cx);
                }
                Some(item) if event.keystroke.key != "right" && item.focusable() => {
                    invoke(item, handle, window, cx);
                }
                _ => {}
            }
        }
        "left" | "escape" if level > 0 => {
            state.update(cx, |state, cx| {
                state.close_from(level - 1);
                state.level(level).focused = None;
                state.level(level - 1).keyboard = true;
                cx.notify();
            });
        }
        "left" => {}
        _ => return false,
    }
    true
}

struct ItemKeys {
    background: [ResourceKey; 4],
    foreground: [ResourceKey; 4],
    glyph: [ResourceKey; 4],
    accelerator: [ResourceKey; 4],
}

fn state_index(state: CommonState) -> usize {
    match state {
        CommonState::Normal => 0,
        CommonState::PointerOver => 1,
        CommonState::Pressed => 2,
        CommonState::Disabled => 3,
    }
}

fn item_keys(item: &MenuFlyoutItemBase) -> ItemKeys {
    use keys::*;
    match item {
        MenuFlyoutItemBase::Toggle(_) | MenuFlyoutItemBase::Radio(_) => ItemKeys {
            // `Background="Transparent"`; Disabled sets no background.
            background: [
                MENU_FLYOUT_ITEM_BACKGROUND,
                MENU_FLYOUT_SUB_ITEM_BACKGROUND_POINTER_OVER,
                MENU_FLYOUT_SUB_ITEM_BACKGROUND_PRESSED,
                MENU_FLYOUT_ITEM_BACKGROUND,
            ],
            foreground: [
                MENU_FLYOUT_ITEM_FOREGROUND,
                MENU_FLYOUT_ITEM_FOREGROUND_POINTER_OVER,
                MENU_FLYOUT_SUB_ITEM_FOREGROUND_PRESSED,
                MENU_FLYOUT_SUB_ITEM_FOREGROUND_DISABLED,
            ],
            glyph: [
                MENU_FLYOUT_SUB_ITEM_CHEVRON,
                MENU_FLYOUT_ITEM_FOREGROUND_POINTER_OVER,
                MENU_FLYOUT_SUB_ITEM_FOREGROUND_PRESSED,
                MENU_FLYOUT_SUB_ITEM_FOREGROUND_DISABLED,
            ],
            accelerator: [
                TOGGLE_MENU_FLYOUT_ITEM_KEYBOARD_ACCELERATOR_TEXT_FOREGROUND,
                TOGGLE_MENU_FLYOUT_ITEM_KEYBOARD_ACCELERATOR_TEXT_FOREGROUND_POINTER_OVER,
                TOGGLE_MENU_FLYOUT_ITEM_KEYBOARD_ACCELERATOR_TEXT_FOREGROUND_PRESSED,
                TOGGLE_MENU_FLYOUT_ITEM_KEYBOARD_ACCELERATOR_TEXT_FOREGROUND_DISABLED,
            ],
        },
        MenuFlyoutItemBase::SubItem(_) => ItemKeys {
            background: [
                MENU_FLYOUT_SUB_ITEM_BACKGROUND,
                MENU_FLYOUT_SUB_ITEM_BACKGROUND_POINTER_OVER,
                MENU_FLYOUT_SUB_ITEM_BACKGROUND_PRESSED,
                MENU_FLYOUT_SUB_ITEM_BACKGROUND_DISABLED,
            ],
            foreground: [
                MENU_FLYOUT_SUB_ITEM_FOREGROUND,
                MENU_FLYOUT_SUB_ITEM_FOREGROUND_POINTER_OVER,
                MENU_FLYOUT_SUB_ITEM_FOREGROUND_PRESSED,
                MENU_FLYOUT_SUB_ITEM_FOREGROUND_DISABLED,
            ],
            glyph: [
                MENU_FLYOUT_SUB_ITEM_CHEVRON,
                MENU_FLYOUT_SUB_ITEM_CHEVRON_POINTER_OVER,
                MENU_FLYOUT_SUB_ITEM_CHEVRON_PRESSED,
                MENU_FLYOUT_SUB_ITEM_CHEVRON_DISABLED,
            ],
            accelerator: [MENU_FLYOUT_ITEM_KEYBOARD_ACCELERATOR_TEXT_FOREGROUND; 4],
        },
        _ => ItemKeys {
            background: [
                MENU_FLYOUT_ITEM_BACKGROUND,
                MENU_FLYOUT_ITEM_BACKGROUND_POINTER_OVER,
                MENU_FLYOUT_ITEM_BACKGROUND_PRESSED,
                MENU_FLYOUT_ITEM_BACKGROUND_DISABLED,
            ],
            foreground: [
                MENU_FLYOUT_ITEM_FOREGROUND,
                MENU_FLYOUT_ITEM_FOREGROUND_POINTER_OVER,
                MENU_FLYOUT_ITEM_FOREGROUND_PRESSED,
                MENU_FLYOUT_ITEM_FOREGROUND_DISABLED,
            ],
            glyph: [
                MENU_FLYOUT_ITEM_FOREGROUND,
                MENU_FLYOUT_ITEM_FOREGROUND_POINTER_OVER,
                MENU_FLYOUT_ITEM_FOREGROUND_PRESSED,
                MENU_FLYOUT_ITEM_FOREGROUND_DISABLED,
            ],
            accelerator: [
                MENU_FLYOUT_ITEM_KEYBOARD_ACCELERATOR_TEXT_FOREGROUND,
                MENU_FLYOUT_ITEM_KEYBOARD_ACCELERATOR_TEXT_FOREGROUND_POINTER_OVER,
                MENU_FLYOUT_ITEM_KEYBOARD_ACCELERATOR_TEXT_FOREGROUND_PRESSED,
                MENU_FLYOUT_ITEM_KEYBOARD_ACCELERATOR_TEXT_FOREGROUND_DISABLED,
            ],
        },
    }
}

fn item_style(theme: &Theme, item: &MenuFlyoutItemBase) -> Style {
    match item {
        MenuFlyoutItemBase::Toggle(_) => theme.control_style(
            "ToggleMenuFlyoutItem",
            Some(styles::DEFAULT_TOGGLE_MENU_FLYOUT_ITEM_STYLE),
        ),
        MenuFlyoutItemBase::Radio(_) => theme.control_style(
            "RadioMenuFlyoutItem",
            Some(styles::DEFAULT_RADIO_MENU_FLYOUT_ITEM_STYLE),
        ),
        MenuFlyoutItemBase::SubItem(_) => theme.control_style(
            "MenuFlyoutSubItem",
            Some(styles::DEFAULT_MENU_FLYOUT_SUB_ITEM_STYLE),
        ),
        _ => theme.control_style(
            "MenuFlyoutItem",
            Some(styles::DEFAULT_MENU_FLYOUT_ITEM_STYLE),
        ),
    }
}

/// Everything a menu level needs to render.
#[derive(Clone)]
struct MenuContext {
    id: ElementId,
    items: Rc<Vec<MenuFlyoutItemBase>>,
    state: gpui::Entity<MenuState>,
    handle: FlyoutHandle,
    theme: Theme,
}

fn glyph(
    theme: &Theme,
    glyph: Glyph,
    size: f32,
    color: gpui_winui_theme::Color,
    window: &Window,
) -> gpui::Div {
    let spec = TextSpec::symbol(theme, size);
    div()
        .flex_none()
        .font(spec.font())
        .text_size(spec.size)
        .line_height(spec.line_height(window))
        .text_color(hsla(color))
        .child(glyph.char().to_string())
}

fn render_row(
    ctx: &MenuContext,
    level: usize,
    index: usize,
    item: &MenuFlyoutItemBase,
    (check_placeholder, icon_placeholder): (bool, bool),
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = &ctx.theme;
    if matches!(item, MenuFlyoutItemBase::Separator) {
        let style = theme.control_style("MenuFlyoutSeparator", None);
        let padding = style.thickness("Padding").unwrap_or_default();
        let background = style
            .brush("Background")
            .map_or_else(Default::default, |brush| brush.representative_color());
        return div()
            .flex_none()
            .ml(px(padding.left))
            .mr(px(padding.right))
            .mt(px(padding.top))
            .mb(px(padding.bottom))
            .h(px(theme.double(keys::MENU_FLYOUT_SEPARATOR_HEIGHT) as f32))
            .bg(hsla(background))
            .into_any_element();
    }
    let common = item.common().cloned().unwrap_or_default();
    let style = item_style(theme, item);
    let row_id = ElementId::from(SharedString::from(format!("item-{level}-{index}")));
    let pointer = pointer_state((row_id.clone(), "pointer"), window, cx);
    let menu = ctx.state.read(cx);
    let level_state = menu.levels.get(level);
    let sub_open = level_state.is_some_and(|l| l.open_sub == Some(index));
    let keyboard_focused = level_state
        .is_some_and(|l| l.keyboard && l.focused == Some(index) && menu.active_level() == level);
    let rows = level_state.map(|l| l.rows.clone());
    let common_state = pointer.read(cx).common_state(common.disabled);
    let keys = item_keys(item);
    let i = state_index(common_state);
    let (mut background, mut foreground, mut glyph_color) =
        (keys.background[i], keys.foreground[i], keys.glyph[i]);
    if sub_open && !common.disabled {
        background = keys::MENU_FLYOUT_SUB_ITEM_BACKGROUND_SUB_MENU_OPENED;
        foreground = keys::MENU_FLYOUT_SUB_ITEM_FOREGROUND_SUB_MENU_OPENED;
        glyph_color = keys::MENU_FLYOUT_SUB_ITEM_CHEVRON_SUB_MENU_OPENED;
    }
    let background = if i == 0 && !sub_open {
        style
            .brush("Background")
            .unwrap_or_else(|| theme.brush(background))
    } else {
        theme.brush(background)
    };
    let foreground = theme.color(foreground);
    let glyph_color = theme.color(glyph_color);
    let accelerator_color = theme.color(keys.accelerator[i]);
    let margin = theme.thickness(keys::MENU_FLYOUT_ITEM_MARGIN);
    // `NarrowPadding`: the menu was opened with a mouse, pen, or keyboard.
    let padding = theme.thickness(keys::MENU_FLYOUT_ITEM_THEME_PADDING_NARROW);
    let radius = style.corner_radius("CornerRadius").unwrap_or_default();
    let border = style.thickness("BorderThickness").unwrap_or_default();
    let border_brush = style
        .brush("BorderBrush")
        .unwrap_or(Brush::Solid(Default::default()));
    let text_spec = TextSpec::control(theme);
    let caption = TextSpec::ramp(theme, TypeRamp::Caption);
    let placeholder = theme.thickness(keys::MENU_FLYOUT_ITEM_PLACEHOLDER_THEME_THICKNESS);
    let double = theme.thickness(keys::MENU_FLYOUT_ITEM_DOUBLE_PLACEHOLDER_THEME_THICKNESS);

    let toggled = match item {
        MenuFlyoutItemBase::Toggle(item) => Some(item.checked),
        MenuFlyoutItemBase::Radio(item) => Some(item.checked),
        _ => None,
    };
    // Text margin and icon position (`CheckPlaceholderStates`/`CheckStates`).
    let (text_margin, icon_margin) = match toggled {
        Some(_) => (
            if common.icon.is_some() {
                placeholder.left
            } else {
                0.0
            },
            0.0,
        ),
        None => match (check_placeholder, icon_placeholder) {
            (true, true) => (double.left, placeholder.left),
            (true, false) | (false, true) => (placeholder.left, 0.0),
            (false, false) => (0.0, 0.0),
        },
    };
    let show_icon = common.icon.is_some() && (icon_placeholder || toggled.is_some());

    let mut content = div().relative().flex_1().min_w_0().flex().items_center();
    if let (true, Some(icon)) = (show_icon, common.icon) {
        content = content.child(
            div()
                .absolute()
                .left(px(icon_margin))
                .top_0()
                .bottom_0()
                .w(px(ICON_SIZE))
                .flex()
                .items_center()
                .justify_center()
                .child(self::glyph(theme, icon, ICON_SIZE, foreground, window)),
        );
    }
    content = content.child(
        div()
            .ml(px(text_margin))
            .min_w_0()
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .child(common.text.clone()),
    );

    let mut row_content = div().flex().items_center().w_full();
    if let Some(checked) = toggled {
        let glyph_char = if matches!(item, MenuFlyoutItemBase::Radio(_)) {
            RADIO_GLYPH
        } else {
            CHECK_GLYPH
        };
        row_content = row_content.child(
            div()
                .mr(px(CHECK_GLYPH_MARGIN))
                .opacity(if checked { 1.0 } else { 0.0 })
                .child(self::glyph(
                    theme,
                    glyph_char,
                    CHECK_GLYPH_SIZE,
                    glyph_color,
                    window,
                )),
        );
    }
    row_content = row_content.child(content);
    if let Some(accelerator) = common.accelerator.clone() {
        let top = if toggled.is_some() { 0.0 } else { 4.0 };
        row_content = row_content.child(
            div()
                .flex_none()
                .ml(px(ACCELERATOR_MARGIN))
                .mt(px(top))
                .font(caption.font())
                .text_size(caption.size)
                .line_height(caption.line_height(window))
                .text_color(hsla(accelerator_color))
                .child(accelerator),
        );
    }
    if matches!(item, MenuFlyoutItemBase::SubItem(_)) {
        let chevron = theme.thickness(keys::MENU_FLYOUT_ITEM_CHEVRON_MARGIN);
        row_content = row_content.child(
            div()
                .flex_none()
                .ml(px(chevron.left))
                .mb(px(chevron.bottom))
                .child(self::glyph(
                    theme,
                    CHEVRON_GLYPH,
                    CHECK_GLYPH_SIZE,
                    glyph_color,
                    window,
                )),
        );
    }

    let chrome = Chrome {
        background,
        background_sizing: BackgroundSizing::InnerBorderEdge,
        border_brush,
        border_thickness: border,
        corner_radius: radius,
    };
    let focus_theme = keyboard_focused.then(|| theme.clone());
    let rows_cell = rows.clone();
    let paint = canvas(
        move |bounds, _, _| bounds,
        move |bounds, _, window, _| {
            chrome.paint(bounds, window);
            if let Some(theme) = &focus_theme {
                paint_focus_visual(bounds, radius, Thickness::default(), theme, window);
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full();
    // The control's bounds include the template root's margin (the submenu owner position).
    let measure = canvas(
        move |bounds, _, _| {
            if let Some(rows) = &rows_cell {
                let mut rows = rows.borrow_mut();
                if rows.len() <= index {
                    rows.resize(index + 1, None);
                }
                rows[index] = Some(bounds);
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
    .size_full();

    let role = match item {
        MenuFlyoutItemBase::Toggle(_) => Role::MenuItemCheckBox,
        MenuFlyoutItemBase::Radio(_) => Role::MenuItemRadio,
        _ => Role::MenuItem,
    };
    let mut button = gpui_base::Button::new(row_id)
        .focusable(false)
        .role(role)
        .accessibility_label(common.text.clone())
        .disabled(common.disabled);
    if let Some(checked) = toggled {
        button = button.aria_toggled(if checked {
            Toggled::True
        } else {
            Toggled::False
        });
    }
    if matches!(item, MenuFlyoutItemBase::SubItem(_)) {
        let expand_ctx = ctx.clone();
        button = expand_actions(button.aria_expanded(sub_open), move |expanded, _, cx| {
            if expanded {
                open_sub(&expand_ctx.state, &expand_ctx.items, level, index, true, cx);
            } else {
                expand_ctx.state.update(cx, |state, cx| {
                    state.close_from(level);
                    cx.notify();
                });
            }
        });
    }
    // The presenter keeps the keyboard focus; the row is announced as its active item.
    if keyboard_focused {
        button = button.aria_active_descendant();
    }
    let click_ctx = ctx.clone();
    let click_item = item.clone();
    button = button.on_click(move |_, window, cx| {
        if matches!(click_item, MenuFlyoutItemBase::SubItem(_)) {
            open_sub(&click_ctx.state, &click_ctx.items, level, index, false, cx);
        } else {
            invoke(&click_item, &click_ctx.handle, window, cx);
        }
    });
    let hover_state = ctx.state.clone();
    let disabled = common.disabled;
    let button = track_pointer_with_hover(button, &pointer, move |hovered, _, cx| {
        if disabled {
            return;
        }
        hover_state.update(cx, |state, cx| {
            let l = state.level(level);
            if hovered {
                l.focused = Some(index);
                l.keyboard = false;
                l.hover = Some((index, Instant::now()));
            } else if l.hover.is_some_and(|(i, _)| i == index) {
                l.hover = None;
            }
            cx.notify();
        });
    });

    div()
        .relative()
        .flex_none()
        .child(measure)
        .child(
            button
                .relative()
                .flex()
                .items_center()
                .justify_start()
                .ml(px(margin.left))
                .mr(px(margin.right))
                .mt(px(margin.top))
                .mb(px(margin.bottom))
                .pl(px(padding.left + border.left))
                .pr(px(padding.right + border.right))
                .pt(px(padding.top + border.top))
                .pb(px(padding.bottom + border.bottom))
                .font(text_spec.font())
                .text_size(text_spec.size)
                .line_height(text_spec.line_height(window))
                .text_color(hsla(foreground))
                .child(paint)
                .child(row_content),
        )
        .into_any_element()
}

/// Renders the items of one level, and its open submenu.
fn render_level(
    ctx: &MenuContext,
    level: usize,
    items: &[MenuFlyoutItemBase],
    window: &mut Window,
    cx: &mut App,
) -> Vec<AnyElement> {
    // Open or close a submenu once the pointer has rested on an item.
    let hover = ctx.state.read(cx).levels.get(level).and_then(|l| l.hover);
    if let Some((index, since)) = hover {
        if since.elapsed() >= MENU_SHOW_DELAY {
            let is_sub = items.get(index).is_some_and(|item| {
                matches!(item, MenuFlyoutItemBase::SubItem(_)) && item.focusable()
            });
            if is_sub {
                if ctx.state.read(cx).levels[level].open_sub != Some(index) {
                    open_sub(&ctx.state, &ctx.items, level, index, false, cx);
                }
            } else {
                ctx.state.update(cx, |state, _| state.close_from(level));
            }
            ctx.state
                .update(cx, |state, _| state.level(level).hover = None);
        } else {
            window.request_animation_frame();
        }
    }
    let flags = placeholders(items);
    let mut elements: Vec<AnyElement> = items
        .iter()
        .enumerate()
        .map(|(index, item)| render_row(ctx, level, index, item, flags, window, cx))
        .collect();

    let now = Instant::now();
    let animated = !cx.reduce_motion();
    let Some(level_state) = ctx.state.read(cx).levels.get(level) else {
        return elements;
    };
    let height = level_state.sub_height.clone();
    let open = level_state.open_sub.is_some();
    let (sub, (opacity, remaining, sliding)) = match (level_state.open_sub, level_state.closing) {
        (Some(index), _) => {
            let opening = level_state
                .opened_at
                .filter(|_| animated)
                .map(|start| menu_opening(start, height.get().into(), SUB_MENU_CLOSED_RATIO, now));
            (index, opening.unwrap_or((1.0, 0.0, false)))
        }
        (None, Some((index, start))) if animated => match menu_closing(start, now) {
            Some(opacity) => (index, (opacity, 0.0, false)),
            None => return elements,
        },
        _ => return elements,
    };
    let owner = level_state.rows.borrow().get(sub).copied().flatten();
    let Some(children) = items.get(sub).and_then(|item| item.children()) else {
        return elements;
    };
    if sliding || !open {
        window.request_animation_frame();
    }
    let Some(owner) = owner else {
        window.request_animation_frame();
        return elements;
    };
    let chrome = PresenterChrome::menu_flyout(&ctx.theme);
    let sub_rows = render_level(ctx, level + 1, children, window, cx);
    let surface = OverlaySurface::new(
        (
            ctx.id.clone(),
            SharedString::from(format!("submenu-{level}")),
        ),
        chrome,
        elevation_depth(level as u32 + 1),
        &ctx.theme,
    )
    .children(sub_rows);
    let owned = ctx.handle.owned_bounds(cx);
    // Until its height is known, a submenu that slides in has no place to start from.
    let unmeasured = sliding && height.get() == px(0.0);
    let position = point(owner.right() - px(SUB_MENU_OVERLAP), owner.top());
    let positioner = Positioner::corner(gpui::Anchor::TopLeft, position)
        .margin(px(0.0))
        .on_position(move |resolved| {
            height.set(resolved.bounds.size.height);
            owned.borrow_mut().push(resolved.bounds);
        });
    let positioner = if open {
        positioner.occlude()
    } else {
        positioner
    };
    let panel = div()
        .id((ctx.id.clone(), "submenu-role"))
        .role(Role::Menu)
        .relative()
        .top(px(-remaining))
        .opacity(if unmeasured { 0.0 } else { opacity })
        .child(surface);
    let clip = div().when(sliding, |clip| clip.overflow_hidden());
    elements.push(
        deferred(positioner.child(clip.child(panel)))
            .with_priority(POPUP_PRIORITY + level + 1)
            .into_any_element(),
    );
    elements
}

/// A WinUI `MenuFlyout`.
///
/// Attach it to a placement target with [`MenuFlyout::target`] (the
/// `Button.Flyout` equivalent: the target opens it through the handle), or
/// to an element that opens it at the pointer on right-click with
/// [`MenuFlyout::context_target`] (`ContextFlyout`).
///
/// # Examples
///
/// ```
/// use gpui_winui_controls::dialogs_flyouts::{
///     MenuFlyout, MenuFlyoutItem, MenuFlyoutSeparator,
/// };
///
/// fn sort_menu() -> MenuFlyout {
///     MenuFlyout::new("sort")
///         .item(MenuFlyoutItem::new("Name").on_click(|_window, _cx| println!("by name")))
///         .item(MenuFlyoutSeparator)
///         .item(MenuFlyoutItem::new("Date").on_click(|_window, _cx| println!("by date")))
///         .context_target("Right-click to sort")
/// }
/// ```
#[derive(IntoElement)]
pub struct MenuFlyout {
    id: ElementId,
    items: Vec<MenuFlyoutItemBase>,
    host: FlyoutHost,
    context: Option<AnyElement>,
    navigate: Option<Navigate>,
}

impl MenuFlyout {
    /// A menu keyed by `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        let id = id.into();
        Self {
            host: FlyoutHost::new(id.clone())
                .role(Role::Menu)
                .motion(OverlayMotion::Menu {
                    closed_ratio: MENU_CLOSED_RATIO,
                }),
            id,
            items: Vec::new(),
            context: None,
            navigate: None,
        }
    }

    /// Adds an item.
    pub fn item(mut self, item: impl Into<MenuFlyoutItemBase>) -> Self {
        self.items.push(item.into());
        self
    }

    /// Adds items.
    pub fn items(mut self, items: impl IntoIterator<Item = MenuFlyoutItemBase>) -> Self {
        self.items.extend(items);
        self
    }

    /// The placement target.
    pub fn target<E: IntoElement>(
        mut self,
        target: impl FnOnce(&FlyoutHandle, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.host = self.host.target(target);
        self
    }

    /// An element whose context requests (right-click, Shift+F10, the Menu key)
    /// open the menu at the pointer.
    pub fn context_target(mut self, element: impl IntoElement) -> Self {
        self.context = Some(element.into_any_element());
        self
    }

    /// `Placement`.
    pub fn placement(mut self, placement: FlyoutPlacementMode) -> Self {
        self.host = self.host.placement(placement);
        self
    }

    /// `ShowMode`.
    pub fn show_mode(mut self, show_mode: FlyoutShowMode) -> Self {
        self.host = self.host.show_mode(show_mode);
        self
    }

    /// Controls the open state.
    pub fn open(mut self, open: bool) -> Self {
        self.host = self.host.open(open);
        self
    }

    /// `Opened`/`Closed`.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.host = self.host.on_open_change(handler);
        self
    }

    /// Opens the menu with its top-left corner at `offset` from the target's
    /// top-left corner (`FlyoutShowOptions.Position`).
    pub fn offset(mut self, offset: gpui::Point<Pixels>) -> Self {
        self.host = self.host.offset(offset);
        self
    }

    /// Called with `true` for Right and `false` for Left when the top level of
    /// the menu does not use the key, as a `MenuBar` moves between its menus.
    pub fn on_horizontal_navigation(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.navigate = Some(Rc::new(handler));
        self
    }
}

/// Registers the keyboard accelerators of `items` and their submenus.
fn register_accelerators(
    id: &ElementId,
    path: &str,
    items: &[MenuFlyoutItemBase],
    handle: &FlyoutHandle,
    window: &mut Window,
    cx: &mut App,
) {
    for (index, item) in items.iter().enumerate() {
        let path = format!("{path}/{index}");
        if let Some(children) = item.children() {
            register_accelerators(id, &path, children, handle, window, cx);
            continue;
        }
        let Some(common) = item.common() else {
            continue;
        };
        if common.accelerator_keys.is_empty() {
            continue;
        }
        let item = item.clone();
        let handle = handle.clone();
        accelerator::register(
            (id.clone(), SharedString::from(format!("accelerator{path}"))),
            &common.accelerator_keys,
            !common.disabled,
            move |window, cx| invoke(&item, &handle, window, cx),
            window,
            cx,
        );
    }
}

impl RenderOnce for MenuFlyout {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let handle = FlyoutHandle::keyed(self.id.clone(), window, cx);
        let state =
            window.use_keyed_state((self.id.clone(), "menu"), cx, |_, _| MenuState::default());
        let open = handle.is_open(cx);
        if !open && state.read(cx).initialized {
            // An open submenu fades out with the menu.
            let closing_at = handle.closing_at(cx);
            state.update(cx, |state, _| {
                let root = std::mem::take(state.level(0));
                *state = MenuState::default();
                *state.level(0) = Level {
                    closing: root.open_sub.zip(closing_at),
                    rows: root.rows,
                    ..Level::default()
                };
            });
        }
        let items = Rc::new(self.items);
        if open && !state.read(cx).initialized {
            // A menu opened from the keyboard focuses its first item.
            let first = handle
                .opened_by_keyboard(cx)
                .then(|| step(&items, None, true))
                .flatten();
            state.update(cx, |state, _| {
                state.initialized = true;
                let root = state.level(0);
                root.focused = first;
                root.keyboard = first.is_some();
            });
        }
        let ctx = MenuContext {
            id: self.id.clone(),
            items: items.clone(),
            state: state.clone(),
            handle: handle.clone(),
            theme: theme.clone(),
        };
        register_accelerators(&self.id, "", &items, &handle, window, cx);
        let key_ctx = ctx.clone();
        let navigate = self.navigate.clone();
        let mut host = self
            .host
            .handle(handle.clone())
            .presenter(HostPresenter::Surface(Box::new(
                PresenterChrome::menu_flyout(&theme),
            )))
            .on_key_down(move |event, window, cx| {
                handle_key(
                    event,
                    &key_ctx.state,
                    &key_ctx.items,
                    &key_ctx.handle,
                    navigate.as_ref(),
                    window,
                    cx,
                )
            })
            .content(move |_, window, cx| {
                div()
                    .flex()
                    .flex_col()
                    .children(render_level(&ctx, 0, &items, window, cx))
            });
        if let Some(element) = self.context {
            host = host.target(move |handle, _, _| {
                let pointer = handle.clone();
                let keyboard = handle.clone();
                div()
                    .id("context-target")
                    .on_mouse_up(MouseButton::Right, move |event, window, cx| {
                        pointer.show_at(event.position, window, cx);
                        cx.stop_propagation();
                    })
                    .on_key_down(move |event, window, cx| {
                        let key = event.keystroke.key.as_str();
                        let shift_f10 = key == "f10" && event.keystroke.modifiers.shift;
                        if shift_f10 || key == "menu" || key == "contextmenu" {
                            if let Some(bounds) = keyboard.target_bounds(cx) {
                                keyboard.show_at(bounds.origin, window, cx);
                            }
                            cx.stop_propagation();
                        }
                    })
                    .child(element)
            });
        }
        host
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn menu() -> Vec<MenuFlyoutItemBase> {
        vec![
            MenuFlyoutItem::new("Reset").into(),
            MenuFlyoutSeparator.into(),
            ToggleMenuFlyoutItem::new("Repeat").checked(true).into(),
            MenuFlyoutItem::new("Disabled").disabled(true).into(),
        ]
    }

    #[test]
    fn keyboard_steps_skip_separators_and_disabled_items_and_wrap() {
        let items = menu();
        assert_eq!(step(&items, None, true), Some(0));
        assert_eq!(step(&items, Some(0), true), Some(2));
        assert_eq!(step(&items, Some(2), true), Some(0));
        assert_eq!(step(&items, Some(0), false), Some(2));
        assert_eq!(step(&items, None, false), Some(2));
    }

    #[test]
    fn placeholders_follow_the_level() {
        assert_eq!(placeholders(&menu()), (true, false));
        let icons = vec![
            MenuFlyoutItem::new("Copy")
                .icon(gpui_winui_icons::glyphs::COPY)
                .into(),
        ];
        assert_eq!(placeholders(&icons), (false, true));
    }
}
