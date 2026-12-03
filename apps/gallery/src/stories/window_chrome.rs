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
    stories::helpers::{
        option_checkbox, option_choice_button, option_choice_group, story_container,
    },
};

/// Metadata and constructor for the Window Chrome story.
pub const ENTRY: StoryEntry = StoryEntry {
    meta: StoryMeta {
        id: "window-chrome",
        title: "Window Chrome",
        category: "Window Chrome",
        icon: IconName::WindowMaximize,
        description: "WinUI 3 TitleBar (Standard 48px & Compact 32px, Pane Toggle, LeftHeader/RightHeader, TabView chrome integration) and Windows 11 CaptionButtons.",
    },
    build: build_view,
};

fn build_view(_window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| WindowChromeStory::new()).into()
}

/// Interactive showcase of `TitleBar` and `CaptionButtons` in safe preview mode.
pub struct WindowChromeStory {
    titlebar_height: TitleBarHeight,
    simulated_maximized: bool,
    back_enabled: bool,
    pane_toggle_visible: bool,
    pane_open: bool,
    show_left_right_headers: bool,
    simulate_macos_inset: bool,
    active_tab: SharedString,
    action_log: Vec<SharedString>,
}

impl WindowChromeStory {
    fn new() -> Self {
        Self {
            titlebar_height: TitleBarHeight::Standard,
            simulated_maximized: false,
            back_enabled: true,
            pane_toggle_visible: true,
            pane_open: true,
            show_left_right_headers: true,
            simulate_macos_inset: false,
            active_tab: SharedString::from("tab-1"),
            action_log: vec![SharedString::new_static(
                "Click any preview Back, Pane Toggle, or CaptionButton to inspect events.",
            )],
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
                                    .tab(
                                        TabViewItem::new("tab-1", "Home")
                                            .icon(IconName::Home)
                                            .closable(false),
                                    )
                                    .tab(
                                        TabViewItem::new("tab-2", "Design.md")
                                            .icon(IconName::Document)
                                            .closable(true),
                                    )
                                    .on_select({
                                        let entity = entity.clone();
                                        move |key, _, cx| {
                                            let key = key.clone();
                                            entity.update(cx, |this, cx| {
                                                this.active_tab = key;
                                                cx.notify();
                                            });
                                        }
                                    }),
                            ),
                    ),
                ),
        )
        .option(TextBlock::caption(format!("Active chrome tab: {}", self.active_tab)));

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

        story_container()
            .child(titlebar_example)
            .child(tab_chrome_example)
            .child(caption_example)
    }
}
