//! Interactive Gallery story showcasing WinUI 3 Menus & Toolbars wrapped in
//! [`ControlExample`] cards: `MenuBar`, `CommandBar` (dynamic overflow + `is_open`),
//! `CommandBarFlyout`, `AppBarButton`, `AppBarToggleButton`, `AppBarSeparator`,
//! `AppBarElementContainer`, `StandardUICommand`, and `XamlUICommand`.

use gpui::{
    AnyView, App, AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString,
    Window, px,
};
use gpui_winui::{
    AppBarButton, AppBarElementContainer, AppBarSeparator, AppBarToggleButton, Button, CommandBar,
    CommandBarButtonItem, CommandBarFlyout, CommandBarItem, CommandBarToggleItem,
    DefaultLabelPosition, IconName, MenuBar, MenuBarAction, MenuBarEntry, MenuBarItem,
    MenuBarSubMenu, StackPanel, StandardUICommand, StandardUICommandKind, TextBlock, WrapPanel,
    XamlUICommand,
};

use crate::{
    ControlExample, StoryEntry, StoryMeta,
    stories::helpers::{
        option_checkbox, option_choice_button, option_choice_group, story_examples,
    },
};

/// Metadata and constructor for the Menus & Toolbars story.
pub const ENTRY: StoryEntry = StoryEntry {
    meta: StoryMeta {
        id: "menus-toolbars",
        title: "Menus & Toolbars",
        category: "Menus & Toolbars",
        icon: IconName::MoreHorizontal,
        description: "MenuBar, CommandBar (dynamic overflow & is_open), CommandBarFlyout, AppBar controls, AppBarElementContainer, StandardUICommand, and XamlUICommand.",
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
    cx.new(|_| MenusToolbarsStory {
        focus_control,
        last_command: SharedString::from("None"),
        show_status_bar: true,
        wrap_lines: false,
        pinned: false,
        label_position: DefaultLabelPosition::Bottom,
        command_bar_open: false,
        dynamic_overflow: true,
        max_visible_primary: 4,
        flyout_open: false,
        appbar_bookmarked: false,
        commands_enabled: true,
    })
    .into()
}

/// Interactive Menus & Toolbars showcase view.
pub struct MenusToolbarsStory {
    focus_control: Option<&'static str>,
    last_command: SharedString,
    show_status_bar: bool,
    wrap_lines: bool,
    pinned: bool,
    label_position: DefaultLabelPosition,
    command_bar_open: bool,
    dynamic_overflow: bool,
    max_visible_primary: usize,
    flyout_open: bool,
    appbar_bookmarked: bool,
    commands_enabled: bool,
}

impl Render for MenusToolbarsStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity().clone();

        // 1. MenuBar
        let menubar_example = ControlExample::new("ex-menu-bar", "MenuBar")
            .description("Desktop application menu bar with cascading submenus, keyboard shortcuts, and checkable view items.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/menus")
            .source_code(
                "MenuBar::new(\"app-menu\")\n\
                 \x20   .items([MenuBarItem::new(\"file\", \"File\").entries([\n\
                 \x20       MenuBarEntry::action(MenuBarAction::new(\"save\", \"Save\").shortcut(\"Ctrl+S\")),\n\
                 \x20   ])]);",
            )
            .preview(
                StackPanel::vertical()
                    .spacing(px(10.0))
                    .child(
                        MenuBar::new("story-menubar")
                            .accessibility_label("Application MenuBar")
                            .accessibility_id("gallery.menus-toolbars.menubar")
                            .items([
                                MenuBarItem::new("file", "File")
                                    .accessibility_id("gallery.menus-toolbars.menubar.file")
                                    .entries([
                                        MenuBarEntry::action(
                                            MenuBarAction::new("file-new", "New Document")
                                                .icon(IconName::Add)
                                                .shortcut("Ctrl+N"),
                                        ),
                                        MenuBarEntry::action(
                                            MenuBarAction::new("file-save", "Save")
                                                .icon(IconName::Save)
                                                .shortcut("Ctrl+S"),
                                        ),
                                        MenuBarEntry::separator(),
                                        MenuBarEntry::sub_menu(
                                            MenuBarSubMenu::new("file-export", "Export As")
                                                .icon(IconName::Share)
                                                .entries([
                                                    MenuBarEntry::action(
                                                        MenuBarAction::new("export-pdf", "PDF Document")
                                                            .icon(IconName::Document),
                                                    ),
                                                    MenuBarEntry::action(
                                                        MenuBarAction::new("export-md", "Markdown")
                                                            .icon(IconName::Code),
                                                    ),
                                                ]),
                                        ),
                                    ]),
                                MenuBarItem::new("edit", "Edit")
                                    .accessibility_id("gallery.menus-toolbars.menubar.edit")
                                    .entries([
                                        MenuBarEntry::action(
                                            MenuBarAction::new("edit-copy", "Copy")
                                                .icon(IconName::Copy)
                                                .shortcut("Ctrl+C"),
                                        ),
                                        MenuBarEntry::action(
                                            MenuBarAction::new("edit-paste", "Paste")
                                                .icon(IconName::Paste)
                                                .shortcut("Ctrl+V"),
                                        ),
                                    ]),
                                MenuBarItem::new("view", "View")
                                    .accessibility_id("gallery.menus-toolbars.menubar.view")
                                    .entries([
                                        MenuBarEntry::action(
                                            MenuBarAction::new("view-status", "Status Bar")
                                                .checked(self.show_status_bar)
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.show_status_bar = !this.show_status_bar;
                                                    cx.notify();
                                                })),
                                        ),
                                        MenuBarEntry::action(
                                            MenuBarAction::new("view-wrap", "Word Wrap")
                                                .checked(self.wrap_lines)
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.wrap_lines = !this.wrap_lines;
                                                    cx.notify();
                                                })),
                                        ),
                                    ]),
                            ])
                            .on_item_activate(cx.listener(|this, id: &SharedString, _, cx| {
                                this.last_command = SharedString::from(format!("MenuBar: {id}"));
                                cx.notify();
                            })),
                    )
                    .child(TextBlock::caption(format!(
                        "Last command: {} · StatusBar: {} · WordWrap: {}",
                        self.last_command, self.show_status_bar, self.wrap_lines
                    ))),
            )
            .option(option_checkbox(
                "opt-mb-status",
                "gallery.menus-toolbars.opt.mb-status",
                "Status Bar checked",
                self.show_status_bar,
                {
                    let entity = entity.clone();
                    move |checked, _, cx| {
                        entity.update(cx, |this, cx| {
                            this.show_status_bar = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        // 2. CommandBar (dynamic overflow + is_open + AppBarElementContainer + StandardUICommand)
        let save_cmd = StandardUICommand::new(StandardUICommandKind::Save)
            .can_execute(self.commands_enabled)
            .on_execute({
                let entity = entity.clone();
                move |_, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.last_command = SharedString::from("StandardUICommand: Save (Ctrl+S)");
                        cx.notify();
                    });
                }
            });
        let share_cmd = StandardUICommand::new(StandardUICommandKind::Share)
            .can_execute(self.commands_enabled)
            .on_execute({
                let entity = entity.clone();
                move |_, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.last_command = SharedString::from("StandardUICommand: Share");
                        cx.notify();
                    });
                }
            });
        let custom_xaml_cmd = XamlUICommand::new("Export Spec")
            .icon(IconName::Download)
            .keyboard_accelerator("Ctrl+Shift+E")
            .can_execute(self.commands_enabled)
            .on_execute({
                let entity = entity.clone();
                move |_, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.last_command = SharedString::from("XamlUICommand: Export Spec");
                        cx.notify();
                    });
                }
            });

        let command_bar_example = ControlExample::new(
            "ex-command-bar",
            "CommandBar (Dynamic Overflow, IsOpen, AppBarElementContainer & UICommands)",
        )
        .description("Horizontal command strip with controlled IsOpen, dynamic primary overflow, embedded AppBarElementContainer, and StandardUICommand / XamlUICommand.")
        .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/command-bar")
        .source_code(
            "let save = StandardUICommand::new(StandardUICommandKind::Save);\n\
             CommandBar::new(\"toolbar\")\n\
             \x20   .is_dynamic_overflow_enabled(true)\n\
             \x20   .is_open(is_open)\n\
             \x20   .primary_command(CommandBarItem::standard_command(\"save\", save))\n\
             \x20   .primary_command(CommandBarItem::element(AppBarElementContainer::new(\"tag\", TextBlock::caption(\"v1.7\"))));",
        )
        .preview(
            StackPanel::vertical()
                .spacing(px(10.0))
                .child(
                    CommandBar::new("story-commandbar")
                        .default_label_position(self.label_position)
                        .is_dynamic_overflow_enabled(self.dynamic_overflow)
                        .max_visible_primary(self.max_visible_primary)
                        .is_open(self.command_bar_open)
                        .accessibility_label("Document CommandBar")
                        .accessibility_id("gallery.menus-toolbars.commandbar")
                        .content(TextBlock::body_strong("Release Draft.md"))
                        .on_is_open_change(cx.listener(|this, open: &bool, _, cx| {
                            this.command_bar_open = *open;
                            cx.notify();
                        }))
                        .primary_commands([
                            CommandBarItem::standard_command("save", save_cmd),
                            CommandBarItem::button(
                                CommandBarButtonItem::new("edit", "Edit")
                                    .icon(IconName::Edit)
                                    .accessibility_id("gallery.menus-toolbars.commandbar.edit")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.last_command = SharedString::from("CommandBar: Edit");
                                        cx.notify();
                                    })),
                            ),
                            CommandBarItem::separator(),
                            CommandBarItem::toggle(
                                CommandBarToggleItem::new("pin", "Pin")
                                    .icon(IconName::Pin)
                                    .checked(self.pinned)
                                    .accessibility_id("gallery.menus-toolbars.commandbar.pin")
                                    .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                        this.pinned = *checked;
                                        this.last_command =
                                            SharedString::from(format!("CommandBar: Pin = {checked}"));
                                        cx.notify();
                                    })),
                            ),
                            CommandBarItem::element(
                                AppBarElementContainer::new(
                                    "cb-container-status",
                                    TextBlock::caption("Draft · Saved"),
                                )
                                .accessibility_id("gallery.menus-toolbars.commandbar.container"),
                            ),
                            CommandBarItem::standard_command("share", share_cmd),
                            CommandBarItem::command("export", custom_xaml_cmd),
                        ])
                        .secondary_commands([
                            CommandBarItem::button(
                                CommandBarButtonItem::new("settings", "Properties")
                                    .icon(IconName::Settings)
                                    .shortcut("Alt+Enter")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.last_command =
                                            SharedString::from("CommandBar Secondary: Properties");
                                        cx.notify();
                                    })),
                            ),
                            CommandBarItem::standard_command(
                                "delete",
                                StandardUICommand::new(StandardUICommandKind::Delete).on_execute({
                                    let entity = entity.clone();
                                    move |_, _, cx| {
                                        entity.update(cx, |this, cx| {
                                            this.last_command =
                                                SharedString::from("StandardUICommand: Delete");
                                            cx.notify();
                                        });
                                    }
                                }),
                            ),
                        ]),
                )
                .child(TextBlock::caption(format!(
                    "Last command: {} · IsOpen: {} · DynamicOverflow: {}",
                    self.last_command, self.command_bar_open, self.dynamic_overflow
                ))),
        )
        .option(option_choice_group(
            "DefaultLabelPosition",
            [
                ("Bottom", DefaultLabelPosition::Bottom, "bottom"),
                ("Right", DefaultLabelPosition::Right, "right"),
                ("Collapsed", DefaultLabelPosition::Collapsed, "collapsed"),
            ]
            .into_iter()
            .map(|(label, pos, slug)| {
                let entity = entity.clone();
                option_choice_button(
                    SharedString::from(format!("opt-cb-pos-{slug}")),
                    format!("gallery.menus-toolbars.opt.cb-pos-{slug}"),
                    label,
                    self.label_position == pos,
                    move |_, cx| {
                        entity.update(cx, |this, cx| {
                            this.label_position = pos;
                            cx.notify();
                        });
                    },
                )
            }),
        ))
        .option(option_checkbox(
            "opt-cb-open",
            "gallery.menus-toolbars.opt.cb-open",
            "IsOpen (overflow)",
            self.command_bar_open,
            {
                let entity = entity.clone();
                move |checked, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.command_bar_open = checked;
                        cx.notify();
                    });
                }
            },
        ))
        .option(option_checkbox(
            "opt-cb-dyn",
            "gallery.menus-toolbars.opt.cb-dyn",
            "Dynamic overflow",
            self.dynamic_overflow,
            {
                let entity = entity.clone();
                move |checked, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.dynamic_overflow = checked;
                        cx.notify();
                    });
                }
            },
        ))
        .option(option_checkbox(
            "opt-cb-cmd-enabled",
            "gallery.menus-toolbars.opt.cb-cmd-enabled",
            "UICommand CanExecute",
            self.commands_enabled,
            {
                let entity = entity.clone();
                move |checked, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.commands_enabled = checked;
                        cx.notify();
                    });
                }
            },
        ));

        // 3. Standalone AppBar Controls & CommandBarFlyout
        let appbar_flyout_example = ControlExample::new(
            "ex-appbar-flyout",
            "AppBarButton, AppBarToggleButton, AppBarSeparator & CommandBarFlyout",
        )
        .description("Standalone AppBar controls and a floating contextual CommandBarFlyout.")
        .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/command-bar-flyout")
        .source_code(
            "AppBarButton::new(\"sync\", \"Sync\").icon(IconName::Sync);\n\
             CommandBarFlyout::new(\"ctx\")\n\
             \x20   .trigger(Button::new(\"open\").label(\"Open CommandBarFlyout\"))\n\
             \x20   .primary_command(CommandBarItem::standard_command(\"copy\", StandardUICommand::new(StandardUICommandKind::Copy)));",
        )
        .preview(
            StackPanel::vertical()
                .spacing(px(12.0))
                .child(
                    WrapPanel::new()
                        .horizontal_spacing(px(8.0))
                        .vertical_spacing(px(8.0))
                        .child(
                            AppBarButton::new("standalone-sync", "Sync")
                                .icon(IconName::Sync)
                                .label_position(DefaultLabelPosition::Right)
                                .accessibility_id("gallery.menus-toolbars.appbar.sync")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.last_command = SharedString::from("AppBarButton: Sync");
                                    cx.notify();
                                })),
                        )
                        .child(AppBarSeparator::new())
                        .child(
                            AppBarToggleButton::new("standalone-bookmark", "Bookmark")
                                .icon(IconName::Star)
                                .checked(self.appbar_bookmarked)
                                .label_position(DefaultLabelPosition::Right)
                                .accessibility_id("gallery.menus-toolbars.appbar.bookmark")
                                .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                    this.appbar_bookmarked = *checked;
                                    this.last_command = SharedString::from(format!(
                                        "AppBarToggleButton: Bookmark = {checked}"
                                    ));
                                    cx.notify();
                                })),
                        )
                        .child(AppBarSeparator::new())
                        .child(
                            CommandBarFlyout::new("story-commandbar-flyout")
                                .open(self.flyout_open)
                                .accessibility_label("Quick Actions CommandBarFlyout")
                                .accessibility_id("gallery.menus-toolbars.flyout")
                                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                    this.flyout_open = *open;
                                    cx.notify();
                                }))
                                .trigger(
                                    Button::new("story-commandbar-flyout-trigger")
                                        .label("Open CommandBarFlyout")
                                        .leading_icon(IconName::MoreVertical)
                                        .accessibility_id("gallery.menus-toolbars.flyout.trigger"),
                                )
                                .primary_commands([
                                    CommandBarItem::standard_command(
                                        "flyout-copy",
                                        StandardUICommand::new(StandardUICommandKind::Copy)
                                            .on_execute({
                                                let entity = entity.clone();
                                                move |_, _, cx| {
                                                    entity.update(cx, |this, cx| {
                                                        this.last_command = SharedString::from(
                                                            "CommandBarFlyout: Copy",
                                                        );
                                                        cx.notify();
                                                    });
                                                }
                                            }),
                                    ),
                                    CommandBarItem::standard_command(
                                        "flyout-share",
                                        StandardUICommand::new(StandardUICommandKind::Share)
                                            .on_execute({
                                                let entity = entity.clone();
                                                move |_, _, cx| {
                                                    entity.update(cx, |this, cx| {
                                                        this.last_command = SharedString::from(
                                                            "CommandBarFlyout: Share",
                                                        );
                                                        cx.notify();
                                                    });
                                                }
                                            }),
                                    ),
                                ])
                                .secondary_commands([CommandBarItem::button(
                                    CommandBarButtonItem::new("flyout-inspect", "Inspect Properties")
                                        .icon(IconName::Info)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.last_command = SharedString::from(
                                                "CommandBarFlyout: Inspect Properties",
                                            );
                                            cx.notify();
                                        })),
                                )]),
                        ),
                )
                .child(TextBlock::caption(format!(
                    "Last command: {} · Bookmarked: {}",
                    self.last_command, self.appbar_bookmarked
                ))),
        )
        .option(option_checkbox(
            "opt-appbar-bookmark",
            "gallery.menus-toolbars.opt.bookmark",
            "Bookmark checked",
            self.appbar_bookmarked,
            {
                let entity = entity.clone();
                move |checked, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.appbar_bookmarked = checked;
                        cx.notify();
                    });
                }
            },
        ));

        story_examples(
            self.focus_control,
            vec![
                (&["menu-bar"], menubar_example),
                (&["command-bar"], command_bar_example),
                (
                    &["app-bar-button", "command-bar-flyout"],
                    appbar_flyout_example,
                ),
            ],
        )
    }
}
