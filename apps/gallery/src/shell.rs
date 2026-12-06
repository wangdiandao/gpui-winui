//! WinUI 3 Gallery application shell with live [`TitleBar`] chrome, hierarchical
//! [`NavigationView`], [`AutoSuggestBox`] live search, back stack, [`BreadcrumbBar`],
//! and [`PageTransitionContainer`].
//!
//! Every interactive control in the shell carries both a unique accessible label (`aria_label`)
//! and a unique Windows UIA `AutomationId` (`gallery.shell.<id>`) so `agent-desktop` never hits
//! `AMBIGUOUS_TARGET`.

use std::rc::Rc;

use gpui::{
    AnyView, App, AppContext as _, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, MouseButton, ParentElement as _, Render, ScrollHandle, SharedString,
    StatefulInteractiveElement, Styled, Subscription, Window, div, point, px,
};
use gpui_base::{LogicalStyledExt as _, TestSupportExt as _};
use gpui_winui::{
    AutoSuggestBox, AutoSuggestItem, BreadcrumbBar, BreadcrumbItem, Button, ColorRole,
    HyperlinkButton, IconName, NavigationView, NavigationViewItem, NavigationViewPaneDisplayMode,
    PageTransition, PageTransitionContainer, PageTransitionKind, ScrollBar, ScrollbarMode, Surface,
    TextBlock, TextBoxEvent, TextBoxState, ThemeMode, TitleBar, TitleBarHeight, ToolTip, TypeRole,
    current_winui_theme, foundation::text_style, resolve_color_role,
};

use crate::{
    catalog::{
        CatalogItem, DesignTopic, GalleryCategory, control_count, find_catalog_item, search_catalog,
    },
    pages::{self, GalleryAppState, GalleryRoute, PageContext},
};

/// Top-level WinUI 3 Gallery application shell view.
pub struct GalleryShell {
    app_state: Entity<GalleryAppState>,
    active_route: GalleryRoute,
    active_view: AnyView,
    history: Vec<GalleryRoute>,
    last_transition_kind: PageTransitionKind,
    transition_seq: u64,
    search_state: Entity<TextBoxState>,
    pane_open: Option<bool>,
    content_scroll: ScrollHandle,
    content_focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

impl GalleryShell {
    /// Creates a new Gallery shell opened directly to `initial_route_key` (or [`GalleryRoute::Home`]).
    pub fn new(
        initial_route_key: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let app_state = cx.new(|cx| GalleryAppState::from_current_theme(window, cx));
        let search_state =
            cx.new(|cx| TextBoxState::new(window, cx).placeholder("Search controls & guidance..."));

        let mut subscriptions = Vec::new();
        subscriptions.push(cx.observe(&app_state, |_, _, cx| {
            cx.notify();
        }));
        subscriptions.push(cx.subscribe(
            &search_state,
            |_this, _state, event: &TextBoxEvent, cx| {
                if matches!(
                    event,
                    TextBoxEvent::Change | TextBoxEvent::Focus | TextBoxEvent::Blur
                ) {
                    cx.notify();
                }
            },
        ));

        let active_route = initial_route_key
            .and_then(GalleryRoute::from_key)
            .unwrap_or(GalleryRoute::Home);

        let page_ctx = Self::make_page_context(cx.entity().clone(), app_state.clone());
        let active_view = pages::build_page(active_route, page_ctx, window, cx);

        Self {
            app_state,
            active_route,
            active_view,
            history: Vec::new(),
            last_transition_kind: PageTransitionKind::Entrance,
            transition_seq: 0,
            search_state,
            pane_open: None,
            content_scroll: ScrollHandle::new(),
            content_focus: cx.focus_handle(),
            _subscriptions: subscriptions,
        }
    }

    fn make_page_context(shell: Entity<Self>, app_state: Entity<GalleryAppState>) -> PageContext {
        let navigate = Rc::new(
            move |route: GalleryRoute, window: &mut Window, cx: &mut App| {
                shell.update(cx, |this, cx| {
                    this.navigate_to(route, window, cx);
                });
            },
        );
        PageContext {
            app_state,
            navigate,
        }
    }

    /// Returns the currently active [`GalleryRoute`].
    pub const fn active_route(&self) -> GalleryRoute {
        self.active_route
    }

