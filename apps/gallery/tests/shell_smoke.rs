//! Headless GPUI integration tests covering [`GalleryShell`], [`ControlExample`],
//! [`gpui_winui_story::catalog`], back-stack history, search filtering, and live [`GalleryAppState`].

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AppContext as _, Bounds, Context, ElementId, Entity, IntoElement, ParentElement as _, Render,
    SharedString, Styled, TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
};
use gpui_winui::{
    Button, CheckBox, CheckboxState, Density, Direction, ElementSoundPlayerState, MaterialBackdrop,
    PageTransitionKind, ReduceMotionPreference, TextBlock, ThemeMode, WinUiRoot, WinUiTheme,
    current_winui_theme,
    test::{TestAppContextExt as _, TestWindowExt as _},
    title_bar_window_options,
};
use gpui_winui_story::{
    AccentPreset, ControlExample, DesignTopic, GalleryCategory, GalleryRoute, GalleryShell,
    catalog::{
        all_catalog_items, control_count, design_guidance_items, find_catalog_item,
        items_in_category, search_catalog,
    },
};

fn gallery_window_options() -> WindowOptions {
    title_bar_window_options(
        Some("WinUI 3 Gallery"),
        MaterialBackdrop::Mica,
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                gpui::point(px(0.0), px(0.0)),
                size(px(1280.0), px(860.0)),
            ))),
            ..WindowOptions::default()
        },
    )
}

#[test]
fn catalog_covers_all_design_topics_and_winui_controls_without_webview2() {
    let items = all_catalog_items();
    assert!(
        control_count() >= 70,
        "expected full WinUI 3 catalog coverage, got {} controls",
        control_count()
    );
    assert_eq!(design_guidance_items().count(), 9);

    let mut seen_ids = HashSet::new();
    for item in items {
        assert!(
            seen_ids.insert(item.id),
            "duplicate catalog id detected: {}",
            item.id
        );
        assert!(
            !item.id.to_ascii_lowercase().contains("webview"),
            "WebView2 must be excluded from catalog: {}",
            item.id
        );
        assert!(
            !item.title.to_ascii_lowercase().contains("webview"),
            "WebView2 must be excluded from catalog: {}",
            item.title
        );
        assert!(
            item.doc_url.starts_with("https://learn.microsoft.com/"),
            "expected official Microsoft Learn doc_url for {}, got {}",
            item.id,
            item.doc_url
        );
        assert!(
            !item.subtitle.contains('`'),
            "catalog subtitle must not contain raw Markdown backticks for {}: {}",
            item.id,
            item.subtitle
        );
    }

    for &topic in DesignTopic::ALL {
        assert!(
            find_catalog_item(topic.id()).is_some(),
            "missing design topic {} in catalog",
            topic.id()
        );
    }

    for &category in GalleryCategory::CONTROL_CATEGORIES {
        assert!(
            !items_in_category(category).is_empty(),
            "category {} should contain at least one control",
            category.title()
        );
    }

    // Spot-check newly merged controls and ranked search.
    for required in [
        "button",
        "navigation-view",
        "rich-edit-box",
        "media-transport-controls",
        "items-view",
        "semantic-zoom",
        "scroll-view",
        "annotated-scroll-bar",
        "two-pane-view",
        "animated-visual-player",
        "page-transitions",
        "title-bar",
        "design-color",
    ] {
        assert!(
            find_catalog_item(required).is_some(),
            "missing required catalog item {required}"
        );
    }

    let rich_results = search_catalog("RichEditBox");
    assert_eq!(rich_results.first().map(|i| i.id), Some("rich-edit-box"));

    let mica_results = search_catalog("mica");
    assert!(
        mica_results.iter().any(|i| i.id == "design-materials"),
        "expected 'mica' keyword search to surface Design Guidance Materials"
    );
}

