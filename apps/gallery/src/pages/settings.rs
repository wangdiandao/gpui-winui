//! Authentic live WinUI 3 Gallery **Settings** page ([`SettingsPage`]).
//!
//! Built with [`SettingsCard`], [`SettingsExpander`], and [`SettingsExpanderItem`], wired directly
//! to the live [`GalleryAppState`] and global [`gpui_winui::WinUiTheme`]:
//! - App theme (`Light`, `Dark`, `HighContrast`, `System`) + High Contrast preset selector
//! - Accent color Windows preset swatches + expandable [`ColorPicker`] calling `AccentPalette::from_seed`
//! - Window backdrop (`Mica`, `MicaAlt`, `DesktopAcrylic`, `InAppAcrylic`, `Solid`)
//! - Density (`Standard` vs `Compact`) & Layout direction (`Ltr` vs `Rtl`)
//! - Motion (`ReduceMotionPreference`), `TextScale` [`Slider`] (`1.0..=2.0`), and `ElementSoundPlayer`
//! - About (`gpui-winui` version and official WinUI 3 references, noting WebView2 exclusion)

use gpui::{
    AnyView, App, AppContext as _, Context, Entity, InteractiveElement, IntoElement,
    ParentElement as _, Render, SharedString, StatefulInteractiveElement as _, Styled,
    Subscription, Window, div, px,
};
use gpui_base::{LogicalStyledExt as _, TestSupportExt as _};
use gpui_winui::{
    Argb, Border, Button, ColorPicker, ColorRole, CornerRadiusRole, Density, Direction,
    ElementSoundPlayerState, ElementSpatialAudioMode, HyperlinkButton, IconName, RadioButtonOption,
    RadioButtons, ReduceMotionPreference, SelectorBar, SelectorBarItem, SettingsCard,
    SettingsExpander, SettingsExpanderItem, Slider, SliderEvent, SliderState, StackPanel,
    TextBlock, ThemeMode, TickPlacement, ToggleButton, ToggleSwitch, WrapPanel,
};

use crate::{
    catalog::{DesignTopic, control_count},
    pages::{
        AccentPreset, AppThemePreference, GalleryAppState, HighContrastPreset, PageContext,
        WindowBackdropChoice,
    },
};

/// Constructs the live Gallery [`SettingsPage`] view.
pub fn build(page_ctx: PageContext, window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| SettingsPage::new(page_ctx, window, cx)).into()
}

/// Live application Settings page driving [`GalleryAppState`] and [`gpui_winui::WinUiTheme`].
pub struct SettingsPage {
    page_ctx: PageContext,
    text_scale_slider: Entity<SliderState>,
    sound_volume_slider: Entity<SliderState>,
    accent_picker_expanded: bool,
    _subscriptions: Vec<Subscription>,
}

