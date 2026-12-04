#![cfg(feature = "test-support")]

use std::sync::Arc;

use gpui::{
    AppContext as _, Context, Image, ImageFormat, IntoElement, ObjectFit, ParentElement as _,
    Render, Role, Styled, TestAppContext, Window, div, px,
};
use gpui_winui_components::display::{BitmapIcon, FontIcon, Icon, PathIcon, SymbolIcon};
use gpui_winui_foundation::{
    ColorRole, Direction, ThemeScope, WinUiRoot, WinUiTheme,
    test::{TestQueryExt as _, TestWindowExt as _},
};
use gpui_winui_icons::{IconName, SegoeGlyph, Symbol};

/// Minimal valid 1×1 opaque blue PNG (68 bytes) for deterministic in-memory `BitmapIcon` tests.
const ONE_BY_ONE_PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4,
    0x89, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x60, 0x60, 0xF8, 0xFF,
    0x1F, 0x00, 0x03, 0x04, 0x01, 0xFE, 0x74, 0x89, 0x26, 0xA8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45,
    0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
];

fn init_test_env(cx: &mut TestAppContext) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light().reduced_motion(true), cx);
    });
}

#[gpui::test]
fn all_builtin_icons_render_regular_and_filled(cx: &mut TestAppContext) {
    init_test_env(cx);

    struct AllIconsHarness;

    impl Render for AllIconsHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let mut container = div().flex().flex_wrap().w(px(640.0)).gap(px(4.0));
            for &icon in IconName::ALL {
                container = container
                    .child(Icon::new(icon).size(px(16.0)))
                    .child(Icon::new(icon).filled(true).size(px(16.0)));
            }
            container
                .child(
                    Icon::new(IconName::Bold)
                        .label("icon-bold", "Bold Icon")
                        .accessibility_id("test.icon.bold"),
                )
                .child(
                    Icon::new(IconName::Terminal)
                        .filled(true)
                        .label("icon-terminal", "Terminal Icon")
                        .accessibility_id("test.icon.terminal"),
                )
        }
    }

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |_, cx| cx.new(|_| AllIconsHarness))
        })
        .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        let bold = window.find_by_label("Bold Icon");
        assert_eq!(bold.role(), Some(Role::Image));
        assert!(bold.bounds().size.width >= px(16.0));

        let terminal = window.find_by_label("Terminal Icon");
        assert_eq!(terminal.role(), Some(Role::Image));
        assert!(terminal.bounds().size.width >= px(16.0));
    })
    .unwrap();
}

#[gpui::test]
fn symbol_icon_and_bitmap_icon_render_in_ltr_and_rtl(cx: &mut TestAppContext) {
    init_test_env(cx);

    struct SymbolAndBitmapHarness {
        bitmap: Arc<Image>,
    }

    impl Render for SymbolAndBitmapHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    SymbolIcon::new(Symbol::Setting)
                        .size(px(20.0))
                        .color_spec(ColorRole::AccentTextFillPrimary)
                        .label("sym-setting", "Settings Symbol")
                        .accessibility_id("test.symbol.setting"),
                )
                .child(
                    SymbolIcon::new(Symbol::Play)
                        .filled(true)
                        .size(px(20.0))
                        .label("sym-play", "Play Symbol"),
                )
                .child(
                    SymbolIcon::new(Symbol::Back)
                        .use_system_font(true)
                        .size(px(20.0))
                        .label("sym-back-font", "Back Font Symbol"),
                )
                .child(
                    ThemeScope::new(
                        SymbolIcon::new(Symbol::Send)
                            .use_system_font(true)
                            .size(px(20.0))
                            .label("sym-send-rtl", "Send RTL Symbol"),
                    )
                    .direction(Direction::Rtl),
                )
                .child(
                    BitmapIcon::new(self.bitmap.clone())
                        .size(px(24.0))
                        .object_fit(ObjectFit::Contain)
                        .label("bmp-mono", "Monochrome Bitmap Icon")
                        .accessibility_id("test.bitmap.mono"),
                )
                .child(
                    BitmapIcon::new(self.bitmap.clone())
                        .show_as_monochrome(false)
                        .size(px(24.0))
                        .fallback(|| Icon::new(IconName::Image).into_any_element())
                        .label("bmp-color", "Full Color Bitmap Icon")
                        .accessibility_id("test.bitmap.color"),
                )
        }
    }

    let bitmap = Arc::new(Image::from_bytes(ImageFormat::Png, ONE_BY_ONE_PNG.to_vec()));
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |_, cx| {
                cx.new(|_| SymbolAndBitmapHarness { bitmap })
            })
        })
        .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        let setting = window.find_by_label("Settings Symbol");
        assert_eq!(setting.role(), Some(Role::Image));
        assert_eq!(setting.bounds().size.width, px(20.0));

        let play = window.find_by_label("Play Symbol");
        assert_eq!(play.role(), Some(Role::Image));
        assert_eq!(play.bounds().size.width, px(20.0));

        let back_font = window.find_by_label("Back Font Symbol");
        assert_eq!(back_font.role(), Some(Role::Image));
        assert_eq!(back_font.bounds().size.width, px(20.0));

        let send_rtl = window.find_by_label("Send RTL Symbol");
        assert_eq!(send_rtl.role(), Some(Role::Image));
        assert_eq!(send_rtl.bounds().size.width, px(20.0));

        let bmp_mono = window.find_by_label("Monochrome Bitmap Icon");
        assert_eq!(bmp_mono.role(), Some(Role::Image));
        assert_eq!(bmp_mono.bounds().size.width, px(24.0));

        let bmp_color = window.find_by_label("Full Color Bitmap Icon");
        assert_eq!(bmp_color.role(), Some(Role::Image));
        assert_eq!(bmp_color.bounds().size.width, px(24.0));
    })
    .unwrap();
}

