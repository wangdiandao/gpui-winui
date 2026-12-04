//! Interactive Gallery story showcasing Windows 11 `SettingsCard` and `SettingsExpander`
//! (with animated reveal, `items_header`, and `items_footer`) wrapped in [`ControlExample`] cards.

use gpui::{
    AnyView, App, AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString,
    Window, px,
};
use gpui_winui::{
    Button, ColorRole, HyperlinkButton, IconName, SettingsCard, SettingsExpander,
    SettingsExpanderItem, StackPanel, TextBlock, ToggleSwitch,
};

use crate::{
    ControlExample, StoryEntry, StoryMeta,
    stories::helpers::{density_scope, option_checkbox, story_examples},
};

/// Metadata and constructor for the Settings story.
pub const ENTRY: StoryEntry = StoryEntry {
    meta: StoryMeta {
        id: "settings",
        title: "Settings Controls",
        category: "Settings",
        icon: IconName::Settings,
        description: "Windows 11 SettingsCard (static, interactive slot, clickable chevron) and SettingsExpander with animated reveal, items_header, and items_footer.",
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
    cx.new(|_| SettingsStory {
        focus_control,
        transparency_enabled: true,
        startup_launch: false,
        cards_disabled: false,
        cards_compact: false,
        updates_expanded: true,
        auto_download: true,
        metered_updates: false,
        show_header_footer: true,
        expander_disabled: false,
        last_action: SharedString::from("None"),
    })
    .into()
}

/// Interactive Windows 11 Settings controls showcase.
pub struct SettingsStory {
    focus_control: Option<&'static str>,
    transparency_enabled: bool,
    startup_launch: bool,
    cards_disabled: bool,
    cards_compact: bool,
    updates_expanded: bool,
    auto_download: bool,
    metered_updates: bool,
    show_header_footer: bool,
    expander_disabled: bool,
    last_action: SharedString,
}

impl Render for SettingsStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity().clone();

        // 1. SettingsCard
        let settings_card_example = ControlExample::new("ex-settings-card", "SettingsCard")
            .description("Windows 11 Settings row card in static info, trailing control, and clickable navigation variants.")
            .doc_url("https://learn.microsoft.com/en-us/windows/communitytoolkit/controls/settingscontrols")
            .source_code(
                "SettingsCard::new(\"transparency\", \"Transparency effects\")\n\
                 \x20   .header_icon(IconName::Sparkle)\n\
                 \x20   .description(\"Windows and surfaces appear translucent.\")\n\
                 \x20   .content(ToggleSwitch::new(\"ts\").checked(enabled));",
            )
            .preview(density_scope(
                self.cards_compact,
                StackPanel::vertical()
                    .spacing(px(6.0))
                    .child(
                        SettingsCard::new("settings-card-about", "About GPUI WinUI")
                            .description("Fluent Design System component library version and metadata.")
                            .header_icon(IconName::Info)
                            .disabled(self.cards_disabled)
                            .accessibility_id("gallery.settings.about")
                            .content(TextBlock::caption("v0.1.0 · WinUI 3")),
                    )
                    .child(
                        SettingsCard::new("settings-card-transparency", "Transparency effects")
                            .description("Windows and surfaces appear translucent using Mica and Acrylic.")
                            .header_icon(IconName::Sparkle)
                            .disabled(self.cards_disabled)
                            .accessibility_id("gallery.settings.transparency.card")
                            .content(
                                ToggleSwitch::new("settings-toggle-transparency")
                                    .checked(self.transparency_enabled)
                                    .disabled(self.cards_disabled)
                                    .accessibility_label("Toggle Transparency Effects")
                                    .accessibility_id("gallery.settings.transparency.toggle")
                                    .on_change({
                                        let entity = entity.clone();
                                        move |checked, _, _, cx| {
                                            entity.update(cx, |this, cx| {
                                                this.transparency_enabled = checked;
                                                this.last_action = SharedString::from(format!(
                                                    "Transparency: {checked}"
                                                ));
                                                cx.notify();
                                            });
                                        }
                                    }),
                            ),
                    )
                    .child(
                        SettingsCard::new("settings-card-startup", "Launch at sign-in")
                            .description("Start the Gallery workspace automatically when signing in.")
                            .header_icon(IconName::Play)
                            .disabled(self.cards_disabled)
                            .accessibility_id("gallery.settings.startup.card")
                            .content(
                                ToggleSwitch::new("settings-toggle-startup")
                                    .checked(self.startup_launch)
                                    .disabled(self.cards_disabled)
                                    .accessibility_label("Toggle Launch at Sign-in")
                                    .accessibility_id("gallery.settings.startup.toggle")
                                    .on_change({
                                        let entity = entity.clone();
                                        move |checked, _, _, cx| {
                                            entity.update(cx, |this, cx| {
                                                this.startup_launch = checked;
                                                this.last_action = SharedString::from(format!(
                                                    "Launch at sign-in: {checked}"
                                                ));
                                                cx.notify();
                                            });
                                        }
                                    }),
                            ),
                    )
                    .child(
                        SettingsCard::new("settings-card-clickable", "Keyboard shortcuts")
                            .description("Inspect global navigation and accessibility key bindings.")
                            .header_icon(IconName::Keyboard)
                            .disabled(self.cards_disabled)
                            .accessibility_id("gallery.settings.shortcuts.card")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.last_action =
                                    SharedString::from("Opened Keyboard shortcuts card");
                                cx.notify();
                            })),
                    )
                    .child(TextBlock::caption(format!("Last action: {}", self.last_action))),
            ))
            .option(option_checkbox(
                "opt-sc-disabled",
                "gallery.settings.opt.sc-disabled",
                "Disable cards",
                self.cards_disabled,
                {
                    let entity = entity.clone();
                    move |checked, _, cx| {
                        entity.update(cx, |this, cx| {
                            this.cards_disabled = checked;
                            cx.notify();
                        });
                    }
                },
            ))
            .option(option_checkbox(
                "opt-sc-compact",
                "gallery.settings.opt.sc-compact",
                "Compact density",
                self.cards_compact,
                {
                    let entity = entity.clone();
                    move |checked, _, cx| {
                        entity.update(cx, |this, cx| {
                            this.cards_compact = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        // 2. SettingsExpander (animated reveal + items_header + items_footer)
        let mut expander =
            SettingsExpander::new("settings-expander-updates", "Windows Update & Sync")
                .header_icon(IconName::Sync)
                .description(
                    "Manage background downloads, metered network policies, and update history.",
                )
                .expanded(self.updates_expanded)
                .disabled(self.expander_disabled)
                .accessibility_id("gallery.settings.expander.updates")
                .header_content(
                    Button::new("settings-check-now")
                        .accent()
                        .label("Check now")
                        .disabled(self.expander_disabled)
                        .accessibility_id("gallery.settings.expander.check-now")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.last_action = SharedString::from("Checked for updates");
                            cx.notify();
                        })),
                )
                .on_expanded_change(cx.listener(|this, expanded: &bool, _, cx| {
                    this.updates_expanded = *expanded;
                    cx.notify();
                }))
                .item(
                    SettingsExpanderItem::new(
                        "settings-exp-auto",
                        "Download updates automatically",
                    )
                    .description("Download Fluent token and runtime patches in the background.")
                    .icon(IconName::Download)
                    .content(
                        ToggleSwitch::new("settings-exp-auto-toggle")
                            .checked(self.auto_download)
                            .disabled(self.expander_disabled)
                            .accessibility_label("Auto Download Updates")
                            .on_change({
                                let entity = entity.clone();
                                move |checked, _, _, cx| {
                                    entity.update(cx, |this, cx| {
                                        this.auto_download = checked;
                                        this.last_action =
                                            SharedString::from(format!("Auto download: {checked}"));
                                        cx.notify();
                                    });
                                }
                            }),
                    ),
                )
                .item(
                    SettingsExpanderItem::new(
                        "settings-exp-metered",
                        "Download over metered connections",
                    )
                    .description("Allow updates even when on cellular or tethered Wi-Fi.")
                    .icon(IconName::Wifi)
                    .content(
                        ToggleSwitch::new("settings-exp-metered-toggle")
                            .checked(self.metered_updates)
                            .disabled(self.expander_disabled)
                            .accessibility_label("Metered Updates")
                            .on_change({
                                let entity = entity.clone();
                                move |checked, _, _, cx| {
                                    entity.update(cx, |this, cx| {
                                        this.metered_updates = checked;
                                        this.last_action = SharedString::from(format!(
                                            "Metered updates: {checked}"
                                        ));
                                        cx.notify();
                                    });
                                }
                            }),
                    ),
                )
                .item(
                    SettingsExpanderItem::new("settings-exp-history", "Update history")
                        .description("Inspect installed releases and rollback checkpoints.")
                        .icon(IconName::History)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.last_action = SharedString::from("Opened Update history");
                            cx.notify();
                        })),
                );

        if self.show_header_footer {
            expander = expander
                .items_header(
                    TextBlock::caption("Update policy options (ItemsHeader slot)")
                        .color(ColorRole::TextFillSecondary),
                )
                .items_footer(
                    HyperlinkButton::new("settings-exp-footer-link", "Learn about update rings")
                        .href("https://learn.microsoft.com/en-us/windows/communitytoolkit/controls/settingscontrols")
                        .trailing_icon(IconName::OpenInNew),
                );
        }

        let settings_expander_example = ControlExample::new(
            "ex-settings-expander",
            "SettingsExpander (Animated Reveal, ItemsHeader & ItemsFooter)",
        )
        .description("Expandable Windows 11 Settings group with rotating chevron, clip-height reveal, and optional ItemsHeader / ItemsFooter slots.")
        .doc_url("https://learn.microsoft.com/en-us/windows/communitytoolkit/controls/settingscontrols")
        .source_code(
            "SettingsExpander::new(\"updates\", \"Windows Update\")\n\
             \x20   .header_icon(IconName::Sync)\n\
             \x20   .items_header(TextBlock::caption(\"Policy\"))\n\
             \x20   .item(SettingsExpanderItem::new(\"auto\", \"Auto download\"))\n\
             \x20   .items_footer(HyperlinkButton::new(\"learn\", \"Learn more\"));",
        )
        .preview(expander)
        .option(option_checkbox(
            "opt-se-expanded",
            "gallery.settings.opt.se-expanded",
            "IsExpanded",
            self.updates_expanded,
            {
                let entity = entity.clone();
                move |checked, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.updates_expanded = checked;
                        cx.notify();
                    });
                }
            },
        ))
        .option(option_checkbox(
            "opt-se-hf",
            "gallery.settings.opt.se-hf",
            "Show ItemsHeader / ItemsFooter",
            self.show_header_footer,
            {
                let entity = entity.clone();
                move |checked, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.show_header_footer = checked;
                        cx.notify();
                    });
                }
            },
        ))
        .option(option_checkbox(
            "opt-se-disabled",
            "gallery.settings.opt.se-disabled",
            "Disable expander",
            self.expander_disabled,
            {
                let entity = entity.clone();
                move |checked, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.expander_disabled = checked;
                        cx.notify();
                    });
                }
            },
        ));

        story_examples(
            self.focus_control,
            vec![
                (&["settings-card"], settings_card_example),
                (&["settings-expander"], settings_expander_example),
            ],
        )
    }
}
