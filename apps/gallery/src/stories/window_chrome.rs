//! Interactive Gallery story showcasing WinUI 3 `TitleBar` (Standard 48px & Compact 32px,
//! Back & Pane Toggle buttons, `left_header`/`right_header`, and `TabView` chrome integration)
//! plus `CaptionButtons`, wrapped in [`ControlExample`] cards.

use gpui::{
    AnyView, App, AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString,
    Styled, Window, div, px,
};
use gpui_winui::{
    Border, Button, CaptionButtonAction, CaptionButtons, ColorRole, CornerRadiusRole, Icon,
    IconName, PersonPicture, StackPanel, TabView, TabViewItem, TabWidthMode, TextBlock, TitleBar,
    TitleBarHeight,
};

use crate::{
    ControlExample, StoryEntry, StoryMeta,
    stories::{
        helpers::{option_checkbox, option_choice_button, option_choice_group, story_examples},
        overview, settings,
    },
};

/// Metadata and constructor for the Window Chrome story.
pub const ENTRY: StoryEntry = StoryEntry {
    meta: StoryMeta {
        id: "window-chrome",
        title: "Windowing & Settings",
        category: "Windowing & Settings",
        icon: IconName::WindowMaximize,
        description: "WinUI 3 TitleBar (Standard 48px & Compact 32px, Pane Toggle, LeftHeader/RightHeader, TabView chrome integration), Windows 11 CaptionButtons, SettingsCard, SettingsExpander, and ThemeScope.",
    },
    build: build_view,
};

fn build_view(window: &mut Window, cx: &mut App) -> AnyView {
    build_for_control(None, window, cx)
}

pub(crate) fn build_for_control(
    focus_control: Option<&'static str>,
    window: &mut Window,
    cx: &mut App,
) -> AnyView {
    let settings_view = settings::build_for_control(None, window, cx);
    let theme_scope_view = overview::build_for_control(Some("theme-scope"), window, cx);
    cx.new(|_| WindowChromeStory::new(focus_control, settings_view, theme_scope_view))
        .into()
}

#[derive(Clone)]
struct ChromeTab {
    key: SharedString,
    title: SharedString,
    icon: IconName,
    closable: bool,
}

/// Interactive showcase of `TitleBar`, `CaptionButtons`, `SettingsCard`, `SettingsExpander`,
/// and `ThemeScope` in safe preview mode.
pub struct WindowChromeStory {
    focus_control: Option<&'static str>,
    titlebar_height: TitleBarHeight,
    simulated_maximized: bool,
    back_enabled: bool,
    pane_toggle_visible: bool,
    pane_open: bool,
    show_left_right_headers: bool,
    simulate_macos_inset: bool,
    chrome_tabs: Vec<ChromeTab>,
    next_tab_num: usize,
    active_tab: SharedString,
    action_log: Vec<SharedString>,
    settings_view: AnyView,
    theme_scope_view: AnyView,
}

impl WindowChromeStory {
    fn new(
        focus_control: Option<&'static str>,
        settings_view: AnyView,
        theme_scope_view: AnyView,
    ) -> Self {
        Self {
            focus_control,
            titlebar_height: TitleBarHeight::Standard,
            simulated_maximized: false,
            back_enabled: true,
            pane_toggle_visible: true,
            pane_open: true,
            show_left_right_headers: true,
            simulate_macos_inset: false,
            chrome_tabs: vec![
                ChromeTab {
                    key: SharedString::new_static("tab-1"),
                    title: SharedString::new_static("Home"),
                    icon: IconName::Home,
                    closable: false,
                },
                ChromeTab {
                    key: SharedString::new_static("tab-2"),
                    title: SharedString::new_static("Design.md"),
                    icon: IconName::Document,
                    closable: true,
                },
            ],
            next_tab_num: 3,
            active_tab: SharedString::new_static("tab-1"),
            action_log: vec![SharedString::new_static(
                "Click any preview Back, Pane Toggle, or CaptionButton to inspect events.",
            )],
            settings_view,
            theme_scope_view,
        }
    }

    fn log(&mut self, msg: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.action_log.insert(0, msg.into());
        self.action_log.truncate(5);
        cx.notify();
    }
}

