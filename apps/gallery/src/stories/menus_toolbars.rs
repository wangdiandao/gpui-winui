//! Interactive Gallery story showcasing WinUI 3 `MenuBar`, `CommandBar`, `CommandBarFlyout`,
//! `AppBarButton`, `AppBarToggleButton`, and `AppBarSeparator`.

use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyView, App, AppContext as _, Context, InteractiveElement, IntoElement,
    ParentElement as _, Render, Role, SharedString, StatefulInteractiveElement, Styled, Toggled,
    Window, div, px,
};
use gpui_winui::{
    AppBarButton, AppBarSeparator, AppBarToggleButton, ColorRole, CommandBar, CommandBarButtonItem,
    CommandBarFlyout, CommandBarItem, CommandBarToggleItem, ControlColors, DefaultLabelPosition,
    IconName, MenuBar, MenuBarAction, MenuBarEntry, MenuBarItem, MenuBarSubMenu, Surface,
    TextBlock, WinUiTheme, current_winui_theme, resolve_color_role,
};

use crate::{StoryEntry, StoryMeta};

/// Metadata and constructor for the Menus & Toolbars story.
pub const ENTRY: StoryEntry = StoryEntry {
    meta: StoryMeta {
        id: "menus-toolbars",
        title: "Menus & Toolbars",
        category: "Menus & Toolbars",
        icon: IconName::MoreHorizontal,
        description: "MenuBar with cascading submenus, CommandBar with automatic overflow, CommandBarFlyout, and AppBar buttons.",
    },
    build: build_view,
};

fn build_view(_window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| MenusToolbarsStory {
        last_command: SharedString::from("None"),
        show_status_bar: true,
        wrap_lines: false,
        pinned: false,
        label_position: DefaultLabelPosition::Bottom,
        flyout_open: false,
        appbar_bookmarked: false,
    })
    .into()
}

/// Interactive Menus & Toolbars showcase view.
pub struct MenusToolbarsStory {
    last_command: SharedString,
    show_status_bar: bool,
    wrap_lines: bool,
    pinned: bool,
    label_position: DefaultLabelPosition,
    flyout_open: bool,
    appbar_bookmarked: bool,
}

