//! Interactive showcase of WinUI 3 Navigation controls wrapped in [`ControlExample`] cards:
//! `NavigationView` (with connected gliding pill), `BreadcrumbBar`, `TabView` (with overflow
//! scroll), `SelectorBar`, and `Pivot`.

use gpui::{
    AnyView, App, AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString,
    Styled, Window, div, px,
};
use gpui_winui::{
    BreadcrumbBar, BreadcrumbItem, Button, IconName, NavigationView, NavigationViewItem,
    NavigationViewPaneDisplayMode, Pivot, PivotItem, SelectorBar, SelectorBarItem, StackPanel,
    Surface, TabView, TabViewItem, TabWidthMode, TextBlock,
};

use crate::{
    ControlExample, StoryEntry, StoryMeta,
    stories::helpers::{
        option_checkbox, option_choice_button, option_choice_group, story_examples,
    },
};

/// Metadata and constructor for the Navigation story.
pub const ENTRY: StoryEntry = StoryEntry {
    meta: StoryMeta {
        id: "navigation",
        title: "Navigation",
        category: "Navigation",
        icon: IconName::Navigation,
        description: "WinUI 3 NavigationView with connected gliding pill, BreadcrumbBar with overflow menu, TabView with overflow scroll, SelectorBar, and Pivot.",
    },
    build: build_view,
};

fn build_view(window: &mut Window, cx: &mut App) -> AnyView {
    build_for_control(None, window, cx)
}

pub(crate) fn build_for_control(
    focus_control: Option<&'static str>,
    _window: &mut Window,
    cx: &mut App,
) -> AnyView {
    cx.new(|_| NavigationStory {
        focus_control,
        ..NavigationStory::default()
    })
    .into()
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
    focus_control: Option<&'static str>,
    nav_mode: NavigationViewPaneDisplayMode,
    nav_selected: SharedString,
    nav_back_count: usize,
    nav_back_visible: bool,
    breadcrumb_path: Vec<(SharedString, SharedString)>,
    breadcrumb_max_visible: usize,
    breadcrumb_last_clicked: SharedString,
    tabs: Vec<DemoTab>,
    selected_tab: SharedString,
    tab_width_mode: TabWidthMode,
    next_tab_index: usize,
    selector_key: SharedString,
    selector_disabled: bool,
    pivot_key: SharedString,
}

impl Default for NavigationStory {
    fn default() -> Self {
        Self {
            focus_control: None,
            nav_mode: NavigationViewPaneDisplayMode::Left,
            nav_selected: SharedString::from("dashboard"),
            nav_back_count: 0,
            nav_back_visible: true,
            breadcrumb_path: Self::full_breadcrumb_path(),
            breadcrumb_max_visible: 3,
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
                DemoTab {
                    key: SharedString::from("motion"),
                    title: SharedString::from("Motion.rs"),
                    icon: IconName::Animation,
                    closable: true,
                },
            ],
            selected_tab: SharedString::from("welcome"),
            tab_width_mode: TabWidthMode::Equal,
            next_tab_index: 5,
            selector_key: SharedString::from("all"),
            selector_disabled: false,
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

impl Render for NavigationStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity().clone();

        // 1. NavigationView
        let nav_view = NavigationView::new("gallery-nav-demo")
            .pane_display_mode(self.nav_mode)
            .open_pane_length(px(220.0))
            .is_back_button_visible(self.nav_back_visible)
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
                    .accessibility_id("gallery.navigation.navview.dashboard"),
            )
            .item(
                NavigationViewItem::new("projects", "Projects")
                    .icon(IconName::Folder)
                    .accessibility_id("gallery.navigation.navview.projects")
                    .child(
                        NavigationViewItem::new("alpha", "Alpha Release")
                            .icon(IconName::Document)
                            .accessibility_id("gallery.navigation.navview.alpha"),
                    )
                    .child(
                        NavigationViewItem::new("beta", "Beta Roadmap")
                            .icon(IconName::Calendar)
                            .accessibility_id("gallery.navigation.navview.beta"),
                    ),
            )
            .item(
                NavigationViewItem::new("messages", "Messages")
                    .icon(IconName::Mail)
                    .info_badge("New")
                    .accessibility_id("gallery.navigation.navview.messages"),
            )
            .item_separator()
            .footer_item(
                NavigationViewItem::new("preferences", "Preferences")
                    .icon(IconName::Settings)
                    .accessibility_id("gallery.navigation.navview.preferences"),
            )
            .on_select({
                let entity = entity.clone();
                move |key, _, cx| {
                    let key = key.clone();
                    entity.update(cx, |this, cx| {
                        this.nav_selected = key;
                        cx.notify();
                    });
                }
            })
            .on_back_requested({
                let entity = entity.clone();
                move |_, cx| {
                    entity.update(cx, |this, cx| {
                        this.nav_back_count += 1;
                        cx.notify();
                    });
                }
            })
            .header(TextBlock::body_strong(format!(
                "Selected destination: {}",
                self.nav_selected
            )))
            .content(
                StackPanel::vertical()
                    .spacing(px(6.0))
                    .child(TextBlock::body(format!(
                        "Active route: '{}' · Mode: {:?} · Back clicks: {}",
                        self.nav_selected, self.nav_mode, self.nav_back_count
                    )))
                    .child(
                        TextBlock::caption(
                            "Switch destinations to watch the connected PointToPoint accent selection pill glide smoothly.",
                        )
                        .wrap(true),
                    ),
            );