impl SettingsPage {
    /// Creates a new [`SettingsPage`] wired to `page_ctx.app_state`.
    pub fn new(page_ctx: PageContext, _window: &mut Window, cx: &mut Context<Self>) -> Self {
        let initial = page_ctx.app_state.read(cx).clone();

        let text_scale_slider = cx.new(|_| {
            SliderState::new()
                .min(1.0)
                .max(2.0)
                .step(0.05)
                .default_value(initial.text_scale)
        });
        let sound_volume_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(1.0)
                .step(0.05)
                .default_value(initial.sound.volume())
        });

        let mut subscriptions = Vec::new();
        subscriptions.push(cx.observe(&page_ctx.app_state, |_, _, cx| {
            cx.notify();
        }));

        let app_state_scale = page_ctx.app_state.clone();
        subscriptions.push(cx.subscribe(
            &text_scale_slider,
            move |_this, slider, event: &SliderEvent, cx| {
                if let SliderEvent::Change(_) = event {
                    let next_scale = slider.read(cx).value().end();
                    app_state_scale.update(cx, |state, cx| {
                        if (state.text_scale - next_scale).abs() > 1e-4 {
                            state.set_text_scale(next_scale);
                            state.apply(cx);
                            cx.notify();
                        }
                    });
                }
            },
        ));

        let app_state_vol = page_ctx.app_state.clone();
        subscriptions.push(cx.subscribe(
            &sound_volume_slider,
            move |_this, slider, event: &SliderEvent, cx| {
                if let SliderEvent::Change(_) = event {
                    let next_volume = slider.read(cx).value().end();
                    app_state_vol.update(cx, |state, cx| {
                        if (state.sound.volume() - next_volume).abs() > 1e-4 {
                            let next_sound = state.sound.with_volume(next_volume);
                            state.set_sound(next_sound);
                            state.apply(cx);
                            cx.notify();
                        }
                    });
                }
            },
        ));

        Self {
            page_ctx,
            text_scale_slider,
            sound_volume_slider,
            accent_picker_expanded: false,
            _subscriptions: subscriptions,
        }
    }

    /// Returns the [`SliderState`] driving live `TextScale` (`1.0..=2.0`).
    pub const fn text_scale_slider(&self) -> &Entity<SliderState> {
        &self.text_scale_slider
    }

    /// Returns the [`SliderState`] driving live `ElementSoundPlayer` volume (`0.0..=1.0`).
    pub const fn sound_volume_slider(&self) -> &Entity<SliderState> {
        &self.sound_volume_slider
    }

    fn theme_pref_index(pref: AppThemePreference) -> usize {
        match pref {
            AppThemePreference::Light => 0,
            AppThemePreference::Dark => 1,
            AppThemePreference::HighContrast => 2,
            AppThemePreference::System => 3,
        }
    }

    fn theme_pref_from_index(index: usize) -> AppThemePreference {
        match index {
            0 => AppThemePreference::Light,
            1 => AppThemePreference::Dark,
            2 => AppThemePreference::HighContrast,
            _ => AppThemePreference::System,
        }
    }

    fn theme_summary_label(state: &GalleryAppState) -> SharedString {
        match state.theme_preference {
            AppThemePreference::Light => SharedString::new_static("Light"),
            AppThemePreference::Dark => SharedString::new_static("Dark"),
            AppThemePreference::HighContrast => SharedString::from(format!(
                "High Contrast ({})",
                state.high_contrast_preset.label()
            )),
            AppThemePreference::System => match state.mode {
                ThemeMode::Light => SharedString::new_static("System (Light)"),
                ThemeMode::Dark => SharedString::new_static("System (Dark)"),
                ThemeMode::HighContrast => SharedString::new_static("System (High Contrast)"),
            },
        }
    }

    fn format_hex_rgb(color: Argb) -> SharedString {
        SharedString::from(format!(
            "#{:02X}{:02X}{:02X}",
            color.red(),
            color.green(),
            color.blue()
        ))
    }

    fn sound_state_key(state: ElementSoundPlayerState) -> &'static str {
        match state {
            ElementSoundPlayerState::Auto => "auto",
            ElementSoundPlayerState::On => "on",
            ElementSoundPlayerState::Off => "off",
        }
    }

    fn sound_state_from_key(key: &str) -> ElementSoundPlayerState {
        match key {
            "auto" => ElementSoundPlayerState::Auto,
            "on" => ElementSoundPlayerState::On,
            _ => ElementSoundPlayerState::Off,
        }
    }

    fn render_theme_section(&self, state: &GalleryAppState) -> impl IntoElement {
        let app_state = self.page_ctx.app_state.clone();
        let theme_radios = RadioButtons::new("settings-theme-radios")
            .max_columns(4)
            .selected_index(Some(Self::theme_pref_index(state.theme_preference)))
            .accessibility_label("Select application theme")
            .accessibility_id("gallery.settings.theme.radios")
            .item(
                RadioButtonOption::new("Light")
                    .accessibility_label("Light theme")
                    .accessibility_id("gallery.settings.theme.light"),
            )
            .item(
                RadioButtonOption::new("Dark")
                    .accessibility_label("Dark theme")
                    .accessibility_id("gallery.settings.theme.dark"),
            )
            .item(
                RadioButtonOption::new("High Contrast")
                    .accessibility_label("High Contrast theme")
                    .accessibility_id("gallery.settings.theme.high-contrast"),
            )
            .item(
                RadioButtonOption::new("Use system setting")
                    .accessibility_label("Use system theme setting")
                    .accessibility_id("gallery.settings.theme.system"),
            )
            .on_select(move |index, _, cx| {
                let pref = Self::theme_pref_from_index(index);
                app_state.update(cx, |s, cx| {
                    s.set_theme_preference(pref, cx);
                    s.apply(cx);
                    cx.notify();
                });
            });

        let mut expander = SettingsExpander::new("settings-expander-theme", "App theme")
            .header_icon(IconName::DarkTheme)
            .description("Select which Windows 11 theme mode to display across the entire app.")
            .default_expanded(true)
            .accessibility_id("gallery.settings.card.theme")
            .header_content(TextBlock::caption(Self::theme_summary_label(state)))
            .item(
                SettingsExpanderItem::new("settings-theme-mode-row", "Theme mode")
                    .description("Switch live between Light, Dark, High Contrast, or System.")
                    .accessibility_id("gallery.settings.theme.mode-row")
                    .content(theme_radios),
            );

        if state.mode == ThemeMode::HighContrast {
            let hc_state = self.page_ctx.app_state.clone();
            let hc_index = HighContrastPreset::ALL
                .iter()
                .position(|&p| p == state.high_contrast_preset)
                .unwrap_or(0);
            let mut hc_radios = RadioButtons::new("settings-hc-preset-radios")
                .max_columns(4)
                .selected_index(Some(hc_index))
                .accessibility_label("Select High Contrast preset")
                .accessibility_id("gallery.settings.hc-preset.radios")
                .on_select(move |index, _, cx| {
                    if let Some(&preset) = HighContrastPreset::ALL.get(index) {
                        hc_state.update(cx, |s, cx| {
                            s.set_high_contrast_preset(preset);
                            s.apply(cx);
                            cx.notify();
                        });
                    }
                });
            for &preset in HighContrastPreset::ALL {
                hc_radios = hc_radios.item(
                    RadioButtonOption::new(preset.label())
                        .accessibility_label(format!("{} High Contrast preset", preset.label()))
                        .accessibility_id(format!("gallery.settings.hc-preset.{}", preset.slug())),
                );
            }
            expander = expander.item(
                SettingsExpanderItem::new("settings-hc-preset-row", "High Contrast preset")
                    .description(
                        "Choose one of Windows 11's four opaque High Contrast system color palettes.",
                    )
                    .accessibility_id("gallery.settings.hc-preset.row")
                    .content(hc_radios),
            );
        }

        expander
    }

    fn render_accent_section(
        &self,
        state: &GalleryAppState,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let app_state = self.page_ctx.app_state.clone();
        let active_seed = state.accent.base;

        let mut swatch_row = WrapPanel::new()
            .horizontal_spacing(px(8.0))
            .vertical_spacing(px(8.0));

        for &(preset, label) in AccentPreset::PRESETS {
            let entity = app_state.clone();
            let slug = label.to_ascii_lowercase();
            let swatch_color = preset.palette().base;
            let checked = state.accent_preset == preset;
            swatch_row = swatch_row.child(
                ToggleButton::new(SharedString::from(format!("settings-accent-{slug}")))
                    .checked(checked)
                    .accessibility_label(format!("Use {label} accent color"))
                    .accessibility_id(format!("gallery.settings.accent.{slug}"))
                    .content(
                        div()
                            .flex_row_dir(cx)
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                Border::new()
                                    .w(px(14.0))
                                    .h(px(14.0))
                                    .corner_radius(CornerRadiusRole::Control)
                                    .background(swatch_color)
                                    .border_color_spec(ColorRole::ControlStrokeDefault)
                                    .border_thickness(px(1.0)),
                            )
                            .child(TextBlock::caption(label).color(if checked {
                                ColorRole::TextOnAccentFillPrimary
                            } else {
                                ColorRole::TextFillPrimary
                            })),
                    )
                    .on_change(move |_, _, _, cx| {
                        entity.update(cx, |s, cx| {
                            s.set_accent_preset(preset);
                            s.apply(cx);
                            cx.notify();
                        });
                    }),
            );
        }

        let picker_state = self.page_ctx.app_state.clone();
        let accent_swatch_badge = div()
            .flex_row_dir(cx)
            .items_center()
            .gap(px(8.0))
            .child(
                Border::new()
                    .w(px(18.0))
                    .h(px(18.0))
                    .corner_radius(CornerRadiusRole::Control)
                    .background(active_seed)
                    .border_color_spec(ColorRole::ControlStrokeDefault)
                    .border_thickness(px(1.0)),
            )
            .child(TextBlock::caption(Self::format_hex_rgb(active_seed)));

        let presets_card = SettingsCard::new("settings-card-accent", "Accent color presets")
            .header_icon(IconName::Color)
            .description(
                "Pick a Windows 11 accent swatch to derive a WCAG-verified 7-step Fluent ramp live.",
            )
            .accessibility_id("gallery.settings.card.accent")
            .content(swatch_row);

        let picker_expander =
            SettingsExpander::new("settings-expander-accent-picker", "Custom accent color")
                .header_icon(IconName::Sparkle)
                .description(
                    "Expand the WinUI 3 ColorPicker to derive any custom accent via AccentPalette::from_seed.",
                )
                .expanded(self.accent_picker_expanded)
                .accessibility_id("gallery.settings.card.accent-picker")
                .header_content(accent_swatch_badge)
                .on_expanded_change(cx.listener(|this, expanded: &bool, _, cx| {
                    this.accent_picker_expanded = *expanded;
                    cx.notify();
                }))
                .custom_item(
                    ColorPicker::new("settings-accent-color-picker")
                        .color(active_seed)
                        .is_alpha_enabled(false)
                        .is_more_button_visible(true)
                        .accessibility_label("Custom accent color picker")
                        .accessibility_id("gallery.settings.accent.picker")
                        .on_change(move |color: &Argb, _, cx| {
                            let seed = *color;
                            picker_state.update(cx, |s, cx| {
                                s.set_custom_accent(seed);
                                s.apply(cx);
                                cx.notify();
                            });
                        }),
                );

        StackPanel::vertical()
            .spacing(px(8.0))
            .w_full()
            .child(presets_card)
            .child(picker_expander)
    }

    fn render_backdrop_section(&self, state: &GalleryAppState) -> impl IntoElement {
        let active_choice = state.backdrop_choice();
        let mut choices_row = WrapPanel::new()
            .horizontal_spacing(px(8.0))
            .vertical_spacing(px(8.0));

        for &choice in WindowBackdropChoice::ALL {
            let entity = self.page_ctx.app_state.clone();
            choices_row = choices_row.child(
                ToggleButton::new(SharedString::from(format!(
                    "settings-backdrop-{}",
                    choice.slug()
                )))
                .label(choice.label())
                .checked(active_choice == choice)
                .accessibility_label(format!("Use {} window backdrop", choice.label()))
                .accessibility_id(format!("gallery.settings.backdrop.{}", choice.slug()))
                .on_change(move |_, _, _, cx| {
                    entity.update(cx, |s, cx| {
                        s.set_backdrop_choice(choice);
                        s.apply(cx);
                        cx.notify();
                    });
                }),
            );
        }

        SettingsCard::new("settings-card-backdrop", "Window backdrop")
            .header_icon(IconName::Layers)
            .description(
                "Switch live window material between Mica, Mica Alt, Desktop Acrylic, In-App Acrylic, and Solid.",
            )
            .accessibility_id("gallery.settings.card.backdrop")
            .content(choices_row)
    }

    fn render_density_layout_section(&self, state: &GalleryAppState) -> impl IntoElement {
        let density_entity = self.page_ctx.app_state.clone();
        let rtl_entity = self.page_ctx.app_state.clone();

        StackPanel::vertical()
            .spacing(px(8.0))
            .w_full()
            .child(
                SettingsCard::new("settings-card-density", "Density")
                    .header_icon(IconName::Layout)
                    .description(
                        "Switch between WinUI 3 Standard (32 epx) and Compact (24 epx) desktop control sizing.",
                    )
                    .accessibility_id("gallery.settings.card.density")
                    .content(
                        ToggleSwitch::new("settings-toggle-density")
                            .checked(state.density == Density::Compact)
                            .on_content("Compact")
                            .off_content("Standard")
                            .accessibility_label("Toggle Compact Density")
                            .accessibility_id("gallery.settings.toggle.density")
                            .on_change(move |compact, _, _, cx| {
                                density_entity.update(cx, |s, cx| {
                                    s.set_density(if compact {
                                        Density::Compact
                                    } else {
                                        Density::Standard
                                    });
                                    s.apply(cx);
                                    cx.notify();
                                });
                            }),
                    ),
            )
            .child(
                SettingsCard::new("settings-card-rtl", "Layout direction")
                    .header_icon(IconName::AlignRight)
                    .description(
                        "Toggle between Left-to-Right (LTR) and mirrored Right-to-Left (RTL) layout and icons.",
                    )
                    .accessibility_id("gallery.settings.card.rtl")
                    .content(
                        ToggleSwitch::new("settings-toggle-rtl")
                            .checked(state.direction == Direction::Rtl)
                            .on_content("RTL")
                            .off_content("LTR")
                            .accessibility_label("Toggle Right-to-Left Layout Direction")
                            .accessibility_id("gallery.settings.toggle.rtl")
                            .on_change(move |rtl, _, _, cx| {
                                rtl_entity.update(cx, |s, cx| {
                                    s.set_direction(if rtl {
                                        Direction::Rtl
                                    } else {
                                        Direction::Ltr
                                    });
                                    s.apply(cx);
                                    cx.notify();
                                });
                            }),
                    ),
            )
    }

    fn render_motion_scaling_sound_section(
        &self,
        state: &GalleryAppState,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let motion_entity = self.page_ctx.app_state.clone();
        let sound_state_entity = self.page_ctx.app_state.clone();
        let spatial_entity = self.page_ctx.app_state.clone();
        let reset_scale_entity = self.page_ctx.app_state.clone();
        let reset_scale_slider = self.text_scale_slider.clone();

        let text_scale_pct = (state.text_scale * 100.0).round() as u32;
        let volume_pct = (state.sound.volume() * 100.0).round() as u32;

        let motion_card = SettingsCard::new("settings-card-motion", "Reduce motion")
            .header_icon(IconName::Animation)
            .description(
                "Collapse page transitions, spring physics, and reveal animations to instant updates.",
            )
            .accessibility_id("gallery.settings.card.motion")
            .content(
                ToggleSwitch::new("settings-toggle-motion")
                    .checked(state.is_reduced_motion())
                    .on_content("Reduced")
                    .off_content("Full")
                    .accessibility_label("Toggle Reduce Motion")
                    .accessibility_id("gallery.settings.toggle.motion")
                    .on_change(move |reduced, _, _, cx| {
                        motion_entity.update(cx, |s, cx| {
                            s.set_reduce_motion(if reduced {
                                ReduceMotionPreference::Reduce
                            } else {
                                ReduceMotionPreference::Allow
                            });
                            s.apply(cx);
                            cx.notify();
                        });
                    }),
            );

        let text_scale_controls = div()
            .flex_row_dir(cx)
            .items_center()
            .gap(px(12.0))
            .child(
                Slider::new("settings-slider-text-scale", &self.text_scale_slider)
                    .length(px(200.0))
                    .tick_frequency(0.25)
                    .tick_placement(TickPlacement::BottomRight)
                    .value_formatter(|v| {
                        SharedString::from(format!("{}%", (v * 100.0).round() as u32))
                    })
                    .accessibility_label("Text scale factor")
                    .accessibility_id("gallery.settings.slider.text-scale"),
            )
            .child(
                TextBlock::body_strong(format!("{text_scale_pct}%"))
                    .color(ColorRole::AccentTextFillPrimary),
            )
            .children(((state.text_scale - 1.0).abs() > 0.01).then(|| {
                Button::new("settings-reset-text-scale")
                    .subtle()
                    .label("Reset")
                    .accessibility_label("Reset text scale to 100 percent")
                    .accessibility_id("gallery.settings.text-scale.reset")
                    .on_click(move |_, window, cx| {
                        reset_scale_slider.update(cx, |slider, cx| {
                            slider.set_value(1.0, window, cx);
                        });
                        reset_scale_entity.update(cx, |s, cx| {
                            s.set_text_scale(1.0);
                            s.apply(cx);
                            cx.notify();
                        });
                    })
            }));

        let text_scale_card = SettingsCard::new("settings-card-text-scale", "Text scale")
            .header_icon(IconName::Font)
            .description("Scale Windows Type Ramp text from 100% to 200% live across all controls.")
            .accessibility_id("gallery.settings.card.text-scale")
            .content(text_scale_controls);

        let sound_selector = SelectorBar::new("settings-sound-state")
            .selected_key(Self::sound_state_key(state.sound.state))
            .accessibility_label("ElementSoundPlayer state")
            .accessibility_id("gallery.settings.sound.state")
            .item(
                SelectorBarItem::new("auto", "Auto")
                    .accessibility_id("gallery.settings.sound.state.auto"),
            )
            .item(
                SelectorBarItem::new("on", "On")
                    .accessibility_id("gallery.settings.sound.state.on"),
            )
            .item(
                SelectorBarItem::new("off", "Off")
                    .accessibility_id("gallery.settings.sound.state.off"),
            )
            .on_select(move |key: &SharedString, _, cx| {
                let next_mode = Self::sound_state_from_key(key.as_ref());
                sound_state_entity.update(cx, |s, cx| {
                    let next = s.sound.with_state(next_mode);
                    s.set_sound(next);
                    s.apply(cx);
                    cx.notify();
                });
            });

        let volume_controls = div()
            .flex_row_dir(cx)
            .items_center()
            .gap(px(12.0))
            .child(
                Slider::new("settings-slider-sound-volume", &self.sound_volume_slider)
                    .length(px(180.0))
                    .value_formatter(|v| {
                        SharedString::from(format!("{}%", (v * 100.0).round() as u32))
                    })
                    .accessibility_label("UI sound volume")
                    .accessibility_id("gallery.settings.slider.sound-volume"),
            )
            .child(TextBlock::caption(format!("{volume_pct}%")));

        let sound_expander = SettingsExpander::new("settings-expander-sound", "UI sound (ElementSoundPlayer)")
            .header_icon(IconName::Volume)
            .description("Control Fluent interaction audio state (Auto, On, Off), playback volume, and spatial audio.")
            .default_expanded(true)
            .accessibility_id("gallery.settings.card.sound")
            .header_content(sound_selector)
            .item(
                SettingsExpanderItem::new("settings-sound-volume-row", "Sound volume")
                    .description("Adjust ElementSoundPlayer playback volume (0% – 100%).")
                    .accessibility_id("gallery.settings.sound.volume-row")
                    .content(volume_controls),
            )
            .item(
                SettingsExpanderItem::new("settings-sound-spatial-row", "Spatial audio")
                    .description("Enable 3D spatialized sound cues when ElementSoundPlayer is audible.")
                    .accessibility_id("gallery.settings.sound.spatial-row")
                    .content(
                        ToggleSwitch::new("settings-toggle-spatial-audio")
                            .checked(state.sound.spatial_audio_mode == ElementSpatialAudioMode::On)
                            .on_content("On")
                            .off_content("Off")
                            .accessibility_label("Toggle Spatial Audio")
                            .accessibility_id("gallery.settings.toggle.spatial-audio")
                            .on_change(move |enabled, _, _, cx| {
                                spatial_entity.update(cx, |s, cx| {
                                    let next = s.sound.with_spatial_audio_mode(if enabled {
                                        ElementSpatialAudioMode::On
                                    } else {
                                        ElementSpatialAudioMode::Off
                                    });
                                    s.set_sound(next);
                                    s.apply(cx);
                                    cx.notify();
                                });
                            }),
                    ),
            );

        StackPanel::vertical()
            .spacing(px(8.0))
            .w_full()
            .child(motion_card)
            .child(text_scale_card)
            .child(sound_expander)
    }

    fn render_about_section(&self) -> impl IntoElement {
        let version = env!("CARGO_PKG_VERSION");
        let total_controls = control_count();
        let total_topics = DesignTopic::ALL.len();

        SettingsExpander::new("settings-expander-about", "WinUI 3 Gallery for GPUI")
            .header_icon(IconName::Info)
            .description(
                "Native Rust & GPUI implementation of WinUI 3 and the Fluent Design System (WebView2 excluded).",
            )
            .default_expanded(true)
            .accessibility_id("gallery.settings.card.about")
            .header_content(TextBlock::caption(format!("gpui-winui v{version}")))
            .item(
                SettingsExpanderItem::new("settings-about-version", "Library version & parity")
                    .description(format!(
                        "gpui-winui v{version} · {total_controls} WinUI 3 controls & {total_topics} Design Guidance topics. WebView2 is intentionally excluded."
                    ))
                    .accessibility_id("gallery.settings.about.version"),
            )
            .item(
                SettingsExpanderItem::new("settings-about-learn", "WinUI 3 Documentation")
                    .description("Official Microsoft Learn design & API documentation for WinUI 3.")
                    .accessibility_id("gallery.settings.about.learn")
                    .content(
                        HyperlinkButton::new("settings-link-learn", "Microsoft Learn")
                            .href("https://learn.microsoft.com/en-us/windows/apps/winui/winui3/")
                            .leading_icon(IconName::Book)
                            .trailing_icon(IconName::OpenInNew)
                            .accessibility_label("Open Microsoft Learn WinUI 3 documentation")
                            .accessibility_id("gallery.settings.about.learn.link")
                            .open_with(|url, _, _, cx| cx.open_url(url)),
                    ),
            )
            .item(
                SettingsExpanderItem::new("settings-about-xaml", "microsoft/microsoft-ui-xaml")
                    .description("Reference WinUI 3 control templates and theme resource dictionaries.")
                    .accessibility_id("gallery.settings.about.xaml")
                    .content(
                        HyperlinkButton::new("settings-link-xaml", "GitHub")
                            .href("https://github.com/microsoft/microsoft-ui-xaml")
                            .leading_icon(IconName::Code)
                            .trailing_icon(IconName::OpenInNew)
                            .accessibility_label("Open microsoft-ui-xaml repository")
                            .accessibility_id("gallery.settings.about.xaml.link")
                            .open_with(|url, _, _, cx| cx.open_url(url)),
                    ),
            )
            .item(
                SettingsExpanderItem::new("settings-about-gallery", "microsoft/WinUI-Gallery")
                    .description(
                        "Reference Microsoft WinUI 3 Gallery application (gpui-winui implements desktop parity excluding WebView2).",
                    )
                    .accessibility_id("gallery.settings.about.gallery")
                    .content(
                        HyperlinkButton::new("settings-link-gallery", "GitHub")
                            .href("https://github.com/microsoft/WinUI-Gallery")
                            .leading_icon(IconName::AllApps)
                            .trailing_icon(IconName::OpenInNew)
                            .accessibility_label("Open WinUI-Gallery repository")
                            .accessibility_id("gallery.settings.about.gallery.link")
                            .open_with(|url, _, _, cx| cx.open_url(url)),
                    ),
            )
    }
}