#[gpui::test]
fn gallery_shell_boots_navigates_updates_back_stack_and_filters_search(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_winui::init(WinUiTheme::dark(), cx));

    let shell_slot: Rc<RefCell<Option<Entity<GalleryShell>>>> = Rc::new(RefCell::new(None));
    let shell_slot_init = shell_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(gallery_window_options(), cx, move |window, cx| {
                let entity = cx.new(|cx| GalleryShell::new(None, window, cx));
                *shell_slot_init.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open GalleryShell window");

    let shell = shell_slot
        .borrow()
        .clone()
        .expect("GalleryShell entity captured");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        // Verify shell landmarks and TitleBar + NavigationView render with non-trivial layout bounds.
        assert!(window.try_find("gallery-titlebar").is_some());
        assert!(
            window.try_find("gallery-titlebar-badge").is_none(),
            "GPUI pill badge should be removed from TitleBar"
        );
        assert!(
            window.try_find("gallery-titlebar-theme-toggle").is_none(),
            "Quick theme toggle should be removed from TitleBar (lives in ItemPage PageHeader)"
        );
        let titlebar_pane_toggle: ElementId =
            (ElementId::from("gallery-titlebar"), "pane-toggle").into();
        assert!(
            window.try_find(titlebar_pane_toggle).is_some(),
            "TitleBar should host the NavigationView pane toggle button"
        );
        let nav = window.find("gallery-nav-view");
        assert!(
            f32::from(nav.bounds().size.height) > 500.0,
            "NavigationView should fill vertical window height, got {:?}",
            nav.bounds().size
        );
        assert!(
            window.try_find("gallery-breadcrumb").is_none(),
            "BreadcrumbBar/header should be suppressed on HomePage"
        );
        assert!(window.try_find("gallery-search").is_some());

        // Initial state: Home with empty back stack.
        assert_eq!(shell.read(cx).active_route(), GalleryRoute::Home);
        assert!(!shell.read(cx).can_go_back());

        // Navigate across All Controls -> Basic Input -> Button -> Design Guidance -> Color -> Settings.
        let routes = [
            GalleryRoute::AllControls,
            GalleryRoute::Category(GalleryCategory::BasicInput),
            GalleryRoute::Control("button"),
            GalleryRoute::DesignGuidance,
            GalleryRoute::DesignTopic(DesignTopic::Color),
            GalleryRoute::Settings,
        ];
        for route in routes {
            shell.update(cx, |s, cx| s.navigate_to(route, window, cx));
            window.render_frame(cx);
            assert_eq!(shell.read(cx).active_route(), route);
            assert!(shell.read(cx).can_go_back());
            assert!(
                window.try_find("gallery-breadcrumb").is_none(),
                "Shell-injected BreadcrumbBar should not render on {route:?}"
            );
            match route {
                GalleryRoute::Category(GalleryCategory::BasicInput) => {
                    assert!(window.try_find("gallery-section-page").is_some());
                    assert!(window.try_find("section-tile-button").is_some());
                }
                GalleryRoute::Control("button") => {
                    assert!(window.try_find("gallery-item-page-header").is_some());
                    assert!(window.try_find("page-header-docs").is_some());
                    assert!(window.try_find("page-header-source").is_some());
                    assert!(window.try_find("page-header-theme-toggle").is_some());
                    assert!(window.try_find("page-header-copy-link").is_some());
                }
                _ => {}
            }
        }
        assert_eq!(shell.read(cx).history().len(), routes.len());

        // Clicking the live TitleBar Back button pops the navigation stack.
        let back_id: ElementId = (ElementId::from("gallery-titlebar"), "back").into();
        window.click(back_id, cx);
        window.render_frame(cx);
        assert_eq!(
            shell.read(cx).active_route(),
            GalleryRoute::DesignTopic(DesignTopic::Color)
        );
        assert_eq!(shell.read(cx).history().len(), routes.len() - 1);

        // Drain the rest of the back stack back to Home.
        while shell.read(cx).can_go_back() {
            shell.update(cx, |s, cx| s.go_back(window, cx));
            window.render_frame(cx);
        }
        assert_eq!(shell.read(cx).active_route(), GalleryRoute::Home);
        assert!(!shell.read(cx).can_go_back());

        // Live search filtering via AutoSuggestBox's TextBoxState.
        let search_state = shell.read(cx).search_state().clone();
        search_state.update(cx, |input, cx| {
            input.set_value(SharedString::from("NavigationView"), window, cx);
        });
        window.render_frame(cx);
        let filtered = shell.read(cx).search_results(cx);
        assert!(!filtered.is_empty());
        assert_eq!(filtered[0].id, "navigation-view");

        // Live GalleryAppState updates propagate into current_winui_theme.
        let app_state = shell.read(cx).app_state().clone();
        app_state.update(cx, |state, cx| {
            state.set_mode(ThemeMode::Light);
            state.set_accent_preset(AccentPreset::Teal);
            state.set_backdrop(MaterialBackdrop::MicaAlt);
            state.set_density(Density::Compact);
            state.set_direction(Direction::Rtl);
            state.set_reduce_motion(ReduceMotionPreference::Reduce);
            state.set_page_transition(PageTransitionKind::Suppress);
            state.set_text_scale(1.25);
            let sound = state.sound.with_state(ElementSoundPlayerState::On);
            state.set_sound(sound);
            state.apply(cx);
            cx.notify();
        });
        window.render_frame(cx);

        let updated = current_winui_theme(window, cx);
        assert_eq!(updated.mode(), ThemeMode::Light);
        assert_eq!(updated.backdrop, MaterialBackdrop::MicaAlt);
        assert_eq!(updated.layout.density, Density::Compact);
        assert_eq!(updated.layout.direction, Direction::Rtl);
        assert!(updated.motion.reduced_motion);
        assert!((updated.typography.text_scale() - 1.25).abs() < 0.01);
        assert_eq!(updated.sound.state, ElementSoundPlayerState::On);
    })
    .expect("run GalleryShell smoke assertions");
}

