//! Interactive Gallery story showcasing Windows 11 `SettingsCard` and `SettingsExpander`.

use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyView, App, AppContext as _, Context, InteractiveElement, IntoElement,
    ParentElement as _, Render, Role, SharedString, StatefulInteractiveElement, Styled, Toggled,
    Window, div, px,
};
use gpui_winui::{
    ColorRole, ControlColors, IconName, SettingsCard, SettingsExpander, SettingsExpanderItem,
    TextBlock, WinUiTheme, current_winui_theme, resolve_color_role,
};

use crate::{StoryEntry, StoryMeta};

/// Metadata and constructor for the Settings story.
pub const ENTRY: StoryEntry = StoryEntry {
    meta: StoryMeta {
        id: "settings",
        title: "Settings",
        category: "Settings",
        icon: IconName::Settings,
        description: "Windows 11 SettingsCard (static, interactive slot, clickable chevron) and SettingsExpander with stacked nested items.",
    },
    build: build_view,
};

fn build_view(_window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| SettingsStory {
        transparency_enabled: true,
        startup_launch: false,
        updates_expanded: true,
        auto_download: true,
        metered_updates: false,
        last_action: SharedString::from("None"),
    })
    .into()
}

/// Interactive Windows 11 Settings page story.
pub struct SettingsStory {
    transparency_enabled: bool,
    startup_launch: bool,
    updates_expanded: bool,
    auto_download: bool,
    metered_updates: bool,
    last_action: SharedString,
}

impl SettingsStory {
    fn toggle_pill(
        id: &'static str,
        a11y_id: &'static str,
        a11y_label: &'static str,
        checked: bool,
        theme: &WinUiTheme,
        on_activate: impl Fn(&mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        let on_activate = Rc::new(on_activate);
        let on_a11y = on_activate.clone();
        let colors = if checked {
            ControlColors::accent(theme, false, false, false)
        } else {
            ControlColors::standard(theme, false, false, false)
        };
        let hover = if checked {
            ControlColors::accent(theme, true, false, false)
        } else {
            ControlColors::standard(theme, true, false, false)
        };
        div()
            .id(id)
            .role(Role::Switch)
            .aria_label(a11y_label)
            .accessibility_id(a11y_id)
            .aria_toggled(if checked {
                Toggled::True
            } else {
                Toggled::False
            })
            .focusable()
            .cursor_pointer()
            .h(px(theme.layout.metrics().control_height))
            .min_w(px(58.0))
            .px(px(12.0))
            .rounded(px(4.0))
            .bg(colors.background)
            .text_color(colors.foreground)
            .border_1()
            .border_color(colors.border.top)
            .hover(move |s| s.bg(hover.background))
            .flex()
            .items_center()
            .justify_center()
            .on_click(move |_, window, cx| {
                on_activate(window, cx);
                window.refresh();
            })
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                on_a11y(window, cx);
                window.refresh();
            })
            .child(if checked { "On" } else { "Off" })
    }
}

impl Render for SettingsStory {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let subtle_bg = resolve_color_role(ColorRole::SubtleFillSecondary, &theme);

        let e_trans = cx.entity().downgrade();
        let e_startup = cx.entity().downgrade();
        let e_auto = cx.entity().downgrade();
        let e_metered = cx.entity().downgrade();

