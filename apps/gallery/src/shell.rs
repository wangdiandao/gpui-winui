//! Port of WinUI-Gallery `MainWindow.xaml`: the `TitleBar` with the controls search
//! box, the `NavigationView` menu built from the catalog, and the root frame with its
//! back stack.

use std::rc::Rc;

use gpui::{
    AnyView, App, AppContext, Context, Entity, Global, InteractiveElement, IntoElement,
    MouseButton, NavigationDirection, ParentElement, Render, SharedString, Styled, WeakEntity,
    Window, div, img, px,
};
use gpui_winui::{
    AutoSuggestBox, KeyboardAccelerator, NavigationView, NavigationViewBackButtonVisible,
    NavigationViewDisplayMode, NavigationViewItem, NavigationViewMenuItem,
    NavigationViewPaneDisplayMode, SETTINGS_ITEM_KEY, TextChangeReason, TitleBar,
    TitleBarContentAlignment, icons::Glyph,
};

use crate::{
    catalog::{self, Group, Item},
    item_page::ItemPage,
    page_frame::{NavigationTransition, PageFrame},
    pages::{self, OpenItem},
    samples, symbols,
};

/// Key of the `Home` menu item.
const HOME_KEY: &str = "Home";
/// Key of the `AllControlsItem` menu item.
const ALL_CONTROLS_KEY: &str = "AllControls";
/// "No results found", the only suggestion when nothing matches.
const NO_RESULTS: &str = "No results found";

