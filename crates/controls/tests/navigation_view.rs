//! NavigationView behavior.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AppContext, Context, ElementId, Entity, IntoElement, Render, SharedString, TestAppContext,
    VisualTestContext, Window, div, point, prelude::*, px, size,
};
use gpui_base::Root;
use gpui_winui_controls::navigation::{
    NavigationView, NavigationViewItem, NavigationViewItemInfoBadge, NavigationViewMenuItem,
    NavigationViewPaneDisplayMode, SETTINGS_ITEM_KEY,
};

struct View {
    mode: NavigationViewPaneDisplayMode,
    selected: SharedString,
    follows: bool,
    log: Rc<RefCell<Vec<String>>>,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let invoked = self.log.clone();
        let pane = self.log.clone();
        let back = self.log.clone();
        div().size_full().child(
            NavigationView::new("nav")
                .pane_display_mode(self.mode)
                .selection_follows_focus(self.follows)
                .back_enabled(true)
                .menu_items([
                    NavigationViewMenuItem::from(
                        NavigationViewItem::new("home", "Home")
                            .info_badge(NavigationViewItemInfoBadge::new(Some(5))),
                    ),
                    NavigationViewMenuItem::header("Group"),
                    NavigationViewItem::new("account", "Account")
                        .children([
                            NavigationViewItem::new("mail", "Mail").into(),
                            NavigationViewItem::new("calendar", "Calendar").into(),
                        ])
                        .into(),
                    NavigationViewItem::new("docs", "Documents")
                        .selects_on_invoked(false)
                        .into(),
                    NavigationViewMenuItem::separator(),
                    NavigationViewItem::new("off", "Disabled")
                        .disabled(true)
                        .into(),
                ])
                .footer_menu_items([NavigationViewItem::new("help", "Help")])
                .selected(Some(self.selected.clone()))
                .header("Header")
                .on_selection_changed(move |event, _, cx| {
                    let key = event.selected_key.clone();
                    entity.update(cx, |view, cx| {
                        view.log.borrow_mut().push(format!("selected:{key}"));
                        view.selected = key;
                        cx.notify();
                    })
                })
                .on_item_invoked(move |event, _, _| {
                    invoked.borrow_mut().push(format!("invoked:{}", event.key))
                })
                .on_pane_open_change(move |open, _, _| {
                    pane.borrow_mut().push(format!("pane:{open}"))
                })
                .on_back_requested(move |_, _| back.borrow_mut().push("back".into()))
                .content(div().child("Content")),
        )
    }
}

fn open(
    cx: &mut TestAppContext,
    mode: NavigationViewPaneDisplayMode,
    follows: bool,
) -> (Rc<RefCell<Vec<String>>>, &mut VisualTestContext) {
    cx.update(gpui_winui_core::init);
    let log = Rc::new(RefCell::new(Vec::new()));
    let view_log = log.clone();
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| View {
            mode,
            selected: "home".into(),
            follows,
            log: view_log,
        });
        Root::new(view, window, cx)
    });
    cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });
    cx.run_until_parked();
    (log, cx)
}

fn item_id(key: &str) -> ElementId {
    ElementId::from((ElementId::from("nav"), SharedString::from(key.to_owned())))
}

fn find(
    cx: &mut VisualTestContext,
    id: &ElementId,
) -> Option<gpui_base::test_support::ElementSnapshot> {
    cx.update(|window, _| gpui_base::test_support::find(window, &[], id))
}

fn click(cx: &mut VisualTestContext, id: &ElementId) {
    let bounds = find(cx, id).expect("element").bounds();
    cx.simulate_click(bounds.center(), gpui::Modifiers::none());
    cx.run_until_parked();
}

fn key(cx: &mut VisualTestContext, key: &str) {
    let keystroke =
        cx.update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap());
    cx.simulate_event(gpui::KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
    cx.run_until_parked();
}

