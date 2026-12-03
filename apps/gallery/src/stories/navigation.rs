//! Navigation story showcasing WinUI 3 `NavigationView`, `BreadcrumbBar`, `TabView`,
//! `SelectorBar`, and `Pivot`.
//!
//! Every interactive control carries both a unique accessible label and a unique Windows UIA
//! `AutomationId` (`gallery.navigation.<control>`) so `agent-desktop` never hits `AMBIGUOUS_TARGET`
//! and never collides with the Gallery shell sidebar (`gallery.shell.nav.*`).

use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyView, App, AppContext as _, ClickEvent, Context, InteractiveElement as _,
    IntoElement, KeyboardClickEvent, ParentElement as _, Render, Role, SharedString,
    StatefulInteractiveElement as _, Styled, Window, div, px,
};
use gpui_base::{Button as BaseButton, LogicalStyledExt as _};
use gpui_winui::{
    BreadcrumbBar, BreadcrumbItem, ControlColors, ElevationLevel, IconName, NavigationView,
    NavigationViewItem, NavigationViewPaneDisplayMode, Pivot, PivotItem, SelectorBar,
    SelectorBarItem, Surface, TabView, TabViewItem, TabWidthMode, TextBlock, WinUiTheme,
    current_winui_theme,
};

use crate::{StoryEntry, StoryMeta};

/// Metadata and constructor for the Navigation story.
pub const ENTRY: StoryEntry = StoryEntry {
    meta: StoryMeta {
        id: "navigation",
        title: "Navigation",
        category: "Navigation",
        icon: IconName::Navigation,
        description: "WinUI 3 NavigationView (Left/LeftCompact/Top/Minimal modes, hierarchical items, footer, InfoBadge), BreadcrumbBar with overflow MenuFlyout, TabView, SelectorBar, and Pivot.",
    },
    build: build_view,
};

fn build_view(_window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| NavigationStory::default()).into()
}

#[derive(Clone)]
struct DemoTab {
    key: SharedString,
    title: SharedString,
    icon: IconName,
    closable: bool,
}

/// Interactive Navigation showcase page.
pub struct NavigationStory {
    nav_mode: NavigationViewPaneDisplayMode,
    nav_selected: SharedString,
    nav_back_count: usize,
    breadcrumb_path: Vec<(SharedString, SharedString)>,
    breadcrumb_last_clicked: SharedString,
    tabs: Vec<DemoTab>,
    selected_tab: SharedString,
    tab_width_mode: TabWidthMode,
    next_tab_index: usize,
    selector_key: SharedString,
    pivot_key: SharedString,
}

impl Default for NavigationStory {
    fn default() -> Self {
        Self {
            nav_mode: NavigationViewPaneDisplayMode::Left,
            nav_selected: SharedString::from("dashboard"),
            nav_back_count: 0,
            breadcrumb_path: Self::full_breadcrumb_path(),
            breadcrumb_last_clicked: SharedString::from("Navigation"),
            tabs: vec![
                DemoTab {
                    key: SharedString::from("welcome"),
                    title: SharedString::from("Welcome.md"),
                    icon: IconName::Document,
                    closable: false,
                },
                DemoTab {
                    key: SharedString::from("theme"),
                    title: SharedString::from("Theme.rs"),
                    icon: IconName::Code,
                    closable: true,
                },
                DemoTab {
                    key: SharedString::from("layout"),
                    title: SharedString::from("Layout.rs"),
                    icon: IconName::Grid,
                    closable: true,
                },
            ],
            selected_tab: SharedString::from("welcome"),
            tab_width_mode: TabWidthMode::Equal,
            next_tab_index: 4,
            selector_key: SharedString::from("all"),
            pivot_key: SharedString::from("overview"),
        }
    }
}