/// A page of the root frame and its navigation parameter.
#[derive(Clone, Debug, PartialEq)]
pub enum Route {
    /// `HomePage`.
    Home,
    /// `AllControlsPage`.
    AllControls,
    /// `SectionPage` with a group identifier.
    Section(&'static str),
    /// `ItemPage` with an item identifier.
    Item(&'static str),
    /// `SearchResultsPage` with the query text.
    Search(SharedString),
    /// `SettingsPage`.
    Settings,
}

impl Route {
    /// The menu item `EnsureNavigationSelection` selects for the page, if any.
    fn selection(&self) -> Option<SharedString> {
        match self {
            Route::Home => Some(HOME_KEY.into()),
            Route::AllControls => Some(ALL_CONTROLS_KEY.into()),
            Route::Section(id) | Route::Item(id) => Some(SharedString::new_static(id)),
            Route::Search(_) => None,
            Route::Settings => Some(SETTINGS_ITEM_KEY.into()),
        }
    }
}

/// The content of the root frame.
#[derive(Clone)]
enum Page {
    View(AnyView),
    AllControls,
    Section(&'static Group),
}

pub struct Shell {
    /// The frame's back stack, each entry with the transition it was navigated to with;
    /// the last entry is the current page.
    history: Vec<(Route, NavigationTransition)>,
    page: Page,
    frame: PageFrame<Page>,
    /// The last selected menu item (search results keep the previous selection).
    selected: Option<SharedString>,
    /// `NavigationView.IsPaneOpen`, kept for the title bar's pane toggle button.
    pane_open: bool,
    search_text: SharedString,
    suggestions: Vec<&'static Item>,
    /// Menu items expanded by `EnsureNavigationSelection`.
    expanded: Vec<SharedString>,
}

struct ActiveShell(WeakEntity<Shell>);

impl Global for ActiveShell {}

/// Navigates the window's root frame to an item page, as `App.MainWindow.Navigate`
/// does in WinUI-Gallery.
pub fn navigate(unique_id: &str, window: &mut Window, cx: &mut App) {
    if let Some(item) = ported_item(unique_id) {
        navigate_to(Route::Item(item.unique_id.as_str()), window, cx);
    }
}

/// Navigates the window's root frame to a page with the default transition.
pub fn navigate_to(route: Route, window: &mut Window, cx: &mut App) {
    navigate_with(route, NavigationTransition::default(), window, cx);
}

fn navigate_with(
    route: Route,
    transition: NavigationTransition,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(shell) = cx
        .try_global::<ActiveShell>()
        .and_then(|active| active.0.upgrade())
    else {
        return;
    };
    // Defer: the caller is usually rendering or handling an event of the current page.
    window.defer(cx, move |window, cx| {
        shell.update(cx, |shell, cx| {
            shell.push_with(route, transition, window, cx);
            cx.notify();
        });
    });
}

/// Opens an item page from a tile (`ItemsPageBase.OnItemGridViewItemClick`).
pub fn open_item() -> OpenItem {
    Rc::new(|item, window, cx| {
        navigate_with(
            Route::Item(item.unique_id.as_str()),
            NavigationTransition::DrillIn,
            window,
            cx,
        )
    })
}

/// `DesignItem` and `AccessibilityItem`: key, title, icon, and the child
/// items (key, content, icon) of `MainWindow.xaml`.
#[allow(clippy::type_complexity)]
const SPECIAL_SECTIONS: [(&str, &str, char, &[(&str, &str, Option<char>)]); 2] = [
    (
        "Design",
        "Design",
        '\u{EB3C}',
        &[
            ("Color", "Color", Some('\u{E790}')),
            ("Geometry", "Geometry", Some('\u{E743}')),
            ("Iconography", "Iconography", Some('\u{ED58}')),
            ("Spacing", "Spacing", Some('\u{E8B3}')),
            ("Typography", "Typography", Some('\u{E8D2}')),
        ],
    ),
    (
        "Accessibility",
        "Accessibility",
        '\u{E776}',
        &[
            ("AccessibilityScreenReader", "Screen reader support", None),
            ("AccessibilityKeyboard", "Keyboard support", None),
            ("AccessibilityColorContrast", "Color contrast", None),
        ],
    ),
];

/// The menu item that contains `key`.
fn parent_key(key: &str) -> Option<&'static str> {
    if let Some((parent, ..)) = SPECIAL_SECTIONS
        .iter()
        .find(|(_, _, _, children)| children.iter().any(|(id, _, _)| *id == key))
    {
        return Some(parent);
    }
    catalog::groups()
        .iter()
        .filter(|group| !group.is_special_section)
        .find(|group| group.items.iter().any(|item| item.unique_id == key))
        .map(|group| group.unique_id.as_str())
}

/// Items of a group that have a ported page.
fn ported(group: &'static Group) -> impl Iterator<Item = &'static Item> {
    group
        .items
        .iter()
        .filter(|item| samples::page(&item.unique_id).is_some())
}

/// The catalog item with a ported page, for item identifiers that come from outside
/// the menu.
fn ported_item(unique_id: &str) -> Option<&'static Item> {
    catalog::item(unique_id).filter(|item| samples::page(&item.unique_id).is_some())
}

/// Parses an `IconGlyph` string such as `""`.
fn glyph(text: &str) -> Option<Glyph> {
    text.chars().next().map(Glyph::new)
}

/// `OnControlsSearchBoxTextChanged`: items whose title or a tag contains every
/// space-separated token, those starting with the query first, then by title.
pub fn search(query: &str) -> Vec<&'static Item> {
    let query_lower = query.to_lowercase();
    let tokens: Vec<String> = query_lower.split(' ').map(str::to_owned).collect();
    let mut items: Vec<&'static Item> = catalog::groups()
        .iter()
        .flat_map(ported)
        .filter(|item| {
            let title = item.title.to_lowercase();
            tokens.iter().all(|token| {
                title.contains(token.as_str())
                    || item
                        .tags
                        .iter()
                        .any(|tag| tag.to_lowercase().contains(token.as_str()))
            })
        })
        .collect();
    items.sort_by(|a, b| {
        let a_starts = a.title.to_lowercase().starts_with(&query_lower);
        let b_starts = b.title.to_lowercase().starts_with(&query_lower);
        b_starts.cmp(&a_starts).then_with(|| a.title.cmp(&b.title))
    });
    items
}

impl Shell {
    pub fn new(item: Option<String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let weak = cx.entity().downgrade();
        cx.set_global(ActiveShell(weak));
        let route = item
            .as_deref()
            .and_then(ported_item)
            .map_or(Route::Home, |item| Route::Item(item.unique_id.as_str()));
        let mut shell = Self {
            history: Vec::new(),
            page: Page::AllControls,
            frame: PageFrame::new(),
            selected: None,
            // The pane is open in Expanded mode, the mode of the default window size.
            pane_open: f32::from(window.viewport_size().width) >= 1008.0,
            search_text: SharedString::default(),
            suggestions: Vec::new(),
            expanded: Vec::new(),
        };
        shell.push(route, window, cx);
        shell
    }

