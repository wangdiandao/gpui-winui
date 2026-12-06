#![cfg(feature = "test-support")]

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AppContext as _, Context, ElementId, Entity, FocusHandle, IntoElement, ParentElement as _,
    Render, Role, SharedString, StatefulInteractiveElement as _, Styled, TestAppContext, Window,
    WindowOptions, canvas, div, px,
};
use gpui_base::Button as BaseButton;
use gpui_winui_components::{
    navigation::{
        BreadcrumbBar, BreadcrumbItem, NavigationView, NavigationViewItem,
        NavigationViewPaneDisplayMode, Pivot, PivotItem, SelectorBar, SelectorBarItem, TabView,
        TabViewItem, TabWidthMode,
    },
    overlays::{
        ContentDialog, ContentDialogButton, Flyout, FlyoutPlacement, MenuFlyout, MenuFlyoutItem,
        MenuFlyoutSubItem, RadioMenuFlyoutItem, TeachingTip, TeachingTipPlacement,
        ToggleMenuFlyoutItem,
    },
};
use gpui_winui_foundation::{
    Density, Direction, ReduceMotionPreference, ThemeMode, ThemeScope, WinUiRoot, WinUiStrings,
    WinUiTheme, current_winui_theme, set_reduce_motion_preference,
    test::{TestQueryExt as _, TestWindowExt as _},
};
use gpui_winui_icons::IconName;

fn child_id(root: &'static str, suffix: &'static str) -> ElementId {
    (ElementId::from(root), suffix).into()
}

fn nested_id(root: &'static str, kind: &'static str, key: &str) -> ElementId {
    (
        ElementId::from((ElementId::from(root), kind)),
        SharedString::from(key.to_owned()),
    )
        .into()
}

// ---------------------------------------------------------------------------
// 1. ContentDialog tests
// ---------------------------------------------------------------------------

struct DialogHarness {
    trigger_focus: FocusHandle,
    open: bool,
    default_button: ContentDialogButton,
    events: Rc<RefCell<Vec<String>>>,
    high_contrast: bool,
}

impl Render for DialogHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let events_p = self.events.clone();
        let events_s = self.events.clone();
        let events_c = self.events.clone();

        let ep = entity.clone();
        let es = entity.clone();
        let ec = entity.clone();
        let e_change = entity.clone();

        let inner = div()
            .size_full()
            .p(px(16.0))
            .child(
                BaseButton::new("open-dialog-btn")
                    .track_focus(&self.trigger_focus)
                    .accessibility_label("Open Dialog Trigger")
                    .accessibility_id("test.dialog.open")
                    .w(px(120.0))
                    .h(px(32.0))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open = true;
                        cx.notify();
                    }))
                    .child("Open"),
            )
            .child(
                ContentDialog::new("test-content-dialog")
                    .open(self.open)
                    .title("Confirm Action")
                    .accessibility_label("Confirm Action Dialog")
                    .accessibility_id("test.dialog")
                    .body(div().child("Are you sure you want to proceed?"))
                    .primary_button_text("Apply")
                    .primary_button_accessibility_id("test.dialog.primary")
                    .secondary_button_text("Alternate")
                    .secondary_button_accessibility_id("test.dialog.secondary")
                    .close_button_text("Cancel")
                    .close_button_accessibility_id("test.dialog.close")
                    .default_button(self.default_button)
                    .on_primary(move |_, cx| {
                        events_p.borrow_mut().push("primary".to_owned());
                        ep.update(cx, |this, cx| {
                            this.open = false;
                            cx.notify();
                        });
                    })
                    .on_secondary(move |_, cx| {
                        events_s.borrow_mut().push("secondary".to_owned());
                        es.update(cx, |this, cx| {
                            this.open = false;
                            cx.notify();
                        });
                    })
                    .on_close(move |_, cx| {
                        events_c.borrow_mut().push("close".to_owned());
                        ec.update(cx, |this, cx| {
                            this.open = false;
                            cx.notify();
                        });
                    })
                    .on_open_change(move |open, _, cx| {
                        e_change.update(cx, |this, cx| {
                            this.open = open;
                            cx.notify();
                        });
                    }),
            );

        if self.high_contrast {
            ThemeScope::new(inner)
                .theme(WinUiTheme::high_contrast())
                .density(Density::Compact)
                .direction(Direction::Rtl)
                .into_any_element()
        } else {
            inner.into_any_element()
        }
    }
}

#[gpui::test]
fn content_dialog_routes_buttons_enter_escape_and_restores_focus(cx: &mut TestAppContext) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light(), cx);
        set_reduce_motion_preference(ReduceMotionPreference::Reduce, cx);
    });

    let events = Rc::new(RefCell::new(Vec::new()));
    let events_clone = events.clone();
    let view_slot: Rc<RefCell<Option<Entity<DialogHarness>>>> = Rc::new(RefCell::new(None));
    let view_slot_clone = view_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let entity = cx.new(|cx| DialogHarness {
                    trigger_focus: cx.focus_handle(),
                    open: false,
                    default_button: ContentDialogButton::Primary,
                    events: events_clone,
                    high_contrast: false,
                });
                *view_slot_clone.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let view = view_slot.borrow().clone().unwrap();
        let trigger_focus = view.read(cx).trigger_focus.clone();
        trigger_focus.focus(window, cx);
        window.render_frame(cx);
        assert!(trigger_focus.is_focused(window));

        // Open dialog by clicking trigger.
        window.click("open-dialog-btn", cx);
        window.render_frame(cx);
        let dialog = window.find("test-content-dialog");
        assert_eq!(dialog.role(), Some(Role::Dialog));
        assert_eq!(dialog.label(), Some("Confirm Action Dialog"));

        // Enter submits Primary default button and closes dialog.
        window.press("enter", cx);
        window.render_frame(cx);
        assert_eq!(events.borrow().as_slice(), ["primary"]);
        assert!(window.try_find("test-content-dialog").is_none());
        assert!(trigger_focus.is_focused(window));

        // Re-open and press Escape -> routes to Close and restores focus.
        view.update(cx, |v, cx| {
            v.open = true;
            cx.notify();
        });
        window.render_frame(cx);
        assert!(window.try_find("test-content-dialog").is_some());
        window.press("escape", cx);
        window.render_frame(cx);
        assert_eq!(events.borrow().as_slice(), ["primary", "close"]);
        assert!(window.try_find("test-content-dialog").is_none());
        assert!(trigger_focus.is_focused(window));

        // Re-open in HighContrast + Compact + RTL and click Secondary button directly.
        view.update(cx, |v, cx| {
            v.high_contrast = true;
            v.default_button = ContentDialogButton::Secondary;
            v.open = true;
            cx.notify();
        });
        window.render_frame(cx);
        let secondary = window.find_by_label("Alternate");
        assert_eq!(secondary.role(), Some(Role::Button));
        window.click(child_id("test-content-dialog", "secondary"), cx);
        window.render_frame(cx);
        assert_eq!(
            events.borrow().as_slice(),
            ["primary", "close", "secondary"]
        );
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// 2. Flyout tests
// ---------------------------------------------------------------------------