struct ControlExampleHarness {
    disabled_preview: bool,
    last_related: Option<String>,
}

impl Render for ControlExampleHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let disabled = self.disabled_preview;
        let entity_related = cx.entity().clone();
        let entity_check = cx.entity().clone();
        div().size_full().p(px(24.0)).child(
            ControlExample::new("sample-button", "A simple Button with options")
                .theme_toggle(true)
                .description("Verifies preview, Options panel, ThemeScope toggle, Source Expander, Copy, and related chips.")
                .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/buttons")
                .source_code("Button::new(\"ok\").accent().label(\"Save\")")
                .related_control("toggle-button", "ToggleButton")
                .on_related_click(move |target: &str, _, cx| {
                    let target = target.to_owned();
                    entity_related.update(cx, |this, cx| {
                        this.last_related = Some(target);
                        cx.notify();
                    });
                })
                .preview(
                    Button::new("sample-preview-btn")
                        .accent()
                        .label("Accent action")
                        .disabled(disabled),
                )
                .option(
                    CheckBox::new("sample-option-disable")
                        .label("Disable button")
                        .state(if disabled {
                            CheckboxState::Checked
                        } else {
                            CheckboxState::Unchecked
                        })
                        .on_change(move |next: CheckboxState, _, _, cx| {
                            entity_check.update(cx, |this, cx| {
                                this.disabled_preview = next == CheckboxState::Checked;
                                cx.notify();
                            });
                        }),
                )
                .option(TextBlock::caption("Right-side Options panel")),
        )
    }
}

