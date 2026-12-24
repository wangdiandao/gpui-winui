//! Resolution checks against values read directly from the vendored XAML.

use gpui_winui_theme::{
    AccentColors, Brush, Color, CornerRadius, Density, GradientMapping, ResourceKey, ResourceValue,
    StyleKey, SystemInputs, Theme, ThemeVariant, Thickness, keys, styles,
};

const VARIANTS: [ThemeVariant; 3] = [
    ThemeVariant::Light,
    ThemeVariant::Dark,
    ThemeVariant::HighContrast,
];

fn argb(theme: &Theme, key: ResourceKey) -> u32 {
    theme.color(key).to_argb()
}

#[test]
fn text_fill_follows_the_theme_dictionaries() {
    // Common_themeresources_any.xaml: Default (dark) #FFFFFF, Light #E4000000.
    assert_eq!(
        argb(
            &Theme::new(ThemeVariant::Dark),
            keys::TEXT_FILL_COLOR_PRIMARY
        ),
        0xFFFF_FFFF
    );
    assert_eq!(
        argb(
            &Theme::new(ThemeVariant::Light),
            keys::TEXT_FILL_COLOR_PRIMARY
        ),
        0xE400_0000
    );
    // HighContrast maps the brush to SystemColorWindowTextColor. (Its raw
    // `TextFillColorPrimary` color is a red sentinel: templates use the brushes.)
    assert_eq!(
        argb(
            &Theme::new(ThemeVariant::HighContrast),
            keys::TEXT_FILL_COLOR_PRIMARY_BRUSH
        ),
        SystemInputs::default().high_contrast.window_text.to_argb()
    );
    assert_eq!(
        argb(
            &Theme::new(ThemeVariant::HighContrast),
            keys::TEXT_FILL_COLOR_PRIMARY
        ),
        0xFFFF_0000
    );
}

#[test]
fn controls_library_overrides_generic() {
    // generic.xaml defines ButtonPadding as 8,4,8,5; Button_themeresources.xaml as 11,5,11,6.
    let theme = Theme::new(ThemeVariant::Light);
    assert_eq!(
        theme.thickness(keys::BUTTON_PADDING),
        Thickness::new(11.0, 5.0, 11.0, 6.0)
    );
    assert_eq!(
        theme.corner_radius(keys::CONTROL_CORNER_RADIUS),
        CornerRadius::uniform(4.0)
    );
    assert_eq!(
        theme.corner_radius(keys::OVERLAY_CORNER_RADIUS),
        CornerRadius::uniform(8.0)
    );
}

#[test]
fn accent_brushes_use_system_inputs() {
    let accent = AccentColors::default();
    let light = Theme::new(ThemeVariant::Light);
    let dark = Theme::new(ThemeVariant::Dark);
    assert_eq!(
        light.color(keys::ACCENT_FILL_COLOR_DEFAULT_BRUSH),
        accent.dark1
    );
    assert_eq!(
        dark.color(keys::ACCENT_FILL_COLOR_DEFAULT_BRUSH),
        accent.light2
    );

    let custom = SystemInputs {
        accent: AccentColors {
            light2: Color::from_argb(0xFF12_3456),
            ..accent
        },
        ..SystemInputs::default()
    };
    let dark = Theme::with_options(ThemeVariant::Dark, Density::Standard, custom);
    assert_eq!(
        dark.color(keys::ACCENT_FILL_COLOR_DEFAULT_BRUSH).to_argb(),
        0xFF12_3456
    );
}

#[test]
fn elevation_border_gradient_is_flipped_in_light_theme() {
    for (variant, flipped) in [(ThemeVariant::Light, true), (ThemeVariant::Dark, false)] {
        let Brush::LinearGradient(gradient) =
            Theme::new(variant).brush(keys::CONTROL_ELEVATION_BORDER_BRUSH)
        else {
            panic!("ControlElevationBorderBrush is a gradient");
        };
        assert_eq!(gradient.mapping, GradientMapping::Absolute);
        assert_eq!((gradient.end.x, gradient.end.y), (0.0, 3.0));
        assert_eq!(gradient.stops.len(), 2);
        assert_eq!(
            gradient
                .relative_transform
                .is_some_and(|t| t.scale_y == -1.0),
            flipped
        );
    }
}

