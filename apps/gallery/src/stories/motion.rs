//! Interactive Gallery story showcasing ALL WinUI 3 Motion, Transitions & Sound primitives
//! wrapped in [`ControlExample`] cards: `PageTransitionContainer`, all 5 XAML Theme Transitions
//! (`Entrance`, `Content`, `Popup`, `AddDelete`, `Reposition`), `ConnectedAnimationService`,
//! `SpringTransition`, and `ElementSoundPlayer` (with `ReduceMotion` toggle).

use std::time::Instant;

use gpui::{
    AnyView, App, AppContext as _, Bounds, Context, IntoElement, ParentElement as _, Render,
    SharedString, Styled, Window, div, point, px, size,
};
use gpui_winui::{
    AddDeleteKind, AddDeleteThemeTransition, Border, Button, ColorRole, ConnectedAnimationConfig,
    ConnectedAnimationService, ContentThemeTransition, CornerRadiusRole, ElementSoundKind,
    ElementSoundPlayer, ElementSoundPlayerState, EntranceThemeTransition, Icon, IconName,
    PageTransition, PageTransitionContainer, PageTransitionKind, PopupThemeTransition,
    ReduceMotionPreference, SpringSpec, SpringTransition, StackPanel, TextBlock, ThemeScope,
    TooltipPlacement, WinUiTheme, WrapPanel, animate_spring_with_status, current_winui_theme,
    set_reduce_motion_preference, with_add_delete_transition, with_content_transition,
    with_entrance_transition, with_popup_transition, with_reposition_transition,
};

use crate::{
    ControlExample, StoryEntry, StoryMeta,
    stories::helpers::{
        demo_tile, option_checkbox, option_choice_button, option_choice_group, story_examples,
    },
};

