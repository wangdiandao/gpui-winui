//! `TabView` and `TabViewItem`.
//!
//! Port of `DefaultTabViewStyle`, the implicit `TabViewItem` and `TabViewListView`
//! styles, `TabScrollViewerStyle`, `TabViewButtonStyle`, `TabViewCloseButtonStyle`,
//! and `TabViewScrollButtonStyle` in `controls/dev/TabView/TabView.xaml` and
//! `TabView_themeresources.xaml` (microsoft-ui-xaml `winui3/release/2.5.4-experimental`).
//! Behavior follows `TabView.cpp` and `TabViewItem.cpp`: tab widths per
//! `TabWidthMode`, the separator and bottom-border-line rules around the selected
//! tab, the selected tab's `TabGeometry`, close-button visibility per
//! `CloseButtonOverlayMode`, the Ctrl+Tab / Ctrl+Shift+Tab / Ctrl+F4 accelerators,
//! middle-click close, and the arrow-key focus order of `TabView::MoveFocus`
//! (tab, its close button, …, add button). Dragging, reordering, and tear-out are
//! not ported.

use std::{panic::Location, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, ElementId, Entity, FocusHandle, GlobalElementId, InspectorElementId,
    InteractiveElement, IntoElement, KeyDownEvent, LayoutId, MouseButton, ParentElement,
    PathBuilder, Pixels, Refineable, RenderOnce, Role, ScrollHandle, SharedString,
    StatefulInteractiveElement, StyleRefinement, Styled, Window, canvas, div, point,
    prelude::FluentBuilder as _, px, quad, size, transparent_black,
};
use gpui_base::TestSupportExt as _;
use gpui_winui_core::{
    focus::paint_focus_visual,
    paint::{Chrome, hsla},
    text::TextSpec,
    theme,
    visual_state::CommonState,
};
use gpui_winui_icons::{Glyph, glyphs};
use gpui_winui_theme::{Brush, Color, CornerRadius, Style, Theme, Thickness, keys, styles};

use crate::common::{
    notify_after_draw,
    pointer::{PointerState, keyboard_focused, pointer_state, retained_focus, track_pointer},
    style::{StateKeys, StyleExt},
};

/// `TabView.cpp` `c_scrollAmount`: how far a scroll button moves the tab strip.
const SCROLL_AMOUNT: f32 = 50.0;
/// `ItemsPresenter.Header` / `.Footer` grids of `TabViewListView`: `Width="4"`.
const ITEMS_EDGE_WIDTH: f32 = 4.0;
/// `LeftBottomBorderLineShort` / `RightBottomBorderLineShort`: `Width="2"`.
const ITEMS_EDGE_SHORT_WIDTH: f32 = 2.0;
/// `LeftContentColumn` and the first column of `TabScrollViewerStyle`: `MinWidth="2"`.
const EDGE_COLUMN_MIN_WIDTH: f32 = 2.0;
/// `ScrollContentPresenter` of `TabScrollViewerStyle`: `Padding="1,0,0,0"`.
const SCROLL_CONTENT_LEFT_PADDING: f32 = 1.0;
/// The `*BottomBorderLine` borders: `Height="1"`.
const LINE_THICKNESS: f32 = 1.0;
/// `LeftOfSelectedTab` / `RightOfSelectedTab`: a `BottomBorderLine.Margin` of 2.
const ADJACENT_LINE_GAP: f32 = 2.0;
/// The `TabSeparator` border: `Width="1"`.
const SEPARATOR_WIDTH: f32 = 1.0;
/// The 4px curving-out corners of `TabGeometry` and of the `LeftRadiusRenderArc` /
/// `RightRadiusRenderArc` paths ("hardcoded in the markup", `TabViewItem::UpdateTabGeometry`).
const OUTER_CORNER: f32 = 4.0;
/// `ContentPresenter.FontWeight` in the `Selected` visual states: `SemiBold`.
const SELECTED_WEIGHT: f32 = 600.0;
/// `AddButton` `Content="&#xE710;"`.
const ADD_GLYPH: Glyph = glyphs::ADD;
/// `CloseButton` `Content="&#xE711;"`.
const CLOSE_GLYPH: Glyph = glyphs::CANCEL;
/// `ScrollDecreaseButton` `FontIcon Glyph="&#xEDD9;"`.
const SCROLL_DECREASE_GLYPH: Glyph = glyphs::CARET_LEFT_SOLID8;
/// `ScrollIncreaseButton` `FontIcon Glyph="&#xEDDA;"`.
const SCROLL_INCREASE_GLYPH: Glyph = glyphs::CARET_RIGHT_SOLID8;
/// Automation names from `Strings/en-us/Resources.resw`.
const ADD_BUTTON_NAME: &str = "Add New Tab";
const CLOSE_BUTTON_NAME: &str = "Close Tab";
const SCROLL_DECREASE_NAME: &str = "Scroll tab list backward";
const SCROLL_INCREASE_NAME: &str = "Scroll tab list forward";

/// How tabs are sized (`TabView.TabWidthMode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TabViewWidthMode {
    /// Tabs share the available width, between `TabViewItemMinWidth` and
    /// `TabViewItemMaxWidth`.
    #[default]
    Equal,
    /// Each tab is as wide as its header.
    SizeToContent,
    /// Unselected tabs show only their icon.
    Compact,
}

/// When close buttons are shown (`TabView.CloseButtonOverlayMode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TabViewCloseButtonOverlayMode {
    /// The default, which behaves as `Always`.
    #[default]
    Auto,
    /// On the selected tab and on the tab under the pointer.
    OnPointerOver,
    /// On every closable tab.
    Always,
}

/// The icon of a tab (`TabViewItem.IconSource`).
pub enum TabViewItemIcon {
    /// A `SymbolIconSource` or `FontIconSource` glyph, drawn with the icon foreground.
    Glyph(Glyph),
    /// Any element, such as a full-color `BitmapIconSource`, fitted to the icon box.
    Element(AnyElement),
}

impl From<Glyph> for TabViewItemIcon {
    fn from(glyph: Glyph) -> Self {
        Self::Glyph(glyph)
    }
}

impl From<AnyElement> for TabViewItemIcon {
    fn from(element: AnyElement) -> Self {
        Self::Element(element)
    }
}

/// A tab of a [`TabView`] (`TabViewItem`).
pub struct TabViewItem {
    key: SharedString,
    header: SharedString,
    icon: Option<TabViewItemIcon>,
    closable: bool,
    disabled: bool,
    content: Option<AnyElement>,
}

impl TabViewItem {
    /// Creates a tab. `key` identifies the tab across renders and must be unique
    /// within its `TabView`: focus and pointer state follow it when tabs are added or
    /// removed. The tab's element id is `(tab_view_id, key)`.
    pub fn new(key: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            header: SharedString::default(),
            icon: None,
            closable: true,
            disabled: false,
            content: None,
        }
    }

    /// Sets `Header`.
    pub fn header(mut self, header: impl Into<SharedString>) -> Self {
        self.header = header.into();
        self
    }

    /// Sets `IconSource`.
    pub fn icon(mut self, icon: impl Into<TabViewItemIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Sets `IsClosable` (default `true`).
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// Sets `IsEnabled` to the opposite of `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets `Content`, shown below the tab strip while the tab is selected.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }
}

type IndexHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type AddHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type RecordWidth = Box<dyn Fn(f32, &mut Window, &mut App)>;

/// A WinUI `TabView`: a strip of tabs above the selected tab's content.
///
/// Selection is controlled: pass [`TabView::selected_index`] and update it from
/// [`TabView::on_selection_changed`]. Closing is a request: remove the tab in
/// [`TabView::on_tab_close_requested`] and choose the next selection with
/// [`TabView::selected_index_after_removal`]. The view sizes like any element
/// (`VerticalAlignment="Top"`); give it a width for equal-width tabs to fill.
///
/// # Examples
///
/// ```
/// use gpui_winui_controls::navigation::{TabView, TabViewItem};
///
/// fn documents(selected: usize) -> TabView {
///     TabView::new("documents")
///         .item(TabViewItem::new("a").header("Document A").content("Text of A"))
///         .item(TabViewItem::new("b").header("Document B").content("Text of B"))
///         .selected_index(Some(selected))
///         .on_selection_changed(|index, _window, _cx| println!("tab {index}"))
/// }
/// ```
#[derive(IntoElement)]
pub struct TabView {
    id: ElementId,
    style: StyleRefinement,
    items: Vec<TabViewItem>,
    selected: Option<usize>,
    width_mode: TabViewWidthMode,
    close_mode: TabViewCloseButtonOverlayMode,
    add_button_visible: bool,
    header: Option<AnyElement>,
    footer: Option<AnyElement>,
    background: Option<Brush>,
    on_selection_changed: Option<IndexHandler>,
    on_close_requested: Option<IndexHandler>,
    on_add: Option<AddHandler>,
}

