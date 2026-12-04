//! Interactive Gallery story showcasing ALL WinUI 3 Media & Iconography controls wrapped in
//! [`ControlExample`] cards: `Image` (stretch modes), `AnimatedIcon` (all 6 procedural sources +
//! state switcher), `AnimatedVisualPlayer` (Play/Pause/Stop/Rate/Progress), `ParallaxView`
//! (scroll-linked shift), `MediaTransportControls` (Compact/Full + Play/Seek/Volume/Speed),
//! `PersonPicture`, and `Icon`/`FontIcon`/`PathIcon`/`SymbolIcon`/`BitmapIcon`.

use std::f32::consts::TAU;
use std::time::Duration;

use gpui::{
    AnyView, App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, PathBuilder,
    Render, ScrollHandle, SharedString, Styled, Window, div, point, px,
};
use gpui_winui::{
    AnimatedIcon, AnimatedIconSource, AnimatedIconState, AnimatedVisualPlayer,
    AnimatedVisualPlayerState, BitmapIcon, Border, Button, ColorRole, CornerRadiusRole, FontIcon,
    Icon, IconName, Image, ImageStretch, MediaTransportControls, ParallaxView, PathIcon,
    PersonPicture, ScrollViewer, ScrollbarMode, SegoeGlyph, StackPanel, Symbol, SymbolIcon,
    TextBlock, WrapPanel, resolve_color_role,
};

use crate::{
    ControlExample, StoryEntry, StoryMeta,
    stories::helpers::{
        option_checkbox, option_choice_button, option_choice_group, story_examples,
    },
};

/// Metadata and constructor for the Media & Iconography story.
pub const ENTRY: StoryEntry = StoryEntry {
    meta: StoryMeta {
        id: "media",
        title: "Media & Icons",
        category: "Media",
        icon: IconName::Play,
        description: "Image stretch modes, AnimatedIcon (all 6 Fluent procedural sources), AnimatedVisualPlayer, ParallaxView, MediaTransportControls, PersonPicture, and Icon/FontIcon/PathIcon/SymbolIcon/BitmapIcon.",
    },
    build: build_view,
};

fn build_view(window: &mut Window, cx: &mut App) -> AnyView {
    build_for_control(None, window, cx)
}

pub(crate) fn build_for_control(
    focus_control: Option<&'static str>,
    _window: &mut Window,
    cx: &mut App,
) -> AnyView {
    let player_state = cx.new(|_| AnimatedVisualPlayerState::new().with_auto_play(true));
    cx.new(|_| MediaStory {
        focus_control,
        image_stretch: ImageStretch::Uniform,
        image_loading: false,
        anim_icon_state: AnimatedIconState::Normal,
        player_state,
        player_rate: 1.0,
        parallax_scroll: ScrollHandle::new(),
        parallax_shift: 40.0,
        media_playing: false,
        media_position: Duration::from_secs(42),
        media_duration: Duration::from_secs(185),
        media_volume: 0.75,
        media_muted: false,
        media_rate: 1.0,
        media_repeat: false,
        media_compact: false,
        media_fullscreen: false,
        icons_filled: false,
    })
    .into()
}

/// Interactive Media & Iconography showcase view.
pub struct MediaStory {
    focus_control: Option<&'static str>,
    image_stretch: ImageStretch,
    image_loading: bool,
    anim_icon_state: AnimatedIconState,
    player_state: Entity<AnimatedVisualPlayerState>,
    player_rate: f32,
    parallax_scroll: ScrollHandle,
    parallax_shift: f32,
    media_playing: bool,
    media_position: Duration,
    media_duration: Duration,
    media_volume: f32,
    media_muted: bool,
    media_rate: f32,
    media_repeat: bool,
    media_compact: bool,
    media_fullscreen: bool,
    icons_filled: bool,
}

