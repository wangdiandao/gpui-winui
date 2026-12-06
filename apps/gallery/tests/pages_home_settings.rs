//! Headless GPUI integration tests for [`HomePage`], [`AllControlsPage`], and [`SettingsPage`].
//!
//! Verifies:
//! - Home hero quick-jump buttons, Recently added & updated highlight tiles, and category tiles
//! - All Controls full catalog coverage (zero WebView2), live search, status bar, category chips,
//!   empty state reset, and tile navigation
//! - Settings live mutations driving `GalleryAppState` and `WinUiTheme`: ThemeMode, High Contrast
//!   presets (`Aquatic`/`Desert`/`Dusk`/`NightSky`), Accent swatches + expandable `ColorPicker`
//!   (`AccentPalette::from_seed`), all 5 Window Backdrops, Density, RTL, ReduceMotion, TextScale
//!   `Slider`, `ElementSoundPlayer` state/volume/spatial audio, and About references.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AppContext as _, Bounds, ElementId, Entity, SharedString, TestAppContext, WindowBounds,
    WindowOptions, point, px, size,
};
use gpui_winui::{
    AccentPalette, Argb, ColorRole, Density, Direction, ElementSoundPlayerState,
    ElementSpatialAudioMode, HighContrastPalette, MaterialBackdrop, ThemeMode, WinUiRoot,
    WinUiTheme, current_winui_theme,
    test::{TestAppContextExt as _, TestWindowExt as _},
    title_bar_window_options,
};
use gpui_winui_story::{
    AccentPreset, GalleryCategory, GalleryRoute, GalleryShell,
    catalog::{all_catalog_items, items_in_category},
    pages::{
        GalleryAppState, HighContrastPreset, PageContext, WindowBackdropChoice,
        all_controls::{AllControlsPage, CatalogStatusFilter, filter_catalog_items},
        home::HOME_HIGHLIGHTS,
        settings::SettingsPage,
    },
};

fn test_window_options(width: f32, height: f32) -> WindowOptions {
    title_bar_window_options(
        Some("WinUI 3 Gallery Test"),
        MaterialBackdrop::Mica,
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.0), px(0.0)),
                size(px(width), px(height)),
            ))),
            ..WindowOptions::default()
        },
    )
}

#[test]
fn home_highlights_and_all_controls_filter_exclude_webview2() {
    assert!(
        HOME_HIGHLIGHTS.len() >= 10,
        "expected comprehensive recently added & updated highlights"
    );
    for highlight in HOME_HIGHLIGHTS {
        assert!(
            !highlight.id.to_ascii_lowercase().contains("webview")
                && !highlight.title.to_ascii_lowercase().contains("webview"),
            "WebView2 must not appear in Home highlights: {}",
            highlight.id
        );
    }

    let all = filter_catalog_items("", None, CatalogStatusFilter::All);
    assert_eq!(all.len(), all_catalog_items().len());
    for item in &all {
        assert!(!item.id.to_ascii_lowercase().contains("webview"));
        assert!(!item.title.to_ascii_lowercase().contains("webview"));
    }

    let only_new = filter_catalog_items("", None, CatalogStatusFilter::New);
    assert!(!only_new.is_empty());
    assert!(only_new.iter().all(|item| item.is_new));

    let only_updated = filter_catalog_items("", None, CatalogStatusFilter::Updated);
    assert!(!only_updated.is_empty());
    assert!(only_updated.iter().all(|item| item.is_updated));

    let layout_only =
        filter_catalog_items("", Some(GalleryCategory::Layout), CatalogStatusFilter::All);
    assert_eq!(
        layout_only.len(),
        items_in_category(GalleryCategory::Layout).len()
    );
    assert!(
        layout_only
            .iter()
            .all(|item| item.category == GalleryCategory::Layout)
    );

    let rich_edit = filter_catalog_items("RichEditBox", None, CatalogStatusFilter::All);
    assert_eq!(rich_edit.first().map(|item| item.id), Some("rich-edit-box"));
}