#[gpui::test]
fn left_items_select_and_report_state(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, NavigationViewPaneDisplayMode::Left, false);
    let home = find(cx, &item_id("home")).expect("home");
    assert_eq!(home.selected(), Some(true));
    assert_eq!(home.label(), Some("Home"));
    // `NavigationViewItemOnLeftMinHeight` for a one-line item.
    let min_height = cx.update(|_, cx| {
        gpui_winui_core::theme(cx)
            .double(gpui_winui_theme::keys::NAVIGATION_VIEW_ITEM_ON_LEFT_MIN_HEIGHT)
    });
    assert_eq!(home.bounds().size.height, px(min_height as f32));
    assert_eq!(
        find(cx, &item_id("off")).and_then(|s| s.disabled()),
        Some(true)
    );
    assert!(find(cx, &item_id(SETTINGS_ITEM_KEY)).is_some());

    click(cx, &item_id("help"));
    assert_eq!(
        *log.borrow(),
        vec!["invoked:help".to_owned(), "selected:help".to_owned()]
    );
    assert_eq!(
        find(cx, &item_id("help")).and_then(|s| s.selected()),
        Some(true)
    );
    assert_eq!(
        find(cx, &item_id("home")).and_then(|s| s.selected()),
        Some(false)
    );

    // Disabled items ignore clicks.
    click(cx, &item_id("off"));
    assert_eq!(log.borrow().len(), 2);
}

#[gpui::test]
fn parents_expand_and_selects_on_invoked(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, NavigationViewPaneDisplayMode::Left, false);
    // The items below take their place at once.
    cx.update(|_, cx| {
        gpui_base::set_reduce_motion_preference(gpui_base::ReduceMotionPreference::Reduce, cx);
    });
    assert!(find(cx, &item_id("mail")).is_none());
    assert_eq!(
        find(cx, &item_id("account")).and_then(|s| s.expanded()),
        Some(false)
    );
    click(cx, &item_id("account"));
    assert_eq!(
        find(cx, &item_id("account")).and_then(|s| s.expanded()),
        Some(true)
    );
    let mail = find(cx, &item_id("mail")).expect("child shown");
    let account = find(cx, &item_id("account")).expect("account");
    assert!(mail.bounds().origin.y > account.bounds().origin.y);
    click(cx, &item_id("mail"));
    assert_eq!(
        find(cx, &item_id("mail")).and_then(|s| s.selected()),
        Some(true)
    );

    // `SelectsOnInvoked="False"` raises ItemInvoked only.
    log.borrow_mut().clear();
    click(cx, &item_id("docs"));
    assert_eq!(*log.borrow(), vec!["invoked:docs".to_owned()]);
}

#[gpui::test]
fn items_below_slide_when_children_show_or_hide(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, NavigationViewPaneDisplayMode::Left, false);
    cx.update(|_, cx| {
        gpui_base::set_reduce_motion_preference(gpui_base::ReduceMotionPreference::Allow, cx);
    });
    let docs = |cx: &mut VisualTestContext| {
        let docs = find(cx, &item_id("docs")).expect("docs");
        f32::from(docs.bounds().origin.y)
    };
    let toggle = ElementId::from((ElementId::from("nav"), "toggle"));
    // Expand the item, close the pane, open it again, collapse the item.
    for (clicked, shows) in [
        (item_id("account"), true),
        (toggle.clone(), false),
        (toggle, true),
        (item_id("account"), false),
    ] {
        let before = docs(cx);
        click(cx, &clicked);
        cx.update(|window, cx| window.draw(cx).clear(cx));
        // The children do not wait for the items below.
        assert_eq!(find(cx, &item_id("mail")).is_some(), shows);
        let mut positions = Vec::new();
        for _ in 0..40 {
            std::thread::sleep(std::time::Duration::from_millis(10));
            cx.update(|window, cx| window.draw(cx).clear(cx));
            positions.push(docs(cx));
        }
        let after = docs(cx);
        assert!((after > before) == shows && after != before);
        let between = |y: &f32| (y - before).abs() > 1.0 && (y - after).abs() > 1.0;
        assert!(positions.iter().any(between), "{positions:?}");
    }
}