struct FlyoutHarness {
    open: bool,
    observed_scope: Rc<RefCell<Option<(ThemeMode, Density, Direction)>>>,
    inner_clicks: Rc<RefCell<usize>>,
    open_changes: Rc<RefCell<Vec<bool>>>,
}

impl Render for FlyoutHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let observed = self.observed_scope.clone();
        let clicks = self.inner_clicks.clone();
        let changes = self.open_changes.clone();

        ThemeScope::new(
            div().size_full().p(px(24.0)).child(
                Flyout::new("test-flyout")
                    .open(self.open)
                    .placement(FlyoutPlacement::BottomStart)
                    .accessibility_label("Scoped Actions Flyout")
                    .accessibility_id("test.flyout")
                    .on_open_change(move |open, _, cx| {
                        changes.borrow_mut().push(open);
                        entity.update(cx, |this, cx| {
                            this.open = open;
                            cx.notify();
                        });
                    })
                    .trigger_interactive(
                        BaseButton::new("flyout-trigger")
                            .accessibility_label("Open Scoped Flyout")
                            .accessibility_id("test.flyout.trigger")
                            .w(px(140.0))
                            .h(px(32.0))
                            .child("Show Flyout"),
                    )
                    .content(move |_, _, _| {
                        let observed = observed.clone();
                        let clicks = clicks.clone();
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(canvas(
                                move |_, window, cx| {
                                    let t = current_winui_theme(window, cx);
                                    *observed.borrow_mut() =
                                        Some((t.mode(), t.layout.density, t.layout.direction));
                                },
                                |_, _, _, _| {},
                            ))
                            .child(
                                BaseButton::new("flyout-inner-btn")
                                    .accessibility_label("Execute Flyout Action")
                                    .accessibility_id("test.flyout.action")
                                    .w(px(120.0))
                                    .h(px(28.0))
                                    .on_click(move |_, _, _| {
                                        *clicks.borrow_mut() += 1;
                                    })
                                    .child("Do Action"),
                            )
                    }),
            ),
        )
        .theme(WinUiTheme::dark())
        .density(Density::Compact)
        .direction(Direction::Rtl)
    }
}

#[gpui::test]
fn flyout_opens_dismisses_on_escape_and_inherits_theme_scope(cx: &mut TestAppContext) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light(), cx);
    });

    let observed_scope = Rc::new(RefCell::new(None));
    let inner_clicks = Rc::new(RefCell::new(0));
    let open_changes = Rc::new(RefCell::new(Vec::new()));

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, {
                let observed_scope = observed_scope.clone();
                let inner_clicks = inner_clicks.clone();
                let open_changes = open_changes.clone();
                move |_, cx| {
                    cx.new(|_| FlyoutHarness {
                        open: false,
                        observed_scope,
                        inner_clicks,
                        open_changes,
                    })
                }
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find("flyout-inner-btn").is_none());
        assert_eq!(window.find("flyout-trigger").expanded(), Some(false));

        // Click trigger -> opens flyout (needs extra frame for Popover anchor measurement).
        window.click("flyout-trigger", cx);
        window.render_frame(cx);
        window.render_frame(cx);

        assert_eq!(window.find("flyout-trigger").expanded(), Some(true));
        assert!(window.try_find("flyout-inner-btn").is_some());
        assert_eq!(
            *observed_scope.borrow(),
            Some((ThemeMode::Dark, Density::Compact, Direction::Rtl))
        );

        // Click inside flyout -> action fires.
        window.click("flyout-inner-btn", cx);
        assert_eq!(*inner_clicks.borrow(), 1);

        // Escape dismisses flyout.
        window.press("escape", cx);
        window.render_frame(cx);
        assert!(window.try_find("flyout-inner-btn").is_none());
        assert_eq!(open_changes.borrow().as_slice(), [true, false]);
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// 3. MenuFlyout tests
// ---------------------------------------------------------------------------

struct MenuHarness {
    open: bool,
    word_wrap: bool,
    sort: SharedString,
    commands: Rc<RefCell<Vec<String>>>,
}

impl Render for MenuHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let c_save = self.commands.clone();
        let c_wrap = self.commands.clone();
        let c_radio = self.commands.clone();
        let c_sub = self.commands.clone();

        let e_open = entity.clone();
        let e_wrap = entity.clone();
        let e_radio = entity.clone();

        div().size_full().p(px(24.0)).child(
            MenuFlyout::new("test-menu")
                .open(self.open)
                .accessibility_label("Editor Context Menu")
                .accessibility_id("test.menu")
                .on_open_change(move |open, _, cx| {
                    e_open.update(cx, |this, cx| {
                        this.open = open;
                        cx.notify();
                    });
                })
                .trigger(
                    BaseButton::new("menu-trigger")
                        .accessibility_label("Open Test Menu")
                        .accessibility_id("test.menu.trigger")
                        .w(px(120.0))
                        .h(px(32.0))
                        .child("Menu"),
                )
                .item(
                    MenuFlyoutItem::new("item-save", "Save")
                        .icon(IconName::Save)
                        .accelerator("Ctrl+S")
                        .accessibility_label("Save File")
                        .accessibility_id("test.menu.save")
                        .on_click(move |_, _| {
                            c_save.borrow_mut().push("save".to_owned());
                        }),
                )
                .toggle_item(
                    ToggleMenuFlyoutItem::new("item-wrap", "Word Wrap", self.word_wrap)
                        .accessibility_label("Toggle Word Wrap")
                        .accessibility_id("test.menu.wrap")
                        .on_change(move |next, _, cx| {
                            c_wrap.borrow_mut().push(format!("wrap:{next}"));
                            e_wrap.update(cx, |this, cx| {
                                this.word_wrap = next;
                                cx.notify();
                            });
                        }),
                )
                .separator()
                .radio_item(
                    RadioMenuFlyoutItem::new(
                        "item-sort-date",
                        "Sort by Date",
                        "sort",
                        self.sort.as_ref() == "date",
                    )
                    .accessibility_label("Sort by Date")
                    .accessibility_id("test.menu.sort-date")
                    .on_select(move |_, cx| {
                        c_radio.borrow_mut().push("sort:date".to_owned());
                        e_radio.update(cx, |this, cx| {
                            this.sort = SharedString::from("date");
                            cx.notify();
                        });
                    }),
                )
                .sub_item(
                    MenuFlyoutSubItem::new("item-export", "Export")
                        .icon(IconName::Share)
                        .accessibility_label("Export Submenu")
                        .accessibility_id("test.menu.export")
                        .item(
                            MenuFlyoutItem::new("item-export-pdf", "Export PDF")
                                .accessibility_label("Export PDF Document")
                                .accessibility_id("test.menu.export.pdf")
                                .on_click(move |_, _| {
                                    c_sub.borrow_mut().push("export:pdf".to_owned());
                                }),
                        ),
                ),
        )
    }
}