    /// `Frame.Navigate`.
    fn push(&mut self, route: Route, window: &mut Window, cx: &mut App) {
        self.push_with(route, NavigationTransition::default(), window, cx);
    }

    /// `Frame.Navigate` with a `NavigationTransitionInfo`.
    fn push_with(
        &mut self,
        route: Route,
        transition: NavigationTransition,
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.history.last().is_some_and(|(last, _)| *last == route) {
            return;
        }
        // The first page of a frame has no transition.
        if !self.history.is_empty() {
            self.frame
                .navigate(self.page.clone(), transition, false, cx);
        }
        self.history.push((route.clone(), transition));
        self.show(route, window, cx);
    }

    /// `Frame.GoBack`.
    fn go_back(&mut self, window: &mut Window, cx: &mut App) {
        if self.history.len() > 1
            && let Some((_, transition)) = self.history.pop()
            && let Some((route, _)) = self.history.last().cloned()
        {
            self.frame.navigate(self.page.clone(), transition, true, cx);
            self.show(route, window, cx);
        }
    }

    fn show(&mut self, route: Route, window: &mut Window, cx: &mut App) {
        if let Some(selected) = route.selection() {
            // `EnsureNavigationSelection`: expand the menu item that contains the selection.
            if let Some(parent) = parent_key(&selected)
                && !self.expanded.iter().any(|key| key.as_ref() == parent)
            {
                self.expanded.push(SharedString::new_static(parent));
            }
            self.selected = Some(selected);
        }
        self.page = match &route {
            Route::Home => Page::View(cx.new(|cx| pages::home::HomePage::new(window, cx)).into()),
            Route::AllControls => Page::AllControls,
            Route::Section(id) => match catalog::groups().iter().find(|g| g.unique_id == *id) {
                Some(group) => Page::Section(group),
                None => Page::AllControls,
            },
            Route::Item(id) => match catalog::item(id) {
                Some(item) => {
                    pages::home::visit(item, cx);
                    Page::View(cx.new(|cx| ItemPage::new(item, window, cx)).into())
                }
                None => Page::AllControls,
            },
            Route::Search(query) => Page::View(
                cx.new(|cx| pages::search::SearchResultsPage::new(query.clone(), window, cx))
                    .into(),
            ),
            Route::Settings => Page::View(
                cx.new(|cx| pages::settings::SettingsPage::new(window, cx))
                    .into(),
            ),
        };
    }

    /// `OnNavigationViewSelectionChanged`.
    fn select(&mut self, key: &str, is_settings: bool, window: &mut Window, cx: &mut App) {
        let route = if is_settings {
            Route::Settings
        } else if key == HOME_KEY {
            Route::Home
        } else if key == ALL_CONTROLS_KEY {
            Route::AllControls
        } else if let Some(group) = catalog::groups()
            .iter()
            .find(|group| !group.is_special_section && group.unique_id == key)
        {
            Route::Section(group.unique_id.as_str())
        } else if let Some(item) = catalog::item(key) {
            Route::Item(item.unique_id.as_str())
        } else {
            return;
        };
        self.push(route, window, cx);
    }

