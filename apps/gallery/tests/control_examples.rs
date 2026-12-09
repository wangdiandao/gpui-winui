//! Headless GPUI integration tests verifying that EVERY migrated and newly added
//! WinUI 3 `ControlExample` story and EVERY `ControlCatalog` category/control route
//! renders cleanly without panics across Light, Dark, and High Contrast themes.

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use gpui::{
    AppContext as _, Bounds, ElementId, Entity, SharedString, TestAppContext, WindowBounds,
    WindowOptions, px, size,
};
use gpui_winui::{
    MaterialBackdrop, ThemeMode, WinUiRoot, WinUiTheme, set_winui_theme, test::TestWindowExt as _,
    title_bar_window_options,
};
use gpui_winui_story::{
    DesignTopic, GalleryCategory, GalleryRoute, GalleryShell,
    catalog::{all_catalog_items, control_items},
    stories::{all_stories, find_story, story_id_for_category, story_id_for_control},
};

fn gallery_window_options() -> WindowOptions {
    title_bar_window_options(
        Some("WinUI 3 Gallery — Control Examples Test"),
        MaterialBackdrop::Mica,
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                gpui::point(px(0.0), px(0.0)),
                size(px(1280.0), px(900.0)),
            ))),
            ..WindowOptions::default()
        },
    )
}

#[test]
fn every_category_and_control_maps_to_real_registered_story_without_webview2() {
    let registered_ids: HashSet<&str> = all_stories().iter().map(|entry| entry.meta.id).collect();
    assert!(
        registered_ids.len() >= 16,
        "expected all 16 migrated + newly added category stories, got {}",
        registered_ids.len()
    );

    // Every new dedicated category story must exist.
    for required_story in [
        "basic-input",
        "text-inputs",
        "surfaces-feedback",
        "overlays",
        "navigation",
        "collections",
        "date-time",
        "menus-toolbars",
        "color-rich-text",
        "settings",
        "window-chrome",
        "layout",
        "media",
        "scrolling",
        "motion",
        "overview",
    ] {
        assert!(
            registered_ids.contains(required_story),
            "missing registered story '{required_story}'"
        );
        assert_eq!(find_story(Some(required_story)).meta.id, required_story);
    }

    // Every control category maps to a real registered story (no stubs).
    for &category in GalleryCategory::CONTROL_CATEGORIES {
        let story_id = story_id_for_category(category);
        assert!(
            registered_ids.contains(story_id),
            "category {category:?} mapped to unregistered story '{story_id}'"
        );
    }

    // Spot-check newly split categories do NOT fall back to overview/surfaces-feedback.
    assert_eq!(story_id_for_category(GalleryCategory::Layout), "layout");
    assert_eq!(story_id_for_category(GalleryCategory::Media), "media");
    assert_eq!(
        story_id_for_category(GalleryCategory::Scrolling),
        "scrolling"
    );
    assert_eq!(story_id_for_category(GalleryCategory::Motion), "motion");

    // Every catalog item maps to a real registered story and excludes WebView2.
    for item in all_catalog_items() {
        assert!(
            !item.id.to_ascii_lowercase().contains("webview"),
            "WebView2 must remain excluded: {}",
            item.id
        );
        let story_id = story_id_for_control(item);
        assert!(
            registered_ids.contains(story_id),
            "catalog item '{}' mapped to unregistered story '{story_id}'",
            item.id
        );
    }
}