impl TabView {
    /// Creates a tab view.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            items: Vec::new(),
            selected: None,
            width_mode: TabViewWidthMode::Equal,
            close_mode: TabViewCloseButtonOverlayMode::Auto,
            add_button_visible: true,
            header: None,
            footer: None,
            background: None,
            on_selection_changed: None,
            on_close_requested: None,
            on_add: None,
        }
    }

    /// Adds a tab (`TabItems`).
    pub fn item(mut self, item: TabViewItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds tabs (`TabItems`).
    pub fn items(mut self, items: impl IntoIterator<Item = TabViewItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Sets `SelectedIndex`.
    pub fn selected_index(mut self, index: Option<usize>) -> Self {
        self.selected = index;
        self
    }

    /// Sets `TabWidthMode`.
    pub fn width_mode(mut self, mode: TabViewWidthMode) -> Self {
        self.width_mode = mode;
        self
    }

    /// Sets `CloseButtonOverlayMode`.
    pub fn close_button_overlay_mode(mut self, mode: TabViewCloseButtonOverlayMode) -> Self {
        self.close_mode = mode;
        self
    }

    /// Sets `IsAddTabButtonVisible` (default `true`).
    pub fn add_tab_button_visible(mut self, visible: bool) -> Self {
        self.add_button_visible = visible;
        self
    }

    /// Sets `TabStripHeader`, shown before the tabs.
    pub fn tab_strip_header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    /// Sets `TabStripFooter`, which fills the strip after the add button.
    /// Equal-width tabs leave room for the footer's laid-out width.
    pub fn tab_strip_footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Overrides the tab strip background (the `TabViewBackground` resource).
    pub fn tab_strip_background(mut self, brush: Brush) -> Self {
        self.background = Some(brush);
        self
    }

    /// Handles a request to select the tab at an index (`SelectionChanged`).
    pub fn on_selection_changed(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_changed = Some(Rc::new(handler));
        self
    }

    /// Handles a request to close the tab at an index (`TabCloseRequested`).
    pub fn on_tab_close_requested(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close_requested = Some(Rc::new(handler));
        self
    }

    /// Handles the add button (`AddTabButtonClick`).
    pub fn on_add_tab_button_click(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_add = Some(Rc::new(handler));
        self
    }

    /// The selection after the tab at `removed` is removed and `remaining` tabs are
    /// left, as `TabView::OnItemsChanged` computes it: the selected tab keeps its
    /// selection (shifting if a tab before it went away), and a removed selected
    /// tab hands the selection to the tab that takes its place, or the new last tab.
    pub fn selected_index_after_removal(
        selected: Option<usize>,
        removed: usize,
        remaining: usize,
    ) -> Option<usize> {
        if remaining == 0 {
            return None;
        }
        match selected {
            Some(selected) if selected > removed => Some(selected - 1),
            Some(selected) if selected < removed => Some(selected),
            _ => Some(removed.min(remaining - 1)),
        }
    }
}

impl Styled for TabView {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Sizes measured in the previous frame, which `TabView::UpdateTabWidths` reads from
/// the template's columns.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct StripLayout {
    /// `TabContainerGrid`.
    width: f32,
    /// `LeftContentColumn`.
    left: f32,
    /// `AddButtonColumn`.
    add: f32,
    /// The desired width of the `TabStripFooter` content.
    footer: f32,
    /// The selection that was last brought into view.
    revealed: Option<usize>,
}

/// Per-tab values the strip needs before the tabs are built.
struct TabInfo {
    id: ElementId,
    disabled: bool,
    closable: bool,
    pointer: Entity<PointerState>,
    focus: FocusHandle,
    close_focus: Option<FocusHandle>,
}

/// Everything shared by the tabs of one frame.
struct Shared {
    theme: Theme,
    item_style: Style,
    close_style: Style,
    line: Color,
    on_select: Option<IndexHandler>,
    close: IndexHandler,
}

impl RenderOnce for TabView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let view_style = theme.control_style("TabView", Some(styles::DEFAULT_TAB_VIEW_STYLE));
        let item_style = theme.control_style("TabViewItem", None);
        let add_style = theme.control_style("Button", Some(styles::TAB_VIEW_BUTTON_STYLE));
        let close_style = theme.control_style("Button", Some(styles::TAB_VIEW_CLOSE_BUTTON_STYLE));
        let scroll_style =
            theme.control_style("RepeatButton", Some(styles::TAB_VIEW_SCROLL_BUTTON_STYLE));

        let id = self.id.clone();
        let count = self.items.len();
        let selected = self.selected.filter(|&index| index < count);
        let padding = view_style.thickness("Padding").unwrap_or_default();
        let line = theme.color(keys::TAB_VIEW_BORDER_BRUSH);

        let layout =
            window.use_keyed_state((id.clone(), "layout"), cx, |_, _| StripLayout::default());
        let scroll = window
            .use_keyed_state((id.clone(), "scroll"), cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();
        let measured = *layout.read(cx);

        // `TabView::UpdateTabWidths`. The left and right scroll viewer columns and the
        // items presenter's header and footer are not part of the available width.
        let min_width = theme.double(keys::TAB_VIEW_ITEM_MIN_WIDTH) as f32;
        let max_width = theme.double(keys::TAB_VIEW_ITEM_MAX_WIDTH) as f32;
        let available = measured.width - measured.left - measured.add - measured.footer;
        let edges = 2.0 * ITEMS_EDGE_WIDTH + padding.left + padding.right;
        let (tab_width, overflow) = match self.width_mode {
            TabViewWidthMode::Equal if count > 0 => {
                if available > 0.0 {
                    let width = ((available - edges) / count as f32).clamp(min_width, max_width);
                    (Some(width), width * count as f32 + edges > available)
                } else {
                    (Some(max_width), false)
                }
            }
            _ => (None, scroll.max_offset().x > px(0.0)),
        };

        // Bring a newly selected tab into view (`TabViewItem::StartBringTabIntoView`).
        if measured.revealed != selected {
            if let Some(index) = selected {
                // The items presenter's header is the scroll content's first child.
                scroll.scroll_to_item(index + 1);
            }
            layout.update(cx, |layout, _| layout.revealed = selected);
        }

        // Retained state of every tab, keyed by the tab's key.
        let mut infos: Vec<TabInfo> = Vec::with_capacity(count);
        for item in &self.items {
            let item_id = ElementId::from((id.clone(), item.key.clone()));
            let pointer = pointer_state((item_id.clone(), "pointer"), window, cx);
            let focus = retained_focus((item_id.clone(), "focus"), window, cx);
            infos.push(TabInfo {
                id: item_id,
                disabled: item.disabled,
                closable: item.closable,
                pointer,
                focus,
                close_focus: None,
            });
        }
        // `TabViewItem::UpdateCloseButton`.
        let mut close_visible = Vec::with_capacity(count);
        for (index, info) in infos.iter_mut().enumerate() {
            let visible = info.closable
                && match self.close_mode {
                    TabViewCloseButtonOverlayMode::OnPointerOver => {
                        selected == Some(index) || info.pointer.read(cx).hovered
                    }
                    _ => true,
                };
            if visible && !info.disabled {
                info.close_focus =
                    Some(retained_focus((info.id.clone(), "close-focus"), window, cx));
            }
            close_visible.push(visible);
        }
        let add_focus = retained_focus((id.clone(), "add-focus"), window, cx);
        // ListView `TabNavigation="Once"`: only the selected tab is a tab stop, or the
        // first enabled one if that is disabled or nothing is selected.
        let tab_stop = selected
            .filter(|index| !infos[*index].disabled)
            .or_else(|| infos.iter().position(|info| !info.disabled));
        for (index, info) in infos.iter().enumerate() {
            let stop = tab_stop == Some(index);
            let _ = info.focus.clone().tab_stop(stop);
            if let Some(close) = &info.close_focus {
                // `CloseButton` `IsTabStop="False"`.
                let _ = close.clone().tab_stop(false);
            }
        }

        // The focus order of `TabView::MoveFocus`.
        let focus_order: Rc<Vec<FocusHandle>> = Rc::new(
            infos
                .iter()
                .filter(|info| !info.disabled)
                .flat_map(|info| {
                    std::iter::once(info.focus.clone()).chain(info.close_focus.clone())
                })
                .chain(self.add_button_visible.then(|| add_focus.clone()))
                .collect(),
        );
        let tab_focus: Rc<Vec<(FocusHandle, Option<FocusHandle>, bool)>> = Rc::new(
            infos
                .iter()
                .map(|info| (info.focus.clone(), info.close_focus.clone(), info.disabled))
                .collect(),
        );

        // `TabView::RequestCloseTab`: move focus off a closing tab, then raise
        // `TabCloseRequested`.
        let on_close = self.on_close_requested.clone();
        let close: IndexHandler = {
            let tab_focus = tab_focus.clone();
            let add_focus = self.add_button_visible.then(|| add_focus.clone());
            Rc::new(move |index, window: &mut Window, cx: &mut App| {
                let Some((tab, close, _)) = tab_focus.get(index) else {
                    return;
                };
                let focused =
                    tab.is_focused(window) || close.as_ref().is_some_and(|c| c.is_focused(window));
                if focused {
                    let next = tab_focus
                        .iter()
                        .enumerate()
                        .skip(index + 1)
                        .chain(tab_focus.iter().enumerate().take(index).rev())
                        .find(|(_, (_, _, disabled))| !disabled)
                        .map(|(_, (handle, _, _))| handle.clone())
                        .or_else(|| add_focus.clone());
                    if let Some(next) = next {
                        window.focus(&next, cx);
                    }
                }
                if let Some(on_close) = &on_close {
                    on_close(index, window, cx);
                }
            })
        };

        let closable: Rc<Vec<bool>> = Rc::new(
            infos
                .iter()
                .map(|info| info.closable && !info.disabled)
                .collect(),
        );

        // Separators: hidden on and left of the selected tab (`SetTabSeparatorOpacity`),
        // on a tab under the pointer or pressed, and left of a tab under the pointer
        // (`HideLeftAdjacentTabSeparator`).
        let hovered: Vec<bool> = infos
            .iter()
            .map(|info| {
                let pointer = *info.pointer.read(cx);
                (pointer.hovered || pointer.pressed()) && !info.disabled
            })
            .collect();

        let shared = Shared {
            theme: theme.clone(),
            item_style,
            close_style,
            line,
            on_select: self.on_selection_changed.clone(),
            close: close.clone(),
        };

        let mut content: Option<AnyElement> = None;
        let mut tabs: Vec<AnyElement> = Vec::with_capacity(count + 2);
        tabs.push(items_edge(
            line,
            if selected == Some(0) {
                ITEMS_EDGE_SHORT_WIDTH
            } else {
                ITEMS_EDGE_WIDTH
            },
            false,
        ));
        for (index, (item, info)) in self.items.into_iter().zip(infos).enumerate() {
            let is_selected = selected == Some(index);
            let separator = !(is_selected
                || selected == Some(index + 1)
                || hovered[index]
                || hovered.get(index + 1).copied().unwrap_or(false));
            let line_state = match selected {
                Some(s) if s == index => LineState::None,
                Some(s) if s == index + 1 => LineState::LeftOfSelected,
                Some(s) if index == s + 1 => LineState::RightOfSelected,
                _ => LineState::Normal,
            };
            let mut item = item;
            if is_selected {
                content = item.content.take();
            }
            tabs.push(render_tab(
                item,
                info,
                TabFlags {
                    index,
                    count,
                    selected: is_selected,
                    separator,
                    line: line_state,
                    close_visible: close_visible[index],
                    compact: self.width_mode == TabViewWidthMode::Compact && !is_selected,
                    width: tab_width,
                },
                &shared,
                window,
                cx,
            ));
        }
        tabs.push(items_edge(
            line,
            if selected.is_some_and(|s| s + 1 == count) {
                ITEMS_EDGE_SHORT_WIDTH
            } else {
                ITEMS_EDGE_WIDTH
            },
            true,
        ));

        // `TabScrollViewerStyle`: scroll buttons appear only while the tabs overflow.
        let offset = scroll.offset().x;
        let max_offset = scroll.max_offset().x;
        let scroll_button = |decrease: bool, window: &mut Window, cx: &mut App| {
            let container = theme.thickness(if decrease {
                keys::TAB_VIEW_ITEM_LEFT_SCROLL_BUTTON_CONTAINER_PADDING
            } else {
                keys::TAB_VIEW_ITEM_RIGHT_SCROLL_BUTTON_CONTAINER_PADDING
            });
            let enabled = if decrease {
                offset < px(0.0)
            } else {
                -offset < max_offset
            };
            let handle = scroll.clone();
            let button_id = ElementId::from((
                id.clone(),
                if decrease {
                    "scroll-decrease"
                } else {
                    "scroll-increase"
                },
            ));
            let button = glyph_button(GlyphButton {
                id: button_id.clone(),
                focus: None,
                glyph: if decrease {
                    SCROLL_DECREASE_GLYPH
                } else {
                    SCROLL_INCREASE_GLYPH
                },
                style: &scroll_style,
                keys: ButtonKeys::scroll(),
                normal_override: None,
                disabled: !enabled,
                label: if decrease {
                    SCROLL_DECREASE_NAME
                } else {
                    SCROLL_INCREASE_NAME
                },
                on_click: Rc::new(move |_, _| {
                    // `TabView::OnScrollDecreaseClick` / `OnScrollIncreaseClick`.
                    let mut position = handle.offset();
                    let max = handle.max_offset().x;
                    position.x = if decrease {
                        (position.x + px(SCROLL_AMOUNT)).min(px(0.0))
                    } else {
                        (position.x - px(SCROLL_AMOUNT)).max(-max)
                    };
                    handle.set_offset(position);
                }),
                theme: &theme,
                window,
                cx,
            });
            div()
                .relative()
                .flex_none()
                .flex()
                .items_end()
                .pl(px(container.left))
                .pr(px(container.right))
                .pb(px(container.bottom))
                .child(bottom_line(line, Thickness::default()))
                .child(button)
        };
        let decrease = if overflow {
            scroll_button(true, window, cx).into_any_element()
        } else {
            div()
                .relative()
                .flex_none()
                .w(px(EDGE_COLUMN_MIN_WIDTH))
                .child(bottom_line(line, Thickness::default()))
                .into_any_element()
        };
        let increase = overflow.then(|| scroll_button(false, window, cx));

        let tab_column = div()
            .flex_none()
            .min_w_0()
            .when(available > 0.0, |el| el.max_w(px(available)))
            .flex()
            .flex_row()
            .child(decrease)
            .child(
                div()
                    .id((id.clone(), "tabs"))
                    .flex_1()
                    .min_w_0()
                    .overflow_x_scroll()
                    .restrict_scroll_to_axis()
                    .track_scroll(&scroll)
                    .flex()
                    .flex_row()
                    .pl(px(SCROLL_CONTENT_LEFT_PADDING + padding.left))
                    .pr(px(padding.right))
                    .pt(px(padding.top))
                    .pb(px(padding.bottom))
                    .children(tabs),
            )
            .children(increase);

        // `AddButton` in a `Border` with `TabViewItemAddButtonContainerPadding`.
        let add_column = self.add_button_visible.then(|| {
            let container = theme.thickness(keys::TAB_VIEW_ITEM_ADD_BUTTON_CONTAINER_PADDING);
            let on_add = self.on_add.clone();
            div()
                .relative()
                .flex_none()
                .flex()
                .items_end()
                .pl(px(container.left))
                .pr(px(container.right))
                .pb(px(container.bottom))
                .child(bottom_line(line, Thickness::default()))
                .child(measure(&layout, |l, w| l.add = w))
                .child(glyph_button(GlyphButton {
                    id: (id.clone(), "add").into(),
                    focus: Some(add_focus.clone()),
                    glyph: ADD_GLYPH,
                    style: &add_style,
                    keys: ButtonKeys::add(),
                    normal_override: None,
                    disabled: false,
                    label: ADD_BUTTON_NAME,
                    on_click: Rc::new(move |window, cx| {
                        if let Some(on_add) = &on_add {
                            on_add(window, cx);
                        }
                    }),
                    theme: &theme,
                    window,
                    cx,
                }))
        });
        if !self.add_button_visible && measured.add != 0.0 {
            layout.update(cx, |l, _| l.add = 0.0);
        }

        let left_column = div()
            .relative()
            .flex_none()
            .min_w(px(EDGE_COLUMN_MIN_WIDTH))
            .flex()
            .child(bottom_line(line, Thickness::default()))
            .child(measure(&layout, |l, w| l.left = w))
            .children(self.header);

        let footer_layout = layout.clone();
        let footer = self.footer;
        if footer.is_none() && measured.footer != 0.0 {
            layout.update(cx, |l, _| l.footer = 0.0);
        }
        let right_column = div()
            .relative()
            .flex_1()
            .min_w_0()
            .flex()
            .child(bottom_line(line, Thickness::default()))
            .children(footer.map(|footer| Measured {
                child: footer,
                record: Box::new(move |width, window, cx| {
                    record_layout(&footer_layout, window, cx, |l| l.footer = width)
                }),
            }));

        let background = self
            .background
            .clone()
            .or_else(|| view_style.brush("Background"))
            .unwrap_or(Brush::Solid(Color::TRANSPARENT));

        // `TabView` keyboard accelerators and `TabViewItem::OnKeyDown`.
        let on_select = self.on_selection_changed.clone();
        let key_close = close.clone();
        let on_key_down = move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
            let keystroke = &event.keystroke;
            let modifiers = keystroke.modifiers;
            match keystroke.key.as_str() {
                "tab" if modifiers.control && !modifiers.alt => {
                    // `TabView::MoveSelection`.
                    let forward = !modifiers.shift;
                    if let Some(next) = move_selection(selected, &tab_focus, forward)
                        && let Some(on_select) = &on_select
                    {
                        on_select(next, window, cx);
                    }
                    cx.stop_propagation();
                }
                "f4" if modifiers.control && !modifiers.alt && !modifiers.shift => {
                    // `TabView::RequestCloseCurrentTab`.
                    if let Some(index) = selected
                        && closable.get(index).copied().unwrap_or(false)
                    {
                        key_close(index, window, cx);
                        cx.stop_propagation();
                    }
                }
                key @ ("left" | "right")
                    if !(modifiers.alt && modifiers.shift)
                        && !modifiers.control
                        && !modifiers.platform =>
                {
                    // `TabView::MoveFocus`.
                    let Some(position) = focus_order.iter().position(|h| h.is_focused(window))
                    else {
                        return;
                    };
                    let len = focus_order.len();
                    let next = if key == "right" {
                        (position + 1) % len
                    } else {
                        (position + len - 1) % len
                    };
                    window.focus(&focus_order[next], cx);
                    cx.stop_propagation();
                }
                _ => {}
            }
        };

        let strip_chrome = Chrome {
            background,
            background_sizing: Default::default(),
            border_brush: Brush::Solid(Color::TRANSPARENT),
            border_thickness: Thickness::default(),
            corner_radius: CornerRadius::default(),
        };
        let strip = div()
            .id((id.clone(), "strip"))
            .role(Role::TabList)
            .relative()
            .flex()
            .flex_row()
            .child(chrome_layer(strip_chrome))
            .child(measure(&layout, |l, w| l.width = w))
            .child(left_column)
            .child(tab_column)
            .children(add_column)
            .child(right_column);

        // `TabContentPresenter`: `BorderBrush`, `BorderThickness`, and `CornerRadius`
        // template-bound to the `TabView`, which sets none of them by default.
        let content_chrome = Chrome {
            background: Brush::Solid(Color::TRANSPARENT),
            background_sizing: Default::default(),
            border_brush: view_style
                .brush("BorderBrush")
                .unwrap_or(Brush::Solid(Color::TRANSPARENT)),
            border_thickness: view_style.thickness("BorderThickness").unwrap_or_default(),
            corner_radius: view_style.corner_radius("CornerRadius").unwrap_or_default(),
        };
        let border = content_chrome.border_thickness;
        let content_area = div()
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .pl(px(border.left))
            .pt(px(border.top))
            .pr(px(border.right))
            .pb(px(border.bottom))
            .child(chrome_layer(content_chrome))
            .children(content);

        let mut root = div()
            .id(id)
            .flex()
            .flex_col()
            .on_key_down(on_key_down)
            .child(strip)
            .child(content_area);
        root.style().refine(&self.style);
        root
    }
}