#[gpui::test]
fn menu_flyout_items_toggle_radio_submenu_and_keyboard_navigation(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));

    let commands = Rc::new(RefCell::new(Vec::new()));
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, {
                let commands = commands.clone();
                move |_, cx| {
                    cx.new(|_| MenuHarness {
                        open: false,
                        word_wrap: false,
                        sort: SharedString::from("name"),
                        commands,
                    })
                }
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        // Open menu & click toggle item.
        window.click("menu-trigger", cx);
        window.render_frame(cx);
        window.render_frame(cx);
        let wrap = window.find("item-wrap");
        assert_eq!(wrap.role(), Some(Role::MenuItemCheckBox));
        assert_eq!(wrap.checked(), Some(false));
        window.click("item-wrap", cx);
        window.render_frame(cx);
        assert_eq!(commands.borrow().as_slice(), ["wrap:true"]);

        // Re-open menu -> verify toggled state updated, then click radio item.
        window.click("menu-trigger", cx);
        window.render_frame(cx);
        window.render_frame(cx);
        assert_eq!(window.find("item-wrap").checked(), Some(true));
        let radio = window.find("item-sort-date");
        assert_eq!(radio.role(), Some(Role::MenuItemRadio));
        assert_eq!(radio.checked(), Some(false));
        window.click("item-sort-date", cx);
        window.render_frame(cx);
        assert_eq!(commands.borrow().as_slice(), ["wrap:true", "sort:date"]);

        // Re-open menu -> open cascading submenu -> activate Export PDF.
        window.click("menu-trigger", cx);
        window.render_frame(cx);
        window.render_frame(cx);
        assert_eq!(window.find("item-export").expanded(), Some(false));
        window.click("item-export", cx);
        window.render_frame(cx);
        window.render_frame(cx);
        assert_eq!(window.find("item-export").expanded(), Some(true));
        assert!(window.try_find("item-export-pdf").is_some());
        window.click("item-export-pdf", cx);
        window.render_frame(cx);
        assert_eq!(
            commands.borrow().as_slice(),
            ["wrap:true", "sort:date", "export:pdf"]
        );

        // Re-open menu -> keyboard Down + Enter activates first command ("save").
        window.click("menu-trigger", cx);
        window.render_frame(cx);
        window.render_frame(cx);
        window.press("down", cx);
        window.press("enter", cx);
        window.render_frame(cx);
        assert_eq!(
            commands.borrow().as_slice(),
            ["wrap:true", "sort:date", "export:pdf", "save"]
        );
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// 4. TeachingTip tests
// ---------------------------------------------------------------------------

struct TeachingTipHarness {
    targeted_open: bool,
    floating_open: bool,
    events: Rc<RefCell<Vec<String>>>,
}

impl Render for TeachingTipHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let ev_a = self.events.clone();
        let ev_c = self.events.clone();
        let ev_f = self.events.clone();
        let e_t_change = entity.clone();
        let e_f_change = entity.clone();

        div()
            .size_full()
            .p(px(40.0))
            .child(
                TeachingTip::new("targeted-tip")
                    .open(self.targeted_open)
                    .placement(TeachingTipPlacement::Bottom)
                    .icon(IconName::Sparkle)
                    .title("Feature Spotlight")
                    .subtitle("Try the new WinUI 3 Fluent callout.")
                    .hero_content(div().h(px(24.0)).child("Hero"))
                    .accessibility_label("Targeted Feature Tip")
                    .accessibility_id("test.tip.targeted")
                    .action_button("Try Now", move |_, _| {
                        ev_a.borrow_mut().push("targeted:action".to_owned());
                    })
                    .close_button("Dismiss", move |_, _| {
                        ev_c.borrow_mut().push("targeted:close".to_owned());
                    })
                    .on_open_change(move |open, _, cx| {
                        e_t_change.update(cx, |this, cx| {
                            this.targeted_open = open;
                            cx.notify();
                        });
                    })
                    .target(
                        BaseButton::new("tip-target")
                            .accessibility_label("Tip Anchor Target")
                            .w(px(120.0))
                            .h(px(32.0))
                            .child("Target"),
                    ),
            )
            .child(
                TeachingTip::new("floating-tip")
                    .open(self.floating_open)
                    .is_light_dismiss_enabled(true)
                    .title("Floating Tip")
                    .subtitle("Press Escape to light-dismiss.")
                    .accessibility_label("Floating Callout Tip")
                    .accessibility_id("test.tip.floating")
                    .on_close(move |_, _| {
                        ev_f.borrow_mut().push("floating:close".to_owned());
                    })
                    .on_open_change(move |open, _, cx| {
                        e_f_change.update(cx, |this, cx| {
                            this.floating_open = open;
                            cx.notify();
                        });
                    }),
            )
    }
}