/// Metadata and constructor for the Motion & Sound story.
pub const ENTRY: StoryEntry = StoryEntry {
    meta: StoryMeta {
        id: "motion",
        title: "Motion, Transitions & Sound",
        category: "Motion",
        icon: IconName::Animation,
        description: "PageTransitionContainer, all 5 Theme Transitions, ConnectedAnimationService, SpringTransition, ElementSoundPlayer, and ReduceMotion.",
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
    cx.new(|_| MotionStory {
        focus_control,
        reduce_motion_demo: false,
        page_kind: PageTransitionKind::DrillIn,
        page_step: 1,
        theme_tx_epoch: 1,
        reposition_end: false,
        add_delete_kind: AddDeleteKind::Add,
        connected_expanded: false,
        connected_config: ConnectedAnimationConfig::default(),
        connected_service: ConnectedAnimationService::new(),
        spring_spec_idx: 1,
        spring_target_end: false,
        sound_enabled: true,
        last_sound: SharedString::from("None"),
    })
    .into()
}

/// Interactive Motion, Transitions, and Sound showcase view.
pub struct MotionStory {
    focus_control: Option<&'static str>,
    reduce_motion_demo: bool,
    page_kind: PageTransitionKind,
    page_step: usize,
    theme_tx_epoch: usize,
    reposition_end: bool,
    add_delete_kind: AddDeleteKind,
    connected_expanded: bool,
    connected_config: ConnectedAnimationConfig,
    connected_service: ConnectedAnimationService,
    spring_spec_idx: usize,
    spring_target_end: bool,
    sound_enabled: bool,
    last_sound: SharedString,
}

impl MotionStory {
    fn scoped_motion_theme(&self, base: &WinUiTheme) -> WinUiTheme {
        let mut t = base.clone();
        t.motion.reduced_motion = self.reduce_motion_demo;
        t
    }
}

impl Render for MotionStory {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity().clone();
        let base_theme = (*current_winui_theme(window, cx)).clone();
        let demo_theme = self.scoped_motion_theme(&base_theme);

        // 1. PageTransitionContainer
        let page_tx = match self.page_kind {
            PageTransitionKind::DrillIn => PageTransition::drill_in(),
            PageTransitionKind::Entrance => PageTransition::entrance(),
            PageTransitionKind::Slide => PageTransition::slide(true),
            PageTransitionKind::Suppress => PageTransition::suppress(),
        };
        let page_example = ControlExample::new(
            "ex-page-transitions",
            "PageTransitionContainer (DrillIn, Entrance, Slide, Suppress)",
        )
        .description("WinUI 3 navigation transition container supporting DrillIn, Entrance, RTL-aware Slide, Suppress, and ReduceMotion instant collapse.")
        .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/motion/page-transitions")
        .source_code(
            "PageTransitionContainer::new(\n\
             \x20   \"page-host\",\n\
             \x20   route_key,\n\
             \x20   PageTransition::drill_in(),\n\
             \x20   page_content,\n\
             );",
        )
        .preview(
            ThemeScope::new(
                StackPanel::vertical()
                    .spacing(px(12.0))
                    .child(PageTransitionContainer::new(
                        "story-page-tx-host",
                        SharedString::from(format!("step-{}", self.page_step)),
                        page_tx,
                        Border::new()
                            .background(ColorRole::CardBackgroundFillSecondary)
                            .border_color_spec(ColorRole::ControlStrokeDefault)
                            .border_thickness(px(1.0))
                            .corner_radius(CornerRadiusRole::Overlay)
                            .padding(px(16.0))
                            .child(
                                StackPanel::vertical()
                                    .spacing(px(4.0))
                                    .child(TextBlock::body_strong(format!(
                                        "Destination Page #{} ({:?})",
                                        self.page_step, self.page_kind
                                    )))
                                    .child(TextBlock::caption(format!(
                                        "ReduceMotion override: {}",
                                        self.reduce_motion_demo
                                    ))),
                            ),
                    ))
                    .child(
                        Button::new("story-page-tx-next")
                            .accent()
                            .label("Navigate to Next Page")
                            .leading_icon(IconName::Forward)
                            .accessibility_id("gallery.motion.page.next")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.page_step += 1;
                                cx.notify();
                            })),
                    ),
            )
            .theme(demo_theme.clone()),
        )
        .option(option_choice_group(
            "PageTransitionKind",
            [
                ("DrillIn", PageTransitionKind::DrillIn, "drill"),
                ("Entrance", PageTransitionKind::Entrance, "entrance"),
                ("Slide", PageTransitionKind::Slide, "slide"),
                ("Suppress", PageTransitionKind::Suppress, "suppress"),
            ]
            .into_iter()
            .map(|(label, kind, slug)| {
                let entity = entity.clone();
                option_choice_button(
                    SharedString::from(format!("opt-ptx-{slug}")),
                    format!("gallery.motion.opt.ptx-{slug}"),
                    label,
                    self.page_kind == kind,
                    move |_, cx| {
                        entity.update(cx, |this, cx| {
                            this.page_kind = kind;
                            this.page_step += 1;
                            cx.notify();
                        });
                    },
                )
            }),
        ))
        .option(option_checkbox(
            "opt-motion-reduce",
            "gallery.motion.opt.reduce-motion",
            "ReduceMotion (instant snap)",
            self.reduce_motion_demo,
            {
                let entity = entity.clone();
                move |checked, _, cx| {
                    set_reduce_motion_preference(
                        if checked {
                            ReduceMotionPreference::Reduce
                        } else {
                            ReduceMotionPreference::Allow
                        },
                        cx,
                    );
                    entity.update(cx, |this, cx| {
                        this.reduce_motion_demo = checked;
                        cx.notify();
                    });
                }
            },
        ));

        // 2. All 5 XAML Theme Transitions
        let epoch = self.theme_tx_epoch;
        let repo_pos = if self.reposition_end {
            point(px(140.0), px(0.0))
        } else {
            point(px(0.0), px(0.0))
        };
        let theme_tx_example = ControlExample::new(
            "ex-theme-transitions",
            "All 5 XAML Theme Transitions",
        )
        .description("Entrance, Content, Popup, AddDelete, and Reposition ThemeTransitions driven by Fluent curves.")
        .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/motion/timing-and-easing")
        .source_code(
            "with_entrance_transition(\"e\", EntranceThemeTransition::default(), child);\n\
             with_content_transition(\"c\", key, ContentThemeTransition::default(), child);\n\
             with_popup_transition(\"p\", PopupThemeTransition::from_placement(TooltipPlacement::Bottom), child);\n\
             with_add_delete_transition(\"a\", AddDeleteThemeTransition::add(), child);\n\
             with_reposition_transition(\"r\", pos, child);",
        )
        .preview(
            ThemeScope::new(
                StackPanel::vertical()
                    .spacing(px(12.0))
                    .child(
                        WrapPanel::new()
                            .horizontal_spacing(px(10.0))
                            .vertical_spacing(px(10.0))
                            .child(with_entrance_transition(
                                SharedString::from(format!("tx-entrance-{epoch}")),
                                EntranceThemeTransition::default(),
                                demo_tile(
                                    "1. Entrance",
                                    ColorRole::CardBackgroundFillSecondary,
                                    ColorRole::TextFillPrimary,
                                ),
                            ))
                            .child(with_content_transition(
                                "tx-content",
                                SharedString::from(format!("content-{epoch}")),
                                ContentThemeTransition::default(),
                                demo_tile(
                                    format!("2. Content #{epoch}"),
                                    ColorRole::CardBackgroundFillSecondary,
                                    ColorRole::TextFillPrimary,
                                ),
                            ))
                            .child(with_popup_transition(
                                SharedString::from(format!("tx-popup-{epoch}")),
                                PopupThemeTransition::from_placement(TooltipPlacement::Bottom),
                                demo_tile(
                                    "3. Popup",
                                    ColorRole::CardBackgroundFillSecondary,
                                    ColorRole::TextFillPrimary,
                                ),
                            ))
                            .child(with_add_delete_transition(
                                SharedString::from(format!("tx-add-del-{epoch}")),
                                match self.add_delete_kind {
                                    AddDeleteKind::Add => AddDeleteThemeTransition::add(),
                                    AddDeleteKind::Delete => AddDeleteThemeTransition::delete(),
                                },
                                demo_tile(
                                    format!("4. {:?}", self.add_delete_kind),
                                    ColorRole::AccentFillDefault,
                                    ColorRole::TextOnAccentFillPrimary,
                                ),
                            )),
                    )
                    .child(
                        div().w_full().h(px(48.0)).child(with_reposition_transition(
                            "tx-reposition",
                            repo_pos,
                            demo_tile(
                                "5. Reposition",
                                ColorRole::AccentFillDefault,
                                ColorRole::TextOnAccentFillPrimary,
                            ),
                        )),
                    ),
            )
            .theme(demo_theme.clone()),
        )
        .option(
            Button::new("opt-tx-replay")
                .accent()
                .label("Replay All Transitions")
                .leading_icon(IconName::Refresh)
                .accessibility_id("gallery.motion.opt.tx-replay")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.theme_tx_epoch += 1;
                    this.reposition_end = !this.reposition_end;
                    cx.notify();
                })),
        )
        .option(option_choice_group(
            "AddDeleteKind",
            [
                ("Add", AddDeleteKind::Add, "add"),
                ("Delete", AddDeleteKind::Delete, "del"),
            ]
            .into_iter()
            .map(|(label, kind, slug)| {
                let entity = entity.clone();
                option_choice_button(
                    SharedString::from(format!("opt-add-del-{slug}")),
                    format!("gallery.motion.opt.add-del-{slug}"),
                    label,
                    self.add_delete_kind == kind,
                    move |_, cx| {
                        entity.update(cx, |this, cx| {
                            this.add_delete_kind = kind;
                            this.theme_tx_epoch += 1;
                            cx.notify();
                        });
                    },
                )
            }),
        ));

        // 3. ConnectedAnimationService
        let now = Instant::now();
        let src_bounds = Bounds::new(point(px(12.0), px(12.0)), size(px(96.0), px(56.0)));
        let dst_bounds = Bounds::new(point(px(148.0), px(12.0)), size(px(164.0), px(82.0)));
        let target_bounds = if self.connected_expanded {
            dst_bounds
        } else {
            src_bounds
        };
        let ca_frame = self
            .connected_service
            .sample("hero-card", now, self.reduce_motion_demo)
            .unwrap_or_else(|| gpui_winui::ConnectedAnimationFrame::completed(target_bounds));
        if ca_frame.is_running() {
            window.request_animation_frame();
        }
        let connected_example = ControlExample::new(
            "ex-connected-anim",
            "ConnectedAnimationService",
        )
        .description("Coordinated shared-element bounds interpolation across master-to-detail transitions (Default, Gravity, Direct, Basic).")
        .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/motion/connected-animation")
        .source_code(
            "service.prepare_with_config(\"hero\", src_bounds, ConnectedAnimationConfig::Gravity, now);\n\
             service.try_start(\"hero\", dst_bounds, now, reduced_motion);",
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
                        .child(
                            div().w_full().h(px(112.0)).relative().child(
                                div()
                                    .absolute()
                                    .left(ca_frame.bounds.origin.x)
                                    .top(ca_frame.bounds.origin.y)
                                    .w(ca_frame.bounds.size.width)
                                    .h(ca_frame.bounds.size.height)
                                    .child(demo_tile(
                                        if self.connected_expanded {
                                            "Expanded Hero"
                                        } else {
                                            "Compact Tile"
                                        },
                                        ColorRole::AccentFillDefault,
                                        ColorRole::TextOnAccentFillPrimary,
                                    )),
                            ),
                        ),
                )
                .child(
                    Button::new("story-connected-trigger")
                        .accent()
                        .label("Animate Connected Element")
                        .accessibility_id("gallery.motion.connected.trigger")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let ts = Instant::now();
                            let from = if this.connected_expanded {
                                dst_bounds
                            } else {
                                src_bounds
                            };
                            let to = if this.connected_expanded {
                                src_bounds
                            } else {
                                dst_bounds
                            };
                            this.connected_expanded = !this.connected_expanded;
                            this.connected_service.prepare_with_config(
                                "hero-card",
                                from,
                                this.connected_config,
                                ts,
                            );
                            this.connected_service.try_start(
                                "hero-card",
                                to,
                                ts,
                                this.reduce_motion_demo,
                            );
                            cx.notify();
                        })),
                ),
        )
        .option(option_choice_group(
            "ConnectedAnimationConfig",
            [
                ("Gravity", ConnectedAnimationConfig::Gravity { is_shadow_enabled: true }, "gravity"),
                ("Gravity (No Shadow)", ConnectedAnimationConfig::Gravity { is_shadow_enabled: false }, "gravity-flat"),
                ("Direct", ConnectedAnimationConfig::Direct, "direct"),
                ("Basic", ConnectedAnimationConfig::Basic, "basic"),
            ]
            .into_iter()
            .map(|(label, cfg, slug)| {
                let entity = entity.clone();
                option_choice_button(
                    SharedString::from(format!("opt-ca-cfg-{slug}")),
                    format!("gallery.motion.opt.ca-{slug}"),
                    label,
                    self.connected_config == cfg,
                    move |_, cx| {
                        entity.update(cx, |this, cx| {
                            this.connected_config = cfg;
                            cx.notify();
                        });
                    },
                )
            }),
        ));

        // 4. SpringTransition
        let spring_specs = [
            ("Snappy", SpringSpec::SNAPPY),
            ("Default", SpringSpec::DEFAULT),
            ("Gentle", SpringSpec::GENTLE),
        ];
        let (spring_name, spring_spec) = spring_specs[self.spring_spec_idx];
        let spring_target = if self.spring_target_end { 180.0 } else { 0.0 };
        let spring_sample =
            animate_spring_with_status("story-spring-demo", spring_target, spring_spec, window, cx);
        let _settled_check = SpringTransition::settled(0.0, spring_spec);
        let spring_example = ControlExample::new("ex-spring-transition", "SpringTransition")
            .description("Analytical damped harmonic oscillator spring supporting Snappy, Default, and Gentle presets.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/motion/timing-and-easing")
            .source_code(
                "let sample = animate_spring_with_status(\"pill\", target, SpringSpec::DEFAULT, window, cx);",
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
                                div().w_full().h(px(44.0)).relative().child(
                                    div().absolute().left(px(spring_sample.value)).top(px(0.0)).child(
                                        demo_tile(
                                            format!("{spring_name} ({:.0}px)", spring_sample.value),
                                            ColorRole::AccentFillDefault,
                                            ColorRole::TextOnAccentFillPrimary,
                                        ),
                                    ),
                                ),
                            ),
                    )
                    .child(
                        Button::new("story-spring-bounce")
                            .accent()
                            .label("Bounce Spring Target")
                            .accessibility_id("gallery.motion.spring.bounce")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.spring_target_end = !this.spring_target_end;
                                cx.notify();
                            })),
                    ),
            )
            .option(option_choice_group(
                "SpringSpec Preset",
                spring_specs.iter().enumerate().map(|(idx, (label, _))| {
                    let entity = entity.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-spring-{idx}")),
                        format!("gallery.motion.opt.spring-{idx}"),
                        *label,
                        self.spring_spec_idx == idx,
                        move |_, cx| {
                            entity.update(cx, |this, cx| {
                                this.spring_spec_idx = idx;
                                this.spring_target_end = !this.spring_target_end;
                                cx.notify();
                            });
                        },
                    )
                }),
            ));

        // 5. ElementSoundPlayer
        let sound_kinds = [
            ("Invoke", ElementSoundKind::Invoke, "invoke"),
            ("Focus", ElementSoundKind::Focus, "focus"),
            ("Show", ElementSoundKind::Show, "show"),
            ("Hide", ElementSoundKind::Hide, "hide"),
            ("GoBack", ElementSoundKind::GoBack, "goback"),
        ];
        let sound_example = ControlExample::new("ex-element-sound", "ElementSoundPlayer")
            .description("Opt-in Fluent UI interaction audio cues honoring global sound state and ReduceMotion.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/style/sound")
            .source_code(
                "ElementSoundPlayer::set_state(ElementSoundPlayerState::On, cx);\n\
                 ElementSoundPlayer::play_in_window(ElementSoundKind::Invoke, window, cx);",
            )
            .preview(
                StackPanel::vertical()
                    .spacing(px(10.0))
                    .child(
                        WrapPanel::new()
                            .horizontal_spacing(px(8.0))
                            .vertical_spacing(px(8.0))
                            .children(sound_kinds.into_iter().map(|(label, kind, slug)| {
                                Button::new(SharedString::from(format!("story-sound-{slug}")))
                                    .leading_icon(IconName::Volume)
                                    .label(label)
                                    .accessibility_id(format!("gallery.motion.sound.{slug}"))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        let played =
                                            ElementSoundPlayer::play_in_window(kind, window, cx);
                                        this.last_sound = SharedString::from(format!(
                                            "{label} (dispatched: {played})"
                                        ));
                                        cx.notify();
                                    }))
                            })),
                    )
                    .child(
                        StackPanel::horizontal()
                            .spacing(px(8.0))
                            .child(Icon::new(IconName::Volume).size(px(14.0)))
                            .child(TextBlock::caption(format!(
                                "State: {:?} · Last cue: {}",
                                ElementSoundPlayer::state(cx),
                                self.last_sound
                            ))),
                    ),
            )
            .option(option_checkbox(
                "opt-sound-enabled",
                "gallery.motion.opt.sound-enabled",
                "ElementSoundPlayerState::On",
                self.sound_enabled,
                {
                    let entity = entity.clone();
                    move |checked, _, cx| {
                        ElementSoundPlayer::set_state(
                            if checked {
                                ElementSoundPlayerState::On
                            } else {
                                ElementSoundPlayerState::Off
                            },
                            cx,
                        );
                        entity.update(cx, |this, cx| {
                            this.sound_enabled = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        story_examples(
            self.focus_control,
            vec![
                (&["page-transitions"], page_example),
                (&["theme-transitions"], theme_tx_example),
                (&["connected-animation"], connected_example),
                (&["spring-transition"], spring_example),
                (&["sound"], sound_example),
            ],
        )
    }
}