    /// The `MenuItems` of `MainWindow.xaml` and `AddNavigationMenuItems`.
    fn menu_items(&self) -> Vec<NavigationViewMenuItem> {
        let is_expanded = |key: &str| {
            self.expanded
                .iter()
                .any(|expanded| expanded.as_ref() == key)
        };
        let mut menu: Vec<NavigationViewMenuItem> = vec![
            NavigationViewItem::new(HOME_KEY, "Home")
                .icon(symbols::Home)
                .into(),
        ];

        let special = SPECIAL_SECTIONS;
        for (key, title, icon, children) in special {
            let children: Vec<NavigationViewMenuItem> = children
                .iter()
                .filter(|(id, _, _)| samples::page(id).is_some())
                .map(|(id, content, icon)| {
                    let item = NavigationViewItem::new(*id, *content);
                    match icon {
                        Some(icon) => item.icon(Glyph::new(*icon)).into(),
                        None => item.into(),
                    }
                })
                .collect();
            if children.is_empty() {
                continue;
            }
            let expanded = is_expanded(key);
            menu.push(
                NavigationViewItem::new(key, title)
                    .icon(Glyph::new(icon))
                    .selects_on_invoked(false)
                    .expanded(expanded)
                    .children(children)
                    .into(),
            );
        }

        menu.push(NavigationViewMenuItem::header("Controls"));
        menu.push(
            NavigationViewItem::new(ALL_CONTROLS_KEY, "All")
                .icon(Glyph::new('\u{E8A9}'))
                .into(),
        );

        let mut groups: Vec<&'static Group> = catalog::groups()
            .iter()
            .filter(|group| !group.is_special_section)
            .collect();
        groups.sort_by(|a, b| a.title.cmp(&b.title));
        for group in groups {
            let children: Vec<NavigationViewMenuItem> = ported(group)
                .map(|item| {
                    let nav = NavigationViewItem::new(item.unique_id.clone(), item.title.clone());
                    // `AutomationProperties.Name` names experimental items "<Title>, Experimental".
                    if item.is_experimental {
                        nav.accessibility_label(format!("{}, Experimental", item.title))
                            .into()
                    } else {
                        nav.into()
                    }
                })
                .collect();
            if children.is_empty() {
                continue;
            }
            let expanded = is_expanded(&group.unique_id);
            let mut item = NavigationViewItem::new(group.unique_id.clone(), group.title.clone())
                .expanded(expanded)
                .children(children);
            if let Some(icon) = group.icon_glyph.as_deref().and_then(glyph) {
                item = item.icon(icon);
            }
            menu.push(item.into());
        }
        menu
    }