#[gpui::test]
fn arrow_keys_move_focus_and_selection_follows(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, NavigationViewPaneDisplayMode::Top, true);
    // Tab into the view; focus the selected item by clicking it.
    click(cx, &item_id("home"));
    log.borrow_mut().clear();
    key(cx, "right");
    assert_eq!(
        find(cx, &item_id("account")).and_then(|s| s.focused()),
        Some(true)
    );
    assert_eq!(*log.borrow(), vec!["selected:account".to_owned()]);
    key(cx, "end");
    assert_eq!(
        find(cx, &item_id("docs")).and_then(|s| s.focused()),
        Some(true)
    );
    key(cx, "home");
    assert_eq!(
        find(cx, &item_id("home")).and_then(|s| s.focused()),
        Some(true)
    );
    // Enter invokes.
    log.borrow_mut().clear();
    key(cx, "enter");
    assert_eq!(*log.borrow(), vec!["invoked:home".to_owned()]);
}

#[gpui::test]
fn pane_toggle_and_back_button(cx: &mut TestAppContext) {
    let (log, cx) = open(cx, NavigationViewPaneDisplayMode::Left, false);
    let toggle: ElementId = (ElementId::from("nav"), "toggle").into();
    assert_eq!(find(cx, &toggle).and_then(|s| s.expanded()), Some(true));
    click(cx, &toggle);
    assert_eq!(*log.borrow(), vec!["pane:false".to_owned()]);
    assert_eq!(find(cx, &toggle).and_then(|s| s.expanded()), Some(false));

    let back: ElementId = (ElementId::from("nav"), "back").into();
    click(cx, &back);
    assert_eq!(log.borrow().last().map(String::as_str), Some("back"));
}

#[gpui::test]
fn top_mode_shows_children_in_a_flyout(cx: &mut TestAppContext) {
    let (_log, cx) = open(cx, NavigationViewPaneDisplayMode::Top, false);
    let home = find(cx, &item_id("home")).expect("home");
    let account = find(cx, &item_id("account")).expect("account");
    assert_eq!(home.bounds().origin.y, account.bounds().origin.y);
    assert!(account.bounds().origin.x > home.bounds().origin.x);
    click(cx, &item_id("account"));
    // Flyout items use their own ids.
    let flyout_mail = ElementId::from((ElementId::from("nav"), SharedString::from("flyout:mail")));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.run_until_parked();
    let mail = find(cx, &flyout_mail).expect("flyout item");
    assert!(mail.bounds().origin.y >= account.bounds().origin.y + account.bounds().size.height);
}

#[gpui::test]
fn item_info_badge_follows_the_pane_layout(_cx: &mut TestAppContext) {
    let badge_id = ElementId::from((item_id("home"), "InfoBadge"));
    for mode in [
        NavigationViewPaneDisplayMode::Left,
        NavigationViewPaneDisplayMode::LeftCompact,
        NavigationViewPaneDisplayMode::Top,
    ] {
        let mut test = TestAppContext::single();
        let (_, cx) = open(&mut test, mode, false);
        let item = find(cx, &item_id("home")).expect("home").bounds();
        let badge = find(cx, &badge_id).expect("InfoBadgePresenter").bounds();
        assert!(item.contains(&badge.center()), "{mode:?}");
        // Right of the icon and content (Left, Top), or at the top-right corner of the
        // compact item (ClosedCompactAndTopLevelItem).
        assert!(badge.center().x > item.center().x, "{mode:?}");
        if mode == NavigationViewPaneDisplayMode::LeftCompact {
            assert!(badge.center().y < item.center().y);
        }
    }
}

/// A long menu whose selection and mode the test controls.
struct Menu {
    mode: NavigationViewPaneDisplayMode,
    selected: SharedString,
    expanded: Rc<RefCell<Vec<String>>>,
    /// The `IsPaneOpen` the application stores, if it does.
    pane_open: Option<bool>,
}

