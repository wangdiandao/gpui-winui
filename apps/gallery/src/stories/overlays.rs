//! Overlays story showcasing WinUI 3 `ContentDialog`, `Flyout`, `MenuFlyout`, and `TeachingTip`.
//!
//! Every interactive control carries both a unique accessible label and a unique Windows UIA
//! `AutomationId` (`gallery.overlays.<control>`) so `agent-desktop` never hits `AMBIGUOUS_TARGET`.

use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyView, App, AppContext as _, ClickEvent, Context, InteractiveElement as _,
    IntoElement, KeyboardClickEvent, ParentElement as _, Render, Role, SharedString,
    StatefulInteractiveElement as _, Styled, Window, div, px,
};
use gpui_base::{Button as BaseButton, LogicalStyledExt as _};
use gpui_winui::{
    ColorRole, ContentDialog, ContentDialogButton, ControlColors, ElevationLevel, Flyout,
    FlyoutPlacement, Icon, IconName, MenuFlyout, MenuFlyoutItem, MenuFlyoutSubItem,
    RadioMenuFlyoutItem, Surface, TeachingTip, TeachingTipPlacement, TextBlock,
    ToggleMenuFlyoutItem, WinUiTheme, current_winui_theme, resolve_color_role,
};

use crate::{StoryEntry, StoryMeta};

/// Metadata and constructor for the Overlays story.
pub const ENTRY: StoryEntry = StoryEntry {
    meta: StoryMeta {
        id: "overlays",
        title: "Dialogs & Flyouts",
        category: "Overlays",
        icon: IconName::OpenInNew,
        description: "WinUI 3 ContentDialog modal over Smoke scrim, Acrylic Flyout, cascading MenuFlyout with toggle/radio/accelerator items, and targeted/floating TeachingTip.",
    },
    build: build_view,
};

fn build_view(_window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| OverlaysStory::default()).into()
}

/// Interactive Overlays showcase page.
pub struct OverlaysStory {
    dialog_open: bool,
    dialog_result: SharedString,
    flyout_open: bool,
    flyout_result: SharedString,
    menu_open: bool,
    menu_last_command: SharedString,
    word_wrap: bool,
    sort_by: SharedString,
    targeted_tip_open: bool,
    floating_tip_open: bool,
    tip_result: SharedString,
}

impl Default for OverlaysStory {
    fn default() -> Self {
        Self {
            dialog_open: false,
            dialog_result: SharedString::from("None"),
            flyout_open: false,
            flyout_result: SharedString::from("No flyout action yet"),
            menu_open: false,
            menu_last_command: SharedString::from("None"),
            word_wrap: true,
            sort_by: SharedString::from("Name"),
            targeted_tip_open: false,
            floating_tip_open: false,
            tip_result: SharedString::from("No tip interaction yet"),
        }
    }
}

type StoryClickHandler = Rc<dyn Fn(&gpui::ClickEvent, &mut Window, &mut App)>;

fn story_button(
    id: &'static str,
    a11y_id: &'static str,
    a11y_label: &'static str,
    visible_text: &'static str,
    accent: bool,
    theme: &WinUiTheme,
    on_click: Option<StoryClickHandler>,
) -> BaseButton {
    let rest = if accent {
        ControlColors::accent(theme, false, false, false)
    } else {
        ControlColors::standard(theme, false, false, false)
    };
    let hover = if accent {
        ControlColors::accent(theme, true, false, false)
    } else {
        ControlColors::standard(theme, true, false, false)
    };
    let pressed = if accent {
        ControlColors::accent(theme, false, true, false)
    } else {
        ControlColors::standard(theme, false, true, false)
    };
    let height = px(theme.layout.metrics().control_height);

    let mut btn = BaseButton::new(id)
        .accessibility_label(a11y_label)
        .accessibility_id(a11y_id)
        .h(height)
        .px(px(14.0))
        .rounded(px(4.0))
        .bg(rest.background)
        .text_color(rest.foreground)
        .border(rest.border.stroke_width)
        .border_color(rest.border.top)
        .cursor_pointer()
        .hover(move |s| s.bg(hover.background).text_color(hover.foreground))
        .active(move |s| s.bg(pressed.background).text_color(pressed.foreground))
        .child(visible_text);

    if let Some(cb) = on_click {
        let a11y_cb = cb.clone();
        btn = btn
            .on_click(move |ev, window, cx| cb(ev, window, cx))
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                let ev = ClickEvent::Keyboard(KeyboardClickEvent::default());
                a11y_cb(&ev, window, cx);
                window.refresh();
            });
    }
    btn
}