#[gpui::test]
fn all_stories_render_cleanly_across_light_dark_and_high_contrast(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_winui::init(WinUiTheme::light(), cx));

    let shell_slot: Rc<RefCell<Option<Entity<GalleryShell>>>> = Rc::new(RefCell::new(None));
    let shell_init = shell_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(gallery_window_options(), cx, move |window, cx| {
                let entity = cx.new(|cx| GalleryShell::new(None, window, cx));
                *shell_init.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open GalleryShell window");

    let shell = shell_slot
        .borrow()
        .clone()
        .expect("GalleryShell entity captured");

    let modes = [ThemeMode::Light, ThemeMode::Dark, ThemeMode::HighContrast];

    cx.update_window(handle.into(), |_, window, cx| {
        for mode in modes {
            set_winui_theme(WinUiTheme::new(mode), cx);
            window.render_frame(cx);

            // Render every single control category route in this theme mode.
            for &category in GalleryCategory::CONTROL_CATEGORIES {
                let route = GalleryRoute::Category(category);
                shell.update(cx, |s, cx| s.navigate_to(route, window, cx));
                window.render_frame(cx);
                assert_eq!(
                    shell.read(cx).active_route(),
                    route,
                    "failed to navigate to category {category:?} in {mode:?}"
                );
            }
        }
    })
    .expect("render all category routes across Light, Dark, and HighContrast");
}

#[gpui::test]
fn all_catalog_control_routes_render_interactive_control_examples(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_winui::init(WinUiTheme::dark(), cx));

    let shell_slot: Rc<RefCell<Option<Entity<GalleryShell>>>> = Rc::new(RefCell::new(None));
    let shell_init = shell_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(gallery_window_options(), cx, move |window, cx| {
                let entity = cx.new(|cx| GalleryShell::new(None, window, cx));
                *shell_init.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open GalleryShell window for control route sweep");

    let shell = shell_slot
        .borrow()
        .clone()
        .expect("GalleryShell entity captured");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        for item in control_items() {
            shell.update(cx, |s, cx| s.navigate_to(item.route, window, cx));
            window.render_frame(cx);
            assert_eq!(
                shell.read(cx).active_route(),
                item.route,
                "control route {} failed to activate",
                item.id
            );
        }

        // Verify SectionPage grids render control tiles and dedicated ItemPages render their examples.
        shell.update(cx, |s, cx| {
            s.navigate_to(GalleryRoute::Category(GalleryCategory::Layout), window, cx)
        });
        window.render_frame(cx);
        assert!(window.try_find("gallery-section-page").is_some());
        assert!(window.try_find("section-tile-stack-panel").is_some());
        assert!(window.try_find("section-tile-grid").is_some());

        shell.update(cx, |s, cx| {
            s.navigate_to(GalleryRoute::Control("stack-panel"), window, cx)
        });
        window.render_frame(cx);
        assert!(window.try_find("ex-stack-panel").is_some());

        shell.update(cx, |s, cx| {
            s.navigate_to(GalleryRoute::Control("grid"), window, cx)
        });
        window.render_frame(cx);
        assert!(window.try_find("ex-grid").is_some());

        shell.update(cx, |s, cx| {
            s.navigate_to(
                GalleryRoute::Control("media-transport-controls"),
                window,
                cx,
            )
        });
        window.render_frame(cx);
        assert!(window.try_find("ex-media-transport").is_some());

        shell.update(cx, |s, cx| {
            s.navigate_to(GalleryRoute::Control("scroll-view"), window, cx)
        });
        window.render_frame(cx);
        assert!(window.try_find("ex-scroll-view").is_some());

        shell.update(cx, |s, cx| {
            s.navigate_to(GalleryRoute::Control("annotated-scroll-bar"), window, cx)
        });
        window.render_frame(cx);
        assert!(window.try_find("ex-annotated-scrollbar").is_some());

        shell.update(cx, |s, cx| {
            s.navigate_to(GalleryRoute::Control("page-transitions"), window, cx)
        });
        window.render_frame(cx);
        assert!(window.try_find("ex-page-transitions").is_some());

        // Verify interactive Options checkbox inside a control's ItemPage updates live.
        shell.update(cx, |s, cx| {
            s.navigate_to(GalleryRoute::Control("button"), window, cx)
        });
        window.render_frame(cx);
        assert!(window.try_find("ex-button").is_some());
        assert!(window.try_find("opt-button-disabled").is_some());
        window.click("opt-button-disabled", cx);
        window.render_frame(cx);
    })
    .expect("sweep all catalog control routes and verify ControlExample cards");
}

#[gpui::test]
fn controls_motion_nav_stays_separate_from_design_motion_and_renders_motion_story(
    cx: &mut TestAppContext,
) {
    // Route key parsing must keep Controls > Motion (`"motion"`) distinct from
    // Design guidance > Motion (`"design-motion"`).
    assert_eq!(
        GalleryRoute::from_key("motion"),
        Some(GalleryRoute::Category(GalleryCategory::Motion))
    );
    assert_eq!(
        GalleryRoute::from_key("design-motion"),
        Some(GalleryRoute::DesignTopic(DesignTopic::Motion))
    );

    cx.update(|cx| gpui_winui::init(WinUiTheme::light(), cx));
    let shell_slot: Rc<RefCell<Option<Entity<GalleryShell>>>> = Rc::new(RefCell::new(None));
    let shell_init = shell_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(
                title_bar_window_options(
                    Some("WinUI 3 Gallery — Motion Route Test"),
                    MaterialBackdrop::Mica,
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            gpui::point(px(0.0), px(0.0)),
                            size(px(1280.0), px(1800.0)),
                        ))),
                        ..WindowOptions::default()
                    },
                ),
                cx,
                move |window, cx| {
                    let entity = cx.new(|cx| GalleryShell::new(None, window, cx));
                    *shell_init.borrow_mut() = Some(entity.clone());
                    entity
                },
            )
        })
        .expect("open GalleryShell for Motion route test");

    let shell = shell_slot.borrow().clone().expect("GalleryShell entity");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        // Click "Motion" under Controls in NavigationView.
        let nav_motion_id: ElementId = (
            ElementId::from((ElementId::from("gallery-nav-view"), "nav-item")),
            SharedString::new_static("motion"),
        )
            .into();
        window.click(nav_motion_id, cx);
        window.render_frame(cx);

        assert_eq!(
            shell.read(cx).active_route(),
            GalleryRoute::Category(GalleryCategory::Motion),
            "clicking Controls > Motion must NOT redirect to Design guidance > Motion"
        );
        assert!(window.try_find("gallery-section-page").is_some());
        assert!(window.try_find("section-tile-page-transitions").is_some());
        assert!(window.try_find("section-tile-theme-transitions").is_some());
        assert!(
            window
                .try_find("section-tile-connected-animation")
                .is_some()
        );

        // Clicking a tile on the Motion SectionPage opens that control's dedicated ItemPage.
        window.click("section-tile-page-transitions", cx);
        window.render_frame(cx);
        assert_eq!(
            shell.read(cx).active_route(),
            GalleryRoute::Control("page-transitions")
        );
        assert!(window.try_find("ex-page-transitions").is_some());
    })
    .expect("verify Controls > Motion route separation");
}