impl NavigationStory {
    fn full_breadcrumb_path() -> Vec<(SharedString, SharedString)> {
        vec![
            (SharedString::from("root"), SharedString::from("Workspace")),
            (
                SharedString::from("engineering"),
                SharedString::from("Engineering"),
            ),
            (SharedString::from("fluent"), SharedString::from("Fluent")),
            (
                SharedString::from("components"),
                SharedString::from("Components"),
            ),
            (
                SharedString::from("navigation"),
                SharedString::from("Navigation"),
            ),
        ]
    }
}

#[allow(clippy::too_many_arguments)]
fn mode_button(
    id: &'static str,
    a11y_id: &'static str,
    a11y_label: &'static str,
    visible_text: &'static str,
    active: bool,
    theme: &WinUiTheme,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let rest = if active {
        ControlColors::accent(theme, false, false, false)
    } else {
        ControlColors::standard(theme, false, false, false)
    };
    let hover = if active {
        ControlColors::accent(theme, true, false, false)
    } else {
        ControlColors::standard(theme, true, false, false)
    };
    let height = px(theme.layout.metrics().control_height);

    let on_click = Rc::new(on_click);
    let a11y_click = on_click.clone();
    BaseButton::new(id)
        .accessibility_label(a11y_label)
        .accessibility_id(a11y_id)
        .h(height)
        .px(px(12.0))
        .rounded(px(4.0))
        .bg(rest.background)
        .text_color(rest.foreground)
        .border(rest.border.stroke_width)
        .border_color(rest.border.top)
        .cursor_pointer()
        .hover(move |s| s.bg(hover.background).text_color(hover.foreground))
        .on_click(move |ev, window, cx| on_click(ev, window, cx))
        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
            let ev = ClickEvent::Keyboard(KeyboardClickEvent::default());
            a11y_click(&ev, window, cx);
            window.refresh();
        })
        .child(visible_text)
}

impl Render for NavigationStory {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let entity = cx.entity();

        // 1. Embedded NavigationView showcase
        let nav_select_entity = entity.clone();
        let nav_back_entity = entity.clone();
        let nav_view = NavigationView::new("gallery-nav-demo")
            .pane_display_mode(self.nav_mode)
            .open_pane_length(px(230.0))
            .is_back_button_visible(true)
            .is_back_enabled(true)
            .pane_title("Demo App")
            .selected_key(self.nav_selected.clone())
            .accessibility_label("Demo Embedded Navigation")
            .accessibility_id("gallery.navigation.navview")
            .back_button_accessibility_label("Demo Navigate Back")
            .back_button_accessibility_id("gallery.navigation.navview.back")
            .pane_toggle_accessibility_label("Toggle Demo Navigation Pane")
            .pane_toggle_accessibility_id("gallery.navigation.navview.toggle")
            .item_header("Workspace")
            .item(
                NavigationViewItem::new("dashboard", "Dashboard")
                    .icon(IconName::Home)
                    .info_badge_count(3)
                    .accessibility_label("Demo Nav Dashboard")
                    .accessibility_id("gallery.navigation.navview.dashboard"),
            )
            .item(
                NavigationViewItem::new("projects", "Projects")
                    .icon(IconName::Folder)
                    .accessibility_label("Demo Nav Projects")
                    .accessibility_id("gallery.navigation.navview.projects")
                    .child(
                        NavigationViewItem::new("alpha", "Alpha Release")
                            .icon(IconName::Document)
                            .accessibility_label("Demo Nav Alpha Release")
                            .accessibility_id("gallery.navigation.navview.alpha"),
                    )
                    .child(
                        NavigationViewItem::new("beta", "Beta Roadmap")
                            .icon(IconName::Calendar)
                            .accessibility_label("Demo Nav Beta Roadmap")
                            .accessibility_id("gallery.navigation.navview.beta"),
                    ),
            )
            .item(
                NavigationViewItem::new("messages", "Messages")
                    .icon(IconName::Mail)
                    .info_badge("New")
                    .accessibility_label("Demo Nav Messages")
                    .accessibility_id("gallery.navigation.navview.messages"),
            )
            .item_separator()
            .footer_item(
                NavigationViewItem::new("preferences", "Preferences")
                    .icon(IconName::Settings)
                    .accessibility_label("Demo Nav Preferences")
                    .accessibility_id("gallery.navigation.navview.preferences"),
            )
            .on_select(move |key, _, cx| {
                let key = key.clone();
                nav_select_entity.update(cx, |this, cx| {
                    this.nav_selected = key;
                    cx.notify();
                });
            })
            .on_back_requested(move |_, cx| {
                nav_back_entity.update(cx, |this, cx| {
                    this.nav_back_count += 1;
                    cx.notify();
                });
            })
            .header(TextBlock::body_strong(format!(
                "Selected destination: {}",
                self.nav_selected
            )))
            .content(
                div()
                    .id("navigation-navview-readout")
                    .role(Role::Status)
                    .accessibility_id("gallery.navigation.navview.readout")
                    .aria_label(SharedString::from(format!(
                        "Embedded navigation selected: {}, back presses: {}",
                        self.nav_selected, self.nav_back_count
                    )))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(TextBlock::body(format!(
                        "Active route: '{}' · Mode: {:?} · Back clicks: {}",
                        self.nav_selected, self.nav_mode, self.nav_back_count
                    )))
                    .child(
                        TextBlock::caption(
                            "Click Projects to expand hierarchical children, or switch between Left, LeftCompact, Top, and LeftMinimal modes.",
                        )
                        .wrap(true),
                    ),
            );