#[gpui::test]
fn home_page_hero_highlights_and_category_tiles_navigate(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_winui::init(WinUiTheme::light(), cx));

    let shell_slot: Rc<RefCell<Option<Entity<GalleryShell>>>> = Rc::new(RefCell::new(None));
    let shell_init = shell_slot.clone();

    // Tall window so hero, highlights, and category grid are all laid out inside viewport bounds.
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(
                test_window_options(1360.0, 2600.0),
                cx,
                move |window, cx| {
                    let entity = cx.new(|cx| GalleryShell::new(None, window, cx));
                    *shell_init.borrow_mut() = Some(entity.clone());
                    entity
                },
            )
        })
        .expect("open GalleryShell Home test window");

    let shell = shell_slot.borrow().clone().expect("GalleryShell entity");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(shell.read(cx).active_route(), GalleryRoute::Home);

        // Hero banner and key landmarks exist.
        assert!(window.try_find("home-hero-banner").is_some());
        assert!(window.try_find("home-hero-all-controls").is_some());
        assert!(window.try_find("home-hero-design-guidance").is_some());
        assert!(window.try_find("home-hero-settings").is_some());

        // Every curated highlight tile and InfoBadge renders.
        for highlight in HOME_HIGHLIGHTS {
            let tile_id = SharedString::from(format!("home-highlight-{}", highlight.id));
            let badge_id = SharedString::from(format!("home-highlight-badge-{}", highlight.id));
            assert!(
                window.try_find(tile_id).is_some(),
                "missing Home highlight tile {}",
                highlight.id
            );
            assert!(
                window.try_find(badge_id).is_some(),
                "missing Home highlight InfoBadge {}",
                highlight.id
            );
        }

        // Every category showcase tile + count badge renders.
        for category in std::iter::once(GalleryCategory::DesignGuidance)
            .chain(GalleryCategory::CONTROL_CATEGORIES.iter().copied())
        {
            let tile_id = SharedString::from(format!("home-category-{}", category.id()));
            let count_id = SharedString::from(format!("home-category-count-{}", category.id()));
            assert!(
                window.try_find(tile_id).is_some(),
                "missing Home category tile {}",
                category.id()
            );
            assert!(
                window.try_find(count_id).is_some(),
                "missing Home category count badge {}",
                category.id()
            );
        }

        // Quick-jump hero button: All controls.
        window.click("home-hero-all-controls", cx);
        window.render_frame(cx);
        assert_eq!(shell.read(cx).active_route(), GalleryRoute::AllControls);

        // Return Home and click Design guidance hero button.
        shell.update(cx, |s, cx| s.go_back(window, cx));
        window.render_frame(cx);
        window.click("home-hero-design-guidance", cx);
        window.render_frame(cx);
        assert_eq!(shell.read(cx).active_route(), GalleryRoute::DesignGuidance);

        // Return Home and click a Recently added highlight tile (RichEditBox).
        shell.update(cx, |s, cx| s.go_back(window, cx));
        window.render_frame(cx);
        window.click("home-highlight-rich-edit-box", cx);
        window.render_frame(cx);
        assert_eq!(
            shell.read(cx).active_route(),
            GalleryRoute::Control("rich-edit-box")
        );

        // Return Home and click Layout Panels highlight tile.
        shell.update(cx, |s, cx| s.go_back(window, cx));
        window.render_frame(cx);
        window.click("home-highlight-layout-panels", cx);
        window.render_frame(cx);
        assert_eq!(
            shell.read(cx).active_route(),
            GalleryRoute::Category(GalleryCategory::Layout)
        );

        // Return Home and click a Browse by category tile (Collections).
        shell.update(cx, |s, cx| s.go_back(window, cx));
        window.render_frame(cx);
        window.click("home-category-collections", cx);
        window.render_frame(cx);
        assert_eq!(
            shell.read(cx).active_route(),
            GalleryRoute::Category(GalleryCategory::Collections)
        );
    })
    .expect("run HomePage navigation assertions");
}