#[gpui::test]
fn teaching_tip_targeted_and_non_targeted_actions_and_light_dismiss(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));

    let events = Rc::new(RefCell::new(Vec::new()));
    let view_slot: Rc<RefCell<Option<Entity<TeachingTipHarness>>>> = Rc::new(RefCell::new(None));
    let view_slot_clone = view_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, {
                let events = events.clone();
                move |_, cx| {
                    let entity = cx.new(|_| TeachingTipHarness {
                        targeted_open: true,
                        floating_open: false,
                        events,
                    });
                    *view_slot_clone.borrow_mut() = Some(entity.clone());
                    entity
                }
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.render_frame(cx);

        let tip = window.find(child_id("targeted-tip", "surface"));
        assert_eq!(tip.role(), Some(Role::Dialog));
        assert_eq!(tip.label(), Some("Targeted Feature Tip"));

        window.click(child_id("targeted-tip", "action"), cx);
        window.click(child_id("targeted-tip", "close"), cx);
        window.render_frame(cx);
        assert!(
            window
                .try_find(child_id("targeted-tip", "surface"))
                .is_none()
        );
        assert_eq!(
            events.borrow().as_slice(),
            ["targeted:action", "targeted:close"]
        );

        // Open non-targeted floating tip and close via Escape.
        let view = view_slot.borrow().clone().unwrap();
        view.update(cx, |v, cx| {
            v.floating_open = true;
            cx.notify();
        });
        window.render_frame(cx);
        assert!(
            window
                .try_find(child_id("floating-tip", "surface"))
                .is_some()
        );
        window.click(child_id("floating-tip", "surface"), cx);
        window.press("escape", cx);
        window.render_frame(cx);
        assert!(
            window
                .try_find(child_id("floating-tip", "surface"))
                .is_none()
        );
        assert_eq!(
            events.borrow().as_slice(),
            ["targeted:action", "targeted:close", "floating:close"]
        );
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// 5. NavigationView tests
// ---------------------------------------------------------------------------

#[test]
fn navigation_view_auto_breakpoints_match_winui_spec() {
    assert_eq!(
        NavigationViewPaneDisplayMode::Auto.resolve_for_width(640.0),
        NavigationViewPaneDisplayMode::LeftMinimal
    );
    assert_eq!(
        NavigationViewPaneDisplayMode::Auto.resolve_for_width(641.0),
        NavigationViewPaneDisplayMode::LeftCompact
    );
    assert_eq!(
        NavigationViewPaneDisplayMode::Auto.resolve_for_width(1007.0),
        NavigationViewPaneDisplayMode::LeftCompact
    );
    assert_eq!(
        NavigationViewPaneDisplayMode::Auto.resolve_for_width(1008.0),
        NavigationViewPaneDisplayMode::Left
    );
}

struct NavViewHarness {
    mode: NavigationViewPaneDisplayMode,
    selected: SharedString,
    back_presses: Rc<RefCell<usize>>,
    pane_changes: Rc<RefCell<Vec<bool>>>,
}

impl Render for NavViewHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let back_presses = self.back_presses.clone();
        let pane_changes = self.pane_changes.clone();

        div().size_full().child(
            NavigationView::new("test-nav")
                .pane_display_mode(self.mode)
                .is_back_button_visible(true)
                .is_back_enabled(true)
                .selected_key(self.selected.clone())
                .accessibility_label("App Navigation")
                .accessibility_id("test.nav")
                .item_header("Main")
                .item(
                    NavigationViewItem::new("home", "Home")
                        .icon(IconName::Home)
                        .info_badge_count(5)
                        .accessibility_label("Nav Home")
                        .accessibility_id("test.nav.home"),
                )
                .item(
                    NavigationViewItem::new("projects", "Projects")
                        .icon(IconName::Folder)
                        .accessibility_label("Nav Projects")
                        .accessibility_id("test.nav.projects")
                        .child(
                            NavigationViewItem::new("alpha", "Alpha")
                                .accessibility_label("Nav Alpha")
                                .accessibility_id("test.nav.alpha"),
                        ),
                )
                .item_separator()
                .footer_item(
                    NavigationViewItem::new("settings", "Settings")
                        .icon(IconName::Settings)
                        .info_badge("New")
                        .accessibility_label("Nav Settings")
                        .accessibility_id("test.nav.settings"),
                )
                .on_select(move |key, _, cx| {
                    let key = key.clone();
                    entity.update(cx, |this, cx| {
                        this.selected = key;
                        cx.notify();
                    });
                })
                .on_back_requested(move |_, _| {
                    *back_presses.borrow_mut() += 1;
                })
                .on_pane_open_change(move |open, _, _| {
                    pane_changes.borrow_mut().push(open);
                })
                .content(div().child(format!("Page: {}", self.selected))),
        )
    }
}

#[gpui::test]
fn navigation_view_hierarchy_footer_back_toggle_and_modes(cx: &mut TestAppContext) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light(), cx);
        set_reduce_motion_preference(ReduceMotionPreference::Reduce, cx);
    });

    let back_presses = Rc::new(RefCell::new(0));
    let pane_changes = Rc::new(RefCell::new(Vec::new()));
    let view_slot: Rc<RefCell<Option<Entity<NavViewHarness>>>> = Rc::new(RefCell::new(None));
    let view_slot_clone = view_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, {
                let back_presses = back_presses.clone();
                let pane_changes = pane_changes.clone();
                move |_, cx| {
                    let entity = cx.new(|_| NavViewHarness {
                        mode: NavigationViewPaneDisplayMode::Left,
                        selected: SharedString::from("home"),
                        back_presses,
                        pane_changes,
                    });
                    *view_slot_clone.borrow_mut() = Some(entity.clone());
                    entity
                }
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find_by_label("Nav Home").selected(), Some(true));
        assert_eq!(window.find_by_label("Nav Projects").expanded(), Some(false));
        assert!(window.try_find_by_label("Nav Alpha").is_none());

        // Click Back button.
        window.click(child_id("test-nav", "back"), cx);
        assert_eq!(*back_presses.borrow(), 1);

        // Expand hierarchical Projects item -> Alpha child appears -> select Alpha.
        window.click(nested_id("test-nav", "nav-item", "projects"), cx);
        window.render_frame(cx);
        assert_eq!(window.find_by_label("Nav Projects").expanded(), Some(true));
        assert!(window.try_find_by_label("Nav Alpha").is_some());

        window.click(nested_id("test-nav", "nav-item", "alpha"), cx);
        window.render_frame(cx);
        assert_eq!(window.find_by_label("Nav Alpha").selected(), Some(true));

        // Select footer Settings item.
        window.click(nested_id("test-nav", "nav-item", "settings"), cx);
        window.render_frame(cx);
        assert_eq!(window.find_by_label("Nav Settings").selected(), Some(true));

        // Toggle pane closed -> callback records false.
        window.click(child_id("test-nav", "pane-toggle"), cx);
        assert_eq!(pane_changes.borrow().as_slice(), [false]);

        // Verify Top and LeftMinimal modes render cleanly.
        let view = view_slot.borrow().clone().unwrap();
        for mode in [
            NavigationViewPaneDisplayMode::LeftCompact,
            NavigationViewPaneDisplayMode::Top,
            NavigationViewPaneDisplayMode::LeftMinimal,
        ] {
            view.update(cx, |v, cx| {
                v.mode = mode;
                cx.notify();
            });
            window.render_frame(cx);
            assert!(window.try_find("test-nav").is_some());
        }
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// 6. BreadcrumbBar tests
// ---------------------------------------------------------------------------