    fn search_box(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let changed = entity.clone();
        let submitted = entity.clone();
        let suggestions: Vec<SharedString> = if self.search_text.is_empty() {
            Vec::new()
        } else if self.suggestions.is_empty() {
            vec![NO_RESULTS.into()]
        } else {
            self.suggestions
                .iter()
                .map(|item| SharedString::from(item.title.clone()))
                .collect()
        };
        // controlsSearchBox: MaxWidth="580" VerticalAlignment="Center". Its MinWidth="320" does
        // not fit next to the caption buttons in the smallest window, so the box shrinks there.
        div().w_full().min_w_0().child(TitleBar::interactive(
            AutoSuggestBox::new("controlsSearchBox")
                .text(self.search_text.clone())
                .max_width(580.0)
                .placeholder("Search controls and samples...")
                .query_icon(symbols::Find)
                .accessibility_label("Search controls and samples")
                .keyboard_accelerator(KeyboardAccelerator::control("F"))
                .suggestions(suggestions)
                .on_text_changed(move |text, reason, _, cx| {
                    let text = text.clone();
                    changed.update(cx, |shell, cx| {
                        shell.search_text = text.clone();
                        if reason == TextChangeReason::UserInput {
                            shell.suggestions = search(&text);
                        }
                        cx.notify();
                    });
                })
                .on_query_submitted(move |event, window, cx| {
                    let chosen = event
                        .chosen_suggestion
                        .and_then(|index| submitted.read(cx).suggestions.get(index).copied());
                    let route = match chosen {
                        Some(item) => Route::Item(item.unique_id.as_str()),
                        None if !event.query_text.is_empty()
                            && event.query_text.as_ref() != NO_RESULTS =>
                        {
                            Route::Search(event.query_text.clone())
                        }
                        None => return,
                    };
                    submitted.update(cx, |shell, cx| {
                        shell.push(route, window, cx);
                        cx.notify();
                    });
                }),
        ))
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let back = entity.clone();
        let toggle = entity.clone();
        let select = entity.clone();
        let pane = entity.clone();
        let mode = entity.clone();
        let expansion = entity.clone();
        let mouse_back = entity.clone();
        let content = self.frame.render(
            &self.page,
            div().size_full(),
            window,
            cx,
            |page, window, cx| match page {
                Page::View(view) => view.clone().into_any_element(),
                Page::AllControls => {
                    pages::all_controls(open_item(), window, cx).into_any_element()
                }
                Page::Section(group) => {
                    pages::section(group, open_item(), window, cx).into_any_element()
                }
            },
        );
        // `NavigationOrientationHelper`: Left uses Auto, Top uses Top.
        let top = crate::settings::get(cx).navigation_top;
        let title_bar = TitleBar::new("titleBar")
            .window_title_bar(true)
            .title(crate::project::APP_TITLE_NAME)
            .icon(
                // The TitleBar shows its icon at 16 px.
                img(crate::project::icon(16.0, window.scale_factor())).size_full(),
            )
            .content_alignment(TitleBarContentAlignment::Stretch)
            .content(self.search_box(cx))
            .content_is_drag_region(true)
            // `IsBackButtonVisible="{x:Bind rootFrame.CanGoBack}"`.
            .back_button_visible(self.history.len() > 1)
            // `OnPaneDisplayModeChanged`: no pane toggle in Top mode.
            .pane_toggle_button_visible(!top)
            .on_back_requested(move |window, cx| {
                back.update(cx, |shell, cx| {
                    shell.go_back(window, cx);
                    cx.notify();
                })
            })
            .on_pane_toggle_requested(move |_, cx| {
                toggle.update(cx, |shell, cx| {
                    shell.pane_open = !shell.pane_open;
                    cx.notify();
                })
            });
        let navigation = NavigationView::new("NavigationViewControl")
            .pane_display_mode(if top {
                NavigationViewPaneDisplayMode::Top
            } else {
                NavigationViewPaneDisplayMode::Auto
            })
            .back_button_visible(NavigationViewBackButtonVisible::Collapsed)
            .pane_toggle_button_visible(false)
            .pane_open(self.pane_open)
            .menu_items(self.menu_items())
            .selected(self.selected.clone())
            .on_selection_changed(move |event, window, cx| {
                let key = event.selected_key.clone();
                let is_settings = event.is_settings_selected;
                select.update(cx, |shell, cx| {
                    shell.select(&key, is_settings, window, cx);
                    cx.notify();
                })
            })
            .on_pane_open_change(move |open, _, cx| {
                pane.update(cx, |shell, cx| {
                    shell.pane_open = open;
                    cx.notify();
                })
            })
            .on_expanded_change(move |key, expanded, _, cx| {
                expansion.update(cx, |shell, cx| {
                    shell.expanded.retain(|other| other != key);
                    if expanded {
                        shell.expanded.push(key.clone());
                    }
                    cx.notify();
                })
            })
            .on_display_mode_changed(move |display_mode, _, cx| {
                mode.update(cx, |shell, cx| {
                    shell.pane_open = display_mode == NavigationViewDisplayMode::Expanded;
                    cx.notify();
                })
            })
            .content(content);
        div()
            .size_full()
            .flex()
            .flex_col()
            // `RootGrid_PointerPressed`: XButton1 goes back.
            .on_mouse_down(
                MouseButton::Navigate(NavigationDirection::Back),
                move |_, window, cx| {
                    mouse_back.update(cx, |shell, cx| {
                        shell.go_back(window, cx);
                        cx.notify();
                    })
                },
            )
            .child(title_bar)
            // NavigationView.Margin="0,-2,0,0" in a restored window (`AdjustNavigationViewMargin`).
            .child(div().flex_1().min_h_0().mt(px(-2.0)).child(navigation))
    }
}

/// Keeps the active shell entity alive in tests and examples.
pub fn active(cx: &App) -> Option<Entity<Shell>> {
    cx.try_global::<ActiveShell>()
        .and_then(|active| active.0.upgrade())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_needs_every_token_and_puts_prefix_matches_first() {
        let results = search("button");
        assert!(!results.is_empty());
        assert!(results[0].title.to_lowercase().starts_with("button"));
        let split = search("split button");
        assert!(split.iter().all(|item| {
            let title = item.title.to_lowercase();
            let tags: Vec<String> = item.tags.iter().map(|t| t.to_lowercase()).collect();
            ["split", "button"]
                .iter()
                .all(|token| title.contains(token) || tags.iter().any(|t| t.contains(token)))
        }));
    }

    #[test]
    fn items_without_a_page_do_not_open() {
        assert!(ported_item("Button").is_some());
        assert!(catalog::item("AppNotification").is_some());
        assert!(ported_item("AppNotification").is_none());
    }

    #[test]
    fn items_expand_their_group() {
        assert_eq!(parent_key("Button"), Some("BasicInput"));
        assert_eq!(parent_key("Color"), Some("Design"));
        assert_eq!(parent_key("Home"), None);
    }

    #[gpui::test]
    fn navigation_plays_a_transition_and_other_updates_do_not(cx: &mut gpui::TestAppContext) {
        use crate::page_frame::tests::next_frame;

        cx.update(|cx| {
            gpui_winui::init(cx);
            cx.set_global(crate::settings::Settings::default());
        });
        let (_, cx) = cx.add_window_view(|window, cx| {
            let shell = cx.new(|cx| Shell::new(None, window, cx));
            gpui_base::Root::new(shell, window, cx)
        });
        let shell = cx.update(|_, cx| active(cx)).expect("shell");
        let running = |cx: &mut gpui::VisualTestContext| {
            shell.read_with(cx, |shell, _| shell.frame.is_running())
        };
        let settle = |cx: &mut gpui::VisualTestContext| {
            for _ in 0..40 {
                next_frame(16, cx);
            }
        };
        next_frame(0, cx);
        assert!(!running(cx), "the first page has no transition");

        let section = catalog::groups()
            .iter()
            .find(|group| !group.is_special_section)
            .map(|group| Route::Section(group.unique_id.as_str()))
            .expect("a section");
        let routes = [
            (Route::AllControls, NavigationTransition::Entrance),
            (section, NavigationTransition::DrillIn),
            (
                Route::Search("button".into()),
                NavigationTransition::Entrance,
            ),
            (Route::Settings, NavigationTransition::Entrance),
            (Route::Home, NavigationTransition::Entrance),
        ];
        for (route, transition) in routes.clone() {
            cx.update(|window, cx| navigate_with(route.clone(), transition, window, cx));
            assert!(running(cx), "{route:?}");
            settle(cx);
            assert!(!running(cx), "{route:?}");
        }

        // Typing in the search box, a theme change, and navigating to the current page.
        shell.update(cx, |shell, cx| {
            shell.search_text = "but".into();
            shell.suggestions = search("but");
            cx.notify();
        });
        next_frame(16, cx);
        assert!(!running(cx));
        cx.update(|_, cx| {
            gpui_winui::set_requested_theme(gpui_winui::RequestedTheme::Dark, cx);
        });
        next_frame(16, cx);
        assert!(!running(cx));
        cx.update(|window, cx| navigate_to(Route::Home, window, cx));
        assert!(!running(cx));

        for _ in routes {
            cx.update(|window, cx| shell.update(cx, |shell, cx| shell.go_back(window, cx)));
            assert!(running(cx));
            settle(cx);
            assert!(!running(cx));
        }
        cx.update(|window, cx| shell.update(cx, |shell, cx| shell.go_back(window, cx)));
        assert!(!running(cx), "there is no page to go back to");
    }
}