#[gpui::test]
async fn control_example_renders_options_theme_scope_toggle_and_source_expander(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| gpui_winui::init(WinUiTheme::light(), cx));

    let harness_slot: Rc<RefCell<Option<Entity<ControlExampleHarness>>>> =
        Rc::new(RefCell::new(None));
    let harness_init = harness_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(gallery_window_options(), cx, move |_, cx| {
                let entity = cx.new(|_| ControlExampleHarness {
                    disabled_preview: false,
                    last_related: None,
                });
                *harness_init.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open ControlExample harness window");

    let harness = harness_slot
        .borrow()
        .clone()
        .expect("ControlExampleHarness entity captured");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        // Preview surface and right-side Options panel are present.
        assert!(window.try_find("sample-button").is_some());
        assert!(
            window
                .try_find((ElementId::from("sample-button"), "options-panel"))
                .is_some()
        );
        assert!(window.try_find("sample-preview-btn").is_some());

        // Interactive option checkbox updates preview state.
        window.click("sample-option-disable", cx);
        window.render_frame(cx);
        assert!(harness.read(cx).disabled_preview);

        // Toggle per-card ThemeScope Light -> Dark -> Light.
        let theme_toggle_id: ElementId = (ElementId::from("sample-button"), "theme-toggle").into();
        let before_label = window
            .find(theme_toggle_id.clone())
            .label()
            .map(str::to_owned);
        window.click(theme_toggle_id.clone(), cx);
        window.render_frame(cx);
        let after_label = window.find(theme_toggle_id).label().map(str::to_owned);
        assert_ne!(
            before_label, after_label,
            "ThemeScope toggle should switch preview target mode"
        );

        // Expand Source code Expander.
        let expander_id: ElementId = (ElementId::from("sample-button"), "source-expander").into();
        window.click(expander_id, cx);
        window.render_frame(cx);
    })
    .expect("expand ControlExample source expander");

    // Advance past the 250ms WinUI Expander reveal animation so the body is fully unclipped.
    cx.executor().timer(Duration::from_millis(320)).await;
    let copy_id: ElementId = (ElementId::from("sample-button"), "copy-source").into();
    let copy_id_wait = copy_id.clone();
    cx.wait_for(
        handle.into(),
        Duration::from_millis(600),
        move |window, _| {
            window
                .try_find(copy_id_wait.clone())
                .is_some_and(|el| el.visible())
        },
    )
    .await;

    cx.update_window(handle.into(), |_, window, cx| {
        assert!(
            window
                .try_find((ElementId::from("sample-button"), "source-code-block"))
                .is_some()
        );

        // Click Copy to write Rust snippet to GPUI clipboard.
        window.click(copy_id, cx);
        window.render_frame(cx);
        let copied = cx
            .read_from_clipboard()
            .and_then(|item| item.text())
            .expect("clipboard should contain copied Rust snippet");
        assert_eq!(copied, "Button::new(\"ok\").accent().label(\"Save\")");

        // Clicking a related-control chip invokes on_related_click.
        let related_id: ElementId = (
            ElementId::from("sample-button"),
            SharedString::from("related-toggle-button"),
        )
            .into();
        window.click(related_id, cx);
        window.render_frame(cx);
        assert_eq!(
            harness.read(cx).last_related.as_deref(),
            Some("toggle-button")
        );

        // Verify doc link is NOT repeated on ControlExample cards (belongs in PageHeader).
        let doc_link_id: ElementId = (ElementId::from("sample-button"), "doc-link").into();
        assert!(
            window.try_find(doc_link_id).is_none(),
            "ControlExample cards should not repeat doc links"
        );
    })
    .expect("run ControlExample post-expand assertions");
}