struct BreadcrumbHarness {
    clicked: Rc<RefCell<Vec<(usize, String)>>>,
}

impl Render for BreadcrumbHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let clicked = self.clicked.clone();
        div().size_full().p(px(24.0)).child(
            BreadcrumbBar::new("test-bc")
                .max_visible_items(2)
                .accessibility_label("Test Path")
                .accessibility_id("test.bc")
                .item(BreadcrumbItem::new("root", "Root").accessibility_label("Crumb Root"))
                .item(BreadcrumbItem::new("src", "Src").accessibility_label("Crumb Src"))
                .item(BreadcrumbItem::new("ui", "UI").accessibility_label("Crumb UI"))
                .item(BreadcrumbItem::new("nav", "Nav").accessibility_label("Crumb Nav"))
                .on_item_click(move |index, key, _, _| {
                    clicked.borrow_mut().push((index, key.to_string()));
                }),
        )
    }
}

#[gpui::test]
fn breadcrumb_bar_overflow_menu_and_inline_clicks(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));

    let clicked = Rc::new(RefCell::new(Vec::new()));
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, {
                let clicked = clicked.clone();
                move |_, cx| cx.new(|_| BreadcrumbHarness { clicked })
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        // Only trailing 2 items ("UI", "Nav") are inline; "Root" and "Src" are in overflow menu.
        assert!(window.try_find_by_label("Crumb UI").is_some());
        assert!(window.try_find_by_label("Crumb Nav").is_some());
        assert!(window.try_find_by_label("Crumb Root").is_none());

        // Click inline item "UI" (original index 2).
        window.click(child_id("test-bc", "item-2"), cx);
        assert_eq!(clicked.borrow().as_slice(), [(2, "ui".to_owned())]);

        // Click overflow ellipsis button -> opens MenuFlyout -> click "Crumb Root" (index 0).
        window.click(child_id("test-bc", "overflow-trigger"), cx);
        window.render_frame(cx);
        window.render_frame(cx);
        assert!(window.try_find_by_label("Crumb Root").is_some());
        window.click(child_id("test-bc", "overflow-item-0"), cx);
        window.render_frame(cx);
        assert_eq!(
            clicked.borrow().as_slice(),
            [(2, "ui".to_owned()), (0, "root".to_owned())]
        );
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// 7. TabView tests
// ---------------------------------------------------------------------------

struct TabViewHarness {
    tabs: Vec<(SharedString, SharedString, bool)>,
    selected: SharedString,
    width_mode: TabWidthMode,
    added_count: usize,
}

impl Render for TabViewHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let e_sel = cx.entity();
        let e_close = cx.entity();
        let e_add = cx.entity();

        let mut tv = TabView::new("test-tabview")
            .selected_key(self.selected.clone())
            .tab_width_mode(self.width_mode)
            .accessibility_label("Test Documents")
            .accessibility_id("test.tabview")
            .on_select(move |key, _, cx| {
                let key = key.clone();
                e_sel.update(cx, |this, cx| {
                    this.selected = key;
                    cx.notify();
                });
            })
            .on_close_tab(move |key, _, cx| {
                let key = key.clone();
                e_close.update(cx, |this, cx| {
                    if let Some(pos) = this.tabs.iter().position(|(k, _, _)| k == &key) {
                        this.tabs.remove(pos);
                        if this.selected == key
                            && let Some((fallback, _, _)) = this.tabs.first()
                        {
                            this.selected = fallback.clone();
                        }
                    }
                    cx.notify();
                });
            })
            .on_add_tab(move |_, cx| {
                e_add.update(cx, |this, cx| {
                    this.added_count += 1;
                    let key = SharedString::from(format!("new-{}", this.added_count));
                    let title = SharedString::from(format!("New {}", this.added_count));
                    this.tabs.push((key.clone(), title, true));
                    this.selected = key;
                    cx.notify();
                });
            })
            .content(div().child(format!("Active: {}", self.selected)));

        for (key, title, closable) in &self.tabs {
            tv = tv.tab(
                TabViewItem::new(key.clone(), title.clone())
                    .icon(IconName::Document)
                    .closable(*closable)
                    .accessibility_label(SharedString::from(format!("Doc {title}"))),
            );
        }
        div().size_full().p(px(16.0)).child(tv)
    }
}

#[gpui::test]
fn tab_view_select_add_close_and_ctrl_shortcuts(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));

    let view_slot: Rc<RefCell<Option<Entity<TabViewHarness>>>> = Rc::new(RefCell::new(None));
    let view_slot_clone = view_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let entity = cx.new(|_| TabViewHarness {
                    tabs: vec![
                        (SharedString::from("t1"), SharedString::from("One"), false),
                        (SharedString::from("t2"), SharedString::from("Two"), true),
                        (SharedString::from("t3"), SharedString::from("Three"), true),
                    ],
                    selected: SharedString::from("t1"),
                    width_mode: TabWidthMode::Equal,
                    added_count: 0,
                });
                *view_slot_clone.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find_by_label("Doc One").selected(), Some(true));

        // Click second tab -> selects t2.
        window.click(nested_id("test-tabview", "tab", "t2"), cx);
        window.render_frame(cx);
        assert_eq!(window.find_by_label("Doc Two").selected(), Some(true));

        // Ctrl+Tab cycles to t3.
        window.press("ctrl-tab", cx);
        window.render_frame(cx);
        assert_eq!(window.find_by_label("Doc Three").selected(), Some(true));

        // Ctrl+W closes active closable tab t3 -> falls back to t1.
        window.press("ctrl-w", cx);
        window.render_frame(cx);
        assert!(window.try_find_by_label("Doc Three").is_none());
        assert_eq!(window.find_by_label("Doc One").selected(), Some(true));

        // Add tab button adds "New 1" and selects it.
        window.click(child_id("test-tabview", "add-tab"), cx);
        window.render_frame(cx);
        assert_eq!(window.find_by_label("Doc New 1").selected(), Some(true));

        // Close button on t2 removes t2.
        window.click(nested_id("test-tabview", "close", "t2"), cx);
        window.render_frame(cx);
        assert!(window.try_find_by_label("Doc Two").is_none());

        // Verify SizeToContent and Compact modes render cleanly.
        let view = view_slot.borrow().clone().unwrap();
        for mode in [TabWidthMode::SizeToContent, TabWidthMode::Compact] {
            view.update(cx, |v, cx| {
                v.width_mode = mode;
                cx.notify();
            });
            window.render_frame(cx);
        }
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// 8. SelectorBar & Pivot tests
// ---------------------------------------------------------------------------