impl Render for Menu {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let expanded = self.expanded.clone();
        let pane = entity.clone();
        NavigationView::new("nav")
            .pane_display_mode(self.mode)
            .when_some(self.pane_open, |view, open| view.pane_open(open))
            .on_pane_open_change(move |open, _, cx| {
                pane.update(cx, |menu, cx| {
                    menu.pane_open = menu.pane_open.map(|_| open);
                    cx.notify();
                })
            })
            .menu_items((0..30).map(|index| {
                let item =
                    NavigationViewItem::new(format!("item-{index}"), format!("Item {index}"));
                if index == 12 {
                    item.children([NavigationViewItem::new("child", "Child").into()])
                } else {
                    item
                }
            }))
            .selected(Some(self.selected.clone()))
            .on_selection_changed(move |event, _, cx| {
                let key = event.selected_key.clone();
                entity.update(cx, |view, cx| {
                    view.selected = key;
                    cx.notify();
                })
            })
            .on_expanded_change(move |key, value, _, _| {
                expanded.borrow_mut().push(format!("{key}:{value}"))
            })
            .content(div().child("Content"))
    }
}

fn open_menu(
    cx: &mut TestAppContext,
    mode: NavigationViewPaneDisplayMode,
) -> (Entity<Menu>, &mut VisualTestContext) {
    cx.update(gpui_winui_core::init);
    let mut menu = None;
    let (_root, cx) = cx.add_window_view(|window, cx| {
        let view = cx.new(|_| Menu {
            mode,
            selected: "item-0".into(),
            expanded: Rc::default(),
            pane_open: None,
        });
        menu = Some(view.clone());
        Root::new(view, window, cx)
    });
    cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });
    cx.run_until_parked();
    cx.simulate_resize(size(px(900.0), px(600.0)));
    cx.run_until_parked();
    (menu.expect("menu"), cx)
}

fn flyout_id(key: &str) -> ElementId {
    item_id(&format!("flyout:{key}"))
}

fn focused(cx: &mut VisualTestContext, id: &ElementId) -> bool {
    find(cx, id).and_then(|s| s.focused()) == Some(true)
}