#[gpui::test]
fn gallery_shell_pointer_navigation_via_nav_view_breadcrumb_and_quick_theme(
    cx: &mut TestAppContext,
) {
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
        .expect("open GalleryShell pointer navigation window");

    let shell = shell_slot
        .borrow()
        .clone()
        .expect("GalleryShell entity captured");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        // Click "All controls" inside NavigationView.
        let nav_all_id: ElementId = (
            ElementId::from((ElementId::from("gallery-nav-view"), "nav-item")),
            SharedString::new_static("all-controls"),
        )
            .into();
        window.click(nav_all_id, cx);
        window.render_frame(cx);
        assert_eq!(shell.read(cx).active_route(), GalleryRoute::AllControls);

        // Click "Settings" pinned footer item inside NavigationView.
        let nav_settings_id: ElementId = (
            ElementId::from((ElementId::from("gallery-nav-view"), "nav-item")),
            SharedString::new_static("settings"),
        )
            .into();
        window.click(nav_settings_id, cx);
        window.render_frame(cx);
        assert_eq!(shell.read(cx).active_route(), GalleryRoute::Settings);

        // Click "Collections" parent in NavigationView: opens SectionPage AND expands child controls.
        let nav_collections_id: ElementId = (
            ElementId::from((ElementId::from("gallery-nav-view"), "nav-item")),
            SharedString::new_static("collections"),
        )
            .into();
        window.click(nav_collections_id, cx);
        window.render_frame(cx);
        assert_eq!(
            shell.read(cx).active_route(),
            GalleryRoute::Category(GalleryCategory::Collections)
        );
        assert!(window.try_find("gallery-section-page").is_some());
        assert!(window.try_find("section-tile-list-view").is_some());

        // Click child "ListView" inside the expanded Collections NavigationView group.
        let nav_list_view_id: ElementId = (
            ElementId::from((ElementId::from("gallery-nav-view"), "nav-item")),
            SharedString::new_static("list-view"),
        )
            .into();
        assert!(
            window.try_find(nav_list_view_id.clone()).is_some(),
            "Expanding Collections should expose child ListView nav item"
        );
        window.click(nav_list_view_id, cx);
        window.render_frame(cx);
        assert_eq!(
            shell.read(cx).active_route(),
            GalleryRoute::Control("list-view")
        );
        assert!(window.try_find("ex-list-view").is_some());
        assert!(window.try_find("ex-list-view-selection").is_some());
        assert!(window.try_find("opt-list-selection-mode").is_some());

        // Click the PageHeader theme toggle button on ListView ItemPage: Light -> Dark.
        assert_eq!(current_winui_theme(window, cx).mode(), ThemeMode::Light);
        window.click("page-header-theme-toggle", cx);
        window.render_frame(cx);
        assert_eq!(current_winui_theme(window, cx).mode(), ThemeMode::Dark);

        // Click PageHeader Copy link button to copy the deep link.
        window.click("page-header-copy-link", cx);
        window.render_frame(cx);
        let copied_link = cx
            .read_from_clipboard()
            .and_then(|item| item.text())
            .expect("clipboard should contain copied deep link");
        assert_eq!(copied_link, "gpui-winui-gallery://control/list-view");

        // Verify content viewport keyboard scrolling (PageDown / PageUp / End / Home) works on a tall page.
        shell.update(cx, |s, cx| {
            s.navigate_to(GalleryRoute::AllControls, window, cx);
        });
        window.render_frame(cx);
        let focus = shell.read(cx).content_focus_handle().clone();
        window.focus(&focus, cx);
        window.render_frame(cx);

        let initial_y = f32::from(shell.read(cx).content_scroll_handle().offset().y);
        window.press("pagedown", cx);
        window.render_frame(cx);
        let after_pgdn_y = f32::from(shell.read(cx).content_scroll_handle().offset().y);
        assert!(
            after_pgdn_y < initial_y,
            "PageDown should scroll viewport down (initial={initial_y}, after={after_pgdn_y})"
        );

        window.press("pageup", cx);
        window.render_frame(cx);
        let after_pgup_y = f32::from(shell.read(cx).content_scroll_handle().offset().y);
        assert!(
            after_pgup_y > after_pgdn_y,
            "PageUp should scroll viewport back up (after_pgdn={after_pgdn_y}, after_pgup={after_pgup_y})"
        );
    })
    .expect("run pointer navigation assertions");
}

#[gpui::test]
fn control_example_theme_toggle_avoids_duplicate_preview_in_accessible_name(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| gpui_winui::init(WinUiTheme::light(), cx));

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(gallery_window_options(), cx, |window, cx| {
                cx.new(|cx| GalleryShell::new(Some("design-accessibility"), window, cx))
            })
        })
        .expect("open Accessibility Design Guidance page");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let toggle_id: ElementId =
            (ElementId::from("design-a11y-preferences"), "theme-toggle").into();
        let label = window
            .find(toggle_id)
            .label()
            .expect("theme toggle accessible label")
            .to_owned();
        assert!(
            !label.to_ascii_lowercase().contains("preview preview"),
            "theme toggle accessible label must not duplicate 'preview': {label}"
        );
    })
    .expect("verify ControlExample theme-toggle accessible name");
}
