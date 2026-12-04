//! Interactive showcase of WinUI 3 Dialogs & Flyouts wrapped in [`ControlExample`] cards:
//! `ContentDialog` (with animated Smoke scrim), `Flyout`, `MenuFlyout`, and `TeachingTip`.

use gpui::{
    AnyView, App, AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Window, px,
};
use gpui_winui::{
    Border, Button, ColorRole, ContentDialog, ContentDialogButton, CornerRadiusRole, Flyout,
    FlyoutPlacement, Icon, IconName, MenuFlyout, MenuFlyoutItem, MenuFlyoutSubItem,
    RadioMenuFlyoutItem, StackPanel, TeachingTip, TeachingTipPlacement, TextBlock,
    ToggleMenuFlyoutItem, WrapPanel,
};

use crate::{
    ControlExample, StoryEntry, StoryMeta,
    stories::helpers::{
        option_checkbox, option_choice_button, option_choice_group, story_examples,
    },
};

/// Metadata and constructor for the Overlays story.
pub const ENTRY: StoryEntry = StoryEntry {
    meta: StoryMeta {
        id: "overlays",
        title: "Dialogs & Flyouts",
        category: "Overlays",
        icon: IconName::Chat,
        description: "WinUI 3 ContentDialog modal with animated Smoke scrim, Acrylic Flyout, cascading MenuFlyout, and targeted/floating TeachingTip.",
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
    cx.new(|_| OverlaysStory {
        focus_control,
        ..OverlaysStory::default()
    })
    .into()
}

/// Interactive Overlays showcase page.
pub struct OverlaysStory {
    focus_control: Option<&'static str>,
    dialog_open: bool,
    dialog_default_btn: ContentDialogButton,
    dialog_result: SharedString,
    flyout_open: bool,
    flyout_placement: FlyoutPlacement,
    flyout_light_dismiss: bool,
    flyout_result: SharedString,
    menu_open: bool,
    menu_last_command: SharedString,
    word_wrap: bool,
    sort_by: SharedString,
    targeted_tip_open: bool,
    floating_tip_open: bool,
    tip_light_dismiss: bool,
    tip_placement: TeachingTipPlacement,
    tip_result: SharedString,
}

impl Default for OverlaysStory {
    fn default() -> Self {
        Self {
            focus_control: None,
            dialog_open: false,
            dialog_default_btn: ContentDialogButton::Primary,
            dialog_result: SharedString::from("None"),
            flyout_open: false,
            flyout_placement: FlyoutPlacement::BottomStart,
            flyout_light_dismiss: true,
            flyout_result: SharedString::from("No flyout action yet"),
            menu_open: false,
            menu_last_command: SharedString::from("None"),
            word_wrap: true,
            sort_by: SharedString::from("Name"),
            targeted_tip_open: false,
            floating_tip_open: false,
            tip_light_dismiss: true,
            tip_placement: TeachingTipPlacement::Bottom,
            tip_result: SharedString::from("No tip interaction yet"),
        }
    }
}

impl Render for OverlaysStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity().clone();

        // 1. ContentDialog
        let dialog_example = ControlExample::new("ex-content-dialog", "ContentDialog (Animated Smoke Scrim)")
            .description("Modal dialog with 250ms 1.05→1.0 scale entrance, SmokeFillDefault scrim fade, Enter/Escape handling, and Primary/Secondary/Close buttons.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/dialogs-and-flyouts/dialogs")
            .source_code(
                "ContentDialog::new(\"save-dialog\")\n\
                 \x20   .open(is_open)\n\
                 \x20   .title(\"Save your work?\")\n\
                 \x20   .primary_button_text(\"Save\")\n\
                 \x20   .secondary_button_text(\"Don't Save\")\n\
                 \x20   .close_button_text(\"Cancel\")\n\
                 \x20   .default_button(ContentDialogButton::Primary);",
            )
            .preview(
                StackPanel::vertical()
                    .items_start()
                    .spacing(px(10.0))
                    .child(
                        Button::new("overlays-open-dialog")
                            .accent()
                            .label("Show ContentDialog")
                            .leading_icon(IconName::Window)
                            .accessibility_label("Open Content Dialog")
                            .accessibility_id("gallery.overlays.dialog.open")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.dialog_open = true;
                                cx.notify();
                            })),
                    )
                    .child(TextBlock::caption(format!(
                        "Last result: {} · Default button: {:?}",
                        self.dialog_result, self.dialog_default_btn
                    )))
                    .child(
                        ContentDialog::new("gallery-overlays-dialog")
                            .open(self.dialog_open)
                            .title("Save your work?")
                            .accessibility_label("Save Changes Content Dialog")
                            .accessibility_id("gallery.overlays.dialog")
                            .body(
                                StackPanel::vertical()
                                    .spacing(px(8.0))
                                    .child(
                                        TextBlock::body(
                                            "You have unsaved edits in your WinUI 3 Fluent document. Choose how to proceed before closing.",
                                        )
                                        .wrap(true),
                                    )
                                    .child(
                                        TextBlock::caption(
                                            "Press Enter to invoke the Accent default button or Escape to dismiss.",
                                        )
                                        .wrap(true),
                                    ),
                            )
                            .primary_button_text("Save Changes")
                            .primary_button_accessibility_id("gallery.overlays.dialog.primary")
                            .secondary_button_text("Discard Draft")
                            .secondary_button_accessibility_id("gallery.overlays.dialog.secondary")
                            .close_button_text("Cancel Dialog")
                            .close_button_accessibility_id("gallery.overlays.dialog.close")
                            .default_button(self.dialog_default_btn)
                            .on_primary({
                                let entity = entity.clone();
                                move |_, cx| {
                                    entity.update(cx, |this, cx| {
                                        this.dialog_result =
                                            SharedString::from("Primary (Save Changes)");
                                        this.dialog_open = false;
                                        cx.notify();
                                    });
                                }
                            })
                            .on_secondary({
                                let entity = entity.clone();
                                move |_, cx| {
                                    entity.update(cx, |this, cx| {
                                        this.dialog_result =
                                            SharedString::from("Secondary (Discard Draft)");
                                        this.dialog_open = false;
                                        cx.notify();
                                    });
                                }
                            })
                            .on_close({
                                let entity = entity.clone();
                                move |_, cx| {
                                    entity.update(cx, |this, cx| {
                                        this.dialog_result =
                                            SharedString::from("Close (Cancel Dialog)");
                                        this.dialog_open = false;
                                        cx.notify();
                                    });
                                }
                            })
                            .on_open_change({
                                let entity = entity.clone();
                                move |open, _, cx| {
                                    entity.update(cx, |this, cx| {
                                        this.dialog_open = open;
                                        cx.notify();
                                    });
                                }
                            }),
                    ),
            )
            .option(option_choice_group(
                "DefaultButton",
                [
                    ("Primary", ContentDialogButton::Primary, "primary"),
                    ("Secondary", ContentDialogButton::Secondary, "secondary"),
                    ("Close", ContentDialogButton::Close, "close"),
                    ("None", ContentDialogButton::None, "none"),
                ]
                .into_iter()
                .map(|(label, btn, slug)| {
                    let entity = entity.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-dialog-def-{slug}")),
                        format!("gallery.overlays.opt.dialog-def-{slug}"),
                        label,
                        self.dialog_default_btn == btn,
                        move |_, cx| {
                            entity.update(cx, |this, cx| {
                                this.dialog_default_btn = btn;
                                cx.notify();
                            });
                        },
                    )
                }),
            ));

        // 2. Flyout
        let flyout_example = ControlExample::new("ex-flyout", "Flyout")
            .description("Light-dismiss Acrylic transient popup anchored to a trigger with PopupThemeTransition.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/dialogs-and-flyouts/flyouts")
            .source_code(
                "Flyout::new(\"confirm-flyout\")\n\
                 \x20   .placement(FlyoutPlacement::BottomStart)\n\
                 \x20   .trigger(Button::new(\"empty\").label(\"Empty Cart\"))\n\
                 \x20   .content(|_, _, _| TextBlock::body(\"Clear all items?\"));",
            )
            .preview(
                StackPanel::vertical()
                    .items_start()
                    .spacing(px(10.0))
                    .child(
                        Flyout::new("gallery-overlays-flyout")
                            .open(self.flyout_open)
                            .placement(self.flyout_placement)
                            .light_dismiss(self.flyout_light_dismiss)
                            .min_width(px(260.0))
                            .accessibility_label("Confirmation Flyout Panel")
                            .accessibility_id("gallery.overlays.flyout.panel")
                            .on_open_change({
                                let entity = entity.clone();
                                move |open, _, cx| {
                                    entity.update(cx, |this, cx| {
                                        this.flyout_open = open;
                                        cx.notify();
                                    });
                                }
                            })
                            .trigger(
                                Button::new("overlays-flyout-trigger")
                                    .label("Empty Cart Flyout")
                                    .accessibility_label("Open Confirmation Flyout")
                                    .accessibility_id("gallery.overlays.flyout.trigger"),
                            )
                            .content({
                                let entity = entity.clone();
                                move |_, _, pop_cx| {
                                    let pop_entity = pop_cx.entity().downgrade();
                                    let story_entity = entity.clone();
                                    StackPanel::vertical()
                                        .items_start()
                                        .spacing(px(10.0))
                                        .child(TextBlock::body_strong("Clear all items in your cart?"))
                                        .child(
                                            TextBlock::caption(
                                                "This Acrylic flyout closes on Escape or outside click when light-dismiss is enabled.",
                                            )
                                            .wrap(true),
                                        )
                                        .child(
                                            Button::new("overlays-flyout-confirm")
                                                .accent()
                                                .label("Yes, empty my cart")
                                                .accessibility_label("Confirm Clear Cart")
                                                .accessibility_id("gallery.overlays.flyout.confirm")
                                                .on_click(move |_, window, cx| {
                                                    story_entity.update(cx, |this, cx| {
                                                        this.flyout_result = SharedString::from(
                                                            "Confirmed: Cart emptied",
                                                        );
                                                        this.flyout_open = false;
                                                        cx.notify();
                                                    });
                                                    let _ = pop_entity
                                                        .update(cx, |s, cx| s.dismiss(window, cx));
                                                }),
                                        )
                                }
                            }),
                    )
                    .child(TextBlock::caption(format!("Flyout status: {}", self.flyout_result))),
            )
            .option(option_choice_group(
                "Placement",
                [
                    ("Top", FlyoutPlacement::Top, "top"),
                    ("BottomStart", FlyoutPlacement::BottomStart, "bottom"),
                    ("Start", FlyoutPlacement::Start, "start"),
                    ("End", FlyoutPlacement::End, "end"),
                ]
                .into_iter()
                .map(|(label, placement, slug)| {
                    let entity = entity.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-flyout-place-{slug}")),
                        format!("gallery.overlays.opt.flyout-{slug}"),
                        label,
                        self.flyout_placement == placement,
                        move |_, cx| {
                            entity.update(cx, |this, cx| {
                                this.flyout_placement = placement;
                                cx.notify();
                            });
                        },
                    )
                }),
            ))
            .option(option_checkbox(
                "opt-flyout-ld",
                "gallery.overlays.opt.flyout-ld",
                "Light dismiss",
                self.flyout_light_dismiss,
                {
                    let entity = entity.clone();
                    move |checked, _, cx| {
                        entity.update(cx, |this, cx| {
                            this.flyout_light_dismiss = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        // 3. MenuFlyout
        let menu_example = ControlExample::new("ex-menu-flyout", "MenuFlyout")
            .description("Contextual command menu with icons, keyboard accelerators, toggle items, radio groups, and cascading submenus.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/menus")
            .source_code(
                "MenuFlyout::new(\"doc-menu\")\n\
                 \x20   .trigger(Button::new(\"btn\").label(\"Options\"))\n\
                 \x20   .item(MenuFlyoutItem::new(\"save\", \"Save\").accelerator(\"Ctrl+S\"))\n\
                 \x20   .toggle_item(ToggleMenuFlyoutItem::new(\"wrap\", \"Word Wrap\", true))\n\
                 \x20   .sub_item(MenuFlyoutSubItem::new(\"export\", \"Export\"));",
            )
            .preview(
                StackPanel::vertical()
                    .items_start()
                    .spacing(px(10.0))
                    .child(
                        MenuFlyout::new("gallery-overlays-menu")
                            .open(self.menu_open)
                            .placement(FlyoutPlacement::BottomStart)
                            .accessibility_label("Document Command Menu")
                            .accessibility_id("gallery.overlays.menu.panel")
                            .on_open_change({
                                let entity = entity.clone();
                                move |open, _, cx| {
                                    entity.update(cx, |this, cx| {
                                        this.menu_open = open;
                                        cx.notify();
                                    });
                                }
                            })
                            .trigger(
                                Button::new("overlays-menu-trigger")
                                    .label("Open MenuFlyout")
                                    .trailing_icon(IconName::ChevronDown)
                                    .accessibility_label("Open Command Menu Flyout")
                                    .accessibility_id("gallery.overlays.menu.trigger"),
                            )
                            .item(
                                MenuFlyoutItem::new("menu-save", "Save Document")
                                    .icon(IconName::Save)
                                    .accelerator("Ctrl+S")
                                    .accessibility_id("gallery.overlays.menu.save")
                                    .on_click({
                                        let entity = entity.clone();
                                        move |_, cx| {
                                            entity.update(cx, |this, cx| {
                                                this.menu_last_command =
                                                    SharedString::from("Save Document");
                                                cx.notify();
                                            });
                                        }
                                    }),
                            )
                            .item(
                                MenuFlyoutItem::new("menu-duplicate", "Duplicate")
                                    .icon(IconName::Copy)
                                    .accelerator("Ctrl+D")
                                    .accessibility_id("gallery.overlays.menu.duplicate")
                                    .on_click({
                                        let entity = entity.clone();
                                        move |_, cx| {
                                            entity.update(cx, |this, cx| {
                                                this.menu_last_command =
                                                    SharedString::from("Duplicate");
                                                cx.notify();
                                            });
                                        }
                                    }),
                            )
                            .separator()
                            .toggle_item(
                                ToggleMenuFlyoutItem::new(
                                    "menu-word-wrap",
                                    "Word Wrap",
                                    self.word_wrap,
                                )
                                .accelerator("Alt+Z")
                                .accessibility_id("gallery.overlays.menu.word-wrap")
                                .on_change({
                                    let entity = entity.clone();
                                    move |checked, _, cx| {
                                        entity.update(cx, |this, cx| {
                                            this.word_wrap = checked;
                                            this.menu_last_command = SharedString::from(format!(
                                                "Word Wrap = {checked}"
                                            ));
                                            cx.notify();
                                        });
                                    }
                                }),
                            )
                            .separator()
                            .radio_item(
                                RadioMenuFlyoutItem::new(
                                    "menu-sort-name",
                                    "Sort by Name",
                                    "sort",
                                    self.sort_by == "Name",
                                )
                                .accessibility_id("gallery.overlays.menu.sort-name")
                                .on_select({
                                    let entity = entity.clone();
                                    move |_, cx| {
                                        entity.update(cx, |this, cx| {
                                            this.sort_by = SharedString::from("Name");
                                            this.menu_last_command =
                                                SharedString::from("Sort: Name");
                                            cx.notify();
                                        });
                                    }
                                }),
                            )
                            .radio_item(
                                RadioMenuFlyoutItem::new(
                                    "menu-sort-date",
                                    "Sort by Date",
                                    "sort",
                                    self.sort_by == "Date",
                                )
                                .accessibility_id("gallery.overlays.menu.sort-date")
                                .on_select({
                                    let entity = entity.clone();
                                    move |_, cx| {
                                        entity.update(cx, |this, cx| {
                                            this.sort_by = SharedString::from("Date");
                                            this.menu_last_command =
                                                SharedString::from("Sort: Date");
                                            cx.notify();
                                        });
                                    }
                                }),
                            )
                            .sub_item(
                                MenuFlyoutSubItem::new("menu-export", "Export As")
                                    .icon(IconName::Share)
                                    .accessibility_id("gallery.overlays.menu.export")
                                    .item(
                                        MenuFlyoutItem::new("menu-export-pdf", "PDF Document")
                                            .icon(IconName::Document)
                                            .accessibility_id("gallery.overlays.menu.export-pdf")
                                            .on_click({
                                                let entity = entity.clone();
                                                move |_, cx| {
                                                    entity.update(cx, |this, cx| {
                                                        this.menu_last_command =
                                                            SharedString::from("Export PDF");
                                                        cx.notify();
                                                    });
                                                }
                                            }),
                                    )
                                    .item(
                                        MenuFlyoutItem::new("menu-export-png", "PNG Image")
                                            .icon(IconName::Image)
                                            .accessibility_id("gallery.overlays.menu.export-png")
                                            .on_click({
                                                let entity = entity.clone();
                                                move |_, cx| {
                                                    entity.update(cx, |this, cx| {
                                                        this.menu_last_command =
                                                            SharedString::from("Export PNG");
                                                        cx.notify();
                                                    });
                                                }
                                            }),
                                    ),
                            ),
                    )
                    .child(TextBlock::caption(format!(
                        "Last command: {} · WordWrap: {} · Sort: {}",
                        self.menu_last_command, self.word_wrap, self.sort_by
                    ))),
            )
            .option(option_checkbox(
                "opt-menu-wrap",
                "gallery.overlays.opt.menu-wrap",
                "Word Wrap checked",
                self.word_wrap,
                {
                    let entity = entity.clone();
                    move |checked, _, cx| {
                        entity.update(cx, |this, cx| {
                            this.word_wrap = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        // 4. TeachingTip
        let teaching_tip_example = ControlExample::new("ex-teaching-tip", "TeachingTip (Targeted & Non-Targeted)")
            .description("Contextual onboarding callout with directional tail, hero banner, primary/close actions, and light-dismiss mode.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/dialogs-and-flyouts/teaching-tip")
            .source_code(
                "TeachingTip::new(\"theme-tip\")\n\
                 \x20   .open(is_open)\n\
                 \x20   .title(\"Change Theme\")\n\
                 \x20   .subtitle(\"Switch Light, Dark, and High Contrast live.\")\n\
                 \x20   .target(Button::new(\"anchor\").label(\"Show Targeted Tip\"));",
            )
            .preview(
                StackPanel::vertical()
                    .spacing(px(12.0))
                    .child(
                        WrapPanel::new()
                            .horizontal_spacing(px(12.0))
                            .vertical_spacing(px(10.0))
                            .child(
                                TeachingTip::new("gallery-overlays-targeted-tip")
                                    .open(self.targeted_tip_open)
                                    .placement(self.tip_placement)
                                    .is_light_dismiss_enabled(self.tip_light_dismiss)
                                    .icon(IconName::Sparkle)
                                    .title("Instant Theme Switching")
                                    .subtitle(
                                        "Every ControlExample card includes a per-card Light/Dark ThemeScope toggle.",
                                    )
                                    .hero_content(
                                        Border::new()
                                            .background(ColorRole::AccentFillDefault)
                                            .corner_radius(CornerRadiusRole::None)
                                            .padding(px(12.0))
                                            .child(
                                                StackPanel::horizontal()
                                                    .spacing(px(8.0))
                                                    .child(
                                                        Icon::new(IconName::Sparkle)
                                                            .size(px(18.0))
                                                            .color_spec(
                                                                ColorRole::TextOnAccentFillPrimary,
                                                            ),
                                                    )
                                                    .child(
                                                        TextBlock::body_strong("Fluent Tip")
                                                            .color(
                                                                ColorRole::TextOnAccentFillPrimary,
                                                            ),
                                                    ),
                                            ),
                                    )
                                    .action_button("Got it", {
                                        let entity = entity.clone();
                                        move |_, cx| {
                                            entity.update(cx, |this, cx| {
                                                this.tip_result =
                                                    SharedString::from("Targeted tip confirmed");
                                                this.targeted_tip_open = false;
                                                cx.notify();
                                            });
                                        }
                                    })
                                    .close_button("Dismiss", {
                                        let entity = entity.clone();
                                        move |_, cx| {
                                            entity.update(cx, |this, cx| {
                                                this.tip_result =
                                                    SharedString::from("Targeted tip dismissed");
                                                this.targeted_tip_open = false;
                                                cx.notify();
                                            });
                                        }
                                    })
                                    .on_open_change({
                                        let entity = entity.clone();
                                        move |open, _, cx| {
                                            entity.update(cx, |this, cx| {
                                                this.targeted_tip_open = open;
                                                cx.notify();
                                            });
                                        }
                                    })
                                    .accessibility_id("gallery.overlays.tip.targeted")
                                    .target(
                                        Button::new("overlays-targeted-tip-btn")
                                            .accent()
                                            .label("Show Targeted TeachingTip")
                                            .accessibility_id("gallery.overlays.tip.targeted.btn")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.targeted_tip_open = !this.targeted_tip_open;
                                                cx.notify();
                                            })),
                                    ),
                            )
                            .child(
                                Button::new("overlays-floating-tip-btn")
                                    .label("Show Non-Targeted Tip")
                                    .accessibility_id("gallery.overlays.tip.floating.btn")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.floating_tip_open = !this.floating_tip_open;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        TeachingTip::new("gallery-overlays-floating-tip")
                            .open(self.floating_tip_open)
                            .is_light_dismiss_enabled(self.tip_light_dismiss)
                            .icon(IconName::Info)
                            .title("Floating Non-Targeted Callout")
                            .subtitle("Appears near the bottom of the viewport with no beak.")
                            .close_button("Close", {
                                let entity = entity.clone();
                                move |_, cx| {
                                    entity.update(cx, |this, cx| {
                                        this.tip_result =
                                            SharedString::from("Floating tip closed");
                                        this.floating_tip_open = false;
                                        cx.notify();
                                    });
                                }
                            })
                            .on_open_change({
                                let entity = entity.clone();
                                move |open, _, cx| {
                                    entity.update(cx, |this, cx| {
                                        this.floating_tip_open = open;
                                        cx.notify();
                                    });
                                }
                            })
                            .accessibility_id("gallery.overlays.tip.floating"),
                    )
                    .child(TextBlock::caption(format!("Tip status: {}", self.tip_result))),
            )
            .option(option_choice_group(
                "Placement",
                [
                    ("Auto", TeachingTipPlacement::Auto, "auto"),
                    ("Top", TeachingTipPlacement::Top, "top"),
                    ("Bottom", TeachingTipPlacement::Bottom, "bottom"),
                ]
                .into_iter()
                .map(|(label, placement, slug)| {
                    let entity = entity.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-tip-place-{slug}")),
                        format!("gallery.overlays.opt.tip-{slug}"),
                        label,
                        self.tip_placement == placement,
                        move |_, cx| {
                            entity.update(cx, |this, cx| {
                                this.tip_placement = placement;
                                cx.notify();
                            });
                        },
                    )
                }),
            ))
            .option(option_checkbox(
                "opt-tip-ld",
                "gallery.overlays.opt.tip-ld",
                "IsLightDismissEnabled",
                self.tip_light_dismiss,
                {
                    let entity = entity.clone();
                    move |checked, _, cx| {
                        entity.update(cx, |this, cx| {
                            this.tip_light_dismiss = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        story_examples(
            self.focus_control,
            vec![
                (&["content-dialog"], dialog_example),
                (&["flyout"], flyout_example),
                (&["menu-flyout"], menu_example),
                (&["teaching-tip"], teaching_tip_example),
            ],
        )
    }
}
