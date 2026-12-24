//! `MenuBar` and `MenuBarItem`.
//!
//! Port of `DefaultMenuBarStyle` (`controls/dev/MenuBar/MenuBar.xaml`) and the
//! `MenuBarItem` style (`controls/dev/MenuBar/MenuBarItem.xaml`), with the
//! resources of `MenuBar_themeresources.xaml` (microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`). Behavior follows `MenuBar.cpp` and
//! `MenuBarItem.cpp`: pressing an item opens its `MenuFlyout` under it
//! (`ShowAt(button, { Position = (0, height) })`); while a menu is open,
//! pointing at another item opens that item's menu, and the bar itself does not
//! light-dismiss the menu (`OverlayInputPassThroughElement`); Down, Enter, and
//! Space open the focused item's menu, Left and Right move between items, and
//! inside an open menu Left and Right open the adjacent menu. Pressing and
//! releasing Alt moves focus to the first item.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    App, Bounds, ElementId, FocusHandle, InteractiveElement, IntoElement, Modifiers, MouseButton,
    ParentElement, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled,
    Window, canvas, div, point, px,
};
use gpui_winui_core::{
    focus::paint_focus_visual,
    paint::{BackgroundSizing, Chrome, hsla},
    text::TextSpec,
    theme,
    visual_state::CommonState,
};
use gpui_winui_theme::{Brush, Thickness, keys, styles};

use gpui_base::TestSupportExt;

use crate::{
    common::{
        accelerator::{self, KeyboardAccelerator},
        overlay::FlyoutHandle,
        pointer::{expand_actions, keyboard_focused, pointer_state, track_pointer_with_hover},
        style::StyleExt,
    },
    dialogs_flyouts::{MenuFlyout, MenuFlyoutItemBase},
};

/// A WinUI `MenuBarItem`: a title that opens a menu.
#[derive(Clone)]
pub struct MenuBarItem {
    title: SharedString,
    items: Vec<MenuFlyoutItemBase>,
}

impl MenuBarItem {
    /// An item with `Title`.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            items: Vec::new(),
        }
    }

    /// Adds an entry to the item's menu.
    pub fn item(mut self, item: impl Into<MenuFlyoutItemBase>) -> Self {
        self.items.push(item.into());
        self
    }

    /// Adds entries to the item's menu.
    pub fn items(mut self, items: impl IntoIterator<Item = MenuFlyoutItemBase>) -> Self {
        self.items.extend(items);
        self
    }
}

#[derive(Default)]
struct MenuBarState {
    open: Option<usize>,
    focus: Vec<FocusHandle>,
    /// Whether each item has a menu to open.
    has_menu: Vec<bool>,
    heights: Rc<RefCell<Vec<Option<Pixels>>>>,
    handles: Rc<RefCell<Vec<Option<FlyoutHandle>>>>,
}

/// A WinUI `MenuBar`: a row of titles that each open a menu.
///
/// # Examples
///
/// ```
/// use gpui_winui_controls::{
///     dialogs_flyouts::MenuFlyoutItem,
///     menus_toolbars::{MenuBar, MenuBarItem},
/// };
///
/// fn menus() -> MenuBar {
///     MenuBar::new("menus").item(
///         MenuBarItem::new("File")
///             .item(MenuFlyoutItem::new("New").on_click(|_window, _cx| println!("new"))),
///     )
/// }
/// ```
#[derive(IntoElement)]
pub struct MenuBar {
    id: ElementId,
    items: Vec<MenuBarItem>,
}

impl MenuBar {
    /// A menu bar keyed by `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
        }
    }

    /// Adds an item.
    pub fn item(mut self, item: MenuBarItem) -> Self {
        self.items.push(item);
        self
    }
}

/// Opens the menu of `index` (or closes every menu, also when `index` has no entries),
/// focusing its item as
/// `MenuBarItem::OnFlyoutOpening` does.
fn open_menu(
    state: &gpui::Entity<MenuBarState>,
    index: Option<usize>,
    window: &mut Window,
    cx: &mut App,
) {
    if let Some(index) = index
        && let Some(focus) = state.read(cx).focus.get(index).cloned()
    {
        focus.focus(window, cx);
    }
    state.update(cx, |state, cx| {
        state.open = index.filter(|index| state.has_menu.get(*index) == Some(&true));
        cx.notify();
    });
    window.refresh();
}