impl Render for SettingsPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.page_ctx.app_state.read(cx).clone();

        StackPanel::vertical().spacing(px(20.0)).w_full().child(
            div()
                .id("settings-page-root")
                .test_support()
                .accessibility_id("gallery.settings.root")
                .w_full()
                .child(
                    StackPanel::vertical()
                        .spacing(px(20.0))
                        .w_full()
                        .child(
                            StackPanel::vertical()
                                .spacing(px(8.0))
                                .w_full()
                                .child(TextBlock::subtitle("Appearance & behavior"))
                                .child(self.render_theme_section(&state))
                                .child(self.render_accent_section(&state, cx))
                                .child(self.render_backdrop_section(&state)),
                        )
                        .child(
                            StackPanel::vertical()
                                .spacing(px(8.0))
                                .w_full()
                                .child(TextBlock::subtitle("Density & layout"))
                                .child(self.render_density_layout_section(&state)),
                        )
                        .child(
                            StackPanel::vertical()
                                .spacing(px(8.0))
                                .w_full()
                                .child(TextBlock::subtitle("Motion, scaling & sound"))
                                .child(self.render_motion_scaling_sound_section(&state, cx)),
                        )
                        .child(
                            StackPanel::vertical()
                                .spacing(px(8.0))
                                .w_full()
                                .child(TextBlock::subtitle("About"))
                                .child(self.render_about_section()),
                        ),
                ),
        )
    }
}
