//! Headless GPUI integration tests covering all 9 WinUI 3 Design Guidance pages
//! (`color`, `typography`, `icons`, `geometry`, `spacing`, `materials`, `motion`,
//! `elevation`, and `accessibility`) plus the Design Guidance overview page.

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use gpui::{
    AppContext as _, Bounds, ElementId, Entity, TestAppContext, WindowBounds, WindowOptions, px,
    size,
};
use gpui_winui::{
    ColorRole, IconCategory, IconName, MaterialBackdrop, Symbol, ThemeMode, WinUiRoot, WinUiTheme,
    test::TestWindowExt as _, title_bar_window_options,
};
use gpui_winui_story::{
    DesignTopic, GalleryRoute, GalleryShell,
    pages::design::{
        color::COLOR_GROUPS,
        icons::{filter_icons, symbol_for_icon},
    },
};

fn gallery_window_options_with_height(height: f32) -> WindowOptions {
    title_bar_window_options(
        Some("WinUI 3 Gallery — Design Guidance Tests"),
        MaterialBackdrop::Mica,
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                gpui::point(px(0.0), px(0.0)),
                size(px(1360.0), px(height)),
            ))),
            ..WindowOptions::default()
        },
    )
}

fn gallery_window_options() -> WindowOptions {
    gallery_window_options_with_height(920.0)
}

#[test]
fn color_groups_partition_all_color_roles_without_duplicates() {
    let mut seen = HashSet::new();
    for group in COLOR_GROUPS {
        assert!(
            !group.roles.is_empty(),
            "color group {} must not be empty",
            group.id
        );
        for &role in group.roles {
            assert!(
                seen.insert(role),
                "duplicate ColorRole {:?} in group {}",
                role,
                group.id
            );
        }
    }

    assert_eq!(
        seen.len(),
        ColorRole::ALL.len(),
        "COLOR_GROUPS must cover every ColorRole in ColorRole::ALL"
    );
    for &role in &ColorRole::ALL {
        assert!(
            seen.contains(&role),
            "ColorRole::{role:?} missing from COLOR_GROUPS"
        );
    }
}

#[test]
fn icons_filter_covers_all_builtin_icons_symbols_and_codepoints() {
    let all = filter_icons("", None);
    assert_eq!(all.len(), IconName::ALL.len());
    assert!(all.len() >= 145);

    let nav_only = filter_icons("", Some(IconCategory::Navigation));
    assert!(!nav_only.is_empty());
    assert!(
        nav_only
            .iter()
            .all(|i| i.category() == IconCategory::Navigation)
    );

    // Search by kebab-case name, Symbol name, and SegoeGlyph hex codepoint.
    let back_hits = filter_icons("back", None);
    assert!(back_hits.contains(&IconName::Back));

    let setting_hits = filter_icons("Setting", None);
    assert!(setting_hits.contains(&IconName::Settings));
    assert_eq!(symbol_for_icon(IconName::Settings), Some(Symbol::Setting));

    // E80F is SegoeGlyph::HOME.
    let codepoint_hits = filter_icons("e80f", None);
    assert!(codepoint_hits.contains(&IconName::Home));
}

#[gpui::test]
fn all_nine_design_guidance_pages_and_overview_render_cleanly(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_winui::init(WinUiTheme::dark(), cx));

    let shell_slot: Rc<RefCell<Option<Entity<GalleryShell>>>> = Rc::new(RefCell::new(None));
    let shell_init = shell_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(gallery_window_options(), cx, move |window, cx| {
                let entity = cx.new(|cx| GalleryShell::new(Some("design-guidance"), window, cx));
                *shell_init.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open GalleryShell on DesignGuidance");

    let shell = shell_slot
        .borrow()
        .clone()
        .expect("GalleryShell entity captured");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(shell.read(cx).active_route(), GalleryRoute::DesignGuidance);
        assert!(window.try_find("design-overview-infobar").is_some());

        let expected_landmarks: &[(DesignTopic, &str)] = &[
            (DesignTopic::Color, "design-color-token-browser"),
            (DesignTopic::Typography, "design-typography-ramp"),
            (DesignTopic::Icons, "design-icons-browser"),
            (DesignTopic::Geometry, "design-geometry-nested"),
            (DesignTopic::Spacing, "design-spacing-density"),
            (DesignTopic::Materials, "design-materials-themes"),
            (DesignTopic::Motion, "design-motion-curves"),
            (DesignTopic::Elevation, "design-elevation-borders"),
            (DesignTopic::Accessibility, "design-a11y-high-contrast"),
        ];

        for &(topic, landmark_id) in expected_landmarks {
            shell.update(cx, |s, cx| {
                s.navigate_to(GalleryRoute::DesignTopic(topic), window, cx);
            });
            window.render_frame(cx);
            assert_eq!(
                shell.read(cx).active_route(),
                GalleryRoute::DesignTopic(topic)
            );
            assert!(
                window.try_find(landmark_id).is_some(),
                "expected landmark `{landmark_id}` on DesignTopic::{topic:?} page"
            );
        }

        // Re-render Accessibility and Spacing under Light and HighContrast modes cleanly.
        let app_state = shell.read(cx).app_state().clone();
        for mode in [ThemeMode::Light, ThemeMode::HighContrast] {
            app_state.update(cx, |s, cx| {
                s.set_mode(mode);
                s.apply(cx);
                cx.notify();
            });
            for topic in [DesignTopic::Spacing, DesignTopic::Accessibility] {
                shell.update(cx, |s, cx| {
                    s.navigate_to(GalleryRoute::DesignTopic(topic), window, cx);
                });
                window.render_frame(cx);
            }
        }
    })
    .expect("render all 9 Design Guidance pages");
}