#[test]
fn compact_density_overrides_only_its_keys() {
    let standard = Theme::new(ThemeVariant::Light);
    let compact = Theme::with_options(
        ThemeVariant::Light,
        Density::Compact,
        SystemInputs::default(),
    );
    assert_eq!(standard.double(keys::COMBO_BOX_MIN_HEIGHT), 32.0);
    assert_eq!(compact.double(keys::COMBO_BOX_MIN_HEIGHT), 24.0);
    assert_eq!(
        compact.thickness(keys::BUTTON_PADDING),
        standard.thickness(keys::BUTTON_PADDING)
    );
}

#[test]
fn styles_flatten_based_on_chains() {
    let theme = Theme::new(ThemeVariant::Light);
    let implicit = theme
        .style(StyleKey::implicit("Button").expect("implicit Button style"))
        .expect("resolved");
    let padding = implicit.get("Padding").and_then(|value| value.thickness());
    assert_eq!(padding, Some(Thickness::new(11.0, 5.0, 11.0, 6.0)));
    assert_eq!(
        implicit
            .get("FocusVisualMargin")
            .and_then(|value| value.literal()),
        Some("-3")
    );

    let body = theme
        .style(styles::BODY_TEXT_BLOCK_STYLE)
        .expect("BodyTextBlockStyle");
    assert_eq!(
        body.get("FontSize").and_then(|value| value.double()),
        Some(14.0)
    );
    assert_eq!(
        body.get("FontWeight")
            .and_then(|value| value.font_weight())
            .map(|w| w.0),
        Some(400)
    );
    let strong = theme
        .style(styles::BODY_STRONG_TEXT_BLOCK_STYLE)
        .expect("BodyStrongTextBlockStyle");
    assert_eq!(
        strong
            .get("FontWeight")
            .and_then(|value| value.font_weight())
            .map(|w| w.0),
        Some(600)
    );
}

#[test]
fn explicit_styles_layer_over_the_default_style() {
    // AccentButtonStyle sets no Padding; XAML takes it from the default Button style.
    let theme = Theme::new(ThemeVariant::Light);
    let accent = theme.control_style("Button", Some(styles::ACCENT_BUTTON_STYLE));
    assert_eq!(
        accent.get("Padding").and_then(|v| v.thickness()),
        Some(Thickness::new(11.0, 5.0, 11.0, 6.0))
    );
    let background = accent
        .get("Background")
        .and_then(|v| v.brush())
        .map(|b| b.representative_color());
    assert_eq!(
        background,
        Some(theme.color(keys::ACCENT_BUTTON_BACKGROUND))
    );
}

#[test]
fn keys_round_trip_by_name() {
    assert_eq!(keys::TEXT_FILL_COLOR_PRIMARY.name(), "TextFillColorPrimary");
    assert_eq!(
        ResourceKey::from_name("TextFillColorPrimary"),
        Some(keys::TEXT_FILL_COLOR_PRIMARY)
    );
    assert_eq!(ResourceKey::from_name("NotAWinUiKey"), None);
    assert_eq!(styles::DEFAULT_BUTTON_STYLE.name(), "DefaultButtonStyle");
}

#[test]
fn every_style_setter_resource_resolves() {
    for variant in VARIANTS {
        for density in [Density::Standard, Density::Compact] {
            let theme = Theme::with_options(variant, density, SystemInputs::default());
            for key in StyleKey::all() {
                let Some(style) = theme.style(key) else {
                    continue;
                };
                for (property, value) in style.setters() {
                    if let gpui_winui_theme::SetterValue::Resource(
                        resource,
                        ResourceValue::Missing,
                    ) = value
                    {
                        panic!(
                            "{variant:?}/{density:?}: {}.{property} references {} which has no value",
                            key.name(),
                            resource.name()
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn empty_implicit_style_keeps_the_default_style() {
    // Deprecated_themeresources.xaml: <Style TargetType="ProgressBar" />.
    let style = Theme::new(ThemeVariant::Light).control_style("ProgressBar", None);
    let min_height = style.get("MinHeight").and_then(|value| value.double());
    assert_eq!(min_height, Some(3.0));
    assert!(style.get("CornerRadius").is_some());
}