        let nav_example = ControlExample::new("ex-nav-view", "NavigationView (Gliding Selection Pill)")
            .description("Adaptive top-level shell supporting Left, LeftCompact, LeftMinimal, and Top modes with hierarchical children and InfoBadges.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/navigationview")
            .source_code(
                "NavigationView::new(\"shell\")\n\
                 \x20   .pane_display_mode(NavigationViewPaneDisplayMode::Left)\n\
                 \x20   .selected_key(selected)\n\
                 \x20   .item(NavigationViewItem::new(\"home\", \"Home\").icon(IconName::Home));",
            )
            .preview(div().w_full().h(px(300.0)).child(nav_view))
            .option(option_choice_group(
                "PaneDisplayMode",
                [
                    ("Left", NavigationViewPaneDisplayMode::Left, "left"),
                    ("LeftCompact", NavigationViewPaneDisplayMode::LeftCompact, "compact"),
                    ("LeftMinimal", NavigationViewPaneDisplayMode::LeftMinimal, "minimal"),
                    ("Top", NavigationViewPaneDisplayMode::Top, "top"),
                ]
                .into_iter()
                .map(|(label, mode, slug)| {
                    let entity = entity.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-nav-mode-{slug}")),
                        format!("gallery.navigation.opt.mode-{slug}"),
                        label,
                        self.nav_mode == mode,
                        move |_, cx| {
                            entity.update(cx, |this, cx| {
                                this.nav_mode = mode;
                                cx.notify();
                            });
                        },
                    )
                }),
            ))
            .option(option_checkbox(
                "opt-nav-back",
                "gallery.navigation.opt.back-visible",
                "Show Back button",
                self.nav_back_visible,
                {
                    let entity = entity.clone();
                    move |checked, _, cx| {
                        entity.update(cx, |this, cx| {
                            this.nav_back_visible = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        // 2. BreadcrumbBar
        let mut breadcrumb = BreadcrumbBar::new("gallery-nav-breadcrumb")
            .max_visible_items(self.breadcrumb_max_visible)
            .accessibility_label("Demo Path Breadcrumb")
            .accessibility_id("gallery.navigation.breadcrumb")
            .overflow_accessibility_label("Overflow Breadcrumb Segments")
            .overflow_accessibility_id("gallery.navigation.breadcrumb.overflow")
            .on_item_click({
                let entity = entity.clone();
                move |index, key, _, cx| {
                    let key = key.clone();
                    entity.update(cx, |this, cx| {
                        this.breadcrumb_path.truncate(index + 1);
                        this.breadcrumb_last_clicked = key;
                        cx.notify();
                    });
                }
            });
        for (key, label) in &self.breadcrumb_path {
            breadcrumb = breadcrumb.item(
                BreadcrumbItem::new(key.clone(), label.clone())
                    .accessibility_id(format!("gallery.navigation.breadcrumb.{key}")),
            );
        }

        let breadcrumb_example = ControlExample::new("ex-breadcrumb", "BreadcrumbBar")
            .description("Horizontal path trail with RTL-aware chevrons and automatic ellipsis overflow MenuFlyout.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/breadcrumbbar")
            .source_code(
                "BreadcrumbBar::new(\"path\")\n\
                 \x20   .max_visible_items(3)\n\
                 \x20   .item(BreadcrumbItem::new(\"root\", \"Workspace\"))\n\
                 \x20   .item(BreadcrumbItem::new(\"nav\", \"Navigation\"));",
            )
            .preview(
                StackPanel::vertical()
                    .spacing(px(10.0))
                    .child(breadcrumb)
                    .child(TextBlock::caption(format!(
                        "Depth: {} · Last clicked: {}",
                        self.breadcrumb_path.len(),
                        self.breadcrumb_last_clicked
                    ))),
            )
            .option(option_choice_group(
                "MaxVisibleItems",
                [2usize, 3, 5].into_iter().map(|max_vis| {
                    let entity = entity.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-bc-max-{max_vis}")),
                        format!("gallery.navigation.opt.bc-max-{max_vis}"),
                        format!("{max_vis}"),
                        self.breadcrumb_max_visible == max_vis,
                        move |_, cx| {
                            entity.update(cx, |this, cx| {
                                this.breadcrumb_max_visible = max_vis;
                                cx.notify();
                            });
                        },
                    )
                }),
            ))
            .option(
                Button::new("opt-bc-reset")
                    .label("Reset full path")
                    .leading_icon(IconName::Refresh)
                    .accessibility_id("gallery.navigation.opt.bc-reset")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.breadcrumb_path = Self::full_breadcrumb_path();
                        this.breadcrumb_last_clicked = SharedString::from("Navigation");
                        cx.notify();
                    })),
            );

        // 3. TabView
        let mut tab_view = TabView::new("gallery-nav-tabview")
            .selected_key(self.selected_tab.clone())
            .tab_width_mode(self.tab_width_mode)
            .accessibility_label("Demo Document Tabs")
            .accessibility_id("gallery.navigation.tabview")
            .add_tab_accessibility_label("Add Document Tab")
            .add_tab_accessibility_id("gallery.navigation.tabview.add")
            .on_select({
                let entity = entity.clone();
                move |key, _, cx| {
                    let key = key.clone();
                    entity.update(cx, |this, cx| {
                        this.selected_tab = key;
                        cx.notify();
                    });
                }
            })
            .on_close_tab({
                let entity = entity.clone();
                move |key, _, cx| {
                    let key = key.clone();
                    entity.update(cx, |this, cx| {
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
                }
            })
            .on_add_tab({
                let entity = entity.clone();
                move |_, cx| {
                    entity.update(cx, |this, cx| {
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
                }
            });
        for tab in &self.tabs {
            tab_view = tab_view.tab(
                TabViewItem::new(tab.key.clone(), tab.title.clone())
                    .icon(tab.icon)
                    .closable(tab.closable)
                    .accessibility_id(format!("gallery.navigation.tabview.tab.{}", tab.key)),
            );
        }
        tab_view = tab_view.content(
            Surface::layer().padding(px(14.0)).child(
                StackPanel::vertical()
                    .spacing(px(4.0))
                    .child(TextBlock::body_strong(format!(
                        "Active tab: {}",
                        self.selected_tab
                    )))
                    .child(TextBlock::caption(format!(
                        "Open tabs: {} · Width mode: {:?} · Click '+' to test horizontal overflow scrolling.",
                        self.tabs.len(),
                        self.tab_width_mode
                    ))),
            ),
        );

        let tab_example = ControlExample::new("ex-tab-view", "TabView (Overflow Scroll & Add/Close)")
            .description("Multi-document tab strip supporting Equal, SizeToContent, and Compact tab widths plus overflow scroll buttons.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/tab-view")
            .source_code(
                "TabView::new(\"docs\")\n\
                 \x20   .tab_width_mode(TabWidthMode::Equal)\n\
                 \x20   .selected_key(selected)\n\
                 \x20   .tab(TabViewItem::new(\"welcome\", \"Welcome.md\").closable(false))\n\
                 \x20   .on_add_tab(|_, _| { /* append tab */ });",
            )
            .preview(div().w_full().child(tab_view))
            .option(option_choice_group(
                "TabWidthMode",
                [
                    ("Equal", TabWidthMode::Equal, "equal"),
                    ("SizeToContent", TabWidthMode::SizeToContent, "size"),
                    ("Compact", TabWidthMode::Compact, "compact"),
                ]
                .into_iter()
                .map(|(label, mode, slug)| {
                    let entity = entity.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-tab-mode-{slug}")),
                        format!("gallery.navigation.opt.tab-{slug}"),
                        label,
                        self.tab_width_mode == mode,
                        move |_, cx| {
                            entity.update(cx, |this, cx| {
                                this.tab_width_mode = mode;
                                cx.notify();
                            });
                        },
                    )
                }),
            ))
            .option(
                Button::new("opt-tab-add-many")
                    .label("Add 3 tabs (overflow)")
                    .leading_icon(IconName::Add)
                    .accessibility_id("gallery.navigation.opt.tab-add-many")
                    .on_click(cx.listener(|this, _, _, cx| {
                        for _ in 0..3 {
                            let idx = this.next_tab_index;
                            this.next_tab_index += 1;
                            let key = SharedString::from(format!("doc-{idx}"));
                            this.tabs.push(DemoTab {
                                key: key.clone(),
                                title: SharedString::from(format!("File {idx}.rs")),
                                icon: IconName::Code,
                                closable: true,
                            });
                            this.selected_tab = key;
                        }
                        cx.notify();
                    })),
            );

        // 4. SelectorBar
        let selector_example = ControlExample::new("ex-selector-bar", "SelectorBar")
            .description("Modern WinUI 3 segmented view selector with animated PointToPoint accent underline pill.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/selectorbar")
            .source_code(
                "SelectorBar::new(\"filter\")\n\
                 \x20   .selected_key(selected)\n\
                 \x20   .item(SelectorBarItem::new(\"all\", \"All\").icon(IconName::Grid))\n\
                 \x20   .item(SelectorBarItem::new(\"recent\", \"Recent\").icon(IconName::Clock));",
            )
            .preview(
                StackPanel::vertical()
                    .spacing(px(10.0))
                    .child(
                        SelectorBar::new("gallery-nav-selector")
                            .selected_key(self.selector_key.clone())
                            .accessibility_label("Content Filter SelectorBar")
                            .accessibility_id("gallery.navigation.selectorbar")
                            .item(
                                SelectorBarItem::new("all", "All")
                                    .icon(IconName::Grid)
                                    .disabled(self.selector_disabled)
                                    .accessibility_id("gallery.navigation.selectorbar.all"),
                            )
                            .item(
                                SelectorBarItem::new("recent", "Recent")
                                    .icon(IconName::Clock)
                                    .disabled(self.selector_disabled)
                                    .accessibility_id("gallery.navigation.selectorbar.recent"),
                            )
                            .item(
                                SelectorBarItem::new("favorites", "Favorites")
                                    .icon(IconName::Star)
                                    .disabled(self.selector_disabled)
                                    .accessibility_id("gallery.navigation.selectorbar.favorites"),
                            )
                            .on_select({
                                let entity = entity.clone();
                                move |key, _, cx| {
                                    let key = key.clone();
                                    entity.update(cx, |this, cx| {
                                        this.selector_key = key;
                                        cx.notify();
                                    });
                                }
                            }),
                    )
                    .child(TextBlock::caption(format!(
                        "Selected segment: {}",
                        self.selector_key
                    ))),
            )
            .option(option_checkbox(
                "opt-selector-disabled",
                "gallery.navigation.opt.selector-disabled",
                "Disable SelectorBar",
                self.selector_disabled,
                {
                    let entity = entity.clone();
                    move |checked, _, cx| {
                        entity.update(cx, |this, cx| {
                            this.selector_disabled = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        // 5. Pivot
        let pivot_body = match self.pivot_key.as_ref() {
            "activity" => {
                "Recent workspace events: PR merged, theme tokens synced, UIA checks green."
            }
            "files" => "Attached specifications: architecture.md, component.md, theme.md.",
            _ => "Overview section summarizing key Fluent Design metrics and active milestones.",
        };
        let pivot_example = ControlExample::new("ex-pivot", "Pivot")
            .description("Horizontal header tab switcher for related content sections.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/pivot")
            .source_code(
                "Pivot::new(\"sections\")\n\
                 \x20   .selected_key(selected)\n\
                 \x20   .item(PivotItem::new(\"overview\", \"Overview\"))\n\
                 \x20   .item(PivotItem::new(\"activity\", \"Activity\"))\n\
                 \x20   .content(TextBlock::body(active_copy));",
            )
            .preview(
                Pivot::new("gallery-nav-pivot")
                    .selected_key(self.pivot_key.clone())
                    .accessibility_label("Project Sections Pivot")
                    .accessibility_id("gallery.navigation.pivot")
                    .item(
                        PivotItem::new("overview", "Overview")
                            .accessibility_id("gallery.navigation.pivot.overview"),
                    )
                    .item(
                        PivotItem::new("activity", "Activity")
                            .accessibility_id("gallery.navigation.pivot.activity"),
                    )
                    .item(
                        PivotItem::new("files", "Files")
                            .accessibility_id("gallery.navigation.pivot.files"),
                    )
                    .content(TextBlock::body(pivot_body).wrap(true))
                    .on_select({
                        let entity = entity.clone();
                        move |key, _, cx| {
                            let key = key.clone();
                            entity.update(cx, |this, cx| {
                                this.pivot_key = key;
                                cx.notify();
                            });
                        }
                    }),
            )
            .option(option_choice_group(
                "Active Pivot",
                [
                    ("Overview", "overview"),
                    ("Activity", "activity"),
                    ("Files", "files"),
                ]
                .into_iter()
                .map(|(label, key)| {
                    let entity = entity.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-pivot-{key}")),
                        format!("gallery.navigation.opt.pivot-{key}"),
                        label,
                        self.pivot_key == key,
                        move |_, cx| {
                            entity.update(cx, |this, cx| {
                                this.pivot_key = SharedString::new_static(key);
                                cx.notify();
                            });
                        },
                    )
                }),
            ));

        story_examples(
            self.focus_control,
            vec![
                (&["navigation-view"], nav_example),
                (&["breadcrumb-bar"], breadcrumb_example),
                (&["tab-view"], tab_example),
                (&["selector-bar"], selector_example),
                (&["pivot"], pivot_example),
            ],
        )
    }
}