impl Render for WindowChromeStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity().clone();
        let inset_px = if self.simulate_macos_inset {
            px(78.0)
        } else {
            px(0.0)
        };

        // 1. TitleBar (Pane Toggle + LeftHeader + Content + RightHeader)
        let mut bar = TitleBar::new("wc-preview-titlebar")
            .height(self.titlebar_height)
            .icon(IconName::Window)
            .title("Contoso Studio")
            .subtitle("Preview")
            .show_back_button(true)
            .back_disabled(!self.back_enabled)
            .is_pane_toggle_button_visible(self.pane_toggle_visible)
            .is_pane_open(self.pane_open)
            .preview_caption_buttons(true)
            .maximized(self.simulated_maximized)
            .traffic_light_inset(inset_px)
            .drag_region(false)
            .accessibility_id("gallery.window-chrome.titlebar")
            .on_back(cx.listener(|this, _, _, cx| {
                this.log("TitleBar Back clicked", cx);
            }))
            .on_pane_toggle_requested(cx.listener(|this, _, _, cx| {
                this.pane_open = !this.pane_open;
                let state = if this.pane_open { "Open" } else { "Closed" };
                this.log(format!("TitleBar Pane Toggle -> {state}"), cx);
            }))
            .on_caption_action(cx.listener(|this, action: &CaptionButtonAction, _, cx| {
                match action {
                    CaptionButtonAction::Maximize => this.simulated_maximized = true,
                    CaptionButtonAction::Restore => this.simulated_maximized = false,
                    _ => {}
                }
                this.log(format!("CaptionButtonAction::{action:?}"), cx);
            }))
            .content(
                Border::new()
                    .background(ColorRole::ControlFillDefault)
                    .border_color_spec(ColorRole::ControlStrokeDefault)
                    .border_thickness(px(1.0))
                    .corner_radius(CornerRadiusRole::Control)
                    .padding(px(4.0))
                    .child(
                        StackPanel::horizontal()
                            .spacing(px(6.0))
                            .child(Icon::new(IconName::Search).size(px(14.0)))
                            .child(TextBlock::caption("Search commands...")),
                    ),
            );

        if self.show_left_right_headers {
            bar = bar
                .left_header(
                    Button::new("wc-left-hdr")
                        .subtle()
                        .leading_icon(IconName::Add)
                        .label("New")
                        .accessibility_id("gallery.window-chrome.left-header")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.log("TitleBar LeftHeader 'New' clicked", cx);
                        })),
                )
                .right_header(
                    StackPanel::horizontal()
                        .spacing(px(6.0))
                        .child(
                            Button::new("wc-right-hdr")
                                .subtle()
                                .leading_icon(IconName::Bell)
                                .accessibility_label("Notifications")
                                .accessibility_id("gallery.window-chrome.right-header")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.log("TitleBar RightHeader Bell clicked", cx);
                                })),
                        )
                        .child(
                            PersonPicture::new("wc-right-avatar")
                                .initials("AL")
                                .size(px(24.0)),
                        ),
                );
        }

        let titlebar_example = ControlExample::new(
            "ex-title-bar",
            "TitleBar (Pane Toggle, LeftHeader, Content & RightHeader)",
        )
        .description("Windows App SDK 1.6+ custom TitleBar supporting 48/32 epx heights, Back & Pane Toggle buttons, LeftHeader/RightHeader slots, and safe preview CaptionButtons.")
        .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/basics/titlebar-design")
        .source_code(
            "TitleBar::new(\"app-titlebar\")\n\
             \x20   .title(\"Contoso Studio\")\n\
             \x20   .show_back_button(true)\n\
             \x20   .is_pane_toggle_button_visible(true)\n\
             \x20   .left_header(Button::new(\"new\").subtle().label(\"New\"))\n\
             \x20   .right_header(PersonPicture::new().initials(\"AL\").size(px(24.0)));",
        )
        .preview(
            StackPanel::vertical()
                .spacing(px(10.0))
                .child(
                    Border::new()
                        .background(ColorRole::SolidBackgroundFillBase)
                        .border_color_spec(ColorRole::CardStrokeDefault)
                        .border_thickness(px(1.0))
                        .corner_radius(CornerRadiusRole::Overlay)
                        .child(div().w_full().overflow_hidden().child(bar)),
                )
                .child(TextBlock::caption(format!(
                    "Pane open: {} · Latest event: {}",
                    self.pane_open,
                    self.action_log.first().map(AsRef::as_ref).unwrap_or("none")
                ))),
        )
        .option(option_choice_group(
            "TitleBarHeight",
            [
                ("Standard (48px)", TitleBarHeight::Standard, "std"),
                ("Compact (32px)", TitleBarHeight::Compact, "cmp"),
            ]
            .into_iter()
            .map(|(label, h, slug)| {
                let entity = entity.clone();
                option_choice_button(
                    SharedString::from(format!("opt-tb-h-{slug}")),
                    format!("gallery.window-chrome.opt.h-{slug}"),
                    label,
                    self.titlebar_height == h,
                    move |_, cx| {
                        entity.update(cx, |this, cx| {
                            this.titlebar_height = h;
                            cx.notify();
                        });
                    },
                )
            }),
        ))
        .option(option_checkbox(
            "opt-tb-pane",
            "gallery.window-chrome.opt.pane-toggle",
            "Pane toggle visible",
            self.pane_toggle_visible,
            {
                let entity = entity.clone();
                move |checked, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.pane_toggle_visible = checked;
                        cx.notify();
                    });
                }
            },
        ))
        .option(option_checkbox(
            "opt-tb-headers",
            "gallery.window-chrome.opt.headers",
            "LeftHeader & RightHeader",
            self.show_left_right_headers,
            {
                let entity = entity.clone();
                move |checked, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.show_left_right_headers = checked;
                        cx.notify();
                    });
                }
            },
        ))
        .option(option_checkbox(
            "opt-tb-back",
            "gallery.window-chrome.opt.back-enabled",
            "Back button enabled",
            self.back_enabled,
            {
                let entity = entity.clone();
                move |checked, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.back_enabled = checked;
                        cx.notify();
                    });
                }
            },
        ))
        .option(option_checkbox(
            "opt-tb-macos",
            "gallery.window-chrome.opt.macos-inset",
            "Simulate macOS inset",
            self.simulate_macos_inset,
            {
                let entity = entity.clone();
                move |checked, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.simulate_macos_inset = checked;
                        cx.notify();
                    });
                }
            },
        ));

        // 2. TitleBar + TabView Chrome Integration
        let tab_chrome_example = ControlExample::new(
            "ex-titlebar-tabs",
            "TitleBar + TabView Chrome Integration",
        )
        .description("Seamless browser-style TabView strip embedded directly inside the TitleBar chrome region.")
        .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/tab-view")
        .source_code(
            "TitleBar::new(\"browser-bar\")\n\
             \x20   .tab_view_integration(true)\n\
             \x20   .tab_strip(tab_view)\n\
             \x20   .preview_caption_buttons(true);",
        )
        .preview(
            Border::new()
                .background(ColorRole::SolidBackgroundFillBase)
                .border_color_spec(ColorRole::CardStrokeDefault)
                .border_thickness(px(1.0))
                .corner_radius(CornerRadiusRole::Overlay)
                .child(
                    div().w_full().overflow_hidden().child(
                        TitleBar::new("wc-tab-chrome-bar")
                            .tab_view_integration(true)
                            .preview_caption_buttons(true)
                            .maximized(self.simulated_maximized)
                            .drag_region(false)
                            .accessibility_id("gallery.window-chrome.tab-titlebar")
                            .tab_strip(
                                TabView::new("wc-embedded-tabs")
                                    .tab_width_mode(TabWidthMode::SizeToContent)
                                    .selected_key(self.active_tab.clone())
                                    .add_tab_accessibility_label("Add new tab")
                                    .add_tab_accessibility_id("gallery.window-chrome.tab-add")
                                    .tabs(self.chrome_tabs.iter().map(|tab| {
                                        TabViewItem::new(tab.key.clone(), tab.title.clone())
                                            .icon(tab.icon)
                                            .closable(tab.closable)
                                    }))
                                    .on_select({
                                        let entity = entity.clone();
                                        move |key, _, cx| {
                                            let key = key.clone();
                                            entity.update(cx, |this, cx| {
                                                this.active_tab = key;
                                                cx.notify();
                                            });
                                        }
                                    })
                                    .on_add_tab({
                                        let entity = entity.clone();
                                        move |_, cx| {
                                            entity.update(cx, |this, cx| {
                                                let n = this.next_tab_num;
                                                this.next_tab_num += 1;
                                                let key = SharedString::from(format!("tab-{n}"));
                                                let title =
                                                    SharedString::from(format!("Document {n}"));
                                                this.chrome_tabs.push(ChromeTab {
                                                    key: key.clone(),
                                                    title: title.clone(),
                                                    icon: IconName::Document,
                                                    closable: true,
                                                });
                                                this.active_tab = key;
                                                this.log(format!("Added chrome tab '{title}'"), cx);
                                            });
                                        }
                                    })
                                    .on_close_tab({
                                        let entity = entity.clone();
                                        move |key, _, cx| {
                                            let key = key.clone();
                                            entity.update(cx, |this, cx| {
                                                if this.chrome_tabs.len() <= 1 {
                                                    return;
                                                }
                                                if let Some(pos) = this
                                                    .chrome_tabs
                                                    .iter()
                                                    .position(|t| t.key == key && t.closable)
                                                {
                                                    let removed = this.chrome_tabs.remove(pos);
                                                    if this.active_tab == key
                                                        && let Some(fallback) = this
                                                            .chrome_tabs
                                                            .get(pos.saturating_sub(1))
                                                            .or_else(|| this.chrome_tabs.first())
                                                    {
                                                        this.active_tab = fallback.key.clone();
                                                    }
                                                    this.log(
                                                        format!(
                                                            "Closed chrome tab '{}'",
                                                            removed.title
                                                        ),
                                                        cx,
                                                    );
                                                }
                                            });
                                        }
                                    }),
                            ),
                    ),
                ),
        )
        .option(TextBlock::caption(format!(
            "Active chrome tab: {} ({} tabs)",
            self.active_tab,
            self.chrome_tabs.len()
        )));

        // 3. Standalone CaptionButtons
        let caption_example = ControlExample::new("ex-caption-buttons", "CaptionButtons")
            .description(
                "Windows 11 Minimize, Maximize/Restore, and red-hover Close caption cluster.",
            )
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/basics/titlebar-design")
            .source_code(
                "CaptionButtons::new(\"caption\")\n\
                 \x20   .maximized(is_maximized)\n\
                 \x20   .on_action(|action, _, _| { /* handle window action */ });",
            )
            .preview(
                StackPanel::vertical()
                    .spacing(px(10.0))
                    .child(
                        Border::new()
                            .background(ColorRole::LayerFillDefault)
                            .border_color_spec(ColorRole::ControlStrokeDefault)
                            .border_thickness(px(1.0))
                            .corner_radius(CornerRadiusRole::Control)
                            .child(
                                CaptionButtons::new("wc-standalone-captions")
                                    .height(self.titlebar_height.pixels())
                                    .maximized(self.simulated_maximized)
                                    .accessibility_id("gallery.window-chrome.captions")
                                    .on_action(cx.listener(
                                        |this, action: &CaptionButtonAction, _, cx| {
                                            match action {
                                                CaptionButtonAction::Maximize => {
                                                    this.simulated_maximized = true;
                                                }
                                                CaptionButtonAction::Restore => {
                                                    this.simulated_maximized = false;
                                                }
                                                _ => {}
                                            }
                                            this.log(format!("Standalone Caption: {action:?}"), cx);
                                        },
                                    )),
                            ),
                    )
                    .child(
                        StackPanel::vertical().spacing(px(2.0)).children(
                            self.action_log
                                .iter()
                                .map(|entry| TextBlock::caption(entry.clone())),
                        ),
                    ),
            )
            .option(option_checkbox(
                "opt-cap-max",
                "gallery.window-chrome.opt.maximized",
                "Simulated Maximized",
                self.simulated_maximized,
                {
                    let entity = entity.clone();
                    move |checked, _, cx| {
                        entity.update(cx, |this, cx| {
                            this.simulated_maximized = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        let mut container = story_examples(
            self.focus_control,
            vec![
                (&["title-bar"], titlebar_example),
                (&["title-bar"], tab_chrome_example),
                (&["caption-buttons"], caption_example),
            ],
        );
        if self.focus_control.is_none() {
            container = container
                .child(self.settings_view.clone())
                .child(self.theme_scope_view.clone());
        }
        container
    }
}