impl MenusToolbarsStory {
    fn pill_button(
        id: &'static str,
        a11y_id: &'static str,
        a11y_label: &'static str,
        text: &'static str,
        active: bool,
        theme: &WinUiTheme,
        on_activate: impl Fn(&mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        let on_activate = Rc::new(on_activate);
        let on_a11y = on_activate.clone();
        let colors = if active {
            ControlColors::accent(theme, false, false, false)
        } else {
            ControlColors::standard(theme, false, false, false)
        };
        let hover = if active {
            ControlColors::accent(theme, true, false, false)
        } else {
            ControlColors::standard(theme, true, false, false)
        };
        div()
            .id(id)
            .role(Role::Button)
            .aria_label(a11y_label)
            .accessibility_id(a11y_id)
            .aria_toggled(if active {
                Toggled::True
            } else {
                Toggled::False
            })
            .focusable()
            .cursor_pointer()
            .h(px(theme.layout.metrics().control_height))
            .px(px(10.0))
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
            .child(text)
    }
}

impl Render for MenusToolbarsStory {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let subtle_bg = resolve_color_role(ColorRole::SubtleFillSecondary, &theme);

        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .w_full()
            // Live command readout banner
            .child(
                div()
                    .id("menus-last-command-banner")
                    .role(Role::Status)
                    .aria_label(format!("Last command: {}", self.last_command))
                    .accessibility_id("gallery.menus-toolbars.status")
                    .px(px(12.0))
                    .py(px(8.0))
                    .rounded(px(4.0))
                    .bg(subtle_bg)
                    .child(TextBlock::body_strong(format!(
                        "Last command: {}",
                        self.last_command
                    ))),
            )
            // 1. MenuBar
            .child(
                Surface::card().padding(px(16.0)).child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(TextBlock::subtitle("MenuBar"))
                        .child(TextBlock::caption(
                            "Click File, Edit, or View to open Acrylic menus; hover across triggers while open or navigate with Left/Right/Up/Down/Esc.",
                        ))
                        .child(
                            MenuBar::new("story-menubar")
                                .accessibility_label("Application MenuBar")
                                .accessibility_id("gallery.menus-toolbars.menubar")
                                .items([
                                    MenuBarItem::new("file", "File")
                                        .accessibility_label("File Menu")
                                        .accessibility_id("gallery.menus-toolbars.menubar.file")
                                        .entries([
                                            MenuBarEntry::action(
                                                MenuBarAction::new("file-new", "New Document")
                                                    .icon(IconName::Add)
                                                    .shortcut("Ctrl+N")
                                                    .accessibility_label("Menu File New Document")
                                                    .accessibility_id(
                                                        "gallery.menus-toolbars.menubar.file.new",
                                                    ),
                                            ),
                                            MenuBarEntry::action(
                                                MenuBarAction::new("file-save", "Save")
                                                    .icon(IconName::Save)
                                                    .shortcut("Ctrl+S")
                                                    .accessibility_label("Menu File Save")
                                                    .accessibility_id(
                                                        "gallery.menus-toolbars.menubar.file.save",
                                                    ),
                                            ),
                                            MenuBarEntry::separator(),
                                            MenuBarEntry::sub_menu(
                                                MenuBarSubMenu::new("file-export", "Export As")
                                                    .icon(IconName::Share)
                                                    .accessibility_label("Menu File Export Submenu")
                                                    .accessibility_id(
                                                        "gallery.menus-toolbars.menubar.file.export",
                                                    )
                                                    .entries([
                                                        MenuBarEntry::action(
                                                            MenuBarAction::new(
                                                                "export-pdf",
                                                                "PDF Document",
                                                            )
                                                            .icon(IconName::Document)
                                                            .accessibility_label(
                                                                "Menu Export PDF Document",
                                                            )
                                                            .accessibility_id(
                                                                "gallery.menus-toolbars.menubar.file.export.pdf",
                                                            ),
                                                        ),
                                                        MenuBarEntry::action(
                                                            MenuBarAction::new(
                                                                "export-svg",
                                                                "Vector SVG",
                                                            )
                                                            .icon(IconName::Image)
                                                            .accessibility_label(
                                                                "Menu Export Vector SVG",
                                                            )
                                                            .accessibility_id(
                                                                "gallery.menus-toolbars.menubar.file.export.svg",
                                                            ),
                                                        ),
                                                    ]),
                                            ),
                                        ]),
                                    MenuBarItem::new("edit", "Edit")
                                        .accessibility_label("Edit Menu")
                                        .accessibility_id("gallery.menus-toolbars.menubar.edit")
                                        .entries([
                                            MenuBarEntry::action(
                                                MenuBarAction::new("edit-undo", "Undo")
                                                    .icon(IconName::Undo)
                                                    .shortcut("Ctrl+Z")
                                                    .accessibility_label("Menu Edit Undo")
                                                    .accessibility_id(
                                                        "gallery.menus-toolbars.menubar.edit.undo",
                                                    ),
                                            ),
                                            MenuBarEntry::action(
                                                MenuBarAction::new("edit-copy", "Copy")
                                                    .icon(IconName::Copy)
                                                    .shortcut("Ctrl+C")
                                                    .accessibility_label("Menu Edit Copy")
                                                    .accessibility_id(
                                                        "gallery.menus-toolbars.menubar.edit.copy",
                                                    ),
                                            ),
                                            MenuBarEntry::action(
                                                MenuBarAction::new("edit-paste", "Paste")
                                                    .icon(IconName::Paste)
                                                    .shortcut("Ctrl+V")
                                                    .accessibility_label("Menu Edit Paste")
                                                    .accessibility_id(
                                                        "gallery.menus-toolbars.menubar.edit.paste",
                                                    ),
                                            ),
                                        ]),
                                    MenuBarItem::new("view", "View")
                                        .accessibility_label("View Menu")
                                        .accessibility_id("gallery.menus-toolbars.menubar.view")
                                        .entries([
                                            MenuBarEntry::action(
                                                MenuBarAction::new(
                                                    "view-status",
                                                    "Show Status Bar",
                                                )
                                                .checked(self.show_status_bar)
                                                .accessibility_label("Menu View Show Status Bar")
                                                .accessibility_id(
                                                    "gallery.menus-toolbars.menubar.view.status",
                                                )
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.show_status_bar = !this.show_status_bar;
                                                    cx.notify();
                                                })),
                                            ),
                                            MenuBarEntry::action(
                                                MenuBarAction::new("view-wrap", "Word Wrap")
                                                    .checked(self.wrap_lines)
                                                    .accessibility_label("Menu View Word Wrap")
                                                    .accessibility_id(
                                                        "gallery.menus-toolbars.menubar.view.wrap",
                                                    )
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
                        ),
                ),
            )
            // 2. CommandBar
            .child(
                Surface::card().padding(px(16.0)).child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(8.0))
                                .child(TextBlock::subtitle("CommandBar"))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(6.0))
                                        .child(Self::pill_button(
                                            "cb-pos-bottom",
                                            "gallery.menus-toolbars.commandbar.pos.bottom",
                                            "CommandBar Labels Bottom",
                                            "Bottom",
                                            self.label_position == DefaultLabelPosition::Bottom,
                                            &theme,
                                            {
                                                let entity = cx.entity().downgrade();
                                                move |_, cx| {
                                                    let _ = entity.update(cx, |this, cx| {
                                                        this.label_position =
                                                            DefaultLabelPosition::Bottom;
                                                        cx.notify();
                                                    });
                                                }
                                            },
                                        ))
                                        .child(Self::pill_button(
                                            "cb-pos-right",
                                            "gallery.menus-toolbars.commandbar.pos.right",
                                            "CommandBar Labels Right",
                                            "Right",
                                            self.label_position == DefaultLabelPosition::Right,
                                            &theme,
                                            {
                                                let entity = cx.entity().downgrade();
                                                move |_, cx| {
                                                    let _ = entity.update(cx, |this, cx| {
                                                        this.label_position =
                                                            DefaultLabelPosition::Right;
                                                        cx.notify();
                                                    });
                                                }
                                            },
                                        ))
                                        .child(Self::pill_button(
                                            "cb-pos-collapsed",
                                            "gallery.menus-toolbars.commandbar.pos.collapsed",
                                            "CommandBar Labels Collapsed",
                                            "Collapsed",
                                            self.label_position == DefaultLabelPosition::Collapsed,
                                            &theme,
                                            {
                                                let entity = cx.entity().downgrade();
                                                move |_, cx| {
                                                    let _ = entity.update(cx, |this, cx| {
                                                        this.label_position =
                                                            DefaultLabelPosition::Collapsed;
                                                        cx.notify();
                                                    });
                                                }
                                            },
                                        )),
                                ),
                        )
                        .child(
                            CommandBar::new("story-commandbar")
                                .default_label_position(self.label_position)
                                .max_visible_primary(4)
                                .accessibility_label("Document CommandBar")
                                .accessibility_id("gallery.menus-toolbars.commandbar")
                                .overflow_button_label("CommandBar More Commands")
                                .content(TextBlock::body_strong("Release Draft.md"))
                                .primary_commands([
                                    CommandBarItem::button(
                                        CommandBarButtonItem::new("add", "Add")
                                            .icon(IconName::Add)
                                            .accessibility_label("CommandBar Add Item")
                                            .accessibility_id(
                                                "gallery.menus-toolbars.commandbar.add",
                                            )
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.last_command =
                                                    SharedString::from("CommandBar: Add");
                                                cx.notify();
                                            })),
                                    ),
                                    CommandBarItem::button(
                                        CommandBarButtonItem::new("edit", "Edit")
                                            .icon(IconName::Edit)
                                            .accessibility_label("CommandBar Edit Item")
                                            .accessibility_id(
                                                "gallery.menus-toolbars.commandbar.edit",
                                            )
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.last_command =
                                                    SharedString::from("CommandBar: Edit");
                                                cx.notify();
                                            })),
                                    ),
                                    CommandBarItem::separator(),
                                    CommandBarItem::toggle(
                                        CommandBarToggleItem::new("pin", "Pin")
                                            .icon(IconName::Pin)
                                            .checked(self.pinned)
                                            .accessibility_label("CommandBar Pin Toggle")
                                            .accessibility_id(
                                                "gallery.menus-toolbars.commandbar.pin",
                                            )
                                            .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                                this.pinned = *checked;
                                                this.last_command = SharedString::from(format!(
                                                    "CommandBar: Pin = {checked}"
                                                ));
                                                cx.notify();
                                            })),
                                    ),
                                    CommandBarItem::button(
                                        CommandBarButtonItem::new("share", "Share")
                                            .icon(IconName::Share)
                                            .accessibility_label("CommandBar Share Item")
                                            .accessibility_id(
                                                "gallery.menus-toolbars.commandbar.share",
                                            )
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.last_command =
                                                    SharedString::from("CommandBar: Share");
                                                cx.notify();
                                            })),
                                    ),
                                    CommandBarItem::button(
                                        CommandBarButtonItem::new("download", "Download")
                                            .icon(IconName::Download)
                                            .shortcut("Ctrl+D")
                                            .accessibility_label("CommandBar Overflow Download")
                                            .accessibility_id(
                                                "gallery.menus-toolbars.commandbar.download",
                                            )
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.last_command = SharedString::from(
                                                    "CommandBar Overflow: Download",
                                                );
                                                cx.notify();
                                            })),
                                    ),
                                ])
                                .secondary_commands([
                                    CommandBarItem::button(
                                        CommandBarButtonItem::new("settings", "Properties")
                                            .icon(IconName::Settings)
                                            .shortcut("Alt+Enter")
                                            .accessibility_label("CommandBar Secondary Properties")
                                            .accessibility_id(
                                                "gallery.menus-toolbars.commandbar.properties",
                                            )
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.last_command = SharedString::from(
                                                    "CommandBar Secondary: Properties",
                                                );
                                                cx.notify();
                                            })),
                                    ),
                                    CommandBarItem::button(
                                        CommandBarButtonItem::new("delete", "Delete")
                                            .icon(IconName::Delete)
                                            .shortcut("Del")
                                            .accessibility_label("CommandBar Secondary Delete")
                                            .accessibility_id(
                                                "gallery.menus-toolbars.commandbar.delete",
                                            )
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.last_command = SharedString::from(
                                                    "CommandBar Secondary: Delete",
                                                );
                                                cx.notify();
                                            })),
                                    ),
                                ]),
                        ),
                ),
            )
            // 3. Standalone AppBar controls + CommandBarFlyout
            .child(
                Surface::card().padding(px(16.0)).child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(12.0))
                        .child(TextBlock::subtitle("AppBar Controls & CommandBarFlyout"))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .flex_wrap()
                                .gap(px(6.0))
                                .child(
                                    AppBarButton::new("standalone-sync", "Sync")
                                        .icon(IconName::Sync)
                                        .label_position(DefaultLabelPosition::Right)
                                        .accessibility_label("AppBar Sync Button")
                                        .accessibility_id("gallery.menus-toolbars.appbar.sync")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.last_command =
                                                SharedString::from("AppBarButton: Sync");
                                            cx.notify();
                                        })),
                                )
                                .child(AppBarSeparator::new())
                                .child(
                                    AppBarToggleButton::new("standalone-bookmark", "Bookmark")
                                        .icon(IconName::Star)
                                        .checked(self.appbar_bookmarked)
                                        .label_position(DefaultLabelPosition::Right)
                                        .accessibility_label("AppBar Bookmark Toggle")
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
                                    CommandBarFlyout::new("story-flyout")
                                        .open(self.flyout_open)
                                        .accessibility_label("Image Context CommandBarFlyout")
                                        .accessibility_id("gallery.menus-toolbars.flyout")
                                        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                            this.flyout_open = *open;
                                            cx.notify();
                                        }))
                                        .trigger(Self::pill_button(
                                            "flyout-trigger-btn",
                                            "gallery.menus-toolbars.flyout.trigger",
                                            "Open CommandBarFlyout",
                                            if self.flyout_open {
                                                "Close CommandBarFlyout"
                                            } else {
                                                "Open CommandBarFlyout"
                                            },
                                            self.flyout_open,
                                            &theme,
                                            {
                                                let entity = cx.entity().downgrade();
                                                move |_, cx| {
                                                    let _ = entity.update(cx, |this, cx| {
                                                        this.flyout_open = !this.flyout_open;
                                                        cx.notify();
                                                    });
                                                }
                                            },
                                        ))
                                        .primary_commands([
                                            CommandBarItem::button(
                                                CommandBarButtonItem::new("cut", "Cut")
                                                    .icon(IconName::Cut)
                                                    .accessibility_label("Flyout Cut Command")
                                                    .accessibility_id(
                                                        "gallery.menus-toolbars.flyout.cut",
                                                    )
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.last_command = SharedString::from(
                                                            "CommandBarFlyout: Cut",
                                                        );
                                                        this.flyout_open = false;
                                                        cx.notify();
                                                    })),
                                            ),
                                            CommandBarItem::button(
                                                CommandBarButtonItem::new("copy", "Copy")
                                                    .icon(IconName::Copy)
                                                    .accessibility_label("Flyout Copy Command")
                                                    .accessibility_id(
                                                        "gallery.menus-toolbars.flyout.copy",
                                                    )
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.last_command = SharedString::from(
                                                            "CommandBarFlyout: Copy",
                                                        );
                                                        this.flyout_open = false;
                                                        cx.notify();
                                                    })),
                                            ),
                                            CommandBarItem::button(
                                                CommandBarButtonItem::new("share", "Share")
                                                    .icon(IconName::Share)
                                                    .accessibility_label("Flyout Share Command")
                                                    .accessibility_id(
                                                        "gallery.menus-toolbars.flyout.share",
                                                    )
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.last_command = SharedString::from(
                                                            "CommandBarFlyout: Share",
                                                        );
                                                        this.flyout_open = false;
                                                        cx.notify();
                                                    })),
                                            ),
                                        ])
                                        .secondary_commands([
                                            CommandBarItem::button(
                                                CommandBarButtonItem::new("rename", "Rename")
                                                    .icon(IconName::Edit)
                                                    .shortcut("F2")
                                                    .accessibility_label("Flyout Rename Command")
                                                    .accessibility_id(
                                                        "gallery.menus-toolbars.flyout.rename",
                                                    )
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.last_command = SharedString::from(
                                                            "CommandBarFlyout: Rename",
                                                        );
                                                        cx.notify();
                                                    })),
                                            ),
                                            CommandBarItem::button(
                                                CommandBarButtonItem::new("delete", "Delete")
                                                    .icon(IconName::Delete)
                                                    .shortcut("Del")
                                                    .accessibility_label("Flyout Delete Command")
                                                    .accessibility_id(
                                                        "gallery.menus-toolbars.flyout.delete",
                                                    )
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.last_command = SharedString::from(
                                                            "CommandBarFlyout: Delete",
                                                        );
                                                        cx.notify();
                                                    })),
                                            ),
                                        ]),
                                ),
                        ),
                ),
            )
    }
}