impl Render for MediaStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity().clone();

        // 1. MediaTransportControls
        let mtc_example = ControlExample::new(
            "ex-media-transport",
            "MediaTransportControls (Full & Compact)",
        )
        .description("WinUI 3 audio/video playback bar with Play/Pause, timeline scrubber, skip intervals, volume/mute, playback rate, repeat, and full-screen toggles.")
        .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/media-playback")
        .source_code(
            "MediaTransportControls::new(\"player\")\n\
             \x20   .is_playing(playing)\n\
             \x20   .position(position).duration(duration)\n\
             \x20   .volume(volume).playback_rate(rate)\n\
             \x20   .is_compact(compact);",
        )
        .preview(
            StackPanel::vertical()
                .spacing(px(10.0))
                .child(
                    MediaTransportControls::new("story-mtc")
                        .is_playing(self.media_playing)
                        .position(self.media_position)
                        .duration(self.media_duration)
                        .volume(self.media_volume)
                        .is_muted(self.media_muted)
                        .playback_rate(self.media_rate)
                        .is_repeat_enabled(self.media_repeat)
                        .is_full_screen(self.media_fullscreen)
                        .is_compact(self.media_compact)
                        .is_stop_button_visible(true)
                        .is_skip_backward_button_visible(true)
                        .is_skip_forward_button_visible(true)
                        .accessibility_label("Showcase MediaTransportControls")
                        .accessibility_id("gallery.media.transport")
                        .on_play_pause({
                            let entity = entity.clone();
                            move |playing: bool, _, cx| {
                                entity.update(cx, |this, cx| {
                                    this.media_playing = playing;
                                    cx.notify();
                                });
                            }
                        })
                        .on_stop({
                            let entity = entity.clone();
                            move |_, cx| {
                                entity.update(cx, |this, cx| {
                                    this.media_playing = false;
                                    this.media_position = Duration::ZERO;
                                    cx.notify();
                                });
                            }
                        })
                        .on_seek({
                            let entity = entity.clone();
                            move |pos: Duration, _, cx| {
                                entity.update(cx, |this, cx| {
                                    this.media_position = pos.min(this.media_duration);
                                    cx.notify();
                                });
                            }
                        })
                        .on_skip_backward({
                            let entity = entity.clone();
                            move |delta: Duration, _, cx| {
                                entity.update(cx, |this, cx| {
                                    this.media_position =
                                        this.media_position.saturating_sub(delta);
                                    cx.notify();
                                });
                            }
                        })
                        .on_skip_forward({
                            let entity = entity.clone();
                            move |delta: Duration, _, cx| {
                                entity.update(cx, |this, cx| {
                                    this.media_position =
                                        (this.media_position + delta).min(this.media_duration);
                                    cx.notify();
                                });
                            }
                        })
                        .on_volume_change({
                            let entity = entity.clone();
                            move |vol: f32, _, cx| {
                                entity.update(cx, |this, cx| {
                                    this.media_volume = vol;
                                    cx.notify();
                                });
                            }
                        })
                        .on_mute_change({
                            let entity = entity.clone();
                            move |muted: bool, _, cx| {
                                entity.update(cx, |this, cx| {
                                    this.media_muted = muted;
                                    cx.notify();
                                });
                            }
                        })
                        .on_playback_rate_change({
                            let entity = entity.clone();
                            move |rate: f32, _, cx| {
                                entity.update(cx, |this, cx| {
                                    this.media_rate = rate;
                                    cx.notify();
                                });
                            }
                        })
                        .on_repeat_change({
                            let entity = entity.clone();
                            move |repeat: bool, _, cx| {
                                entity.update(cx, |this, cx| {
                                    this.media_repeat = repeat;
                                    cx.notify();
                                });
                            }
                        })
                        .on_full_screen_change({
                            let entity = entity.clone();
                            move |fs: bool, _, cx| {
                                entity.update(cx, |this, cx| {
                                    this.media_fullscreen = fs;
                                    cx.notify();
                                });
                            }
                        }),
                )
                .child(TextBlock::caption(format!(
                    "Playing: {} · Pos: {}s/{}s · Vol: {:.0}%{} · Speed: {:.2}x",
                    self.media_playing,
                    self.media_position.as_secs(),
                    self.media_duration.as_secs(),
                    self.media_volume * 100.0,
                    if self.media_muted { " (Muted)" } else { "" },
                    self.media_rate
                ))),
        )
        .option(option_checkbox(
            "opt-mtc-compact",
            "gallery.media.opt.mtc-compact",
            "IsCompact (single row)",
            self.media_compact,
            {
                let entity = entity.clone();
                move |checked, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.media_compact = checked;
                        cx.notify();
                    });
                }
            },
        ))
        .option(option_checkbox(
            "opt-mtc-playing",
            "gallery.media.opt.mtc-playing",
            "IsPlaying",
            self.media_playing,
            {
                let entity = entity.clone();
                move |checked, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.media_playing = checked;
                        cx.notify();
                    });
                }
            },
        ));

        // 2. AnimatedIcon (all 6 procedural Fluent sources + state switcher)
        let anim_sources = [
            (
                "ChevronDownSmall",
                AnimatedIconSource::ChevronDownSmall,
                "chevron",
            ),
            (
                "GlobalNavigation",
                AnimatedIconSource::GlobalNavigationButton,
                "nav",
            ),
            ("Back", AnimatedIconSource::Back, "back"),
            ("Search", AnimatedIconSource::Search, "search"),
            ("Settings", AnimatedIconSource::Settings, "settings"),
            ("CheckMark", AnimatedIconSource::CheckMark, "check"),
        ];
        let anim_icon_example = ControlExample::new(
            "ex-animated-icon",
            "AnimatedIcon (All 6 Procedural Fluent Sources)",
        )
        .description("State-driven procedural vector icons transitioning smoothly across Normal, PointerOver, Pressed, and Fallback states.")
        .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/animated-icon")
        .source_code(
            "AnimatedIcon::new(\"gear\", AnimatedIconSource::Settings)\n\
             \x20   .state(AnimatedIconState::PointerOver)\n\
             \x20   .size(px(28.0));",
        )
        .preview(
            WrapPanel::new()
                .horizontal_spacing(px(12.0))
                .vertical_spacing(px(12.0))
                .children(anim_sources.into_iter().map(|(label, src, slug)| {
                    Border::new()
                        .background(ColorRole::CardBackgroundFillSecondary)
                        .border_color_spec(ColorRole::ControlStrokeDefault)
                        .border_thickness(px(1.0))
                        .corner_radius(CornerRadiusRole::Control)
                        .padding(px(12.0))
                        .child(
                            StackPanel::vertical()
                                .spacing(px(6.0))
                                .child(
                                    AnimatedIcon::new(
                                        SharedString::from(format!("story-anim-icon-{slug}")),
                                        src,
                                    )
                                    .state(self.anim_icon_state)
                                    .size(px(28.0))
                                    .color_spec(ColorRole::AccentTextFillPrimary)
                                    .accessibility_id(format!("gallery.media.anim-icon.{slug}")),
                                )
                                .child(TextBlock::caption(label)),
                        )
                })),
        )
        .option(option_choice_group(
            "AnimatedIconState",
            [
                ("Normal", AnimatedIconState::Normal, "normal"),
                ("PointerOver", AnimatedIconState::PointerOver, "hover"),
                ("Pressed", AnimatedIconState::Pressed, "pressed"),
                ("Fallback", AnimatedIconState::Fallback, "fallback"),
            ]
            .into_iter()
            .map(|(label, state, slug)| {
                let entity = entity.clone();
                option_choice_button(
                    SharedString::from(format!("opt-ai-state-{slug}")),
                    format!("gallery.media.opt.ai-{slug}"),
                    label,
                    self.anim_icon_state == state,
                    move |_, cx| {
                        entity.update(cx, |this, cx| {
                            this.anim_icon_state = state;
                            cx.notify();
                        });
                    },
                )
            }),
        ));

        // 3. AnimatedVisualPlayer
        let player_state = self.player_state.clone();
        let avp_example = ControlExample::new(
            "ex-animated-visual-player",
            "AnimatedVisualPlayer",
        )
        .description("Timeline-driven vector animation player supporting Play, Pause, Stop, playback rate, and progress scrubbing.")
        .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/animated-visual-player")
        .source_code(
            "AnimatedVisualPlayer::from_fn(\"orbit\", Duration::from_secs(2), |progress, bounds, theme, window, _| {\n\
             \x20   // paint procedural frame at `progress` (0.0..=1.0)\n\
             }).state(&player_state);",
        )
        .preview(
            StackPanel::vertical()
                .spacing(px(10.0))
                .child(
                    Border::new()
                        .background(ColorRole::LayerFillDefault)
                        .border_color_spec(ColorRole::ControlStrokeDefault)
                        .border_thickness(px(1.0))
                        .corner_radius(CornerRadiusRole::Control)
                        .padding(px(12.0))
                        .child(
                            div().w(px(220.0)).h(px(96.0)).child(
                                AnimatedVisualPlayer::from_fn(
                                    "story-avp",
                                    Duration::from_millis(2200),
                                    |progress, bounds, theme, window, _| {
                                        let accent =
                                            resolve_color_role(ColorRole::AccentFillDefault, theme);
                                        let cx_pt =
                                            f32::from(bounds.origin.x) + f32::from(bounds.size.width) * 0.5;
                                        let cy_pt =
                                            f32::from(bounds.origin.y) + f32::from(bounds.size.height) * 0.5;
                                        let r = f32::from(bounds.size.height).min(f32::from(bounds.size.width)) * 0.34;
                                        let angle = progress * TAU;
                                        let dot_x = cx_pt + r * angle.cos();
                                        let dot_y = cy_pt + r * angle.sin();
                                        let mut builder = PathBuilder::fill();
                                        let segments = 16;
                                        let dot_r = 10.0;
                                        for i in 0..=segments {
                                            let a = (i as f32 / segments as f32) * TAU;
                                            let p = point(
                                                px(dot_x + dot_r * a.cos()),
                                                px(dot_y + dot_r * a.sin()),
                                            );
                                            if i == 0 {
                                                builder.move_to(p);
                                            } else {
                                                builder.line_to(p);
                                            }
                                        }
                                        if let Ok(path) = builder.build() {
                                            window.paint_path(path, accent);
                                        }
                                    },
                                )
                                .state(&self.player_state)
                                .playback_rate(self.player_rate)
                                .accessibility_label("Orbiting Vector AnimatedVisualPlayer")
                                .accessibility_id("gallery.media.avp"),
                            ),
                        ),
                )
                .child(TextBlock::caption(format!(
                    "Playback rate: {:.1}x (respects ReduceMotion)",
                    self.player_rate
                ))),
        )
        .option(
            WrapPanel::new()
                .horizontal_spacing(px(6.0))
                .vertical_spacing(px(6.0))
                .child(
                    Button::new("opt-avp-play")
                        .accent()
                        .label("Play")
                        .accessibility_id("gallery.media.opt.avp-play")
                        .on_click({
                            let ps = player_state.clone();
                            move |_, _, cx| {
                                ps.update(cx, |s, cx| {
                                    s.play(0.0, 1.0, true);
                                    cx.notify();
                                });
                            }
                        }),
                )
                .child(
                    Button::new("opt-avp-pause")
                        .label("Pause")
                        .accessibility_id("gallery.media.opt.avp-pause")
                        .on_click({
                            let ps = player_state.clone();
                            move |_, _, cx| {
                                ps.update(cx, |s, cx| {
                                    s.pause();
                                    cx.notify();
                                });
                            }
                        }),
                )
                .child(
                    Button::new("opt-avp-stop")
                        .label("Stop")
                        .accessibility_id("gallery.media.opt.avp-stop")
                        .on_click({
                            let ps = player_state.clone();
                            move |_, _, cx| {
                                ps.update(cx, |s, cx| {
                                    s.stop();
                                    cx.notify();
                                });
                            }
                        }),
                ),
        )
        .option(option_choice_group(
            "PlaybackRate",
            [(0.5f32, "0.5x"), (1.0, "1.0x"), (2.0, "2.0x")]
                .into_iter()
                .map(|(rate, label)| {
                    let entity = entity.clone();
                    let ps = player_state.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-avp-rate-{label}")),
                        format!("gallery.media.opt.avp-rate-{label}"),
                        label,
                        (self.player_rate - rate).abs() < 0.05,
                        move |_, cx| {
                            ps.update(cx, |s, cx| {
                                s.set_playback_rate(rate);
                                cx.notify();
                            });
                            entity.update(cx, |this, cx| {
                                this.player_rate = rate;
                                cx.notify();
                            });
                        },
                    )
                }),
        ));

        // 4. Image & ParallaxView
        let image_parallax_example = ControlExample::new(
            "ex-image-parallax",
            "Image (Stretch Modes) & ParallaxView",
        )
        .description("WinUI 3 Image supporting Uniform/UniformToFill/Fill/None stretch + loading fallback, paired with scroll-linked ParallaxView.")
        .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/images-imagebrushes")
        .source_code(
            "Image::empty(\"hero\").stretch(ImageStretch::Uniform).corner_radius(CornerRadiusRole::Control);\n\
             ParallaxView::new().source(&scroll_handle).vertical_shift(40.0).child(backdrop);",
        )
        .preview(
            StackPanel::vertical()
                .spacing(px(14.0))
                .child(
                    div().w(px(280.0)).h(px(64.0)).child(
                        Image::empty("story-media-image")
                            .stretch(self.image_stretch)
                            .corner_radius(CornerRadiusRole::Control)
                            .loading(self.image_loading)
                            .alt_text("WinUI 3 Image fallback showcase")
                            .accessibility_id("gallery.media.image")
                            .fallback(|| {
                                Border::new()
                                    .size_full()
                                    .background(ColorRole::AccentFillDefault)
                                    .corner_radius(CornerRadiusRole::Control)
                                    .padding(px(12.0))
                                    .child(
                                        div()
                                            .size_full()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .justify_center()
                                            .gap(px(8.0))
                                            .child(
                                                Icon::new(IconName::Image)
                                                    .size(px(20.0))
                                                    .color_spec(ColorRole::TextOnAccentFillPrimary),
                                            )
                                            .child(
                                                TextBlock::body_strong("Fluent Image Surface")
                                                    .color(ColorRole::TextOnAccentFillPrimary),
                                            ),
                                    )
                                    .into_any_element()
                            }),
                    ),
                )
                .child(TextBlock::caption(format!(
                    "ImageStretch: {:?} · Loading: {}",
                    self.image_stretch, self.image_loading
                )))
                .child(
                    Border::new()
                        .w_full()
                        .background(ColorRole::LayerFillDefault)
                        .border_color_spec(ColorRole::ControlStrokeDefault)
                        .border_thickness(px(1.0))
                        .corner_radius(CornerRadiusRole::Control)
                        .overflow_hidden()
                        .child(
                            div()
                                .w_full()
                                .flex()
                                .flex_col()
                                .child(
                                    div().w_full().h(px(72.0)).overflow_hidden().child(
                                        ParallaxView::new()
                                            .id("story-parallax")
                                            .source(&self.parallax_scroll)
                                            .vertical_shift(self.parallax_shift)
                                            .w_full()
                                            .child(
                                                Border::new()
                                                    .w_full()
                                                    .background(ColorRole::SubtleFillSecondary)
                                                    .corner_radius(CornerRadiusRole::None)
                                                    .padding(px(14.0))
                                                    .child(
                                                        StackPanel::vertical()
                                                            .spacing(px(4.0))
                                                            .child(TextBlock::body_strong(
                                                                "Parallax Background Layer",
                                                            ))
                                                            .child(TextBlock::caption(format!(
                                                                "Scroll the foreground list below (shift = {:.0} epx).",
                                                                self.parallax_shift
                                                            ))),
                                                    ),
                                            ),
                                    ),
                                )
                                .child(
                                    div()
                                        .w_full()
                                        .h(px(136.0))
                                        .px(px(12.0))
                                        .py(px(8.0))
                                        .child(
                                            ScrollViewer::new("story-parallax-scroll")
                                                .size_full()
                                                .scroll_handle(&self.parallax_scroll)
                                                .mode(ScrollbarMode::Always)
                                                .child(
                                                    StackPanel::vertical()
                                                        .spacing(px(4.0))
                                                        .pb(px(4.0))
                                                        .children((1..=8).map(|n| {
                                                            div()
                                                                .h(px(26.0))
                                                                .flex()
                                                                .items_center()
                                                                .child(TextBlock::caption(format!(
                                                                    "Foreground scroll item #{n}"
                                                                )))
                                                        })),
                                                ),
                                        ),
                                ),
                        ),
                ),
        )
        .option(option_choice_group(
            "ImageStretch",
            [
                ("Uniform", ImageStretch::Uniform, "uniform"),
                ("UniformToFill", ImageStretch::UniformToFill, "utofill"),
                ("Fill", ImageStretch::Fill, "fill"),
                ("None", ImageStretch::None, "none"),
            ]
            .into_iter()
            .map(|(label, stretch, slug)| {
                let entity = entity.clone();
                option_choice_button(
                    SharedString::from(format!("opt-img-stretch-{slug}")),
                    format!("gallery.media.opt.img-{slug}"),
                    label,
                    self.image_stretch == stretch,
                    move |_, cx| {
                        entity.update(cx, |this, cx| {
                            this.image_stretch = stretch;
                            cx.notify();
                        });
                    },
                )
            }),
        ))
        .option(option_checkbox(
            "opt-img-loading",
            "gallery.media.opt.img-loading",
            "Show loading placeholder",
            self.image_loading,
            {
                let entity = entity.clone();
                move |checked, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.image_loading = checked;
                        cx.notify();
                    });
                }
            },
        ));

        // 5. Icon Elements & PersonPicture
        let icons_example = ControlExample::new(
            "ex-icons-person",
            "Icon, FontIcon, PathIcon, SymbolIcon, BitmapIcon & PersonPicture",
        )
        .description("All five WinUI 3 icon element primitives plus PersonPicture avatars.")
        .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/icon-element")
        .source_code(
            "Icon::new(IconName::Sparkle).filled(true).size(px(22.0));\n\
             FontIcon::new(SegoeGlyph::SETTINGS).size(px(22.0));\n\
             SymbolIcon::new(Symbol::Favorite).size(px(22.0));\n\
             PathIcon::polygon([(0.5, 0.05), (0.95, 0.9), (0.05, 0.9)]).size(px(22.0));",
        )
        .preview(
            WrapPanel::new()
                .horizontal_spacing(px(16.0))
                .vertical_spacing(px(12.0))
                .child(
                    StackPanel::horizontal()
                        .spacing(px(8.0))
                        .child(
                            Icon::new(IconName::Sparkle)
                                .filled(self.icons_filled)
                                .size(px(22.0))
                                .color_spec(ColorRole::AccentTextFillPrimary),
                        )
                        .child(TextBlock::caption("Icon")),
                )
                .child(
                    StackPanel::horizontal()
                        .spacing(px(8.0))
                        .child(FontIcon::new(SegoeGlyph::SETTING).size(px(22.0)))
                        .child(TextBlock::caption("FontIcon")),
                )
                .child(
                    StackPanel::horizontal()
                        .spacing(px(8.0))
                        .child(
                            SymbolIcon::new(Symbol::Favorite)
                                .filled(self.icons_filled)
                                .size(px(22.0))
                                .color_spec(ColorRole::AccentTextFillPrimary),
                        )
                        .child(TextBlock::caption("SymbolIcon")),
                )
                .child(
                    StackPanel::horizontal()
                        .spacing(px(8.0))
                        .child(
                            PathIcon::polygon([(0.5, 0.08), (0.92, 0.9), (0.08, 0.9)])
                                .size(px(22.0))
                                .color_spec(ColorRole::AccentTextFillPrimary),
                        )
                        .child(TextBlock::caption("PathIcon")),
                )
                .child(
                    StackPanel::horizontal()
                        .spacing(px(8.0))
                        .child(
                            BitmapIcon::new(gpui::ImageSource::Resource(gpui::Resource::Embedded(
                                SharedString::new_static("placeholder"),
                            )))
                            .size(px(22.0))
                            .fallback(|| {
                                Icon::new(IconName::Image)
                                    .size(px(20.0))
                                    .color_spec(ColorRole::TextFillSecondary)
                                    .into_any_element()
                            }),
                        )
                        .child(TextBlock::caption("BitmapIcon")),
                )
                .child(
                    StackPanel::horizontal()
                        .spacing(px(8.0))
                        .child(
                            PersonPicture::new("story-media-person")
                                .display_name("Grace Hopper")
                                .size(px(32.0)),
                        )
                        .child(TextBlock::caption("PersonPicture")),
                ),
        )
        .option(option_checkbox(
            "opt-icons-filled",
            "gallery.media.opt.icons-filled",
            "Filled icon variant",
            self.icons_filled,
            {
                let entity = entity.clone();
                move |checked, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.icons_filled = checked;
                        cx.notify();
                    });
                }
            },
        ));

        story_examples(
            self.focus_control,
            vec![
                (&["media-transport-controls"], mtc_example),
                (&["animated-icon"], anim_icon_example),
                (&["animated-visual-player"], avp_example),
                (&["image", "parallax-view"], image_parallax_example),
                (&["icon-elements", "person-picture"], icons_example),
            ],
        )
    }
}