        // 2. BreadcrumbBar showcase
        let bc_entity = entity.clone();
        let mut breadcrumb = BreadcrumbBar::new("gallery-nav-breadcrumb")
            .max_visible_items(3)
            .accessibility_label("Demo Path Breadcrumb")
            .accessibility_id("gallery.navigation.breadcrumb")
            .overflow_accessibility_label("Overflow Breadcrumb Segments")
            .overflow_accessibility_id("gallery.navigation.breadcrumb.overflow")
            .on_item_click(move |index, key, _, cx| {
                let key = key.clone();
                bc_entity.update(cx, |this, cx| {
                    this.breadcrumb_path.truncate(index + 1);
                    this.breadcrumb_last_clicked = key;
                    cx.notify();
                });
            });
        for (key, label) in &self.breadcrumb_path {
            breadcrumb = breadcrumb.item(
                BreadcrumbItem::new(key.clone(), label.clone())
                    .accessibility_label(SharedString::from(format!("Breadcrumb {label}")))
                    .accessibility_id(SharedString::from(format!(
                        "gallery.navigation.breadcrumb.{key}"
                    ))),
            );
        }

        // 3. TabView showcase
        let tab_select_entity = entity.clone();
        let tab_close_entity = entity.clone();
        let tab_add_entity = entity.clone();
        let mut tab_view = TabView::new("gallery-nav-tabview")
            .selected_key(self.selected_tab.clone())
            .tab_width_mode(self.tab_width_mode)
            .accessibility_label("Demo Document Tabs")
            .accessibility_id("gallery.navigation.tabview")
            .add_tab_accessibility_label("Add Document Tab")
            .add_tab_accessibility_id("gallery.navigation.tabview.add")
            .on_select(move |key, _, cx| {
                let key = key.clone();
                tab_select_entity.update(cx, |this, cx| {
                    this.selected_tab = key;
                    cx.notify();
                });
            })
            .on_close_tab(move |key, _, cx| {
                let key = key.clone();
                tab_close_entity.update(cx, |this, cx| {
                    if let Some(pos) = this.tabs.iter().position(|t| t.key == key) {
                        this.tabs.remove(pos);
                        if this.selected_tab == key
                            && let Some(fallback) =
                                this.tabs.get(pos.saturating_sub(1)).or(this.tabs.first())
                        {
                            this.selected_tab = fallback.key.clone();
                        }
                    }
                    cx.notify();
                });
            })
            .on_add_tab(move |_, cx| {
                tab_add_entity.update(cx, |this, cx| {
                    let idx = this.next_tab_index;
                    this.next_tab_index += 1;
                    let key = SharedString::from(format!("doc-{idx}"));
                    let title = SharedString::from(format!("Document {idx}.txt"));
                    this.tabs.push(DemoTab {
                        key: key.clone(),
                        title,
                        icon: IconName::Document,
                        closable: true,
                    });
                    this.selected_tab = key;
                    cx.notify();
                });
            });
        for tab in &self.tabs {
            tab_view = tab_view.tab(
                TabViewItem::new(tab.key.clone(), tab.title.clone())
                    .icon(tab.icon)
                    .closable(tab.closable)
                    .accessibility_label(SharedString::from(format!("Document Tab {}", tab.title)))
                    .accessibility_id(SharedString::from(format!(
                        "gallery.navigation.tabview.tab.{}",
                        tab.key
                    )))
                    .close_accessibility_label(SharedString::from(format!(
                        "Close Document Tab {}",
                        tab.title
                    )))
                    .close_accessibility_id(SharedString::from(format!(
                        "gallery.navigation.tabview.close.{}",
                        tab.key
                    ))),
            );
        }
        let active_tab_title = self
            .tabs
            .iter()
            .find(|t| t.key == self.selected_tab)
            .map(|t| t.title.clone())
            .unwrap_or_else(|| SharedString::from("None"));
        tab_view = tab_view.content(
            div()
                .id("navigation-tabview-readout")
                .role(Role::Status)
                .accessibility_id("gallery.navigation.tabview.readout")
                .aria_label(SharedString::from(format!(
                    "Active document tab: {}, total tabs: {}",
                    active_tab_title,
                    self.tabs.len()
                )))
                .child(TextBlock::body(format!(
                    "Viewing {active_tab_title} ({} open tabs) — use Ctrl+Tab / Ctrl+W or click + to add a tab.",
                    self.tabs.len()
                ))),
        );