/// `TabView::MoveSelection`: the next enabled tab after (or before) the selection,
/// wrapping around.
fn move_selection(
    selected: Option<usize>,
    tabs: &[(FocusHandle, Option<FocusHandle>, bool)],
    forward: bool,
) -> Option<usize> {
    let count = tabs.len();
    if count == 0 {
        return None;
    }
    let original = selected.map_or(-1, |s| s as isize);
    let increment = if forward { 1 } else { -1 };
    let mut current = original + increment;
    for _ in 0..count {
        if current < 0 {
            current = count as isize - 1;
        } else if current >= count as isize {
            current = 0;
        }
        if current == original {
            return None;
        }
        if !tabs[current as usize].2 {
            return Some(current as usize);
        }
        current += increment;
    }
    None
}

/// The `BottomBorderLine` states of a tab.
#[derive(Clone, Copy, PartialEq, Eq)]
enum LineState {
    Normal,
    LeftOfSelected,
    RightOfSelected,
    None,
}

struct TabFlags {
    index: usize,
    count: usize,
    selected: bool,
    separator: bool,
    line: LineState,
    close_visible: bool,
    compact: bool,
    width: Option<f32>,
}

/// One `TabViewItem`.
fn render_tab(
    item: TabViewItem,
    info: TabInfo,
    flags: TabFlags,
    shared: &Shared,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = &shared.theme;
    let style = &shared.item_style;
    let pointer = *info.pointer.read(cx);
    let state = pointer.common_state(item.disabled);

    // `CommonStates` and `DisabledStates` of the `TabViewItem` template.
    let (background, foreground, icon_foreground, close_background, close_foreground) =
        if item.disabled {
            (
                keys::TAB_VIEW_ITEM_HEADER_BACKGROUND_DISABLED,
                keys::TAB_VIEW_ITEM_HEADER_FOREGROUND_DISABLED,
                // The later `IconControl.Foreground` setter of `Disabled` wins.
                keys::TAB_VIEW_BUTTON_FOREGROUND_DISABLED,
                keys::TAB_VIEW_ITEM_HEADER_DISABLED_CLOSE_BUTTON_BACKGROUND,
                keys::TAB_VIEW_ITEM_HEADER_DISABLED_CLOSE_BUTTON_FOREGROUND,
            )
        } else if flags.selected {
            (
                keys::TAB_VIEW_ITEM_HEADER_BACKGROUND,
                keys::TAB_VIEW_ITEM_HEADER_FOREGROUND_SELECTED,
                keys::TAB_VIEW_ITEM_ICON_FOREGROUND_SELECTED,
                keys::TAB_VIEW_ITEM_HEADER_SELECTED_CLOSE_BUTTON_BACKGROUND,
                keys::TAB_VIEW_ITEM_HEADER_SELECTED_CLOSE_BUTTON_FOREGROUND,
            )
        } else {
            match state {
                CommonState::Pressed => (
                    keys::TAB_VIEW_ITEM_HEADER_BACKGROUND_PRESSED,
                    keys::TAB_VIEW_ITEM_HEADER_FOREGROUND_PRESSED,
                    keys::TAB_VIEW_ITEM_ICON_FOREGROUND_PRESSED,
                    keys::TAB_VIEW_ITEM_HEADER_PRESSED_CLOSE_BUTTON_BACKGROUND,
                    keys::TAB_VIEW_ITEM_HEADER_PRESSED_CLOSE_BUTTON_FOREGROUND,
                ),
                CommonState::PointerOver => (
                    keys::TAB_VIEW_ITEM_HEADER_BACKGROUND_POINTER_OVER,
                    keys::TAB_VIEW_ITEM_HEADER_FOREGROUND_POINTER_OVER,
                    keys::TAB_VIEW_ITEM_ICON_FOREGROUND_POINTER_OVER,
                    keys::TAB_VIEW_ITEM_HEADER_POINTER_OVER_CLOSE_BUTTON_BACKGROUND,
                    keys::TAB_VIEW_ITEM_HEADER_POINTER_OVER_CLOSE_BUTTON_FOREGROUND,
                ),
                _ => (
                    keys::TAB_VIEW_ITEM_HEADER_BACKGROUND,
                    keys::TAB_VIEW_ITEM_HEADER_FOREGROUND,
                    keys::TAB_VIEW_ITEM_ICON_FOREGROUND,
                    keys::TAB_VIEW_ITEM_HEADER_CLOSE_BUTTON_BACKGROUND,
                    keys::TAB_VIEW_ITEM_HEADER_CLOSE_BUTTON_FOREGROUND,
                ),
            }
        };

    let radius = style.corner_radius("CornerRadius").unwrap_or_default();
    // `TabContainer` `CornerRadius`: `TopCornerRadiusFilterConverter`.
    let top_radius = CornerRadius::new(radius.top_left, radius.top_right, 0.0, 0.0);
    let (container_margin, border_brush, border_thickness) = if flags.selected {
        (
            theme.thickness(keys::TAB_VIEW_SELECTED_ITEM_HEADER_MARGIN),
            theme.brush(keys::TAB_VIEW_SELECTED_ITEM_BORDER_BRUSH),
            theme.thickness(keys::TAB_VIEW_SELECTED_ITEM_BORDER_THICKNESS),
        )
    } else {
        (
            Thickness::default(),
            style
                .brush("BorderBrush")
                .unwrap_or_else(|| theme.brush(keys::TAB_VIEW_ITEM_BORDER_BRUSH)),
            style.thickness("BorderThickness").unwrap_or_default(),
        )
    };
    // `CloseIconStates`.
    let container_padding = theme.thickness(if flags.close_visible {
        keys::TAB_VIEW_ITEM_HEADER_PADDING_WITH_CLOSE_BUTTON
    } else {
        keys::TAB_VIEW_ITEM_HEADER_PADDING_WITHOUT_CLOSE_BUTTON
    });
    let focused = keyboard_focused(&info.focus, window);
    let chrome = Chrome {
        background: theme.brush(background),
        background_sizing: Default::default(),
        border_brush,
        border_thickness,
        corner_radius: top_radius,
    };
    let focus_theme = focused.then(|| theme.clone());
    let container_layer = canvas(
        |bounds, _, _| bounds,
        move |bounds: Bounds<Pixels>, _, window, _| {
            chrome.paint(bounds, window);
            if let Some(theme) = &focus_theme {
                // `Control.IsTemplateFocusTarget`; `FocusVisualMargin` is 0.
                paint_focus_visual(bounds, top_radius, Thickness::default(), theme, window);
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full();

    // `IconBox`: a `Viewbox` of `TabViewItemHeaderIconSize` with
    // `TabViewItemHeaderIconMargin` (no margin in the `Compact` state).
    let icon_size = theme.double(keys::TAB_VIEW_ITEM_HEADER_ICON_SIZE) as f32;
    let icon_margin = if flags.compact {
        Thickness::default()
    } else {
        theme.thickness(keys::TAB_VIEW_ITEM_HEADER_ICON_MARGIN)
    };
    let icon = item.icon.map(|icon| {
        let symbol = TextSpec::symbol(theme, icon_size);
        div()
            .flex_none()
            .size(px(icon_size))
            .ml(px(icon_margin.left))
            .mr(px(icon_margin.right))
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .text_color(hsla(theme.color(icon_foreground)))
            .child(match icon {
                TabViewItemIcon::Glyph(glyph) => div()
                    .font(symbol.font())
                    .text_size(symbol.size)
                    .line_height(px(icon_size))
                    .child(glyph.char().to_string())
                    .into_any_element(),
                TabViewItemIcon::Element(element) => element,
            })
    });

    // `ContentPresenter`: the header at `TabViewItemHeaderFontSize`.
    let header_text = TextSpec::control(theme)
        .with_size(theme.double(keys::TAB_VIEW_ITEM_HEADER_FONT_SIZE) as f32)
        .with_weight(if flags.selected {
            SELECTED_WEIGHT
        } else {
            400.0
        });
    let header = (!flags.compact).then(|| {
        div()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .font(header_text.font())
            .text_size(header_text.size)
            .line_height(header_text.line_height(window))
            .text_color(hsla(theme.color(foreground)))
            .child(item.header.clone())
    });

    // `CloseButton`.
    let close_button = flags.close_visible.then(|| {
        let margin = theme.thickness(keys::TAB_VIEW_ITEM_HEADER_CLOSE_MARGIN);
        let close = shared.close.clone();
        let index = flags.index;
        div()
            .flex_none()
            .ml(px(margin.left))
            // The tab does not see presses on its close button.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(glyph_button(GlyphButton {
                id: (info.id.clone(), "close").into(),
                focus: info.close_focus.clone(),
                glyph: CLOSE_GLYPH,
                style: &shared.close_style,
                keys: ButtonKeys::close(),
                normal_override: Some((close_background, close_foreground)),
                disabled: item.disabled,
                label: CLOSE_BUTTON_NAME,
                on_click: Rc::new(move |window, cx| close(index, window, cx)),
                theme,
                window,
                cx,
            }))
    });

    let container = div()
        .relative()
        .flex_1()
        .min_w_0()
        .ml(px(container_margin.left))
        .mt(px(container_margin.top))
        .mr(px(container_margin.right))
        .mb(px(container_margin.bottom))
        .pl(px(border_thickness.left + container_padding.left))
        .pt(px(border_thickness.top + container_padding.top))
        .pr(px(border_thickness.right + container_padding.right))
        .pb(px(border_thickness.bottom + container_padding.bottom))
        .flex()
        .flex_row()
        .items_center()
        .child(container_layer)
        .children(icon)
        .children(header)
        .children(close_button);

    // Decorations painted behind `TabContainer`, in template order.
    let line = shared.line;
    let selected_fill = theme.color(keys::TAB_VIEW_ITEM_HEADER_BACKGROUND_SELECTED);
    let separator_color = theme.color(keys::TAB_VIEW_ITEM_SEPARATOR);
    let separator_margin = theme.thickness(keys::TAB_VIEW_ITEM_SEPARATOR_MARGIN);
    let corner = (radius.top_left, radius.top_right);
    let paint_flags = PaintFlags {
        line: match flags.line {
            LineState::Normal => Some((0.0, 0.0)),
            LineState::LeftOfSelected => Some((0.0, ADJACENT_LINE_GAP)),
            LineState::RightOfSelected => Some((ADJACENT_LINE_GAP, 0.0)),
            LineState::None => None,
        },
        selected: flags.selected,
        separator: flags.separator,
    };
    let decorations = canvas(
        |bounds, _, _| bounds,
        move |bounds: Bounds<Pixels>, _, window, _| {
            paint_tab_decorations(
                bounds,
                &paint_flags,
                line,
                selected_fill,
                separator_color,
                separator_margin,
                corner,
                window,
            )
        },
    )
    .absolute()
    .inset_0()
    .size_full();

    let min_height = style.number("MinHeight").unwrap_or_default() as f32;
    let on_select = shared.on_select.clone();
    let index = flags.index;
    let is_selected = flags.selected;
    let middle_close = shared.close.clone();
    let closable = item.closable && !item.disabled;
    let tab = div()
        .id(info.id.clone())
        .test_support()
        .track_focus(&info.focus)
        .role(Role::Tab)
        .aria_label(item.header.clone())
        .aria_selected(flags.selected)
        .aria_position_in_set(flags.index + 1)
        .aria_size_of_set(flags.count)
        .relative()
        .flex_none()
        .flex()
        .flex_col()
        .min_h(px(min_height))
        .when_some(flags.width, |el, width| el.w(px(width)))
        .child(decorations)
        .child(container)
        .when(!item.disabled, |el| {
            el.on_click(move |_, window, cx| {
                if !is_selected && let Some(on_select) = &on_select {
                    on_select(index, window, cx);
                }
            })
            // `TabViewItem::OnPointerReleased`: a middle click closes a closable tab.
            .on_mouse_up(MouseButton::Middle, move |_, window, cx| {
                if closable {
                    middle_close(index, window, cx);
                }
            })
        });
    if item.disabled {
        tab.into_any_element()
    } else {
        track_pointer(tab, &info.pointer).into_any_element()
    }
}