        let left_col = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(TextBlock::body_strong("Personalization & Behavior"))
            .child(
                SettingsCard::new("settings-card-static", "About GPUI WinUI")
                    .description("Fluent Design System component library version and metadata.")
                    .header_icon(IconName::Info)
                    .accessibility_label("About GPUI WinUI Info Card")
                    .accessibility_id("gallery.settings.about")
                    .content(TextBlock::caption("v0.1.0 · WinUI 3")),
            )
            .child(
                SettingsCard::new("settings-card-transparency", "Transparency effects")
                    .description("Windows and surfaces appear translucent using Mica and Acrylic.")
                    .header_icon(IconName::Sparkle)
                    .accessibility_label("Transparency effects SettingsCard")
                    .accessibility_id("gallery.settings.transparency.card")
                    .content(Self::toggle_pill(
                        "settings-toggle-transparency",
                        "gallery.settings.transparency.toggle",
                        "Toggle Transparency Effects",
                        self.transparency_enabled,
                        &theme,
                        move |_, cx| {
                            let _ = e_trans.update(cx, |this, cx| {
                                this.transparency_enabled = !this.transparency_enabled;
                                this.last_action = SharedString::from(format!(
                                    "Transparency {}",
                                    if this.transparency_enabled {
                                        "On"
                                    } else {
                                        "Off"
                                    }
                                ));
                                cx.notify();
                            });
                        },
                    )),
            )
            .child(
                SettingsCard::new("settings-card-startup", "Launch at sign-in")
                    .description("Automatically open the application when Windows starts.")
                    .header_icon(IconName::Clock)
                    .accessibility_label("Launch at sign-in SettingsCard")
                    .accessibility_id("gallery.settings.startup.card")
                    .content(Self::toggle_pill(
                        "settings-toggle-startup",
                        "gallery.settings.startup.toggle",
                        "Toggle Launch at Sign-in",
                        self.startup_launch,
                        &theme,
                        move |_, cx| {
                            let _ = e_startup.update(cx, |this, cx| {
                                this.startup_launch = !this.startup_launch;
                                this.last_action = SharedString::from(format!(
                                    "Startup {}",
                                    if this.startup_launch { "On" } else { "Off" }
                                ));
                                cx.notify();
                            });
                        },
                    )),
            )
            .child(TextBlock::body_strong("Navigation & Actions"))
            .child(
                SettingsCard::new("settings-card-accounts", "Accounts & sync")
                    .description("Manage connected sign-in profiles and workspace preferences.")
                    .header_icon(IconName::Person)
                    .accessibility_label("Open Accounts and Sync Settings")
                    .accessibility_id("gallery.settings.accounts")
                    .content(TextBlock::caption("2 profiles"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.last_action = SharedString::from("Opened Accounts & sync");
                        cx.notify();
                    })),
            )
            .child(
                SettingsCard::new("settings-card-docs", "WinUI 3 design guidelines")
                    .description("Reference official Fluent Design System tokens and guidance.")
                    .header_icon(IconName::Globe)
                    .action_icon(IconName::OpenInNew)
                    .accessibility_label("Open WinUI 3 Design Guidelines")
                    .accessibility_id("gallery.settings.docs")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.last_action = SharedString::from("Opened WinUI 3 docs");
                        cx.notify();
                    })),
            )
            .child(
                SettingsCard::new("settings-card-disabled", "Enterprise policy lock")
                    .description("Managed by your organization administrator.")
                    .header_icon(IconName::Lock)
                    .clickable(true)
                    .disabled(true)
                    .accessibility_label("Enterprise Policy Lock Disabled")
                    .accessibility_id("gallery.settings.policy"),
            );

        let right_col = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(TextBlock::body_strong("Updates & Diagnostics"))
            .child(
                SettingsExpander::new("settings-expander-updates", "App updates")
                    .description("Configure background downloads, metered limits, and diagnostics.")
                    .header_icon(IconName::Download)
                    .expanded(self.updates_expanded)
                    .accessibility_label("Expand App Updates Settings")
                    .accessibility_id("gallery.settings.updates.expander")
                    .on_expanded_change(cx.listener(|this, expanded: &bool, _, cx| {
                        this.updates_expanded = *expanded;
                        this.last_action = SharedString::from(if *expanded {
                            "Expanded App updates"
                        } else {
                            "Collapsed App updates"
                        });
                        cx.notify();
                    }))
                    .header_content(TextBlock::caption("Up to date"))
                    .items([
                        SettingsExpanderItem::new(
                            "settings-exp-auto",
                            "Download updates automatically",
                        )
                        .description("Fetch verified releases in the background when idle.")
                        .icon(IconName::Sync)
                        .accessibility_label("Download updates automatically row")
                        .accessibility_id("gallery.settings.updates.auto.row")
                        .content(Self::toggle_pill(
                            "settings-toggle-auto-dl",
                            "gallery.settings.updates.auto.toggle",
                            "Toggle Automatic Update Downloads",
                            self.auto_download,
                            &theme,
                            move |_, cx| {
                                let _ = e_auto.update(cx, |this, cx| {
                                    this.auto_download = !this.auto_download;
                                    this.last_action = SharedString::from(format!(
                                        "Auto download {}",
                                        if this.auto_download { "On" } else { "Off" }
                                    ));
                                    cx.notify();
                                });
                            },
                        )),
                        SettingsExpanderItem::new(
                            "settings-exp-metered",
                            "Download over metered connections",
                        )
                        .description("Additional carrier data charges may apply.")
                        .accessibility_label("Download over metered connections row")
                        .accessibility_id("gallery.settings.updates.metered.row")
                        .content(Self::toggle_pill(
                            "settings-toggle-metered",
                            "gallery.settings.updates.metered.toggle",
                            "Toggle Metered Connection Downloads",
                            self.metered_updates,
                            &theme,
                            move |_, cx| {
                                let _ = e_metered.update(cx, |this, cx| {
                                    this.metered_updates = !this.metered_updates;
                                    this.last_action = SharedString::from(format!(
                                        "Metered updates {}",
                                        if this.metered_updates { "On" } else { "Off" }
                                    ));
                                    cx.notify();
                                });
                            },
                        )),
                        SettingsExpanderItem::new("settings-exp-history", "View update history")
                            .description("Inspect installed package revisions and release notes.")
                            .icon(IconName::Document)
                            .accessibility_label("Open Update History")
                            .accessibility_id("gallery.settings.updates.history")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.last_action = SharedString::from("Opened Update history");
                                cx.notify();
                            })),
                    ]),
            );

        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .w_full()
            // Live state readout
            .child(
                div()
                    .id("settings-status-banner")
                    .role(Role::Status)
                    .aria_label(format!(
                        "Settings state: transparency={}, startup={}, updates_expanded={}, last={}",
                        self.transparency_enabled,
                        self.startup_launch,
                        self.updates_expanded,
                        self.last_action
                    ))
                    .accessibility_id("gallery.settings.status")
                    .px(px(12.0))
                    .py(px(8.0))
                    .rounded(px(4.0))
                    .bg(subtle_bg)
                    .child(TextBlock::caption(format!(
                        "Transparency: {} · Startup: {} · Expander: {} · Last action: {}",
                        if self.transparency_enabled {
                            "On"
                        } else {
                            "Off"
                        },
                        if self.startup_launch { "On" } else { "Off" },
                        if self.updates_expanded {
                            "Expanded"
                        } else {
                            "Collapsed"
                        },
                        self.last_action
                    ))),
            )
            // Two-column layout so nested SettingsExpander controls stay cleanly visible without clipping
            .child(
                div()
                    .w_full()
                    .flex()
                    .gap(px(12.0))
                    .items_start()
                    .child(left_col)
                    .child(right_col),
            )
    }
}
