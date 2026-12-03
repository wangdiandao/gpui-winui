//! Gallery story showcasing WinUI 3 `TitleBar` (Standard 48px & Compact 32px) and interactive
//! preview `CaptionButtons` that log actions safely without closing the Gallery window.

use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyView, App, AppContext as _, Context, InteractiveElement, IntoElement,
    ParentElement as _, Render, Role, SharedString, StatefulInteractiveElement, Styled, Toggled,
    Window, div, px,
};
use gpui_base::LogicalStyledExt as _;
use gpui_winui::{
    CaptionButtonAction, CaptionButtons, ColorRole, ControlColors, Icon, IconName, Surface,
    TextBlock, TitleBar, TitleBarHeight, current_winui_theme, resolve_color_role,
};

use crate::{StoryEntry, StoryMeta};

/// Metadata and constructor for the Window Chrome story.
pub const ENTRY: StoryEntry = StoryEntry {
    meta: StoryMeta {
        id: "window-chrome",
        title: "Window Chrome",
        category: "Window Chrome",
        icon: IconName::WindowMaximize,
        description: "WinUI 3 custom TitleBar (48 epx Standard & 32 epx Compact), Back button, search slot, and Windows 11 CaptionButtons.",
    },
    build: build_view,
};

fn build_view(_window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| WindowChromeStory::new()).into()
}

type ToggleActivateHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Interactive showcase of `TitleBar` and `CaptionButtons` in safe preview mode.
pub struct WindowChromeStory {
    simulated_maximized: bool,
    back_enabled: bool,
    simulate_macos_inset: bool,
    action_log: Vec<SharedString>,
}

impl WindowChromeStory {
    fn new() -> Self {
        Self {
            simulated_maximized: false,
            back_enabled: true,
            simulate_macos_inset: false,
            action_log: vec![SharedString::new_static(
                "Click any preview Back or CaptionButton to inspect logged chrome events.",
            )],
        }
    }

    fn log(&mut self, msg: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.action_log.insert(0, msg.into());
        self.action_log.truncate(6);
        cx.notify();
    }
}

impl Render for WindowChromeStory {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let border = resolve_color_role(ColorRole::CardStrokeDefault, &theme);
        let search_bg = resolve_color_role(ColorRole::ControlFillDefault, &theme);
        let search_fg = resolve_color_role(ColorRole::TextFillSecondary, &theme);
        let max_sim = self.simulated_maximized;
        let back_enabled = self.back_enabled;
        let macos_inset = self.simulate_macos_inset;