struct SelectorPivotHarness {
    selector_key: SharedString,
    pivot_key: SharedString,
}

impl Render for SelectorPivotHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let e_sel = cx.entity();
        let e_piv = cx.entity();

        div()
            .size_full()
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(
                SelectorBar::new("test-selector")
                    .selected_key(self.selector_key.clone())
                    .accessibility_label("View Filter")
                    .accessibility_id("test.selector")
                    .item(
                        SelectorBarItem::new("all", "All")
                            .accessibility_label("Filter All")
                            .accessibility_id("test.selector.all"),
                    )
                    .item(
                        SelectorBarItem::new("locked", "Locked")
                            .disabled(true)
                            .accessibility_label("Filter Locked")
                            .accessibility_id("test.selector.locked"),
                    )
                    .item(
                        SelectorBarItem::new("recent", "Recent")
                            .accessibility_label("Filter Recent")
                            .accessibility_id("test.selector.recent"),
                    )
                    .on_select(move |key, _, cx| {
                        let key = key.clone();
                        e_sel.update(cx, |this, cx| {
                            this.selector_key = key;
                            cx.notify();
                        });
                    }),
            )
            .child(
                Pivot::new("test-pivot")
                    .title("Details")
                    .selected_key(self.pivot_key.clone())
                    .accessibility_label("Details Pivot")
                    .accessibility_id("test.pivot")
                    .item(
                        PivotItem::new("info", "Info")
                            .accessibility_label("Pivot Info")
                            .accessibility_id("test.pivot.info"),
                    )
                    .item(
                        PivotItem::new("disabled", "Disabled")
                            .disabled(true)
                            .accessibility_label("Pivot Disabled")
                            .accessibility_id("test.pivot.disabled"),
                    )
                    .item(
                        PivotItem::new("history", "History")
                            .accessibility_label("Pivot History")
                            .accessibility_id("test.pivot.history"),
                    )
                    .on_select(move |key, _, cx| {
                        let key = key.clone();
                        e_piv.update(cx, |this, cx| {
                            this.pivot_key = key;
                            cx.notify();
                        });
                    })
                    .content(div().child(format!("Pivot: {}", self.pivot_key))),
            )
    }
}

#[gpui::test]
fn selector_bar_and_pivot_selection_disabled_skip_and_roving_keyboard(cx: &mut TestAppContext) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light(), cx);
        set_reduce_motion_preference(ReduceMotionPreference::Reduce, cx);
    });

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, |_, cx| {
                cx.new(|_| SelectorPivotHarness {
                    selector_key: SharedString::from("all"),
                    pivot_key: SharedString::from("info"),
                })
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find_by_label("Filter All").selected(), Some(true));
        assert_eq!(window.find_by_label("Filter Locked").disabled(), Some(true));
        assert_eq!(window.find_by_label("Pivot Info").selected(), Some(true));
        assert_eq!(
            window.find_by_label("Pivot Disabled").disabled(),
            Some(true)
        );

        // Clicking disabled SelectorBar item does not select it.
        window.click(nested_id("test-selector", "item", "locked"), cx);
        window.render_frame(cx);
        assert_eq!(window.find_by_label("Filter All").selected(), Some(true));

        // Focus "Filter All", press Right (skips disabled "Locked" -> focuses "Recent"), press Enter -> selects "Recent".
        window.click(nested_id("test-selector", "item", "all"), cx);
        window.press("right", cx);
        window.press("enter", cx);
        window.render_frame(cx);
        assert_eq!(window.find_by_label("Filter Recent").selected(), Some(true));

        // Focus "Pivot Info", press End (focuses "Pivot History"), press Space -> selects "Pivot History".
        window.click(nested_id("test-pivot", "header", "info"), cx);
        window.press("end", cx);
        window.press("space", cx);
        window.render_frame(cx);
        assert_eq!(window.find_by_label("Pivot History").selected(), Some(true));
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// 9. Wave 3D: ContentDialog motion, NavigationView Minimal scrim + Compact
//    tooltips + WinUiStrings + pill glide, TabView overflow scroll buttons
// ---------------------------------------------------------------------------

#[gpui::test]
fn content_dialog_entrance_exit_animation_and_reduced_motion(cx: &mut TestAppContext) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light(), cx);
        set_reduce_motion_preference(ReduceMotionPreference::Allow, cx);
    });

    let events = Rc::new(RefCell::new(Vec::new()));
    let view_slot: Rc<RefCell<Option<Entity<DialogHarness>>>> = Rc::new(RefCell::new(None));
    let view_slot_clone = view_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, {
                let events = events.clone();
                move |_, cx| {
                    let entity = cx.new(|cx| DialogHarness {
                        trigger_focus: cx.focus_handle(),
                        open: false,
                        default_button: ContentDialogButton::Primary,
                        events,
                        high_contrast: false,
                    });
                    *view_slot_clone.borrow_mut() = Some(entity.clone());
                    entity
                }
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let view = view_slot.borrow().clone().unwrap();
        let trigger_focus = view.read(cx).trigger_focus.clone();
        trigger_focus.focus(window, cx);
        window.render_frame(cx);

        // Open under normal motion: dialog mounts and animates scale (1.05 -> 1.0) + scrim fade.
        view.update(cx, |v, cx| {
            v.open = true;
            cx.notify();
        });
        window.render_frame(cx);
        assert_eq!(
            window.find("test-content-dialog").role(),
            Some(Role::Dialog)
        );
        // Advance several animation frames without panic.
        for _ in 0..4 {
            window.render_frame(cx);
        }

        // Escape dismisses dialog: modal role & focus restore immediately even while exit fades.
        window.press("escape", cx);
        window.render_frame(cx);
        assert_eq!(events.borrow().as_slice(), ["close"]);
        assert!(window.try_find("test-content-dialog").is_none());
        assert!(trigger_focus.is_focused(window));
        for _ in 0..4 {
            window.render_frame(cx);
        }

        // Switch to reduced motion and verify instant open/close settlement.
        set_reduce_motion_preference(ReduceMotionPreference::Reduce, cx);
        view.update(cx, |v, cx| {
            v.open = true;
            cx.notify();
        });
        window.render_frame(cx);
        assert!(window.try_find("test-content-dialog").is_some());
        window.press("escape", cx);
        window.render_frame(cx);
        assert!(window.try_find("test-content-dialog").is_none());
        assert!(
            window
                .try_find(child_id("test-content-dialog", "exit-transition"))
                .is_none()
        );
    })
    .unwrap();
}