#[gpui::test]
fn design_icons_search_toggle_inspect_and_copy_work(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_winui::init(WinUiTheme::light(), cx));

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(
                gallery_window_options_with_height(1200.0),
                cx,
                |window, cx| cx.new(|cx| GalleryShell::new(Some("design-icons"), window, cx)),
            )
        })
        .expect("open Icons Design Guidance page");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        assert!(window.try_find("design-icons-browser").is_some());
        assert!(window.try_find("design-icon-tile-home").is_some());

        // Toggle Filled and RTL mirror switches without panicking.
        window.click("design-icons-filled-toggle", cx);
        window.render_frame(cx);
        window.click("design-icons-rtl-toggle", cx);
        window.render_frame(cx);

        // Select the Home icon tile and copy its Rust snippet to the clipboard.
        window.click("design-icon-tile-home", cx);
        window.render_frame(cx);
        window.click("design-icons-copy-snippet", cx);
        window.render_frame(cx);

        let copied = cx
            .read_from_clipboard()
            .and_then(|item| item.text())
            .expect("clipboard should contain copied icon snippet");
        assert!(
            copied.contains("IconName::Home"),
            "expected IconName::Home in copied snippet, got: {copied}"
        );
        assert!(
            copied.contains(".filled(true)"),
            "expected .filled(true) in copied snippet, got: {copied}"
        );
    })
    .expect("exercise Icons page interactions");
}

#[gpui::test]
fn design_motion_triggers_and_color_token_copy_work(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_winui::init(WinUiTheme::dark(), cx));

    let shell_slot: Rc<RefCell<Option<Entity<GalleryShell>>>> = Rc::new(RefCell::new(None));
    let shell_init = shell_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(
                gallery_window_options_with_height(3200.0),
                cx,
                move |window, cx| {
                    let entity = cx.new(|cx| GalleryShell::new(Some("design-motion"), window, cx));
                    *shell_init.borrow_mut() = Some(entity.clone());
                    entity
                },
            )
        })
        .expect("open Motion Design Guidance page");

    let shell = shell_slot
        .borrow()
        .clone()
        .expect("GalleryShell entity captured");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        // Trigger Motion playground animations (curves, spring, page transition, theme transitions,
        // connected animation, and ReduceMotion comparison).
        for trigger_id in [
            "design-motion-trigger-curves",
            "design-motion-spring-trigger",
            "motion-page-kind-slide",
            "motion-tt-entrance",
            "motion-tt-content",
            "motion-tt-popup",
            "motion-tt-reposition",
            "motion-tt-add",
            "design-motion-connected-trigger",
            "design-motion-compare-trigger",
        ] {
            assert!(
                window.try_find(trigger_id).is_some(),
                "expected Motion control `{trigger_id}`"
            );
            window.click(trigger_id, cx);
            window.render_frame(cx);
        }

        // Navigate to Color page and copy a semantic token name.
        shell.update(cx, |s, cx| {
            s.navigate_to(GalleryRoute::DesignTopic(DesignTopic::Color), window, cx);
        });
        window.render_frame(cx);

        let copy_id = "copy-role-winui.sys.color.text-fill-primary";
        assert!(window.try_find(copy_id).is_some());
        window.click(copy_id, cx);
        window.render_frame(cx);

        let copied = cx
            .read_from_clipboard()
            .and_then(|item| item.text())
            .expect("clipboard should contain copied color token name");
        assert_eq!(copied, ColorRole::TextFillPrimary.name());
    })
    .expect("exercise Motion triggers and Color token copy");
}