        let make_toggle = |id: &'static str,
                           a11y_id: &'static str,
                           label: &'static str,
                           text: &'static str,
                           active: bool,
                           on_activate: ToggleActivateHandler| {
            let on_a11y = on_activate.clone();
            let colors = if active {
                ControlColors::accent(&theme, false, false, false)
            } else {
                ControlColors::standard(&theme, false, false, false)
            };
            let hover = if active {
                ControlColors::accent(&theme, true, false, false)
            } else {
                ControlColors::standard(&theme, true, false, false)
            };
            div()
                .id(id)
                .role(Role::Button)
                .aria_label(label)
                .accessibility_id(a11y_id)
                .aria_toggled(if active {
                    Toggled::True
                } else {
                    Toggled::False
                })
                .focusable()
                .cursor_pointer()
                .h(px(theme.layout.metrics().control_height))
                .px(px(12.0))
                .rounded(px(4.0))
                .bg(colors.background)
                .text_color(colors.foreground)
                .border(colors.border.stroke_width)
                .border_color(colors.border.top)
                .hover(move |s| s.bg(hover.background))
                .flex()
                .items_center()
                .on_click(move |_, window, cx| {
                    on_activate(window, cx);
                    window.refresh();
                })
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    on_a11y(window, cx);
                    window.refresh();
                })
                .child(text)
        };

        let search_slot = div()
            .w(px(220.0))
            .h(px(30.0))
            .px(px(10.0))
            .rounded(px(4.0))
            .bg(search_bg)
            .border_1()
            .border_color(border)
            .flex_row_dir(cx)
            .items_center()
            .gap(px(8.0))
            .text_color(search_fg)
            .child(Icon::new(IconName::Search).size(px(14.0)))
            .child(TextBlock::caption("Search commands..."));

        let inset_px = if macos_inset { px(78.0) } else { px(0.0) };

        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .w_full()
            .child(
                Surface::card()
                    .padding(px(16.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child(TextBlock::subtitle("Preview Controls"))
                            .child(
                                div()
                                    .flex_row_dir(cx)
                                    .flex_wrap()
                                    .gap(px(8.0))
                                    .child(make_toggle(
                                        "wc-toggle-max",
                                        "gallery.window-chrome.toggle-maximized",
                                        "Simulate Maximized State",
                                        if max_sim {
                                            "Window State: Maximized"
                                        } else {
                                            "Window State: Normal"
                                        },
                                        max_sim,
                                        {
                                            let entity = cx.entity().downgrade();
                                            Rc::new(move |_, cx| {
                                                let _ = entity.update(cx, |this, cx| {
                                                    this.simulated_maximized =
                                                        !this.simulated_maximized;
                                                    this.log(
                                                        format!(
                                                            "Preview state -> {}",
                                                            if this.simulated_maximized {
                                                                "Maximized"
                                                            } else {
                                                                "Normal"
                                                            }
                                                        ),
                                                        cx,
                                                    );
                                                });
                                            })
                                        },
                                    ))
                                    .child(make_toggle(
                                        "wc-toggle-back",
                                        "gallery.window-chrome.toggle-back",
                                        "Toggle Back Button Enabled",
                                        if back_enabled {
                                            "Back Button: Enabled"
                                        } else {
                                            "Back Button: Disabled"
                                        },
                                        back_enabled,
                                        {
                                            let entity = cx.entity().downgrade();
                                            Rc::new(move |_, cx| {
                                                let _ = entity.update(cx, |this, cx| {
                                                    this.back_enabled = !this.back_enabled;
                                                    cx.notify();
                                                });
                                            })
                                        },
                                    ))
                                    .child(make_toggle(
                                        "wc-toggle-macos",
                                        "gallery.window-chrome.toggle-macos-inset",
                                        "Toggle macOS Traffic Light Inset",
                                        if macos_inset {
                                            "macOS Inset: 78 epx"
                                        } else {
                                            "macOS Inset: Off"
                                        },
                                        macos_inset,
                                        {
                                            let entity = cx.entity().downgrade();
                                            Rc::new(move |_, cx| {
                                                let _ = entity.update(cx, |this, cx| {
                                                    this.simulate_macos_inset =
                                                        !this.simulate_macos_inset;
                                                    cx.notify();
                                                });
                                            })
                                        },
                                    )),
                            ),
                    ),
            )
            .child(
                Surface::card()
                    .padding(px(16.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(10.0))
                            .child(TextBlock::subtitle("Standard TitleBar (48 epx)"))
                            .child(TextBlock::caption(
                                "Hosts optional Back button, app icon, Caption title, subtitle, centered custom slot, and Windows 11 CaptionButtons.",
                            ))
                            .child(
                                div()
                                    .w_full()
                                    .rounded(px(8.0))
                                    .overflow_hidden()
                                    .border_1()
                                    .border_color(border)
                                    .child(
                                        TitleBar::new("wc-titlebar-standard")
                                            .height(TitleBarHeight::Standard)
                                            .show_back_button(true)
                                            .back_disabled(!back_enabled)
                                            .back_accessibility_label("Standard TitleBar Back")
                                            .back_accessibility_id(
                                                "gallery.window-chrome.standard.back",
                                            )
                                            .on_back(cx.listener(|this, _, _, cx| {
                                                this.log("Standard TitleBar: Back clicked", cx);
                                            }))
                                            .icon(IconName::Sparkle)
                                            .title("WinUI 3 Studio")
                                            .subtitle("Preview")
                                            .content(search_slot)
                                            .center_content(true)
                                            .traffic_light_inset(inset_px)
                                            .drag_region(false)
                                            .show_caption_buttons(true)
                                            .preview_caption_buttons(true)
                                            .maximized(max_sim)
                                            .caption_accessibility_label("Standard TitleBar")
                                            .caption_accessibility_id(
                                                "gallery.window-chrome.standard.caption",
                                            )
                                            .on_caption_action(cx.listener(
                                                |this, action: &CaptionButtonAction, _, cx| {
                                                    if matches!(
                                                        *action,
                                                        CaptionButtonAction::Maximize
                                                            | CaptionButtonAction::Restore
                                                    ) {
                                                        this.simulated_maximized =
                                                            !this.simulated_maximized;
                                                    }
                                                    this.log(
                                                        format!("Standard TitleBar: {action:?}"),
                                                        cx,
                                                    );
                                                },
                                            ))
                                            .accessibility_label("Standard 48px TitleBar Preview")
                                            .accessibility_id("gallery.window-chrome.standard"),
                                    ),
                            ),
                    ),
            )
            .child(
                Surface::card()
                    .padding(px(16.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(10.0))
                            .child(TextBlock::subtitle("Compact TitleBar (32 epx)"))
                            .child(TextBlock::caption(
                                "Compact 32 epx bar suited for utility dialogs and dense desktop windows.",
                            ))
                            .child(
                                div()
                                    .w_full()
                                    .rounded(px(8.0))
                                    .overflow_hidden()
                                    .border_1()
                                    .border_color(border)
                                    .child(
                                        TitleBar::new("wc-titlebar-compact")
                                            .compact()
                                            .icon(IconName::Document)
                                            .title("Untitled.txt")
                                            .subtitle("Notepad")
                                            .traffic_light_inset(inset_px)
                                            .drag_region(false)
                                            .show_caption_buttons(true)
                                            .preview_caption_buttons(true)
                                            .maximized(max_sim)
                                            .caption_accessibility_label("Compact TitleBar")
                                            .caption_accessibility_id(
                                                "gallery.window-chrome.compact.caption",
                                            )
                                            .on_caption_action(cx.listener(
                                                |this, action: &CaptionButtonAction, _, cx| {
                                                    this.log(
                                                        format!("Compact TitleBar: {action:?}"),
                                                        cx,
                                                    );
                                                },
                                            ))
                                            .accessibility_label("Compact 32px TitleBar Preview")
                                            .accessibility_id("gallery.window-chrome.compact"),
                                    ),
                            ),
                    ),
            )
            .child(
                Surface::card()
                    .padding(px(16.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(10.0))
                            .child(TextBlock::subtitle("Standalone CaptionButtons & Action Log"))
                            .child(
                                div()
                                    .flex_row_dir(cx)
                                    .items_center()
                                    .gap(px(16.0))
                                    .child(
                                        div()
                                            .rounded(px(4.0))
                                            .overflow_hidden()
                                            .border_1()
                                            .border_color(border)
                                            .child(
                                                CaptionButtons::new("wc-standalone-captions")
                                                    .height(px(36.0))
                                                    .maximized(max_sim)
                                                    .preview_mode(true)
                                                    .accessibility_label("Standalone Caption")
                                                    .accessibility_id(
                                                        "gallery.window-chrome.standalone.caption",
                                                    )
                                                    .on_action(cx.listener(
                                                        |this, action: &CaptionButtonAction, _, cx| {
                                                            this.log(
                                                                format!(
                                                                    "Standalone CaptionButtons: {action:?}"
                                                                ),
                                                                cx,
                                                            );
                                                        },
                                                    )),
                                            ),
                                    )
                                    .child(TextBlock::caption(
                                        "Hover Close to verify Windows 11 #C42B1C red fill + white glyph.",
                                    )),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.0))
                                    .p(px(10.0))
                                    .rounded(px(4.0))
                                    .bg(resolve_color_role(ColorRole::LayerFillDefault, &theme))
                                    .border_1()
                                    .border_color(border)
                                    .children(
                                        self.action_log
                                            .iter()
                                            .cloned()
                                            .map(TextBlock::caption),
                                    ),
                            ),
                    ),
            )
    }
}