#[gpui::test]
fn all_controls_page_renders_full_catalog_filters_and_navigates(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_winui::init(WinUiTheme::dark(), cx));

    let page_slot: Rc<RefCell<Option<Entity<AllControlsPage>>>> = Rc::new(RefCell::new(None));
    let page_init = page_slot.clone();
    let navigated_route: Rc<RefCell<Option<GalleryRoute>>> = Rc::new(RefCell::new(None));
    let nav_capture = navigated_route.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(
                test_window_options(1360.0, 4800.0),
                cx,
                move |window, cx| {
                    let app_state = cx.new(|cx| GalleryAppState::from_current_theme(window, cx));
                    let nav_sink = nav_capture.clone();
                    let page_ctx = PageContext {
                        app_state,
                        navigate: Rc::new(move |route, _, _| {
                            *nav_sink.borrow_mut() = Some(route);
                        }),
                    };
                    let entity = cx.new(|cx| AllControlsPage::new(page_ctx, window, cx));
                    *page_init.borrow_mut() = Some(entity.clone());
                    entity
                },
            )
        })
        .expect("open AllControlsPage test window");

    let page = page_slot.borrow().clone().expect("AllControlsPage entity");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        // Every single entry in ControlCatalog renders when unfiltered (zero WebView2).
        for item in all_catalog_items() {
            assert!(!item.id.to_ascii_lowercase().contains("webview"));
            let tile_id = SharedString::from(format!("all-controls-tile-{}", item.id));
            assert!(
                window.try_find(tile_id).is_some(),
                "AllControlsPage should render tile for catalog item {}",
                item.id
            );
        }

        // Category ToggleButton chip filters to Scrolling only.
        window.click("all-controls-category-scrolling", cx);
        window.render_frame(cx);
        assert_eq!(
            page.read(cx).selected_category(),
            Some(GalleryCategory::Scrolling)
        );
        assert!(window.try_find("all-controls-tile-scroll-view").is_some());
        assert!(
            window
                .try_find("all-controls-tile-annotated-scroll-bar")
                .is_some()
        );
        assert!(window.try_find("all-controls-tile-button").is_none());

        // Reset category chip back to All.
        window.click("all-controls-category-all", cx);
        window.render_frame(cx);
        assert_eq!(page.read(cx).selected_category(), None);
        assert!(window.try_find("all-controls-tile-button").is_some());

        // Status SelectorBar switches to "new".
        let new_tab_id: ElementId = (
            ElementId::from((ElementId::from("all-controls-status-bar"), "item")),
            SharedString::new_static("new"),
        )
            .into();
        window.click(new_tab_id, cx);
        window.render_frame(cx);
        assert_eq!(page.read(cx).status_filter(), CatalogStatusFilter::New);
        assert!(window.try_find("all-controls-tile-rich-edit-box").is_some());
        assert!(window.try_find("all-controls-tile-button").is_none());

        // Switch status back to "all" and type live search query.
        let all_tab_id: ElementId = (
            ElementId::from((ElementId::from("all-controls-status-bar"), "item")),
            SharedString::new_static("all"),
        )
            .into();
        window.click(all_tab_id, cx);
        window.render_frame(cx);

        let filter_state = page.read(cx).filter_state().clone();
        filter_state.update(cx, |input, cx| {
            input.set_value(SharedString::from("AnnotatedScrollBar"), window, cx);
        });
        window.render_frame(cx);
        assert!(
            window
                .try_find("all-controls-tile-annotated-scroll-bar")
                .is_some()
        );
        assert!(window.try_find("all-controls-tile-button").is_none());

        // Clicking a filtered tile navigates to its route.
        window.click("all-controls-tile-annotated-scroll-bar", cx);
        window.render_frame(cx);
        assert_eq!(
            *navigated_route.borrow(),
            Some(GalleryRoute::Control("annotated-scroll-bar"))
        );

        // Unmatched query displays empty state and Clear filters restores full catalog.
        filter_state.update(cx, |input, cx| {
            input.set_value(SharedString::from("webview2-never-exists"), window, cx);
        });
        window.render_frame(cx);
        assert!(window.try_find("all-controls-empty-reset").is_some());
        window.click("all-controls-empty-reset", cx);
        window.render_frame(cx);
        assert!(window.try_find("all-controls-tile-button").is_some());
    })
    .expect("run AllControlsPage assertions");
}