#[gpui::test]
fn materials_dark_theme_scope_resolves_dark_mica_and_mica_alt_colors(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_winui::init(WinUiTheme::light(), cx));

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(
                gallery_window_options_with_height(1600.0),
                cx,
                |window, cx| cx.new(|cx| GalleryShell::new(Some("design-materials"), window, cx)),
            )
        })
        .expect("open Materials Design Guidance page");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        // In Light mode, Mica (#F3F3F3) and MicaAlt (#DADADA) resolve from the active Light theme.
        let light_mica_label = window
            .find("design-materials-tile-mica")
            .label()
            .expect("Mica tile accessible label")
            .to_owned();
        let light_mica_alt_label = window
            .find("design-materials-tile-mica-alt")
            .label()
            .expect("MicaAlt tile accessible label")
            .to_owned();
        assert!(
            light_mica_label.contains("#F3F3F3"),
            "expected Light Mica #F3F3F3 before toggle, got: {light_mica_label}"
        );
        assert!(
            light_mica_alt_label.contains("#DADADA"),
            "expected Light MicaAlt #DADADA before toggle, got: {light_mica_alt_label}"
        );

        // Toggle per-card Dark ThemeScope on the Materials showcase ControlExample.
        let toggle_id: ElementId =
            (ElementId::from("design-materials-showcase"), "theme-toggle").into();
        window.click(toggle_id, cx);
        window.render_frame(cx);

        // Inside Dark ThemeScope, Mica and MicaAlt MUST resolve Dark fills (#202020 and #0A0A0A)
        // instead of stale Light fills.
        let dark_mica_label = window
            .find("design-materials-tile-mica")
            .label()
            .expect("Mica tile accessible label after Dark toggle")
            .to_owned();
        let dark_mica_alt_label = window
            .find("design-materials-tile-mica-alt")
            .label()
            .expect("MicaAlt tile accessible label after Dark toggle")
            .to_owned();
        assert!(
            dark_mica_label.contains("#202020"),
            "expected Dark Mica #202020 inside Dark ThemeScope, got: {dark_mica_label}"
        );
        assert!(
            dark_mica_alt_label.contains("#0A0A0A"),
            "expected Dark MicaAlt #0A0A0A inside Dark ThemeScope, got: {dark_mica_alt_label}"
        );
    })
    .expect("verify Materials Dark ThemeScope Mica & MicaAlt colors");
}

#[gpui::test]
fn design_icons_rtl_toggle_mirrors_font_icon_and_symbol_icon_previews(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_winui::init(WinUiTheme::light(), cx));

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(
                gallery_window_options_with_height(1200.0),
                cx,
                |window, cx| cx.new(|cx| GalleryShell::new(Some("design-icons"), window, cx)),
            )
        })
        .expect("open Icons Design Guidance page");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        // Default selection is IconName::Back (SegoeGlyph U+E72B, Symbol::Back).
        // In LTR mode, neither FontIcon nor SymbolIcon mirrors.
        let ltr_segoe = window
            .find("design-icons-preview-segoe")
            .label()
            .expect("SegoeGlyph preview label")
            .to_owned();
        let ltr_symbol = window
            .find("design-icons-preview-symbol")
            .label()
            .expect("SymbolIcon preview label")
            .to_owned();
        assert!(
            ltr_segoe.contains("U+E72B") && ltr_segoe.contains("mirrored=false"),
            "expected unmirrored U+E72B in LTR, got: {ltr_segoe}"
        );
        assert!(
            ltr_symbol.contains("SymbolIcon Back") && ltr_symbol.contains("mirrored=false"),
            "expected unmirrored Symbol::Back in LTR, got: {ltr_symbol}"
        );

        // Enable the RTL mirroring preview toggle.
        window.click("design-icons-rtl-toggle", cx);
        window.render_frame(cx);

        // Both FontIcon (U+E72B Back -> U+E72A Forward) and SymbolIcon (Symbol::Back)
        // must resolve inside the RTL ThemeScope and mirror.
        let rtl_segoe = window
            .find("design-icons-preview-segoe")
            .label()
            .expect("SegoeGlyph preview label after RTL toggle")
            .to_owned();
        let rtl_symbol = window
            .find("design-icons-preview-symbol")
            .label()
            .expect("SymbolIcon preview label after RTL toggle")
            .to_owned();
        assert!(
            rtl_segoe.contains("U+E72A")
                && rtl_segoe.contains("dir=Rtl")
                && rtl_segoe.contains("mirrored=true"),
            "expected FontIcon U+E72B to mirror to U+E72A in RTL, got: {rtl_segoe}"
        );
        assert!(
            rtl_symbol.contains("SymbolIcon Back")
                && rtl_symbol.contains("dir=Rtl")
                && rtl_symbol.contains("mirrored=true"),
            "expected SymbolIcon::new(Symbol::Back) to mirror in RTL, got: {rtl_symbol}"
        );
    })
    .expect("verify Icons page RTL mirroring for FontIcon and SymbolIcon");
}