#[gpui::test]
fn a_mode_change_updates_the_stored_pane_state(cx: &mut TestAppContext) {
    let (menu, cx) = open_menu(cx, NavigationViewPaneDisplayMode::Auto);
    menu.update(cx, |menu, cx| {
        menu.pane_open = Some(false);
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_resize(size(px(1600.0), px(600.0)));
    cx.run_until_parked();
    assert_eq!(menu.read_with(cx, |menu, _| menu.pane_open), Some(true));
    cx.simulate_resize(size(px(900.0), px(600.0)));
    cx.run_until_parked();
    // The pane does not stay open over the content.
    assert_eq!(menu.read_with(cx, |menu, _| menu.pane_open), Some(false));
}

#[gpui::test]
fn auto_mode_follows_a_resize_without_further_input(cx: &mut TestAppContext) {
    let (_menu, cx) = open_menu(cx, NavigationViewPaneDisplayMode::Auto);
    let width = |cx: &mut VisualTestContext| {
        f32::from(
            find(cx, &item_id("item-0"))
                .expect("item")
                .bounds()
                .size
                .width,
        )
    };
    assert!(width(cx) < 48.0, "compact pane");
    // Maximizing sends one resize and nothing else.
    cx.simulate_resize(size(px(1600.0), px(600.0)));
    cx.run_until_parked();
    assert!(width(cx) > 300.0, "expanded pane");
    cx.simulate_resize(size(px(900.0), px(600.0)));
    cx.run_until_parked();
    assert!(width(cx) < 48.0, "compact pane");
}

#[gpui::test]
fn children_flyout_toggles_and_closes_with_escape(cx: &mut TestAppContext) {
    let (_log, cx) = open(cx, NavigationViewPaneDisplayMode::LeftCompact, false);
    click(cx, &item_id("account"));
    // The flyout takes focus, and arrow keys stay in it.
    assert!(focused(cx, &flyout_id("mail")));
    key(cx, "down");
    assert!(focused(cx, &flyout_id("calendar")));
    key(cx, "down");
    assert!(focused(cx, &flyout_id("calendar")));
    key(cx, "escape");
    assert!(find(cx, &flyout_id("mail")).is_none());
    assert!(focused(cx, &item_id("account")));

    // Clicking the item again closes its flyout.
    click(cx, &item_id("account"));
    assert!(find(cx, &flyout_id("mail")).is_some());
    click(cx, &item_id("account"));
    assert!(find(cx, &flyout_id("mail")).is_none());
}

#[gpui::test]
fn top_items_that_do_not_fit_move_to_the_overflow_flyout(cx: &mut TestAppContext) {
    let (_menu, cx) = open_menu(cx, NavigationViewPaneDisplayMode::Top);
    let overflow: ElementId = (ElementId::from("nav"), "overflow").into();
    let settings = find(cx, &item_id(SETTINGS_ITEM_KEY)).expect("settings");
    assert!(settings.bounds().right() <= px(900.0));
    assert!(find(cx, &item_id("item-1")).is_some());
    assert!(find(cx, &item_id("item-29")).is_none());

    click(cx, &overflow);
    assert!(find(cx, &flyout_id("item-1")).is_none());
    // Children expand inline in the flyout.
    click(cx, &flyout_id("item-12"));
    assert!(find(cx, &flyout_id("child")).is_some());
    click(cx, &flyout_id("item-15"));
    // The selected item moves to the bar.
    assert!(find(cx, &flyout_id("item-15")).is_none());
    let selected = find(cx, &item_id("item-15")).expect("selected item");
    assert_eq!(selected.selected(), Some(true));
    assert!(selected.bounds().right() <= settings.bounds().left());

    // Everything fits in a wide window.
    cx.simulate_resize(size(px(6000.0), px(600.0)));
    cx.run_until_parked();
    assert!(find(cx, &overflow).is_none());
    assert!(find(cx, &item_id("item-29")).is_some());
}

#[gpui::test]
fn focused_and_selected_items_scroll_into_view(cx: &mut TestAppContext) {
    let (menu, cx) = open_menu(cx, NavigationViewPaneDisplayMode::Left);
    let visible = |cx: &mut VisualTestContext, key: &str| {
        let settings = find(cx, &item_id(SETTINGS_ITEM_KEY)).expect("settings");
        let item = find(cx, &item_id(key)).expect("item").bounds();
        item.top() >= px(0.0) && item.bottom() <= settings.bounds().top()
    };
    assert!(!visible(cx, "item-29"));
    click(cx, &item_id("item-1"));
    key(cx, "end");
    assert!(focused(cx, &item_id("item-29")));
    assert!(visible(cx, "item-29"));
    key(cx, "home");
    assert!(visible(cx, "item-0"));

    // `SelectedItem` set by the application.
    menu.update(cx, |menu, cx| {
        menu.selected = "item-25".into();
        cx.notify();
    });
    cx.run_until_parked();
    assert!(visible(cx, "item-25"));
}

#[gpui::test]
fn expanding_and_collapsing_is_reported(cx: &mut TestAppContext) {
    let (menu, cx) = open_menu(cx, NavigationViewPaneDisplayMode::Left);
    cx.simulate_resize(size(px(900.0), px(900.0)));
    cx.run_until_parked();
    for _ in 0..2 {
        let item = find(cx, &item_id("item-12")).expect("item").bounds();
        let chevron = point(item.right() - px(30.0), item.center().y);
        cx.simulate_click(chevron, gpui::Modifiers::none());
        cx.run_until_parked();
    }
    let log = menu.read_with(cx, |menu, _| menu.expanded.borrow().clone());
    assert_eq!(log, ["item-12:true", "item-12:false"]);
}