struct NavFidelityHarness {
    mode: NavigationViewPaneDisplayMode,
    selected: SharedString,
    pane_changes: Rc<RefCell<Vec<bool>>>,
}

impl Render for NavFidelityHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let pane_changes = self.pane_changes.clone();
        let strings = WinUiStrings::default()
            .back("Zurück")
            .open_navigation("Menü öffnen")
            .close_navigation("Menü schließen")
            .settings("Einstellungen");

        ThemeScope::new(
            div().size_full().child(
                NavigationView::new("fidelity-nav")
                    .pane_display_mode(self.mode)
                    .is_back_button_visible(true)
                    .is_back_enabled(true)
                    .is_settings_visible(true)
                    .selected_key(self.selected.clone())
                    .accessibility_id("fidelity.nav")
                    .item(NavigationViewItem::new("home", "Home").icon(IconName::Home))
                    .item(NavigationViewItem::new("library", "Library").icon(IconName::Folder))
                    .on_select(move |key, _, cx| {
                        let key = key.clone();
                        entity.update(cx, |this, cx| {
                            this.selected = key;
                            cx.notify();
                        });
                    })
                    .on_pane_open_change(move |open, _, _| {
                        pane_changes.borrow_mut().push(open);
                    })
                    .content(div().child(format!("View: {}", self.selected))),
            ),
        )
        .strings(strings)
    }
}

#[gpui::test]
fn navigation_view_minimal_scrim_compact_tooltips_pill_glide_and_winui_strings(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light(), cx);
        set_reduce_motion_preference(ReduceMotionPreference::Allow, cx);
    });

    let pane_changes = Rc::new(RefCell::new(Vec::new()));
    let view_slot: Rc<RefCell<Option<Entity<NavFidelityHarness>>>> = Rc::new(RefCell::new(None));
    let view_slot_clone = view_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, {
                let pane_changes = pane_changes.clone();
                move |_, cx| {
                    let entity = cx.new(|_| NavFidelityHarness {
                        mode: NavigationViewPaneDisplayMode::Left,
                        selected: SharedString::from("home"),
                        pane_changes,
                    });
                    *view_slot_clone.borrow_mut() = Some(entity.clone());
                    entity
                }
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        // Localized WinUiStrings for Back, Pane Toggle, and built-in Settings footer item.
        assert_eq!(
            window.find(child_id("fidelity-nav", "back")).label(),
            Some("Zurück")
        );
        assert_eq!(
            window.find(child_id("fidelity-nav", "pane-toggle")).label(),
            Some("Menü schließen")
        );
        assert_eq!(
            window
                .find(nested_id("fidelity-nav", "nav-item", "settings"))
                .label(),
            Some("Einstellungen")
        );

        // Switch selection across items under normal motion (exercises PointToPoint pill glide).
        window.click(nested_id("fidelity-nav", "nav-item", "library"), cx);
        window.render_frame(cx);
        window.render_frame(cx);
        assert_eq!(
            window
                .find(nested_id("fidelity-nav", "nav-item", "library"))
                .selected(),
            Some(true)
        );
        window.click(nested_id("fidelity-nav", "nav-item", "settings"), cx);
        window.render_frame(cx);
        assert_eq!(
            window
                .find(nested_id("fidelity-nav", "nav-item", "settings"))
                .selected(),
            Some(true)
        );

        // Switch to LeftMinimal -> open pane -> verify Smoke scrim renders and click dismisses it.
        set_reduce_motion_preference(ReduceMotionPreference::Reduce, cx);
        let view = view_slot.borrow().clone().unwrap();
        view.update(cx, |v, cx| {
            v.mode = NavigationViewPaneDisplayMode::LeftMinimal;
            cx.notify();
        });
        window.render_frame(cx);
        // Collapsed minimal mode has no scrim yet, toggle button reads "Menü öffnen".
        assert!(
            window
                .try_find(child_id("fidelity-nav", "minimal-scrim"))
                .is_none()
        );
        assert_eq!(
            window.find(child_id("fidelity-nav", "pane-toggle")).label(),
            Some("Menü öffnen")
        );

        // Open Minimal overlay pane -> Smoke scrim mounts with localized close label.
        window.click(child_id("fidelity-nav", "pane-toggle"), cx);
        window.render_frame(cx);
        let scrim = window.find(child_id("fidelity-nav", "minimal-scrim"));
        assert_eq!(scrim.role(), Some(Role::Button));
        assert_eq!(scrim.label(), Some("Menü schließen"));

        // Clicking the Smoke scrim dismisses the Minimal pane.
        window.click(child_id("fidelity-nav", "minimal-scrim"), cx);
        window.render_frame(cx);
        assert!(
            window
                .try_find(child_id("fidelity-nav", "minimal-scrim"))
                .is_none()
        );
        assert_eq!(pane_changes.borrow().as_slice(), [true, false]);

        // Re-open Minimal pane and dismiss via Escape key.
        window.click(child_id("fidelity-nav", "pane-toggle"), cx);
        window.render_frame(cx);
        assert!(
            window
                .try_find(child_id("fidelity-nav", "minimal-scrim"))
                .is_some()
        );
        window.press("escape", cx);
        window.render_frame(cx);
        assert!(
            window
                .try_find(child_id("fidelity-nav", "minimal-scrim"))
                .is_none()
        );

        // Switch to LeftCompact -> verify compact rail items expose ToolTips on keyboard focus.
        view.update(cx, |v, cx| {
            v.mode = NavigationViewPaneDisplayMode::LeftCompact;
            cx.notify();
        });
        window.render_frame(cx);
        // Click Home to focus inside compact rail, then press Down to keyboard-focus Library -> ToolTip opens.
        window.click(nested_id("fidelity-nav", "nav-item", "home"), cx);
        window.render_frame(cx);
        window.press("down", cx);
        window.render_frame(cx);
        let compact_tip = window.find((
            nested_id("fidelity-nav", "nav-item-tooltip", "library"),
            "popup",
        ));
        assert_eq!(compact_tip.role(), Some(Role::Tooltip));
        assert_eq!(compact_tip.label(), Some("Library"));
    })
    .unwrap();
}