    /// Returns the navigation back-stack history (oldest to most recent).
    pub fn history(&self) -> &[GalleryRoute] {
        &self.history
    }

    /// Returns `true` when at least one previous route exists on the back stack.
    pub fn can_go_back(&self) -> bool {
        !self.history.is_empty()
    }

    /// Returns the live [`GalleryAppState`] entity shared across Settings and Design Guidance pages.
    pub const fn app_state(&self) -> &Entity<GalleryAppState> {
        &self.app_state
    }

    /// Returns the [`TextBoxState`] driving the NavigationView `AutoSuggestBox` search field.
    pub const fn search_state(&self) -> &Entity<TextBoxState> {
        &self.search_state
    }

    /// Returns the [`ScrollHandle`] controlling the main page content viewport.
    pub const fn content_scroll_handle(&self) -> &ScrollHandle {
        &self.content_scroll
    }

    /// Returns the [`FocusHandle`] attached to the scrollable page content viewport.
    pub const fn content_focus_handle(&self) -> &FocusHandle {
        &self.content_focus
    }

    fn scroll_content_for_key(
        &mut self,
        key: &str,
        allow_home_end: bool,
        cx: &mut Context<Self>,
    ) -> bool {
        let max_y = f32::from(self.content_scroll.max_offset().y).max(0.0);
        if max_y <= 0.0 {
            return false;
        }
        let current = self.content_scroll.offset();
        let current_y = f32::from(current.y);
        let viewport_h = f32::from(self.content_scroll.bounds().size.height);
        let page_step = if viewport_h > 80.0 {
            (viewport_h * 0.85).max(160.0)
        } else {
            420.0
        };
        let next_y = match key {
            "pagedown" => (current_y - page_step).clamp(-max_y, 0.0),
            "pageup" => (current_y + page_step).clamp(-max_y, 0.0),
            "home" if allow_home_end => 0.0,
            "end" if allow_home_end => -max_y,
            _ => return false,
        };
        self.content_scroll.set_offset(point(current.x, px(next_y)));
        cx.notify();
        true
    }

    fn handle_content_key_down(
        &mut self,
        event: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.keystroke.modifiers.control
            || event.keystroke.modifiers.alt
            || event.keystroke.modifiers.platform
        {
            return;
        }
        if self.scroll_content_for_key(event.keystroke.key.as_str(), true, cx) {
            cx.stop_propagation();
        }
    }

    fn handle_shell_key_down(
        &mut self,
        event: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.keystroke.modifiers.control
            || event.keystroke.modifiers.alt
            || event.keystroke.modifiers.platform
        {
            return;
        }
        if self.scroll_content_for_key(event.keystroke.key.as_str(), false, cx) {
            cx.stop_propagation();
        }
    }

    /// Returns the filtered catalog items matching the current search input text.
    pub fn search_results(&self, cx: &App) -> Vec<&'static CatalogItem> {
        let query = self.search_state.read(cx).value();
        search_catalog(query.as_ref())
    }

    /// Navigates to `route`, pushing the current route onto the back stack and selecting an
    /// appropriate WinUI 3 [`PageTransitionKind`].
    pub fn navigate_to(
        &mut self,
        route: GalleryRoute,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.active_route == route {
            return;
        }
        let previous = self.active_route;
        self.history.push(previous);
        let preferred = self.app_state.read(cx).page_transition;
        let transition_kind = if preferred == PageTransitionKind::Suppress {
            PageTransitionKind::Suppress
        } else if route.is_drill_in_from(previous) {
            PageTransitionKind::DrillIn
        } else {
            PageTransitionKind::Entrance
        };
        self.swap_route(route, transition_kind, window, cx);
    }