struct PaintFlags {
    line: Option<(f32, f32)>,
    selected: bool,
    separator: bool,
}

/// Paints `BottomBorderLine`, the `*RadiusRenderArc` paths, `SelectedBackgroundPath`,
/// and `TabSeparator` of one tab.
#[allow(clippy::too_many_arguments)]
fn paint_tab_decorations(
    bounds: Bounds<Pixels>,
    flags: &PaintFlags,
    line: Color,
    selected_fill: Color,
    separator: Color,
    separator_margin: Thickness,
    (left_corner, right_corner): (f32, f32),
    window: &mut Window,
) {
    let x = f32::from(bounds.origin.x);
    let y = f32::from(bounds.origin.y);
    let w = f32::from(bounds.size.width);
    let h = f32::from(bounds.size.height);
    let fill = |x0: f32, y0: f32, x1: f32, y1: f32, color: Color, window: &mut Window| {
        if x1 > x0 && y1 > y0 {
            window.paint_quad(quad(
                Bounds::from_corners(point(px(x0), px(y0)), point(px(x1), px(y1))),
                gpui::Corners::default(),
                hsla(color),
                gpui::Edges::default(),
                transparent_black(),
                Default::default(),
            ));
        }
    };
    if let Some((left, right)) = flags.line {
        fill(
            x + left,
            y + h - LINE_THICKNESS,
            x + w - right,
            y + h,
            line,
            window,
        );
    }
    if flags.selected {
        // `LeftRadiusRenderArc` (Margin="-4,0,0,0") and `RightRadiusRenderArc`
        // (Margin="0,0,-4,0"), 4x4 and bottom-aligned; path data copied from the template.
        let c = OUTER_CORNER;
        let p = |px_: f32, py_: f32| point(px(px_), px(py_));
        let top = y + h - c;
        let mut left = PathBuilder::fill();
        let ox = x - c;
        left.move_to(p(ox + 4.0, top));
        left.cubic_bezier_to(
            p(ox + 2.64582, top + 3.0),
            p(ox + 4.0, top + 1.19469),
            p(ox + 3.47624, top + 2.26706),
        );
        left.line_to(p(ox, top + 3.0));
        left.cubic_bezier_to(
            p(ox + 3.0, top),
            p(ox + 1.65685, top + 3.0),
            p(ox + 3.0, top + 1.65685),
        );
        left.line_to(p(ox + 4.0, top));
        left.close();
        let mut right = PathBuilder::fill();
        let ox = x + w;
        right.move_to(p(ox, top));
        right.cubic_bezier_to(
            p(ox + 1.35418, top + 3.0),
            p(ox, top + 1.19469),
            p(ox + 0.523755, top + 2.26706),
        );
        right.line_to(p(ox + 4.0, top + 3.0));
        right.cubic_bezier_to(
            p(ox + 1.0, top),
            p(ox + 2.34315, top + 3.0),
            p(ox + 1.0, top + 1.65685),
        );
        right.line_to(p(ox, top));
        right.close();
        for path in [left, right] {
            if let Ok(path) = path.build() {
                window.paint_path(path, hsla(line));
            }
        }
        // `SelectedBackgroundPath`: `TabViewTemplateSettings.TabGeometry` from
        // `TabViewItem::UpdateTabGeometry`, offset by its `Margin="-4,0"`.
        let mut shape = PathBuilder::fill();
        let (l, r) = (left_corner, right_corner);
        shape.move_to(p(x - c, y + h));
        shape.arc_to(p(c, c), px(0.0), false, false, p(x, y + h - c));
        shape.line_to(p(x, y + l));
        shape.arc_to(p(l, l), px(0.0), false, true, p(x + l, y));
        shape.line_to(p(x + w - r, y));
        shape.arc_to(p(r, r), px(0.0), false, true, p(x + w, y + r));
        shape.line_to(p(x + w, y + h - c));
        shape.arc_to(p(c, c), px(0.0), false, false, p(x + w + c, y + h));
        shape.close();
        if let Ok(shape) = shape.build() {
            window.paint_path(shape, hsla(selected_fill));
        }
    }
    if flags.separator {
        // `TabSeparator`: right-aligned in the middle column.
        fill(
            x + w - SEPARATOR_WIDTH,
            y + separator_margin.top,
            x + w,
            y + h - separator_margin.bottom,
            separator,
            window,
        );
    }
}