        // 4. SelectorBar showcase
        let selector_entity = entity.clone();
        let selector_bar = SelectorBar::new("gallery-nav-selector")
            .selected_key(self.selector_key.clone())
            .accessibility_label("Demo Filter Selector Bar")
            .accessibility_id("gallery.navigation.selector")
            .item(
                SelectorBarItem::new("all", "All")
                    .icon(IconName::List)
                    .accessibility_label("Selector All Items")
                    .accessibility_id("gallery.navigation.selector.all"),
            )
            .item(
                SelectorBarItem::new("active", "Active")
                    .icon(IconName::Sparkle)
                    .accessibility_label("Selector Active Items")
                    .accessibility_id("gallery.navigation.selector.active"),
            )
            .item(
                SelectorBarItem::new("archived", "Archived")
                    .icon(IconName::Folder)
                    .accessibility_label("Selector Archived Items")
                    .accessibility_id("gallery.navigation.selector.archived"),
            )
            .on_select(move |key, _, cx| {
                let key = key.clone();
                selector_entity.update(cx, |this, cx| {
                    this.selector_key = key;
                    cx.notify();
                });
            });

        // 5. Pivot showcase
        let pivot_entity = entity.clone();
        let pivot_body = match self.pivot_key.as_ref() {
            "specs" => {
                "Pivot Specifications: Windows 11 section headers with bold active title and bottom Accent bar."
            }
            "changelog" => {
                "Pivot Changelog: Roving Left/Right/Home/End keyboard navigation via gpui_base::Tabs."
            }
            _ => {
                "Pivot Overview: Switch cleanly between related content sections with keyboard or pointer."
            }
        };
        let pivot = Pivot::new("gallery-nav-pivot")
            .selected_key(self.pivot_key.clone())
            .accessibility_label("Demo Section Pivot")
            .accessibility_id("gallery.navigation.pivot")
            .item(
                PivotItem::new("overview", "Summary")
                    .accessibility_label("Pivot Summary Section")
                    .accessibility_id("gallery.navigation.pivot.overview"),
            )
            .item(
                PivotItem::new("specs", "Specs")
                    .accessibility_label("Pivot Specs Section")
                    .accessibility_id("gallery.navigation.pivot.specs"),
            )
            .item(
                PivotItem::new("changelog", "Changelog")
                    .accessibility_label("Pivot Changelog Section")
                    .accessibility_id("gallery.navigation.pivot.changelog"),
            )
            .on_select(move |key, _, cx| {
                let key = key.clone();
                pivot_entity.update(cx, |this, cx| {
                    this.pivot_key = key;
                    cx.notify();
                });
            })
            .content(
                div()
                    .id("navigation-pivot-readout")
                    .role(Role::Status)
                    .accessibility_id("gallery.navigation.pivot.readout")
                    .aria_label(SharedString::from(format!(
                        "Active pivot section: {}",
                        self.pivot_key
                    )))
                    .child(TextBlock::body(pivot_body).wrap(true)),
            );

        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .w_full()
            .child(
                Surface::card()
                    .elevation(ElevationLevel::Card)
                    .padding(px(16.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child(TextBlock::subtitle("NavigationView"))
                            .child(
                                div()
                                    .flex_row_dir(cx)
                                    .flex_wrap()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(mode_button(
                                        "nav-mode-left",
                                        "gallery.navigation.nav.mode-left",
                                        "Nav Mode Left",
                                        "Left",
                                        self.nav_mode == NavigationViewPaneDisplayMode::Left,
                                        &theme,
                                        cx.listener(|this, _, _, cx| {
                                            this.nav_mode = NavigationViewPaneDisplayMode::Left;
                                            cx.notify();
                                        }),
                                    ))
                                    .child(mode_button(
                                        "nav-mode-compact",
                                        "gallery.navigation.nav.mode-compact",
                                        "Nav Mode LeftCompact",
                                        "LeftCompact",
                                        self.nav_mode == NavigationViewPaneDisplayMode::LeftCompact,
                                        &theme,
                                        cx.listener(|this, _, _, cx| {
                                            this.nav_mode =
                                                NavigationViewPaneDisplayMode::LeftCompact;
                                            cx.notify();
                                        }),
                                    ))
                                    .child(mode_button(
                                        "nav-mode-top",
                                        "gallery.navigation.nav.mode-top",
                                        "Nav Mode Top",
                                        "Top",
                                        self.nav_mode == NavigationViewPaneDisplayMode::Top,
                                        &theme,
                                        cx.listener(|this, _, _, cx| {
                                            this.nav_mode = NavigationViewPaneDisplayMode::Top;
                                            cx.notify();
                                        }),
                                    ))
                                    .child(mode_button(
                                        "nav-mode-minimal",
                                        "gallery.navigation.nav.mode-minimal",
                                        "Nav Mode LeftMinimal",
                                        "LeftMinimal",
                                        self.nav_mode == NavigationViewPaneDisplayMode::LeftMinimal,
                                        &theme,
                                        cx.listener(|this, _, _, cx| {
                                            this.nav_mode =
                                                NavigationViewPaneDisplayMode::LeftMinimal;
                                            cx.notify();
                                        }),
                                    )),
                            )
                            .child(div().w_full().min_h(px(280.0)).child(nav_view)),
                    ),
            )
            .child(
                Surface::card()
                    .elevation(ElevationLevel::Card)
                    .padding(px(16.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(10.0))
                            .child(TextBlock::subtitle("BreadcrumbBar"))
                            .child(
                                div()
                                    .flex_row_dir(cx)
                                    .flex_wrap()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(12.0))
                                    .child(breadcrumb)
                                    .child(mode_button(
                                        "breadcrumb-reset",
                                        "gallery.navigation.breadcrumb.reset",
                                        "Reset Breadcrumb Path",
                                        "Reset Path",
                                        false,
                                        &theme,
                                        cx.listener(|this, _, _, cx| {
                                            this.breadcrumb_path = Self::full_breadcrumb_path();
                                            this.breadcrumb_last_clicked =
                                                SharedString::from("Navigation");
                                            cx.notify();
                                        }),
                                    )),
                            )
                            .child(
                                div()
                                    .id("navigation-breadcrumb-readout")
                                    .role(Role::Status)
                                    .accessibility_id("gallery.navigation.breadcrumb.readout")
                                    .aria_label(SharedString::from(format!(
                                        "Breadcrumb selected: {}, depth: {}",
                                        self.breadcrumb_last_clicked,
                                        self.breadcrumb_path.len()
                                    )))
                                    .child(TextBlock::caption(format!(
                                        "Last clicked segment: '{}' · Visible depth: {} (max 3 inline, earlier collapse into ... MenuFlyout)",
                                        self.breadcrumb_last_clicked,
                                        self.breadcrumb_path.len()
                                    ))),
                            ),
                    ),
            )
            .child(
                Surface::card()
                    .elevation(ElevationLevel::Card)
                    .padding(px(16.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(10.0))
                            .child(TextBlock::subtitle("TabView"))
                            .child(
                                div()
                                    .flex_row_dir(cx)
                                    .flex_wrap()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(mode_button(
                                        "tab-width-equal",
                                        "gallery.navigation.tabview.width-equal",
                                        "Tab Width Equal",
                                        "Equal",
                                        self.tab_width_mode == TabWidthMode::Equal,
                                        &theme,
                                        cx.listener(|this, _, _, cx| {
                                            this.tab_width_mode = TabWidthMode::Equal;
                                            cx.notify();
                                        }),
                                    ))
                                    .child(mode_button(
                                        "tab-width-content",
                                        "gallery.navigation.tabview.width-content",
                                        "Tab Width SizeToContent",
                                        "SizeToContent",
                                        self.tab_width_mode == TabWidthMode::SizeToContent,
                                        &theme,
                                        cx.listener(|this, _, _, cx| {
                                            this.tab_width_mode = TabWidthMode::SizeToContent;
                                            cx.notify();
                                        }),
                                    ))
                                    .child(mode_button(
                                        "tab-width-compact",
                                        "gallery.navigation.tabview.width-compact",
                                        "Tab Width Compact",
                                        "Compact",
                                        self.tab_width_mode == TabWidthMode::Compact,
                                        &theme,
                                        cx.listener(|this, _, _, cx| {
                                            this.tab_width_mode = TabWidthMode::Compact;
                                            cx.notify();
                                        }),
                                    )),
                            )
                            .child(tab_view),
                    ),
            )
            .child(
                Surface::card()
                    .elevation(ElevationLevel::Card)
                    .padding(px(16.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(10.0))
                            .child(TextBlock::subtitle("SelectorBar"))
                            .child(selector_bar)
                            .child(
                                div()
                                    .id("navigation-selector-readout")
                                    .role(Role::Status)
                                    .accessibility_id("gallery.navigation.selector.readout")
                                    .aria_label(SharedString::from(format!(
                                        "SelectorBar selection: {}",
                                        self.selector_key
                                    )))
                                    .child(TextBlock::caption(format!(
                                        "Selected filter: '{}'",
                                        self.selector_key
                                    ))),
                            ),
                    ),
            )
            .child(
                Surface::card()
                    .elevation(ElevationLevel::Card)
                    .padding(px(16.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(10.0))
                            .child(TextBlock::subtitle("Pivot"))
                            .child(pivot),
                    ),
            )
    }
}