#[gpui::test]
async fn settings_page_live_mutations_drive_winui_theme_and_app_state(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_winui::init(WinUiTheme::light(), cx));

    let page_slot: Rc<RefCell<Option<Entity<SettingsPage>>>> = Rc::new(RefCell::new(None));
    let page_init = page_slot.clone();
    let app_state_slot: Rc<RefCell<Option<Entity<GalleryAppState>>>> = Rc::new(RefCell::new(None));
    let app_state_init = app_state_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(
                test_window_options(1360.0, 2600.0),
                cx,
                move |window, cx| {
                    let app_state = cx.new(|cx| GalleryAppState::from_current_theme(window, cx));
                    *app_state_init.borrow_mut() = Some(app_state.clone());
                    let page_ctx = PageContext {
                        app_state,
                        navigate: Rc::new(|_, _, _| {}),
                    };
                    let entity = cx.new(|cx| SettingsPage::new(page_ctx, window, cx));
                    *page_init.borrow_mut() = Some(entity.clone());
                    entity
                },
            )
        })
        .expect("open SettingsPage test window");

    let page = page_slot.borrow().clone().expect("SettingsPage entity");
    let app_state = app_state_slot
        .borrow()
        .clone()
        .expect("GalleryAppState entity");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let root_el = window.find("settings-page-root");
        assert!(
            f32::from(root_el.bounds().size.width) <= 1064.5,
            "SettingsPage root column should be constrained to max_w(1064.0), got {:?}",
            root_el.bounds().size.width
        );

        // 1. App theme ComboBox: Light -> Dark -> High Contrast.
        window.click("settings-theme-combo", cx);
        window.render_frame(cx);
        let dark_option: ElementId = ElementId::NamedChild(
            ElementId::from("settings-theme-combo").into(),
            "option-1".into(),
        );
        window.click(dark_option, cx);
        window.render_frame(cx);
        assert_eq!(current_winui_theme(window, cx).mode(), ThemeMode::Dark);

        // High Contrast option reveals High Contrast preset selector.
        window.click("settings-theme-combo", cx);
        window.render_frame(cx);
        let hc_option: ElementId = ElementId::NamedChild(
            ElementId::from("settings-theme-combo").into(),
            "option-2".into(),
        );
        window.click(hc_option, cx);
        window.render_frame(cx);
        assert_eq!(
            current_winui_theme(window, cx).mode(),
            ThemeMode::HighContrast
        );
        assert!(window.try_find("settings-hc-preset-row").is_some());

        // Switch High Contrast preset: Desert (index 1), Dusk (index 2), Night Sky (index 3).
        let desert_radio: ElementId = ElementId::NamedChild(
            ElementId::from("settings-hc-preset-radios").into(),
            "item-1".into(),
        );
        assert!(window.try_find(desert_radio.clone()).is_some());
        window.click(desert_radio.clone(), cx);
        window.render_frame(cx);
        assert_eq!(
            app_state.read(cx).high_contrast_preset,
            HighContrastPreset::Desert
        );
        assert_eq!(
            current_winui_theme(window, cx).color(ColorRole::SolidBackgroundFillBase),
            HighContrastPalette::DESERT.window
        );

        let night_sky_radio: ElementId = ElementId::NamedChild(
            ElementId::from("settings-hc-preset-radios").into(),
            "item-3".into(),
        );
        window.click(night_sky_radio, cx);
        window.render_frame(cx);
        assert_eq!(
            app_state.read(cx).high_contrast_preset,
            HighContrastPreset::NightSky
        );
        assert_eq!(
            current_winui_theme(window, cx).color(ColorRole::SolidBackgroundFillBase),
            HighContrastPalette::NIGHT_SKY.window
        );

        // Return to Light mode (hides High Contrast presets) to verify Accent palette projections.
        window.click("settings-theme-combo", cx);
        window.render_frame(cx);
        let light_option: ElementId = ElementId::NamedChild(
            ElementId::from("settings-theme-combo").into(),
            "option-0".into(),
        );
        window.click(light_option, cx);
        window.render_frame(cx);
        assert_eq!(current_winui_theme(window, cx).mode(), ThemeMode::Light);
        assert!(window.try_find("settings-hc-preset-row").is_none());
        assert!(window.try_find(desert_radio).is_none());

        // 2. Accent color Windows preset swatches.
        window.click("settings-accent-teal", cx);
        window.render_frame(cx);
        assert_eq!(app_state.read(cx).accent_preset, AccentPreset::Teal);
        assert_eq!(
            current_winui_theme(window, cx).colors.accent(),
            AccentPreset::Teal.palette()
        );

        window.click("settings-accent-plum", cx);
        window.render_frame(cx);
        assert_eq!(app_state.read(cx).accent_preset, AccentPreset::Plum);
        assert_eq!(
            current_winui_theme(window, cx).colors.accent(),
            AccentPreset::Plum.palette()
        );

        // Custom AccentPalette::from_seed mutation propagates live.
        let custom_seed = Argb::from_rgb(0x2E, 0x7D, 0x32);
        app_state.update(cx, |s, cx| {
            s.set_custom_accent(custom_seed);
            s.apply(cx);
            cx.notify();
        });
        window.render_frame(cx);
        assert_eq!(
            current_winui_theme(window, cx).colors.accent(),
            AccentPalette::from_seed(custom_seed)
        );

        // 3. Window backdrop: Mica, MicaAlt, DesktopAcrylic, InAppAcrylic, Solid.
        let backdrop_checks = [
            (
                "settings-backdrop-mica-alt",
                WindowBackdropChoice::MicaAlt,
                MaterialBackdrop::MicaAlt,
            ),
            (
                "settings-backdrop-desktop-acrylic",
                WindowBackdropChoice::DesktopAcrylic,
                MaterialBackdrop::Acrylic,
            ),
            (
                "settings-backdrop-in-app-acrylic",
                WindowBackdropChoice::InAppAcrylic,
                MaterialBackdrop::Acrylic,
            ),
            (
                "settings-backdrop-solid",
                WindowBackdropChoice::Solid,
                MaterialBackdrop::Solid,
            ),
            (
                "settings-backdrop-mica",
                WindowBackdropChoice::Mica,
                MaterialBackdrop::Mica,
            ),
        ];
        for (btn_id, expected_choice, expected_backdrop) in backdrop_checks {
            window.click(btn_id, cx);
            window.render_frame(cx);
            assert_eq!(app_state.read(cx).backdrop_choice(), expected_choice);
            assert_eq!(current_winui_theme(window, cx).backdrop, expected_backdrop);
        }

        // 4. Density (Standard <-> Compact) & Layout direction (LTR <-> RTL).
        window.click("settings-toggle-density", cx);
        window.render_frame(cx);
        assert_eq!(
            current_winui_theme(window, cx).layout.density,
            Density::Compact
        );

        window.click("settings-toggle-rtl", cx);
        window.render_frame(cx);
        assert_eq!(
            current_winui_theme(window, cx).layout.direction,
            Direction::Rtl
        );

        // 5. Reduce motion toggle.
        window.click("settings-toggle-motion", cx);
        window.render_frame(cx);
        assert!(current_winui_theme(window, cx).motion.reduced_motion);

        // 6. TextScale Slider (1.0..=2.0).
        let text_scale_slider = page.read(cx).text_scale_slider().clone();
        text_scale_slider.update(cx, |slider, cx| {
            let delta = 1.5 - slider.value().end();
            slider.step_thumb(true, delta, window, cx);
            slider.handle_release(cx);
        });
    })
    .expect("step TextScale slider");

    // Flush GPUI entity subscription effects emitted by SliderState.
    cx.run_until_parked();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let got_slider = page.read(cx).text_scale_slider().read(cx).value().end();
        let got_state = app_state.read(cx).text_scale;
        let got_theme = current_winui_theme(window, cx).typography.text_scale();
        assert!(
            (got_theme - 1.5).abs() < 0.01,
            "expected text_scale ~1.5: slider={got_slider}, app_state={got_state}, theme={got_theme}"
        );
        assert!(window.try_find("settings-reset-text-scale").is_some());

        window.click("settings-reset-text-scale", cx);
        window.render_frame(cx);
        assert!((current_winui_theme(window, cx).typography.text_scale() - 1.0).abs() < 0.01);

        // 7. ElementSoundPlayer state (Auto/On/Off), volume Slider, and spatial audio.
        let sound_on_id: ElementId = (
            ElementId::from((ElementId::from("settings-sound-state"), "item")),
            SharedString::new_static("on"),
        )
            .into();
        window.click(sound_on_id, cx);
        window.render_frame(cx);
        assert_eq!(
            current_winui_theme(window, cx).sound.state,
            ElementSoundPlayerState::On
        );

        let sound_auto_id: ElementId = (
            ElementId::from((ElementId::from("settings-sound-state"), "item")),
            SharedString::new_static("auto"),
        )
            .into();
        window.click(sound_auto_id, cx);
        window.render_frame(cx);
        assert_eq!(
            current_winui_theme(window, cx).sound.state,
            ElementSoundPlayerState::Auto
        );

        let volume_slider = page.read(cx).sound_volume_slider().clone();
        volume_slider.update(cx, |slider, cx| {
            let delta = 0.4 - slider.value().end();
            slider.step_thumb(true, delta, window, cx);
            slider.handle_release(cx);
        });
    })
    .expect("step Sound volume slider");

    cx.run_until_parked();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert!((current_winui_theme(window, cx).sound.volume() - 0.4).abs() < 0.01);

        window.click("settings-toggle-spatial-audio", cx);
        window.render_frame(cx);
        assert_eq!(
            current_winui_theme(window, cx).sound.spatial_audio_mode,
            ElementSpatialAudioMode::On
        );

        // 8. About references render.
        assert!(window.try_find("settings-link-learn").is_some());
        assert!(window.try_find("settings-link-xaml").is_some());
        assert!(window.try_find("settings-link-gallery").is_some());

        // 9. Expand the Custom Accent ColorPicker SettingsExpander.
        window.click("settings-expander-accent-picker-trigger", cx);
        window.render_frame(cx);
    })
    .expect("run SettingsPage live mutation assertions");

    // Advance past expander reveal transition (instant since ReduceMotion is active, safe either way).
    cx.executor().timer(Duration::from_millis(50)).await;
    cx.wait_for(handle.into(), Duration::from_millis(500), |window, _| {
        window
            .try_find("settings-accent-color-picker")
            .is_some_and(|el| el.visible())
    })
    .await;

    cx.update_window(handle.into(), |_, window, _| {
        assert!(window.try_find("settings-accent-color-picker").is_some());
    })
    .expect("verify expanded ColorPicker is visible");
}