    /// Pops the most recent route from the navigation back stack and navigates back to it.
    pub fn go_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(previous) = self.history.pop() else {
            return;
        };
        let preferred = self.app_state.read(cx).page_transition;
        let transition_kind = if preferred == PageTransitionKind::Suppress {
            PageTransitionKind::Suppress
        } else {
            PageTransitionKind::Entrance
        };
        self.swap_route(previous, transition_kind, window, cx);
    }

    fn swap_route(
        &mut self,
        route: GalleryRoute,
        transition_kind: PageTransitionKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let page_ctx = Self::make_page_context(cx.entity().clone(), self.app_state.clone());
        self.active_route = route;
        self.active_view = pages::build_page(route, page_ctx, window, cx);
        self.last_transition_kind = transition_kind;
        self.transition_seq = self.transition_seq.wrapping_add(1);
        self.content_scroll.set_offset(point(px(0.0), px(0.0)));
        cx.notify();
    }

    fn toggle_quick_theme(&mut self, cx: &mut Context<Self>) {
        self.app_state.update(cx, |state, cx| {
            let next_mode = match state.mode {
                ThemeMode::Dark => ThemeMode::Light,
                ThemeMode::Light | ThemeMode::HighContrast => ThemeMode::Dark,
            };
            state.set_mode(next_mode);
            state.apply(cx);
            cx.notify();
        });
    }

    fn effective_pane_open(&self, window: &Window) -> bool {
        self.pane_open.unwrap_or_else(|| {
            let mode = NavigationViewPaneDisplayMode::Auto
                .resolve_for_width(f32::from(window.viewport_size().width));
            matches!(mode, NavigationViewPaneDisplayMode::Left)
        })
    }

    fn build_title_bar(&self, window: &mut Window, cx: &mut Context<Self>) -> TitleBar {
        let current_mode = self.app_state.read(cx).mode;
        let is_pane_open = self.effective_pane_open(window);
        let (theme_icon, theme_label) = match current_mode {
            ThemeMode::Dark => (IconName::LightTheme, "Switch to Light theme"),
            ThemeMode::Light | ThemeMode::HighContrast => {
                (IconName::DarkTheme, "Switch to Dark theme")
            }
        };

        let search_slot = div()
            .w(px(380.0))
            .max_w(px(380.0))
            .flex_shrink(1.0)
            .min_w_0()
            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                // Prevent TitleBar's drag region from starting a window move or double-click maximize
                // when interacting with the centered search box.
                cx.stop_propagation();
            })
            .child(self.build_search_box(cx));

        let quick_theme_btn = div()
            .flex_shrink_0()
            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                // Prevent TitleBar's drag region from starting a window move or double-click maximize
                // when clicking interactive title bar controls (especially on Linux CSD / headless tests).
                cx.stop_propagation();
            })
            .child(
                ToolTip::new(
                    "gallery-titlebar-theme-tooltip",
                    Button::new("gallery-titlebar-theme-toggle")
                        .subtle()
                        .leading_icon(theme_icon)
                        .accessibility_label(theme_label)
                        .accessibility_id("gallery.shell.titlebar.theme-toggle")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.toggle_quick_theme(cx);
                        })),
                )
                .text(theme_label),
            );

        TitleBar::new("gallery-titlebar")
            .height(TitleBarHeight::Standard)
            .icon(IconName::AllApps)
            .title("WinUI 3 Gallery")
            .show_back_button(true)
            .back_disabled(!self.can_go_back())
            .back_accessibility_label("Navigate Back")
            .back_accessibility_id("gallery.shell.titlebar.back")
            .on_back(cx.listener(|this, _, window, cx| {
                this.go_back(window, cx);
            }))
            .is_pane_toggle_button_visible(true)
            .is_pane_open(is_pane_open)
            .pane_toggle_accessibility_label("Toggle Navigation Pane")
            .pane_toggle_accessibility_id("gallery.shell.titlebar.pane-toggle")
            .on_pane_toggle_requested(cx.listener(|this, _, window, cx| {
                let next = !this.effective_pane_open(window);
                this.pane_open = Some(next);
                cx.notify();
            }))
            .center_content(true)
            .content(search_slot)
            .right_header(quick_theme_btn)
            .caption_accessibility_id("gallery.shell.caption")
            .accessibility_label("WinUI 3 Gallery Title Bar")
            .accessibility_id("gallery.shell.titlebar")
    }

    fn build_search_box(&self, cx: &mut Context<Self>) -> AutoSuggestBox {
        let query = self.search_state.read(cx).value();
        let suggestions: Vec<AutoSuggestItem> = search_catalog(query.as_ref())
            .into_iter()
            .take(12)
            .map(|item| {
                AutoSuggestItem::new(item.id, item.title)
                    .detail(item.category.title())
                    .icon(item.icon)
            })
            .collect();

        let shell = cx.entity().clone();
        AutoSuggestBox::new("gallery-search", &self.search_state)
            .placeholder("Search controls & guidance...")
            .suggestions(suggestions)
            .show_no_results(true)
            .accessibility_label("Search WinUI 3 Gallery")
            .accessibility_id("gallery.shell.search")
            .on_suggestion_chosen(
                cx.listener(move |this, item: &AutoSuggestItem, window, cx| {
                    if let Some(found) = find_catalog_item(item.id.as_ref()) {
                        this.navigate_to(found.route, window, cx);
                    }
                }),
            )
            .on_query_submitted(
                move |query: SharedString, chosen: Option<&AutoSuggestItem>, window, cx| {
                    let target = if let Some(item) = chosen {
                        find_catalog_item(item.id.as_ref()).map(|found| found.route)
                    } else {
                        let trimmed = query.trim();
                        if trimmed.is_empty() {
                            Some(GalleryRoute::AllControls)
                        } else {
                            search_catalog(trimmed)
                                .into_iter()
                                .next()
                                .map(|found| found.route)
                        }
                    };
                    if let Some(route) = target {
                        shell.update(cx, |this, cx| {
                            this.navigate_to(route, window, cx);
                        });
                    }
                },
            )
    }

    fn build_page_header(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let accent_bg = resolve_color_role(ColorRole::AccentFillDefault, &theme);
        let accent_fg = resolve_color_role(ColorRole::TextOnAccentFillPrimary, &theme);
        let breadcrumbs = self.active_route.breadcrumbs();
        let header_info = self.active_route.header_info();

        let shell_for_bc = cx.entity().clone();
        let mut breadcrumb_bar = BreadcrumbBar::new("gallery-breadcrumb")
            .accessibility_label("Gallery Location")
            .accessibility_id("gallery.shell.breadcrumb")
            .on_item_click(move |_idx, key: &SharedString, window, cx| {
                if let Some(route) = GalleryRoute::from_key(key.as_ref()) {
                    shell_for_bc.update(cx, |this, cx| {
                        this.navigate_to(route, window, cx);
                    });
                }
            });

        for entry in breadcrumbs {
            let key = entry.route.route_key();
            let mut item = BreadcrumbItem::new(
                match entry.route {
                    GalleryRoute::Control(id) => SharedString::new_static(id),
                    _ => key.clone(),
                },
                entry.label,
            )
            .accessibility_id(format!("gallery.shell.breadcrumb.{key}"));
            if let Some(icon) = entry.icon {
                item = item.icon(icon);
            }
            breadcrumb_bar = breadcrumb_bar.item(item);
        }

        let mut title_cluster = div()
            .flex_1()
            .min_w_0()
            .flex_row_dir(cx)
            .flex_wrap()
            .items_center()
            .gap(px(10.0))
            .child(TextBlock::title(header_info.title));

        if let Some(badge_label) = header_info.badge {
            title_cluster = title_cluster.child(
                div()
                    .px(px(8.0))
                    .py(px(2.0))
                    .rounded_full()
                    .bg(accent_bg)
                    .child(
                        text_style(div(), TypeRole::Caption, window, cx)
                            .text_color(accent_fg)
                            .child(badge_label),
                    ),
            );
        }

        let doc_link = header_info.doc_url.map(|url| {
            HyperlinkButton::new("gallery-page-doc-link", "WinUI 3 Docs")
                .href(url)
                .leading_icon(IconName::Book)
                .trailing_icon(IconName::OpenInNew)
                .accessibility_label(format!(
                    "Open WinUI 3 documentation for {}",
                    header_info.title
                ))
                .accessibility_id("gallery.shell.header.docs")
                .open_with(|href, _, _, cx| {
                    cx.open_url(href);
                })
        });

        div()
            .id("gallery-page-header")
            .test_support()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(breadcrumb_bar)
            .child(
                div()
                    .w_full()
                    .flex_row_dir(cx)
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .child(title_cluster)
                    .children(doc_link),
            )
            .child(TextBlock::caption(header_info.subtitle).wrap(true))
    }

    fn build_navigation_view(&self, window: &mut Window, cx: &mut Context<Self>) -> NavigationView {
        let design_children = DesignTopic::ALL.iter().copied().map(|topic| {
            NavigationViewItem::new(topic.id(), topic.title())
                .icon(topic.icon())
                .accessibility_id(format!("gallery.shell.nav.{}", topic.id()))
        });

        let design_group = NavigationViewItem::new("design-guidance", "Design guidance")
            .icon(IconName::Design)
            .accessibility_id("gallery.shell.nav.design-guidance")
            .children(design_children);

        let shell_for_pane = cx.entity().clone();
        let mut nav = NavigationView::new("gallery-nav-view")
            .pane_display_mode(NavigationViewPaneDisplayMode::Auto)
            .open_pane_length(px(280.0))
            .is_back_button_visible(false)
            .is_pane_toggle_visible(false)
            .accessibility_label("WinUI 3 Gallery Navigation")
            .accessibility_id("gallery.shell.nav")
            .selected_key(self.active_route.nav_selection_key())
            .on_pane_open_change(move |open, _, cx| {
                shell_for_pane.update(cx, |this, cx| {
                    this.pane_open = Some(open);
                    cx.notify();
                });
            })
            .item(
                NavigationViewItem::new("home", "Home")
                    .icon(IconName::Home)
                    .accessibility_id("gallery.shell.nav.home"),
            )
            .item(design_group)
            .item(
                NavigationViewItem::new("all-controls", "All controls")
                    .icon(IconName::AllApps)
                    .info_badge_count(control_count() as i32)
                    .accessibility_id("gallery.shell.nav.all-controls"),
            )
            .item_separator()
            .item_header("Controls");

        for &category in GalleryCategory::CONTROL_CATEGORIES {
            nav = nav.item(
                NavigationViewItem::new(category.id(), category.title())
                    .icon(category.icon())
                    .accessibility_id(format!("gallery.shell.nav.{}", category.id())),
            );
        }

        if let Some(open) = self.pane_open {
            nav = nav.is_pane_open(open);
        }

        let transition_kind = if self.app_state.read(cx).is_reduced_motion() {
            PageTransitionKind::Suppress
        } else {
            self.last_transition_kind
        };
        let transition_key = SharedString::from(format!(
            "{}#{}",
            self.active_route.route_key(),
            self.transition_seq
        ));

        let is_home = self.active_route == GalleryRoute::Home;
        let page_container = PageTransitionContainer::new(
            "gallery-page-transition",
            transition_key,
            PageTransition::from_kind(transition_kind),
            self.active_view.clone(),
        )
        .animate_on_mount(false)
        .w_full();

        let scroll_content = if is_home {
            div().w_full().pb(px(32.0)).child(page_container)
        } else {
            div()
                .w_full()
                .px(px(36.0))
                .pt(px(20.0))
                .pb(px(32.0))
                .flex()
                .flex_col()
                .gap(px(20.0))
                .child(self.build_page_header(window, cx))
                .child(page_container)
        };

        let body = div()
            .relative()
            .size_full()
            .min_h_0()
            .child(
                div()
                    .id("gallery-content-scroll")
                    .test_support()
                    .accessibility_id("gallery.shell.content-scroll")
                    .track_focus(&self.content_focus)
                    .on_key_down(cx.listener(Self::handle_content_key_down))
                    .size_full()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.content_scroll)
                    .child(scroll_content),
            )
            .child(
                ScrollBar::vertical(&self.content_scroll)
                    .id("gallery-content-scrollbar")
                    .mode(ScrollbarMode::Always),
            );

        nav.footer_item(
            NavigationViewItem::new("settings", "Settings")
                .icon(IconName::Settings)
                .accessibility_id("gallery.shell.nav.settings"),
        )
        .content(body)
        .on_select(cx.listener(|this, key: &SharedString, window, cx| {
            if let Some(route) = GalleryRoute::from_key(key.as_ref()) {
                this.navigate_to(route, window, cx);
            }
        }))
    }
}

impl Render for GalleryShell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let title_bar = self.build_title_bar(window, cx);
        let nav_view = self.build_navigation_view(window, cx);

        Surface::window_backdrop().child(
            div()
                .id("gallery-shell-root")
                .test_support()
                .accessibility_id("gallery.shell.root")
                .on_key_down(cx.listener(Self::handle_shell_key_down))
                .size_full()
                .flex()
                .flex_col()
                .overflow_hidden()
                .child(title_bar)
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .w_full()
                        .flex()
                        .flex_row()
                        .items_stretch()
                        .overflow_hidden()
                        .child(nav_view),
                ),
        )
    }
}