impl RenderOnce for MenuBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let bar_style = theme.control_style("MenuBar", Some(styles::DEFAULT_MENU_BAR_STYLE));
        let item_style = theme.control_style("MenuBarItem", None);
        let count = self.items.len();
        let state = window.use_keyed_state((self.id.clone(), "menu-bar"), cx, |_, _| {
            MenuBarState::default()
        });
        state.update(cx, |state, cx| {
            state.has_menu = self
                .items
                .iter()
                .map(|item| !item.items.is_empty())
                .collect();
            if let Some(open) = state.open
                && state.has_menu.get(open) != Some(&true)
            {
                state.open = None;
            }
            state.focus.truncate(count);
            while state.focus.len() < count {
                state.focus.push(cx.focus_handle());
            }
            state.heights.borrow_mut().resize(count, None);
            state.handles.borrow_mut().resize(count, None);
        });
        let (open, focus, heights, handles) = {
            let s = state.read(cx);
            (
                s.open,
                s.focus.clone(),
                s.heights.clone(),
                s.handles.clone(),
            )
        };

        // Alt moves focus to the first item.
        let alt_focus = focus.first().cloned();
        let alt_list = focus.clone();
        accelerator::register(
            (self.id.clone(), "alt"),
            &[KeyboardAccelerator::new("Alt", Modifiers::default())],
            count > 0,
            move |window, cx| {
                if alt_list.iter().any(|f| f.is_focused(window)) {
                    return;
                }
                if let Some(first) = &alt_focus {
                    first.focus(window, cx);
                }
            },
            window,
            cx,
        );

        let margin = item_style
            .thickness("Margin")
            .unwrap_or_else(|| theme.thickness(keys::MENU_BAR_ITEM_MARGIN));
        let padding = theme.thickness(keys::MENU_BAR_ITEM_BUTTON_PADDING);
        let radius = item_style
            .corner_radius("CornerRadius")
            .unwrap_or_else(|| theme.corner_radius(keys::CONTROL_CORNER_RADIUS));
        let border = item_style
            .thickness("BorderThickness")
            .unwrap_or_else(|| theme.thickness(keys::MENU_BAR_ITEM_BORDER_THICKNESS));
        let focus_margin = item_style
            .thickness("FocusVisualMargin")
            .unwrap_or(Thickness::uniform(-3.0));
        let text = TextSpec::control(&theme);

        let mut row = div().flex().flex_row().items_stretch();
        for (index, item) in self.items.into_iter().enumerate() {
            let item_focus = focus[index].clone();
            let height = heights.borrow().get(index).copied().flatten();
            let menu_id: ElementId =
                (self.id.clone(), SharedString::from(format!("menu-{index}"))).into();
            let item_id: ElementId = ("MenuBarItem", index).into();
            let is_open = open == Some(index);
            let close_state = state.clone();
            let nav_state = state.clone();
            let mut menu = MenuFlyout::new(menu_id)
                .items(item.items)
                .open(is_open)
                .on_open_change(move |opened, _, cx| {
                    if !opened {
                        close_state.update(cx, |state, cx| {
                            if state.open == Some(index) {
                                state.open = None;
                                cx.notify();
                            }
                        });
                    }
                })
                .on_horizontal_navigation(move |forward, window, cx| {
                    let next = if forward {
                        (index + 1) % count
                    } else {
                        (index + count - 1) % count
                    };
                    open_menu(&nav_state, Some(next), window, cx);
                });
            if let Some(height) = height {
                menu = menu.offset(point(px(0.0), height));
            }

            let theme = theme.clone();
            let text = text.clone();
            let heights = heights.clone();
            let handles = handles.clone();
            let state = state.clone();
            let title = item.title;
            let menu = menu.target(move |handle, window, cx| {
                if let Some(slot) = handles.borrow_mut().get_mut(index) {
                    *slot = Some(handle.clone());
                }
                let pointer = pointer_state((item_id.clone(), "pointer"), window, cx);
                let pressed = pointer.read(cx).common_state(false);
                // `UpdateVisualStates`: Pressed, PointerOver, then Selected while the menu is open.
                let (background, border_brush) = match pressed {
                    CommonState::Pressed => (
                        keys::MENU_BAR_ITEM_BACKGROUND_PRESSED,
                        keys::MENU_BAR_ITEM_BORDER_BRUSH_PRESSED,
                    ),
                    CommonState::PointerOver => (
                        keys::MENU_BAR_ITEM_BACKGROUND_POINTER_OVER,
                        keys::MENU_BAR_ITEM_BORDER_BRUSH_POINTER_OVER,
                    ),
                    _ if is_open => (
                        keys::MENU_BAR_ITEM_BACKGROUND_SELECTED,
                        keys::MENU_BAR_ITEM_BORDER_BRUSH_SELECTED,
                    ),
                    _ => (
                        keys::MENU_BAR_ITEM_BACKGROUND,
                        keys::MENU_BAR_ITEM_BORDER_BRUSH,
                    ),
                };
                // The `ContentButton` is a `Button` with transparent backgrounds: its
                // foreground follows the button's `CommonStates`.
                let foreground = match pressed {
                    CommonState::Pressed => theme.color(keys::BUTTON_FOREGROUND_PRESSED),
                    CommonState::PointerOver => theme.color(keys::BUTTON_FOREGROUND_POINTER_OVER),
                    _ => theme.color(keys::MENU_BAR_ITEM_FOREGROUND),
                };
                let chrome = Chrome {
                    background: theme.brush(background),
                    background_sizing: BackgroundSizing::InnerBorderEdge,
                    border_brush: theme.brush(border_brush),
                    border_thickness: border,
                    corner_radius: radius,
                };
                let show_focus = keyboard_focused(&item_focus, window);
                let focus_theme = theme.clone();
                let paint = canvas(
                    |bounds, _, _| bounds,
                    move |bounds, _, window, _| {
                        chrome.paint(bounds, window);
                        if show_focus {
                            paint_focus_visual(bounds, radius, focus_margin, &focus_theme, window);
                        }
                    },
                )
                .absolute()
                .inset_0()
                .size_full();
                let measure = canvas(
                    move |bounds: Bounds<Pixels>, _, _| {
                        if let Some(slot) = heights.borrow_mut().get_mut(index) {
                            *slot = Some(bounds.size.height);
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0()
                .size_full();

                let press_state = state.clone();
                let hover_state = state.clone();
                let key_state = state.clone();
                let action_state = state.clone();
                let element = div()
                    .id(item_id.clone())
                    .test_support()
                    .role(Role::MenuItem)
                    .aria_label(title.clone())
                    .aria_expanded(is_open)
                    .track_focus(&item_focus)
                    .relative()
                    .flex()
                    .items_center()
                    .pl(px(padding.left + border.left))
                    .pt(px(padding.top + border.top))
                    .pr(px(padding.right + border.right))
                    .pb(px(padding.bottom + border.bottom))
                    .font(text.font())
                    .text_size(text.size)
                    .line_height(text.line_height(window))
                    .text_color(hsla(foreground))
                    .child(paint)
                    .child(measure)
                    .child(title.clone())
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        // `OnMenuBarItemPointerPressed`: open unless a menu is open;
                        // pressing the open item closes its menu.
                        let current = press_state.read(cx).open;
                        let next = match current {
                            None => Some(index),
                            Some(open) if open == index => None,
                            Some(_) => Some(index),
                        };
                        open_menu(&press_state, next, window, cx);
                        cx.stop_propagation();
                    })
                    .on_key_down(move |event, window, cx| {
                        if event.keystroke.modifiers.modified() {
                            return;
                        }
                        let focus = key_state.read(cx).focus.clone();
                        match event.keystroke.key.as_str() {
                            "down" | "enter" | "space" => {
                                open_menu(&key_state, Some(index), window, cx);
                            }
                            "right" => focus[(index + 1) % focus.len()].focus(window, cx),
                            "left" => {
                                focus[(index + focus.len() - 1) % focus.len()].focus(window, cx)
                            }
                            _ => return,
                        }
                        cx.stop_propagation();
                    });
                let element = expand_actions(element, move |expanded, window, cx| {
                    if expanded {
                        open_menu(&action_state, Some(index), window, cx);
                    } else if action_state.read(cx).open == Some(index) {
                        open_menu(&action_state, None, window, cx);
                    }
                });
                track_pointer_with_hover(element, &pointer, move |hovered, window, cx| {
                    // `OnMenuBarItemPointerEntered`: switch menus while one is open.
                    let current = hover_state.read(cx).open;
                    if hovered && current.is_some() && current != Some(index) {
                        open_menu(&hover_state, Some(index), window, cx);
                    }
                })
            });
            row = row.child(
                div()
                    .flex()
                    .ml(px(margin.left))
                    .mt(px(margin.top))
                    .mr(px(margin.right))
                    .mb(px(margin.bottom))
                    .child(menu),
            );
        }

        let background = bar_style
            .brush("Background")
            .unwrap_or_else(|| theme.brush(keys::MENU_BAR_BACKGROUND));
        let min_height = bar_style
            .number("MinHeight")
            .unwrap_or_else(|| theme.double(keys::MENU_BAR_HEIGHT)) as f32;
        // Presses on the bar go to its items instead of light-dismissing the open menu.
        let pass_through = handles.clone();
        div()
            .id(self.id)
            .role(Role::MenuBar)
            .relative()
            .flex()
            .flex_row()
            .w_full()
            .min_h(px(min_height))
            .child(
                canvas(
                    move |bounds, _, cx| {
                        for handle in pass_through.borrow().iter().flatten() {
                            handle.own_bounds(bounds, cx);
                        }
                    },
                    move |bounds, _, window, _| {
                        Chrome {
                            background: background.clone(),
                            background_sizing: BackgroundSizing::InnerBorderEdge,
                            border_brush: Brush::Solid(Default::default()),
                            border_thickness: Thickness::default(),
                            corner_radius: Default::default(),
                        }
                        .paint(bounds, window)
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .child(row)
    }
}