struct TabOverflowHarness {
    selected: SharedString,
}

impl Render for TabOverflowHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let strings = WinUiStrings::default()
            .add_tab("Neuer Tab")
            .close_tab("Tab schließen")
            .backward("Zurück scrollen")
            .forward("Weiter scrollen");

        let mut tv = TabView::new("overflow-tabs")
            .selected_key(self.selected.clone())
            .tab_width_mode(TabWidthMode::Equal)
            .accessibility_id("overflow.tabs")
            .on_select(move |key, _, cx| {
                let key = key.clone();
                entity.update(cx, |this, cx| {
                    this.selected = key;
                    cx.notify();
                });
            })
            .content(div().child("Body"));

        for i in 1..=8 {
            tv = tv.tab(
                TabViewItem::new(format!("t{i}"), format!("Document {i}"))
                    .icon(IconName::Document)
                    .closable(true),
            );
        }

        ThemeScope::new(div().w(px(340.0)).p(px(8.0)).child(tv)).strings(strings)
    }
}

#[gpui::test]
fn tab_view_overflow_scroll_buttons_and_winui_strings(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, |_, cx| {
                cx.new(|_| TabOverflowHarness {
                    selected: SharedString::from("t1"),
                })
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        // Two frames so layout measurement detects overflow and mounts scroll buttons.
        window.render_frame(cx);
        window.render_frame(cx);

        // Localized WinUiStrings on add button and close button.
        assert_eq!(
            window.find(child_id("overflow-tabs", "add-tab")).label(),
            Some("Neuer Tab")
        );
        assert_eq!(
            window
                .find(nested_id("overflow-tabs", "close", "t1"))
                .label(),
            Some("Tab schließen Document 1")
        );

        // Overflow scroll buttons appear when 8 tabs exceed 340 epx width.
        let left_btn = window.find(child_id("overflow-tabs", "scroll-left"));
        let right_btn = window.find(child_id("overflow-tabs", "scroll-right"));
        assert_eq!(left_btn.label(), Some("Zurück scrollen"));
        assert_eq!(right_btn.label(), Some("Weiter scrollen"));
        assert_eq!(left_btn.disabled(), Some(true));
        assert_ne!(right_btn.disabled(), Some(true));

        // Clicking scroll-right advances horizontal scroll and enables scroll-left.
        window.click(child_id("overflow-tabs", "scroll-right"), cx);
        window.render_frame(cx);
        assert_ne!(
            window
                .find(child_id("overflow-tabs", "scroll-left"))
                .disabled(),
            Some(true)
        );

        // Clicking scroll-left scrolls back to the leading edge.
        window.click(child_id("overflow-tabs", "scroll-left"), cx);
        window.render_frame(cx);
        assert_eq!(
            window
                .find(child_id("overflow-tabs", "scroll-left"))
                .disabled(),
            Some(true)
        );
    })
    .unwrap();
}

struct NavSquishRegressionHarness {
    selected: SharedString,
}

impl Render for NavSquishRegressionHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let mut design_guidance = NavigationViewItem::new("design", "Design guidance")
            .icon(IconName::Document)
            .expanded(true);
        for i in 1..=14 {
            design_guidance = design_guidance.child(NavigationViewItem::new(
                format!("child-{i}"),
                format!("Topic {i}"),
            ));
        }

        div().w(px(900.0)).h(px(360.0)).child(
            NavigationView::new("squish-nav")
                .pane_display_mode(NavigationViewPaneDisplayMode::Left)
                .is_settings_visible(true)
                .selected_key(self.selected.clone())
                .item(NavigationViewItem::new("home", "Home").icon(IconName::Home))
                .item_header("Guidance")
                .item(design_guidance)
                .item_separator()
                .item(NavigationViewItem::new("controls", "All controls").icon(IconName::Folder))
                .on_select(move |key, _, cx| {
                    let key = key.clone();
                    entity.update(cx, |this, cx| {
                        this.selected = key;
                        cx.notify();
                    });
                })
                .content(div().child("Content")),
        )
    }
}

#[gpui::test]
fn navigation_view_expanded_children_never_squish_below_36px(cx: &mut TestAppContext) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light(), cx);
        set_reduce_motion_preference(ReduceMotionPreference::Reduce, cx);
    });

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, |_, cx| {
                cx.new(|_| NavSquishRegressionHarness {
                    selected: SharedString::from("home"),
                })
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        for key in [
            "home", "design", "child-1", "child-2", "child-10", "child-14", "settings",
        ] {
            let bounds = window
                .find(nested_id("squish-nav", "nav-item", key))
                .bounds();
            let h = f32::from(bounds.size.height);
            assert!(
                h >= 36.0,
                "NavigationViewItem '{key}' was squished to {h}px (< 36px)"
            );
        }

        // Verify default open pane width is 320px and Settings footer stays pinned at the bottom.
        let pane_bounds = window.find(child_id("squish-nav", "pane")).bounds();
        assert!(
            (f32::from(pane_bounds.size.width) - 320.0).abs() <= 1.0,
            "expected default open pane width 320px, got {}",
            f32::from(pane_bounds.size.width)
        );
        let settings_bounds = window
            .find(nested_id("squish-nav", "nav-item", "settings"))
            .bounds();
        assert!(
            settings_bounds.bottom() <= pane_bounds.bottom() + px(1.0),
            "footer Settings should remain pinned within pane bounds"
        );
    })
    .unwrap();
}