/// The `ItemsPresenter.Header` (`leading`) or `.Footer` grid with its short bottom line.
fn items_edge(line: Color, line_width: f32, trailing: bool) -> AnyElement {
    div()
        .relative()
        .flex_none()
        .w(px(ITEMS_EDGE_WIDTH))
        .child(
            canvas(
                |bounds, _, _| bounds,
                move |bounds: Bounds<Pixels>, _, window, _| {
                    let x = if trailing {
                        bounds.origin.x + bounds.size.width - px(line_width)
                    } else {
                        bounds.origin.x
                    };
                    window.paint_quad(quad(
                        Bounds {
                            origin: point(x, bounds.bottom() - px(LINE_THICKNESS)),
                            size: size(px(line_width), px(LINE_THICKNESS)),
                        },
                        gpui::Corners::default(),
                        hsla(line),
                        gpui::Edges::default(),
                        transparent_black(),
                        Default::default(),
                    ));
                },
            )
            .absolute()
            .inset_0()
            .size_full(),
        )
        .into_any_element()
}

/// A bottom-aligned 1px `Border` with `TabViewBorderBrush`, inset by `margin`.
fn bottom_line(line: Color, margin: Thickness) -> impl IntoElement {
    canvas(
        |bounds, _, _| bounds,
        move |bounds: Bounds<Pixels>, _, window, _| {
            let width = bounds.size.width - px(margin.left + margin.right);
            if width <= px(0.0) {
                return;
            }
            window.paint_quad(quad(
                Bounds {
                    origin: point(
                        bounds.origin.x + px(margin.left),
                        bounds.bottom() - px(LINE_THICKNESS),
                    ),
                    size: size(width, px(LINE_THICKNESS)),
                },
                gpui::Corners::default(),
                hsla(line),
                gpui::Edges::default(),
                transparent_black(),
                Default::default(),
            ));
        },
    )
    .absolute()
    .inset_0()
    .size_full()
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

/// Records a width measured during layout and re-renders the tab strip when it changed.
fn record_layout(
    layout: &Entity<StripLayout>,
    window: &Window,
    cx: &mut App,
    record: impl FnOnce(&mut StripLayout),
) {
    let mut next = *layout.read(cx);
    record(&mut next);
    if next != *layout.read(cx) {
        layout.update(cx, |layout, _| *layout = next);
        notify_after_draw(layout, window, cx);
    }
}

/// Records the width of the parent element into the strip layout.
fn measure(layout: &Entity<StripLayout>, set: fn(&mut StripLayout, f32)) -> impl IntoElement {
    let layout = layout.clone();
    canvas(
        move |bounds: Bounds<Pixels>, window, cx| {
            let width = f32::from(bounds.size.width);
            record_layout(&layout, window, cx, |l| set(l, width));
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
    .size_full()
}

/// A transparent wrapper that reports its child's laid-out width.
struct Measured {
    child: AnyElement,
    record: RecordWidth,
}

impl gpui::Element for Measured {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        (self.record)(f32::from(bounds.size.width), window, cx);
        self.child.prepaint(window, cx);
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
        self.child.paint(window, cx);
    }
}

/// Resource keys of a glyph button's `CommonStates`.
struct ButtonKeys {
    background: StateKeys,
    foreground: StateKeys,
    border: StateKeys,
}

impl ButtonKeys {
    /// `TabViewButtonStyle`.
    fn add() -> Self {
        Self {
            background: StateKeys {
                normal: keys::TAB_VIEW_BUTTON_BACKGROUND,
                pointer_over: keys::TAB_VIEW_BUTTON_BACKGROUND_POINTER_OVER,
                pressed: keys::TAB_VIEW_BUTTON_BACKGROUND_PRESSED,
                disabled: keys::TAB_VIEW_BUTTON_BACKGROUND_DISABLED,
            },
            foreground: StateKeys {
                normal: keys::TAB_VIEW_BUTTON_FOREGROUND,
                pointer_over: keys::TAB_VIEW_BUTTON_FOREGROUND_POINTER_OVER,
                pressed: keys::TAB_VIEW_BUTTON_FOREGROUND_PRESSED,
                disabled: keys::TAB_VIEW_BUTTON_FOREGROUND_DISABLED,
            },
            border: StateKeys {
                normal: keys::TAB_VIEW_BUTTON_BORDER_BRUSH,
                pointer_over: keys::TAB_VIEW_BUTTON_BORDER_BRUSH_POINTER_OVER,
                pressed: keys::TAB_VIEW_BUTTON_BORDER_BRUSH_PRESSED,
                disabled: keys::TAB_VIEW_BUTTON_BORDER_BRUSH_DISABLED,
            },
        }
    }

    /// `TabViewScrollButtonStyle`.
    fn scroll() -> Self {
        Self {
            background: StateKeys {
                normal: keys::TAB_VIEW_SCROLL_BUTTON_BACKGROUND,
                pointer_over: keys::TAB_VIEW_SCROLL_BUTTON_BACKGROUND_POINTER_OVER,
                pressed: keys::TAB_VIEW_SCROLL_BUTTON_BACKGROUND_PRESSED,
                disabled: keys::TAB_VIEW_SCROLL_BUTTON_BACKGROUND_DISABLED,
            },
            foreground: StateKeys {
                normal: keys::TAB_VIEW_SCROLL_BUTTON_FOREGROUND,
                pointer_over: keys::TAB_VIEW_SCROLL_BUTTON_FOREGROUND_POINTER_OVER,
                pressed: keys::TAB_VIEW_SCROLL_BUTTON_FOREGROUND_PRESSED,
                disabled: keys::TAB_VIEW_SCROLL_BUTTON_FOREGROUND_DISABLED,
            },
            border: StateKeys {
                normal: keys::TAB_VIEW_SCROLL_BUTTON_BORDER_BRUSH,
                pointer_over: keys::TAB_VIEW_SCROLL_BUTTON_BORDER_BRUSH_POINTER_OVER,
                pressed: keys::TAB_VIEW_SCROLL_BUTTON_BORDER_BRUSH_PRESSED,
                disabled: keys::TAB_VIEW_SCROLL_BUTTON_BORDER_BRUSH_DISABLED,
            },
        }
    }

    /// `TabViewCloseButtonStyle`. Its template has no `Disabled` state; the item's
    /// `Disabled` setters provide the normal values instead.
    fn close() -> Self {
        Self {
            background: StateKeys {
                normal: keys::TAB_VIEW_ITEM_HEADER_CLOSE_BUTTON_BACKGROUND,
                pointer_over: keys::TAB_VIEW_ITEM_HEADER_CLOSE_BUTTON_BACKGROUND_POINTER_OVER,
                pressed: keys::TAB_VIEW_ITEM_HEADER_CLOSE_BUTTON_BACKGROUND_PRESSED,
                disabled: keys::TAB_VIEW_ITEM_HEADER_DISABLED_CLOSE_BUTTON_BACKGROUND,
            },
            foreground: StateKeys {
                normal: keys::TAB_VIEW_ITEM_HEADER_CLOSE_BUTTON_FOREGROUND,
                pointer_over: keys::TAB_VIEW_ITEM_HEADER_CLOSE_BUTTON_FOREGROUND_POINTER_OVER,
                pressed: keys::TAB_VIEW_ITEM_HEADER_CLOSE_BUTTON_FOREGROUND_PRESSED,
                disabled: keys::TAB_VIEW_ITEM_HEADER_DISABLED_CLOSE_BUTTON_FOREGROUND,
            },
            border: StateKeys {
                normal: keys::TAB_VIEW_ITEM_HEADER_CLOSE_BUTTON_BORDER_BRUSH,
                pointer_over: keys::TAB_VIEW_ITEM_HEADER_CLOSE_BUTTON_BORDER_BRUSH_POINTER_OVER,
                pressed: keys::TAB_VIEW_ITEM_HEADER_CLOSE_BUTTON_BORDER_BRUSH_PRESSED,
                disabled: keys::TAB_VIEW_ITEM_HEADER_CLOSE_BUTTON_BORDER_BRUSH_DISABLED,
            },
        }
    }
}

struct GlyphButton<'a> {
    id: ElementId,
    focus: Option<FocusHandle>,
    glyph: Glyph,
    style: &'a Style,
    keys: ButtonKeys,
    /// The item-state `Background`/`Foreground` setters that replace the style's
    /// normal values (`CloseButton.Background` / `.Foreground` in the item template).
    normal_override: Option<(gpui_winui_theme::ResourceKey, gpui_winui_theme::ResourceKey)>,
    disabled: bool,
    label: &'static str,
    on_click: AddHandler,
    theme: &'a Theme,
    window: &'a mut Window,
    cx: &'a mut App,
}

/// A `Button` or `RepeatButton` whose template is a single `ContentPresenter` with a
/// symbol glyph: the add, close, and scroll buttons.
fn glyph_button(button: GlyphButton<'_>) -> AnyElement {
    let GlyphButton {
        id,
        focus,
        glyph,
        style,
        mut keys,
        normal_override,
        disabled,
        label,
        on_click,
        theme,
        window,
        cx,
    } = button;
    if let Some((background, foreground)) = normal_override {
        keys.background.normal = background;
        keys.foreground.normal = foreground;
        keys.background.disabled = background;
        keys.foreground.disabled = foreground;
    }
    let pointer = pointer_state((id.clone(), "pointer"), window, cx);
    let state = pointer.read(cx).common_state(disabled);
    let width = style.number("Width").unwrap_or_default() as f32;
    let height = style.number("Height").unwrap_or_default() as f32;
    let font_size = style.number("FontSize").unwrap_or_default() as f32;
    let radius = style.corner_radius("CornerRadius").unwrap_or_default();
    let focus_margin = style
        .thickness("FocusVisualMargin")
        .unwrap_or(Thickness::uniform(-3.0));
    let chrome = Chrome {
        background: keys.background.brush(theme, state),
        background_sizing: style.background_sizing(),
        border_brush: keys.border.brush(theme, state),
        border_thickness: style.thickness("BorderThickness").unwrap_or_default(),
        corner_radius: radius,
    };
    let focused = focus.as_ref().is_some_and(|f| keyboard_focused(f, window));
    let focus_theme = focused.then(|| theme.clone());
    let symbol = TextSpec::symbol(theme, font_size);
    let mut base = gpui_base::Button::new(id)
        .disabled(disabled)
        .accessibility_label(label)
        .on_click(move |_, window, cx| on_click(window, cx));
    match &focus {
        Some(focus) => base = base.track_focus(focus),
        None => base = base.focusable(false),
    }
    track_pointer(base, &pointer)
        .relative()
        .flex_none()
        .w(px(width))
        .h(px(height))
        .flex()
        .items_center()
        .justify_center()
        .font(symbol.font())
        .text_size(symbol.size)
        .line_height(px(height))
        .text_color(hsla(keys.foreground.color(theme, state)))
        .child(
            canvas(
                |bounds, _, _| bounds,
                move |bounds: Bounds<Pixels>, _, window, _| {
                    chrome.paint(bounds, window);
                    if let Some(theme) = &focus_theme {
                        paint_focus_visual(bounds, radius, focus_margin, theme, window);
                    }
                },
            )
            .absolute()
            .inset_0()
            .size_full(),
        )
        .child(glyph.char().to_string())
        .into_any_element()
}