impl Render for OverlaysStory {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let entity = cx.entity();
        let accent_bg = resolve_color_role(ColorRole::AccentFillDefault, &theme);
        let on_accent = resolve_color_role(ColorRole::TextOnAccentFillPrimary, &theme);

        // 1. ContentDialog section
        let dialog_open_btn = story_button(
            "overlays-open-dialog",
            "gallery.overlays.dialog.open",
            "Open Content Dialog",
            "Open ContentDialog",
            true,
            &theme,
            Some(Rc::new(cx.listener(|this, _, _, cx| {
                this.dialog_open = true;
                cx.notify();
            }))),
        );

        let dialog_entity_primary = entity.clone();
        let dialog_entity_secondary = entity.clone();
        let dialog_entity_close = entity.clone();
        let dialog_entity_change = entity.clone();

        let dialog = ContentDialog::new("gallery-overlays-dialog")
            .open(self.dialog_open)
            .title("Save your work?")
            .accessibility_label("Save Changes Content Dialog")
            .accessibility_id("gallery.overlays.dialog")
            .body(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        TextBlock::body(
                            "You have unsaved edits in your WinUI 3 Fluent document. Choose how to proceed before closing.",
                        )
                        .wrap(true),
                    )
                    .child(
                        TextBlock::caption(
                            "Press Enter to invoke the Accent Primary button or Escape to cancel.",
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
            .default_button(ContentDialogButton::Primary)
            .on_primary(move |_, cx| {
                dialog_entity_primary.update(cx, |this, cx| {
                    this.dialog_result = SharedString::from("Primary (Save Changes)");
                    this.dialog_open = false;
                    cx.notify();
                });
            })
            .on_secondary(move |_, cx| {
                dialog_entity_secondary.update(cx, |this, cx| {
                    this.dialog_result = SharedString::from("Secondary (Discard Draft)");
                    this.dialog_open = false;
                    cx.notify();
                });
            })
            .on_close(move |_, cx| {
                dialog_entity_close.update(cx, |this, cx| {
                    this.dialog_result = SharedString::from("Close (Cancel Dialog)");
                    this.dialog_open = false;
                    cx.notify();
                });
            })
            .on_open_change(move |open, _, cx| {
                dialog_entity_change.update(cx, |this, cx| {
                    this.dialog_open = open;
                    cx.notify();
                });
            });

        // 2. Flyout section
        let flyout_entity_change = entity.clone();
        let flyout_entity_action = entity.clone();
        let flyout_theme = theme.clone();
        let flyout = Flyout::new("gallery-overlays-flyout")
            .open(self.flyout_open)
            .placement(FlyoutPlacement::BottomStart)
            .accessibility_label("Confirmation Flyout Panel")
            .accessibility_id("gallery.overlays.flyout.panel")
            .min_width(px(260.0))
            .on_open_change(move |open, _, cx| {
                flyout_entity_change.update(cx, |this, cx| {
                    this.flyout_open = open;
                    cx.notify();
                });
            })
            .trigger_interactive(story_button(
                "overlays-flyout-trigger",
                "gallery.overlays.flyout.trigger",
                "Open Confirmation Flyout",
                "Empty Cart Flyout",
                false,
                &theme,
                None,
            ))
            .content(move |pop_state, _, pop_cx| {
                let pop_entity = pop_cx.entity().downgrade();
                let story_entity = flyout_entity_action.clone();
                let _ = pop_state;
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(TextBlock::body_strong("Clear all items in your cart?"))
                    .child(
                        TextBlock::caption(
                            "This light-dismiss Acrylic flyout closes on Escape or outside click.",
                        )
                        .wrap(true),
                    )
                    .child(story_button(
                        "overlays-flyout-confirm",
                        "gallery.overlays.flyout.confirm",
                        "Confirm Clear Cart",
                        "Yes, empty my cart",
                        true,
                        &flyout_theme,
                        Some(Rc::new(move |_, window, cx| {
                            story_entity.update(cx, |this, cx| {
                                this.flyout_result = SharedString::from("Confirmed: Cart emptied");
                                this.flyout_open = false;
                                cx.notify();
                            });
                            let _ = pop_entity.update(cx, |s, cx| s.dismiss(window, cx));
                        })),
                    ))
            });

        // 3. MenuFlyout section
        let menu_entity_change = entity.clone();
        let menu_save = entity.clone();
        let menu_dup = entity.clone();
        let menu_wrap = entity.clone();
        let menu_sort_name = entity.clone();
        let menu_sort_date = entity.clone();
        let menu_sort_size = entity.clone();
        let menu_export_pdf = entity.clone();
        let menu_export_png = entity.clone();

        let menu_flyout = MenuFlyout::new("gallery-overlays-menu")
            .open(self.menu_open)
            .placement(FlyoutPlacement::BottomStart)
            .accessibility_label("Document Command Menu")
            .accessibility_id("gallery.overlays.menu.panel")
            .on_open_change(move |open, _, cx| {
                menu_entity_change.update(cx, |this, cx| {
                    this.menu_open = open;
                    cx.notify();
                });
            })
            .trigger_interactive(story_button(
                "overlays-menu-trigger",
                "gallery.overlays.menu.trigger",
                "Open Command Menu Flyout",
                "Open MenuFlyout",
                false,
                &theme,
                None,
            ))
            .item(
                MenuFlyoutItem::new("menu-save", "Save Document")
                    .icon(IconName::Save)
                    .accelerator("Ctrl+S")
                    .accessibility_label("Menu Save Document")
                    .accessibility_id("gallery.overlays.menu.save")
                    .on_click(move |_, cx| {
                        menu_save.update(cx, |this, cx| {
                            this.menu_last_command = SharedString::from("Save Document (Ctrl+S)");
                            cx.notify();
                        });
                    }),
            )
            .item(
                MenuFlyoutItem::new("menu-duplicate", "Duplicate Entry")
                    .icon(IconName::Copy)
                    .accelerator("Ctrl+D")
                    .accessibility_label("Menu Duplicate Entry")
                    .accessibility_id("gallery.overlays.menu.duplicate")
                    .on_click(move |_, cx| {
                        menu_dup.update(cx, |this, cx| {
                            this.menu_last_command = SharedString::from("Duplicate Entry (Ctrl+D)");
                            cx.notify();
                        });
                    }),
            )
            .separator()
            .toggle_item(
                ToggleMenuFlyoutItem::new("menu-word-wrap", "Word Wrap", self.word_wrap)
                    .accelerator("Alt+Z")
                    .accessibility_label("Menu Toggle Word Wrap")
                    .accessibility_id("gallery.overlays.menu.word-wrap")
                    .on_change(move |checked, _, cx| {
                        menu_wrap.update(cx, |this, cx| {
                            this.word_wrap = checked;
                            this.menu_last_command = SharedString::from(format!(
                                "Word Wrap -> {}",
                                if checked { "On" } else { "Off" }
                            ));
                            cx.notify();
                        });
                    }),
            )
            .separator()
            .radio_item(
                RadioMenuFlyoutItem::new(
                    "menu-sort-name",
                    "Sort by Name",
                    "sort",
                    self.sort_by.as_ref() == "Name",
                )
                .accessibility_label("Menu Sort by Name")
                .accessibility_id("gallery.overlays.menu.sort-name")
                .on_select(move |_, cx| {
                    menu_sort_name.update(cx, |this, cx| {
                        this.sort_by = SharedString::from("Name");
                        this.menu_last_command = SharedString::from("Sort by Name");
                        cx.notify();
                    });
                }),
            )
            .radio_item(
                RadioMenuFlyoutItem::new(
                    "menu-sort-date",
                    "Sort by Date",
                    "sort",
                    self.sort_by.as_ref() == "Date",
                )
                .accessibility_label("Menu Sort by Date")
                .accessibility_id("gallery.overlays.menu.sort-date")
                .on_select(move |_, cx| {
                    menu_sort_date.update(cx, |this, cx| {
                        this.sort_by = SharedString::from("Date");
                        this.menu_last_command = SharedString::from("Sort by Date");
                        cx.notify();
                    });
                }),
            )
            .radio_item(
                RadioMenuFlyoutItem::new(
                    "menu-sort-size",
                    "Sort by Size",
                    "sort",
                    self.sort_by.as_ref() == "Size",
                )
                .accessibility_label("Menu Sort by Size")
                .accessibility_id("gallery.overlays.menu.sort-size")
                .on_select(move |_, cx| {
                    menu_sort_size.update(cx, |this, cx| {
                        this.sort_by = SharedString::from("Size");
                        this.menu_last_command = SharedString::from("Sort by Size");
                        cx.notify();
                    });
                }),
            )
            .separator()
            .sub_item(
                MenuFlyoutSubItem::new("menu-export", "Export As")
                    .icon(IconName::Share)
                    .accessibility_label("Menu Export As Submenu")
                    .accessibility_id("gallery.overlays.menu.export")
                    .item(
                        MenuFlyoutItem::new("menu-export-pdf", "Export PDF")
                            .icon(IconName::Document)
                            .accessibility_label("Menu Export PDF")
                            .accessibility_id("gallery.overlays.menu.export-pdf")
                            .on_click(move |_, cx| {
                                menu_export_pdf.update(cx, |this, cx| {
                                    this.menu_last_command = SharedString::from("Export -> PDF");
                                    cx.notify();
                                });
                            }),
                    )
                    .item(
                        MenuFlyoutItem::new("menu-export-png", "Export PNG")
                            .icon(IconName::Image)
                            .accessibility_label("Menu Export PNG")
                            .accessibility_id("gallery.overlays.menu.export-png")
                            .on_click(move |_, cx| {
                                menu_export_png.update(cx, |this, cx| {
                                    this.menu_last_command = SharedString::from("Export -> PNG");
                                    cx.notify();
                                });
                            }),
                    ),
            );

        // 4. TeachingTip section (targeted + non-targeted)
        let tip_target_action = entity.clone();
        let tip_target_close = entity.clone();
        let tip_target_change = entity.clone();
        let targeted_tip = TeachingTip::new("gallery-overlays-targeted-tip")
            .open(self.targeted_tip_open)
            .placement(TeachingTipPlacement::Top)
            .accessibility_label("Targeted Sync Teaching Tip")
            .accessibility_id("gallery.overlays.tip.targeted")
            .hero_content(
                div()
                    .w_full()
                    .h(px(56.0))
                    .bg(accent_bg)
                    .text_color(on_accent)
                    .px(px(16.0))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(Icon::new(IconName::Sparkle).size(px(18.0)).color(on_accent))
                    .child(
                        TextBlock::body_strong("Fluent Hero Banner")
                            .color(ColorRole::TextOnAccentFillPrimary),
                    ),
            )
            .icon(IconName::Sync)
            .title("Smart Cloud Sync")
            .subtitle("Keep your preferences synced automatically across Windows 11 devices.")
            .action_button("Enable Sync", move |_, cx| {
                tip_target_action.update(cx, |this, cx| {
                    this.tip_result = SharedString::from("Targeted tip: Enable Sync");
                    this.targeted_tip_open = false;
                    cx.notify();
                });
            })
            .action_button_accessibility_id("gallery.overlays.tip.targeted.action")
            .close_button("Maybe Later", move |_, cx| {
                tip_target_close.update(cx, |this, cx| {
                    this.tip_result = SharedString::from("Targeted tip: Closed");
                    this.targeted_tip_open = false;
                    cx.notify();
                });
            })
            .close_button_accessibility_id("gallery.overlays.tip.targeted.close")
            .dismiss_button_accessibility_id("gallery.overlays.tip.targeted.dismiss")
            .on_open_change(move |open, _, cx| {
                tip_target_change.update(cx, |this, cx| {
                    this.targeted_tip_open = open;
                    cx.notify();
                });
            })
            .target(story_button(
                "overlays-targeted-tip-trigger",
                "gallery.overlays.tip.targeted-trigger",
                "Show Targeted Teaching Tip",
                "Show Targeted TeachingTip",
                false,
                &theme,
                Some(Rc::new(cx.listener(|this, _, _, cx| {
                    this.targeted_tip_open = !this.targeted_tip_open;
                    this.floating_tip_open = false;
                    cx.notify();
                }))),
            ));

        let tip_float_action = entity.clone();
        let tip_float_close = entity.clone();
        let tip_float_change = entity.clone();
        let floating_tip = TeachingTip::new("gallery-overlays-floating-tip")
            .open(self.floating_tip_open)
            .placement(TeachingTipPlacement::Bottom)
            .is_light_dismiss_enabled(true)
            .accessibility_label("Floating Shortcut Teaching Tip")
            .accessibility_id("gallery.overlays.tip.floating")
            .icon(IconName::Info)
            .title("Non-Targeted Callout")
            .subtitle("Light-dismiss TeachingTip anchored cleanly to the viewport edge without a target beak.")
            .action_button("Acknowledge Tip", move |_, cx| {
                tip_float_action.update(cx, |this, cx| {
                    this.tip_result = SharedString::from("Floating tip: Acknowledged");
                    this.floating_tip_open = false;
                    cx.notify();
                });
            })
            .action_button_accessibility_id("gallery.overlays.tip.floating.action")
            .close_button("Dismiss Tip", move |_, cx| {
                tip_float_close.update(cx, |this, cx| {
                    this.tip_result = SharedString::from("Floating tip: Dismissed");
                    this.floating_tip_open = false;
                    cx.notify();
                });
            })
            .close_button_accessibility_id("gallery.overlays.tip.floating.close")
            .on_open_change(move |open, _, cx| {
                tip_float_change.update(cx, |this, cx| {
                    this.floating_tip_open = open;
                    cx.notify();
                });
            });

        let floating_tip_trigger = story_button(
            "overlays-floating-tip-trigger",
            "gallery.overlays.tip.floating-trigger",
            "Show Floating Teaching Tip",
            "Show Non-Targeted TeachingTip",
            false,
            &theme,
            Some(Rc::new(cx.listener(|this, _, _, cx| {
                this.floating_tip_open = !this.floating_tip_open;
                this.targeted_tip_open = false;
                cx.notify();
            }))),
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
                            .gap(px(10.0))
                            .child(TextBlock::subtitle("ContentDialog"))
                            .child(
                                TextBlock::caption(
                                    "Modal dialog centered over SmokeFillDefault scrim with FocusTrap, Enter/Escape routing, and focus restoration.",
                                )
                                .wrap(true),
                            )
                            .child(
                                div()
                                    .flex_row_dir(cx)
                                    .items_center()
                                    .gap(px(12.0))
                                    .child(dialog_open_btn)
                                    .child(
                                        div()
                                            .id("overlays-dialog-readout")
                                            .role(Role::Status)
                                            .accessibility_id("gallery.overlays.dialog.readout")
                                            .aria_label(SharedString::from(format!(
                                                "Dialog result: {}",
                                                self.dialog_result
                                            )))
                                            .child(TextBlock::body(format!(
                                                "Last result: {}",
                                                self.dialog_result
                                            ))),
                                    ),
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
                            .child(TextBlock::subtitle("Flyout"))
                            .child(
                                TextBlock::caption(
                                    "Light-dismiss Acrylic transient container anchored via gpui_base::Popover with ThemeScope inheritance.",
                                )
                                .wrap(true),
                            )
                            .child(
                                div()
                                    .flex_row_dir(cx)
                                    .items_center()
                                    .gap(px(12.0))
                                    .child(flyout)
                                    .child(
                                        div()
                                            .id("overlays-flyout-readout")
                                            .role(Role::Status)
                                            .accessibility_id("gallery.overlays.flyout.readout")
                                            .aria_label(SharedString::from(format!(
                                                "Flyout status: {}",
                                                self.flyout_result
                                            )))
                                            .child(TextBlock::body(self.flyout_result.clone())),
                                    ),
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
                            .child(TextBlock::subtitle("MenuFlyout"))
                            .child(
                                TextBlock::caption(
                                    "Command menu with icons, keyboard accelerators, toggle item, radio group, separator, and cascading submenu.",
                                )
                                .wrap(true),
                            )
                            .child(
                                div()
                                    .flex_row_dir(cx)
                                    .flex_wrap()
                                    .items_center()
                                    .gap(px(12.0))
                                    .child(menu_flyout)
                                    .child(
                                        div()
                                            .id("overlays-menu-readout")
                                            .role(Role::Status)
                                            .accessibility_id("gallery.overlays.menu.readout")
                                            .aria_label(SharedString::from(format!(
                                                "Menu command: {}",
                                                self.menu_last_command
                                            )))
                                            .child(TextBlock::body(format!(
                                                "Last command: {} · Wrap: {} · Sort: {}",
                                                self.menu_last_command,
                                                if self.word_wrap { "On" } else { "Off" },
                                                self.sort_by
                                            ))),
                                    ),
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
                            .child(TextBlock::subtitle("TeachingTip"))
                            .child(
                                TextBlock::caption(
                                    "Targeted callout with directional beak and hero content, plus non-targeted light-dismiss callout.",
                                )
                                .wrap(true),
                            )
                            .child(
                                div()
                                    .flex_row_dir(cx)
                                    .flex_wrap()
                                    .items_center()
                                    .gap(px(12.0))
                                    .child(targeted_tip)
                                    .child(floating_tip_trigger)
                                    .child(
                                        div()
                                            .id("overlays-tip-readout")
                                            .role(Role::Status)
                                            .accessibility_id("gallery.overlays.tip.readout")
                                            .aria_label(SharedString::from(format!(
                                                "Teaching tip status: {}",
                                                self.tip_result
                                            )))
                                            .child(TextBlock::body(self.tip_result.clone())),
                                    ),
                            ),
                    ),
            )
            .child(dialog)
            .child(floating_tip)
    }
}