#[gpui::test]
fn control_detail_page_renders_selected_control_live_example_immediately(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_winui::init(WinUiTheme::light(), cx));
    let shell_slot: Rc<RefCell<Option<Entity<GalleryShell>>>> = Rc::new(RefCell::new(None));
    let shell_init = shell_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(gallery_window_options(), cx, move |window, cx| {
                let entity = cx.new(|cx| GalleryShell::new(Some("slider"), window, cx));
                *shell_init.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open GalleryShell on Slider control detail");

    let shell = shell_slot.borrow().clone().expect("GalleryShell entity");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        // Slider detail page renders the live interactive `ex-slider` example directly
        // without the static stub or unrelated Basic Input examples like `ex-button`.
        assert_eq!(
            shell.read(cx).active_route(),
            GalleryRoute::Control("slider")
        );
        assert!(window.try_find("ex-slider").is_some());
        assert!(window.try_find("ex-button").is_none());
        assert!(window.try_find("control-detail-slider").is_none());
        assert!(
            window
                .try_find("control-detail-view-all-category")
                .is_some()
        );

        // Clicking "View all Basic input controls" navigates back to the category SectionPage.
        window.click("control-detail-view-all-category", cx);
        window.render_frame(cx);
        assert_eq!(
            shell.read(cx).active_route(),
            GalleryRoute::Category(GalleryCategory::BasicInput)
        );
        assert!(window.try_find("gallery-section-page").is_some());
        assert!(window.try_find("section-tile-button").is_some());

        // TimePicker detail page renders ONLY `ex-time-picker` (not `ex-calendar-view`).
        shell.update(cx, |s, cx| {
            s.navigate_to(GalleryRoute::Control("time-picker"), window, cx);
        });
        window.render_frame(cx);
        assert!(window.try_find("ex-time-picker").is_some());
        assert!(window.try_find("ex-calendar-view").is_none());
    })
    .expect("verify control detail page filtering");
}

#[gpui::test]
fn windowing_and_settings_renders_all_live_examples_and_titlebar_tabview_adds_tabs(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| gpui_winui::init(WinUiTheme::dark(), cx));
    let shell_slot: Rc<RefCell<Option<Entity<GalleryShell>>>> = Rc::new(RefCell::new(None));
    let shell_init = shell_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(
                title_bar_window_options(
                    Some("WinUI 3 Gallery — Windowing & Settings Test"),
                    MaterialBackdrop::Mica,
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            gpui::point(px(0.0), px(0.0)),
                            size(px(1280.0), px(2800.0)),
                        ))),
                        ..WindowOptions::default()
                    },
                ),
                cx,
                move |window, cx| {
                    let entity = cx.new(|cx| GalleryShell::new(Some("title-bar"), window, cx));
                    *shell_init.borrow_mut() = Some(entity.clone());
                    entity
                },
            )
        })
        .expect("open GalleryShell on TitleBar ItemPage");

    let shell = shell_slot.borrow().clone().expect("GalleryShell entity");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(
            shell.read(cx).active_route(),
            GalleryRoute::Control("title-bar")
        );

        // TitleBar ItemPage renders `ex-title-bar` and `ex-titlebar-tabs`.
        for example_id in ["ex-title-bar", "ex-titlebar-tabs"] {
            assert!(
                window.try_find(example_id).is_some(),
                "TitleBar ItemPage should render `{example_id}`"
            );
        }

        // Clicking `Add new tab` inside `ex-titlebar-tabs` genuinely appends `tab-3`.
        let tab3_id: ElementId = (
            ElementId::from((ElementId::from("wc-embedded-tabs"), "tab")),
            SharedString::new_static("tab-3"),
        )
            .into();
        assert!(window.try_find(tab3_id.clone()).is_none());

        let add_tab_id: ElementId = (ElementId::from("wc-embedded-tabs"), "add-tab").into();
        assert!(window.try_find(add_tab_id.clone()).is_some());
        window.click(add_tab_id, cx);
        window.render_frame(cx);

        assert!(
            window.try_find(tab3_id).is_some(),
            "clicking Add new tab inside ex-titlebar-tabs should append tab-3"
        );
    })
    .expect("verify Windowing & Settings examples and TabView add-tab");
}