#[gpui::test]
fn font_icon_rtl_mirroring_resolves_mirrored_glyphs_and_svg_fallback(cx: &mut TestAppContext) {
    init_test_env(cx);

    // Direct glyph resolution checks for official mirrored Segoe Fluent Icons pairs.
    let back_auto = FontIcon::new(SegoeGlyph::BACK);
    assert!(back_auto.should_mirror_in(Direction::Rtl));
    assert!(!back_auto.should_mirror_in(Direction::Ltr));
    assert_eq!(
        back_auto.resolved_glyph(Direction::Rtl).as_ref(),
        SegoeGlyph::FORWARD.to_string()
    );

    let setting_auto = FontIcon::new(SegoeGlyph::SETTING);
    assert!(!setting_auto.should_mirror_in(Direction::Rtl));

    let sym_back = SymbolIcon::new(Symbol::Back);
    assert!(sym_back.should_mirror_in(Direction::Rtl));
    assert!(!sym_back.should_mirror_in(Direction::Ltr));

    let back_mirrored = FontIcon::new(SegoeGlyph::BACK).mirror_in_rtl(true);
    assert_eq!(
        back_mirrored.resolved_glyph(Direction::Ltr).as_ref(),
        SegoeGlyph::BACK.to_string()
    );
    assert_eq!(
        back_mirrored.resolved_glyph(Direction::Rtl).as_ref(),
        SegoeGlyph::FORWARD.to_string()
    );

    let back_unmirrored = FontIcon::new(SegoeGlyph::BACK).mirror_in_rtl(false);
    assert_eq!(
        back_unmirrored.resolved_glyph(Direction::Rtl).as_ref(),
        SegoeGlyph::BACK.to_string()
    );

    let bullet_mirrored = FontIcon::new(SegoeGlyph::BULLET_LIST).mirror_in_rtl(true);
    assert_eq!(
        bullet_mirrored.resolved_glyph(Direction::Rtl).as_ref(),
        SegoeGlyph::BULLETED_LIST_MIRRORED.to_string()
    );

    let send_mirrored = FontIcon::new(SegoeGlyph::SEND).mirror_in_rtl(true);
    assert_eq!(
        send_mirrored.resolved_glyph(Direction::Rtl).as_ref(),
        SegoeGlyph::SEND_MIRRORED.to_string()
    );

    struct RtlFontIconHarness;

    impl Render for RtlFontIconHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            ThemeScope::new(
                div()
                    .flex()
                    .gap(px(8.0))
                    .child(
                        // Paired Segoe glyph: BACK -> FORWARD in RTL
                        FontIcon::new(SegoeGlyph::BACK)
                            .mirror_in_rtl(true)
                            .size(px(18.0))
                            .label("rtl-back", "RTL Back FontIcon"),
                    )
                    .child(
                        // Unpaired directional Segoe glyph: auto-mirrors via Fluent SVG fallback
                        FontIcon::new(SegoeGlyph::VOLUME)
                            .size(px(18.0))
                            .label("rtl-volume", "RTL Volume FontIcon"),
                    )
                    .child(
                        SymbolIcon::new(Symbol::Back)
                            .size(px(18.0))
                            .label("rtl-symbol-back", "RTL Back SymbolIcon"),
                    )
                    .child(
                        SymbolIcon::new(Symbol::Back)
                            .use_system_font(true)
                            .size(px(18.0))
                            .label("rtl-symbol-back-font", "RTL Back SymbolIcon Font"),
                    )
                    .child(
                        // Custom PathIcon mirroring in RTL
                        PathIcon::polygon([(0.2, 0.1), (0.9, 0.5), (0.2, 0.9)])
                            .mirror_in_rtl(true)
                            .size(px(18.0))
                            .label("rtl-path", "RTL PathIcon"),
                    ),
            )
            .direction(Direction::Rtl)
        }
    }

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |_, cx| {
                cx.new(|_| RtlFontIconHarness)
            })
        })
        .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        let rtl_back = window.find_by_label("RTL Back FontIcon");
        assert_eq!(rtl_back.role(), Some(Role::Image));
        assert_eq!(rtl_back.bounds().size.width, px(18.0));

        let rtl_volume = window.find_by_label("RTL Volume FontIcon");
        assert_eq!(rtl_volume.role(), Some(Role::Image));
        assert_eq!(rtl_volume.bounds().size.width, px(18.0));

        let rtl_sym = window.find_by_label("RTL Back SymbolIcon");
        assert_eq!(rtl_sym.role(), Some(Role::Image));
        assert_eq!(rtl_sym.bounds().size.width, px(18.0));

        let rtl_sym_font = window.find_by_label("RTL Back SymbolIcon Font");
        assert_eq!(rtl_sym_font.role(), Some(Role::Image));
        assert_eq!(rtl_sym_font.bounds().size.width, px(18.0));

        let rtl_path = window.find_by_label("RTL PathIcon");
        assert_eq!(rtl_path.role(), Some(Role::Image));
        assert_eq!(rtl_path.bounds().size.width, px(18.0));
    })
    .unwrap();
}
