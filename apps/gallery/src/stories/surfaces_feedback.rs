//! Interactive showcase of WinUI 3 Status, Feedback & Surface controls wrapped in
//! [`ControlExample`] cards: `InfoBadge`, `InfoBar`, `ProgressBar` (2-bar indeterminate +
//! determinate/paused/error), `ProgressRing` (dual-chase), `ToolTip`, `PersonPicture`,
//! `Expander`, `SplitView`, `Border`, `Card`, and `Surface`.

use std::time::Duration;

use gpui::{
    AnyView, App, AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString,
    Styled, Window, div, px,
};
use gpui_winui::{
    Border, Button, Card, ColorRole, CornerRadiusRole, Divider, ElevationLevel, ExpandDirection,
    Expander, Icon, IconName, InfoBadge, InfoBadgeSeverity, InfoBar, InfoBarSeverity, LogicalEdges,
    PersonPicture, ProgressBar, ProgressRing, ProgressState, SplitView, SplitViewDisplayMode,
    SplitViewPanePlacement, StackPanel, Surface, TextBlock, ToolTip, TooltipPlacement, WrapPanel,
};

use crate::{
    ControlExample, StoryEntry, StoryMeta,
    stories::helpers::{
        density_scope, option_checkbox, option_choice_button, option_choice_group, story_examples,
    },
};

/// Metadata and constructor for the Surfaces & Feedback Gallery story.
pub const ENTRY: StoryEntry = StoryEntry {
    meta: StoryMeta {
        id: "surfaces-feedback",
        title: "Status, Feedback & Surfaces",
        category: "Status & Info",
        icon: IconName::Info,
        description: "InfoBadge, InfoBar, ProgressBar (2-bar indeterminate), ProgressRing (dual-chase), ToolTip, PersonPicture, Expander, SplitView, Border, Card, and Surface.",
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
    cx.new(|_| SurfacesFeedbackStory::new(focus_control)).into()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ProgressModeChoice {
    Determinate,
    Indeterminate,
    Paused,
    Error,
}

/// Interactive Gallery page covering Status, Feedback, and core Fluent Surfaces.
pub struct SurfacesFeedbackStory {
    focus_control: Option<&'static str>,
    // InfoBadge
    badge_value: i32,
    // InfoBar
    info_severity: InfoBarSeverity,
    info_open: bool,
    info_closable: bool,
    // ProgressBar & ProgressRing
    progress_mode: ProgressModeChoice,
    progress_value: f32,
    // ToolTip
    tooltip_placement: TooltipPlacement,
    // PersonPicture
    person_size: f32,
    person_badge_visible: bool,
    // Expander
    expander_open: bool,
    expander_direction: ExpandDirection,
    expander_disabled: bool,
    // SplitView
    split_open: bool,
    split_mode: SplitViewDisplayMode,
    split_placement: SplitViewPanePlacement,
    // Card & Surface
    card_clicks: usize,
    card_selected: bool,
    card_compact: bool,
}

impl SurfacesFeedbackStory {
    fn new(focus_control: Option<&'static str>) -> Self {
        Self {
            focus_control,
            badge_value: 7,
            info_severity: InfoBarSeverity::Informational,
            info_open: true,
            info_closable: true,
            progress_mode: ProgressModeChoice::Determinate,
            progress_value: 0.65,
            tooltip_placement: TooltipPlacement::Top,
            person_size: 48.0,
            person_badge_visible: true,
            expander_open: true,
            expander_direction: ExpandDirection::Down,
            expander_disabled: false,
            split_open: true,
            split_mode: SplitViewDisplayMode::Inline,
            split_placement: SplitViewPanePlacement::Start,
            card_clicks: 0,
            card_selected: false,
            card_compact: false,
        }
    }
}

impl Render for SurfacesFeedbackStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity().clone();

        // 1. InfoBadge
        let info_badge_example = ControlExample::new("ex-info-badge", "InfoBadge")
            .description(
                "Dot, Icon, and numeric Value badges across all five WinUI 3 semantic severities.",
            )
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/info-badge")
            .source_code(
                "InfoBadge::value(7).severity(InfoBadgeSeverity::Attention);\n\
                 InfoBadge::icon(IconName::Checkmark).severity(InfoBadgeSeverity::Success);\n\
                 InfoBadge::dot().severity(InfoBadgeSeverity::Critical);",
            )
            .preview(
                WrapPanel::new()
                    .horizontal_spacing(px(16.0))
                    .vertical_spacing(px(12.0))
                    .child(
                        StackPanel::horizontal()
                            .spacing(px(8.0))
                            .child(TextBlock::body("Attention"))
                            .child(
                                InfoBadge::value(self.badge_value)
                                    .severity(InfoBadgeSeverity::Attention)
                                    .accessibility_id("gallery.status.badge.attention"),
                            ),
                    )
                    .child(
                        StackPanel::horizontal()
                            .spacing(px(8.0))
                            .child(TextBlock::body("Informational"))
                            .child(
                                InfoBadge::value(self.badge_value + 12)
                                    .severity(InfoBadgeSeverity::Informational)
                                    .accessibility_id("gallery.status.badge.info"),
                            ),
                    )
                    .child(
                        StackPanel::horizontal()
                            .spacing(px(8.0))
                            .child(TextBlock::body("Success"))
                            .child(
                                InfoBadge::icon(IconName::Checkmark)
                                    .severity(InfoBadgeSeverity::Success)
                                    .accessibility_id("gallery.status.badge.success"),
                            ),
                    )
                    .child(
                        StackPanel::horizontal()
                            .spacing(px(8.0))
                            .child(TextBlock::body("Caution"))
                            .child(
                                InfoBadge::icon(IconName::Warning)
                                    .severity(InfoBadgeSeverity::Caution)
                                    .accessibility_id("gallery.status.badge.caution"),
                            ),
                    )
                    .child(
                        StackPanel::horizontal()
                            .spacing(px(8.0))
                            .child(TextBlock::body("Critical Dot"))
                            .child(
                                InfoBadge::dot()
                                    .severity(InfoBadgeSeverity::Critical)
                                    .accessibility_id("gallery.status.badge.critical"),
                            ),
                    ),
            )
            .option(
                StackPanel::horizontal()
                    .spacing(px(6.0))
                    .child(
                        Button::new("opt-badge-dec")
                            .label("-1")
                            .accessibility_id("gallery.status.opt.badge-dec")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.badge_value = (this.badge_value - 1).max(0);
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("opt-badge-inc")
                            .label("+1")
                            .accent()
                            .accessibility_id("gallery.status.opt.badge-inc")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.badge_value = (this.badge_value + 1).min(999);
                                cx.notify();
                            })),
                    )
                    .child(TextBlock::caption(format!("Value: {}", self.badge_value))),
            );

        // 2. InfoBar
        let (bar_title, bar_msg) = match self.info_severity {
            InfoBarSeverity::Informational => (
                "Update Available",
                "Windows App SDK 1.7 Fluent tokens are ready to apply.",
            ),
            InfoBarSeverity::Success => (
                "Build Succeeded",
                "All WinUI 3 controls compiled with zero warnings.",
            ),
            InfoBarSeverity::Warning => (
                "Reduced Motion Active",
                "Animations snap instantly when Reduce Motion is enabled.",
            ),
            InfoBarSeverity::Error => (
                "Connection Interrupted",
                "Unable to sync remote palette; retry when online.",
            ),
        };
        let info_bar_example = ControlExample::new("ex-info-bar", "InfoBar")
            .description("App-wide inline notification banner with Informational, Success, Warning, and Error severities.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/infobar")
            .source_code(
                "InfoBar::new(\"status\")\n\
                 \x20   .severity(InfoBarSeverity::Success)\n\
                 \x20   .title(\"Build Succeeded\")\n\
                 \x20   .message(\"All controls compiled cleanly.\")\n\
                 \x20   .closable(true);",
            )
            .preview(
                StackPanel::vertical()
                    .spacing(px(10.0))
                    .child(
                        InfoBar::new("story-infobar")
                            .severity(self.info_severity)
                            .open(self.info_open)
                            .closable(self.info_closable)
                            .title(bar_title)
                            .message(bar_msg)
                            .accessibility_id("gallery.status.infobar")
                            .action(
                                Button::new("story-infobar-action")
                                    .label("Action")
                                    .accessibility_id("gallery.status.infobar.action"),
                            )
                            .on_close({
                                let view = view.clone();
                                move |_, cx| {
                                    view.update(cx, |this, cx| {
                                        this.info_open = false;
                                        cx.notify();
                                    });
                                }
                            }),
                    )
                    .children((!self.info_open).then(|| {
                        Button::new("story-infobar-reopen")
                            .label("Reopen InfoBar")
                            .accent()
                            .accessibility_id("gallery.status.infobar.reopen")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.info_open = true;
                                cx.notify();
                            }))
                    })),
            )
            .option(option_choice_group(
                "Severity",
                [
                    ("Info", InfoBarSeverity::Informational, "info"),
                    ("Success", InfoBarSeverity::Success, "success"),
                    ("Warning", InfoBarSeverity::Warning, "warning"),
                    ("Error", InfoBarSeverity::Error, "error"),
                ]
                .into_iter()
                .map(|(label, sev, slug)| {
                    let view = view.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-infobar-sev-{slug}")),
                        format!("gallery.status.opt.infobar-{slug}"),
                        label,
                        self.info_severity == sev,
                        move |_, cx| {
                            view.update(cx, |this, cx| {
                                this.info_severity = sev;
                                this.info_open = true;
                                cx.notify();
                            });
                        },
                    )
                }),
            ))
            .option(option_checkbox(
                "opt-infobar-open",
                "gallery.status.opt.infobar-open",
                "IsOpen",
                self.info_open,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.info_open = checked;
                            cx.notify();
                        });
                    }
                },
            ))
            .option(option_checkbox(
                "opt-infobar-closable",
                "gallery.status.opt.infobar-closable",
                "IsClosable",
                self.info_closable,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.info_closable = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        // 3. ProgressBar & ProgressRing
        let progress_state = match self.progress_mode {
            ProgressModeChoice::Determinate => ProgressState::Determinate(self.progress_value),
            ProgressModeChoice::Indeterminate => ProgressState::Indeterminate,
            ProgressModeChoice::Paused => ProgressState::Paused,
            ProgressModeChoice::Error => ProgressState::Error,
        };
        let progress_example = ControlExample::new(
            "ex-progress",
            "ProgressBar (2-Bar Indeterminate) & ProgressRing (Dual-Chase)",
        )
        .description(
            "Linear 2-bar staggered indeterminate ProgressBar and circular dual-chase ProgressRing supporting Determinate, Indeterminate, Paused, and Error states.",
        )
        .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/progress-controls")
        .source_code(
            "ProgressBar::new(\"download\")\n\
             \x20   .state(ProgressState::Indeterminate);\n\n\
             ProgressRing::new(\"spinner\")\n\
             \x20   .state(ProgressState::Determinate(0.65))\n\
             \x20   .size(px(40.0));",
        )
        .preview(
            StackPanel::vertical()
                .spacing(px(16.0))
                .child(
                    div().w_full().max_w(px(360.0)).child(
                        ProgressBar::new("story-progress-bar")
                            .state(progress_state)
                            .accessibility_label("Showcase ProgressBar")
                            .accessibility_id("gallery.status.progress-bar"),
                    ),
                )
                .child(
                    StackPanel::horizontal()
                        .spacing(px(20.0))
                        .child(
                            ProgressRing::new("story-progress-ring-sm")
                                .state(progress_state)
                                .size(px(24.0))
                                .accessibility_label("Compact ProgressRing")
                                .accessibility_id("gallery.status.progress-ring.sm"),
                        )
                        .child(
                            ProgressRing::new("story-progress-ring-md")
                                .state(progress_state)
                                .size(px(40.0))
                                .accessibility_label("Standard ProgressRing")
                                .accessibility_id("gallery.status.progress-ring.md"),
                        )
                        .child(
                            ProgressRing::new("story-progress-ring-lg")
                                .state(progress_state)
                                .size(px(56.0))
                                .accessibility_label("Large ProgressRing")
                                .accessibility_id("gallery.status.progress-ring.lg"),
                        ),
                )
                .child(TextBlock::caption(format!(
                    "Mode: {:?} · Progress: {:.0}%",
                    self.progress_mode,
                    self.progress_value * 100.0
                ))),
        )
        .option(option_choice_group(
            "ProgressState",
            [
                ("Determinate", ProgressModeChoice::Determinate, "det"),
                ("Indeterminate", ProgressModeChoice::Indeterminate, "indet"),
                ("Paused", ProgressModeChoice::Paused, "paused"),
                ("Error", ProgressModeChoice::Error, "error"),
            ]
            .into_iter()
            .map(|(label, mode, slug)| {
                let view = view.clone();
                option_choice_button(
                    SharedString::from(format!("opt-prog-mode-{slug}")),
                    format!("gallery.status.opt.prog-{slug}"),
                    label,
                    self.progress_mode == mode,
                    move |_, cx| {
                        view.update(cx, |this, cx| {
                            this.progress_mode = mode;
                            cx.notify();
                        });
                    },
                )
            }),
        ))
        .option(
            StackPanel::horizontal()
                .spacing(px(6.0))
                .child(
                    Button::new("opt-prog-dec")
                        .label("-15%")
                        .accessibility_id("gallery.status.opt.prog-dec")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.progress_value = (this.progress_value - 0.15).clamp(0.0, 1.0);
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("opt-prog-inc")
                        .label("+15%")
                        .accent()
                        .accessibility_id("gallery.status.opt.prog-inc")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.progress_value = (this.progress_value + 0.15).clamp(0.0, 1.0);
                            cx.notify();
                        })),
                ),
        );

        // 4. ToolTip & PersonPicture
        let tooltip_person_example = ControlExample::new(
            "ex-tooltip-person",
            "ToolTip & PersonPicture",
        )
        .description(
            "Hover/focus ToolTip with PopupThemeTransition and circular PersonPicture avatars.",
        )
        .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/tooltips")
        .source_code(
            "ToolTip::new(\"hint\", \"Saves changes (Ctrl+S)\")\n\
                 \x20   .placement(TooltipPlacement::Top)\n\
                 \x20   .child(Button::new(\"save\").label(\"Hover for ToolTip\"));\n\n\
                 PersonPicture::new().display_name(\"Ada Lovelace\").size(px(48.0));",
        )
        .preview(
            StackPanel::vertical()
                .spacing(px(14.0))
                .child(
                    WrapPanel::new()
                        .horizontal_spacing(px(12.0))
                        .vertical_spacing(px(10.0))
                        .child(
                            ToolTip::new(
                                "story-tooltip-demo",
                                Button::new("story-tooltip-target")
                                    .label("Hover or focus for ToolTip")
                                    .leading_icon(IconName::QuestionCircle)
                                    .accessibility_id("gallery.status.tooltip.target"),
                            )
                            .text("WinUI 3 ToolTip with Acrylic PopupThemeTransition")
                            .placement(self.tooltip_placement)
                            .show_delay(Duration::from_millis(150)),
                        ),
                )
                .child(Divider::horizontal())
                .child(
                    WrapPanel::new()
                        .horizontal_spacing(px(14.0))
                        .vertical_spacing(px(10.0))
                        .child({
                            let mut pic = PersonPicture::new("story-person-ada")
                                .display_name("Ada Lovelace")
                                .size(px(self.person_size))
                                .accessibility_id("gallery.status.person.ada");
                            if self.person_badge_visible {
                                pic = pic.badge(
                                    InfoBadge::icon(IconName::Checkmark)
                                        .severity(InfoBadgeSeverity::Success),
                                );
                            }
                            pic
                        })
                        .child(
                            PersonPicture::new("story-person-initials")
                                .initials("GH")
                                .size(px(self.person_size))
                                .accessibility_id("gallery.status.person.initials"),
                        )
                        .child(
                            PersonPicture::new("story-person-fallback")
                                .size(px(self.person_size))
                                .accessibility_id("gallery.status.person.fallback"),
                        ),
                ),
        )
        .option(option_choice_group(
            "TooltipPlacement",
            [
                ("Top", TooltipPlacement::Top, "top"),
                ("Bottom", TooltipPlacement::Bottom, "bottom"),
                ("Start", TooltipPlacement::Start, "start"),
                ("End", TooltipPlacement::End, "end"),
            ]
            .into_iter()
            .map(|(label, placement, slug)| {
                let view = view.clone();
                option_choice_button(
                    SharedString::from(format!("opt-tt-place-{slug}")),
                    format!("gallery.status.opt.tt-{slug}"),
                    label,
                    self.tooltip_placement == placement,
                    move |_, cx| {
                        view.update(cx, |this, cx| {
                            this.tooltip_placement = placement;
                            cx.notify();
                        });
                    },
                )
            }),
        ))
        .option(option_choice_group(
            "PersonPicture Size",
            [(32.0f32, "32"), (48.0, "48"), (64.0, "64")]
                .into_iter()
                .map(|(sz, label)| {
                    let view = view.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-person-sz-{label}")),
                        format!("gallery.status.opt.person-{label}"),
                        format!("{label}px"),
                        (self.person_size - sz).abs() < 0.5,
                        move |_, cx| {
                            view.update(cx, |this, cx| {
                                this.person_size = sz;
                                cx.notify();
                            });
                        },
                    )
                }),
        ))
        .option(option_checkbox(
            "opt-person-badge",
            "gallery.status.opt.person-badge",
            "Show status badge",
            self.person_badge_visible,
            {
                let view = view.clone();
                move |checked, _, cx| {
                    view.update(cx, |this, cx| {
                        this.person_badge_visible = checked;
                        cx.notify();
                    });
                }
            },
        ));

        // 5. Expander
        let expander_example = ControlExample::new("ex-expander", "Expander")
            .description("Collapsible Fluent header card smoothly revealing content downward or upward.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/expander")
            .source_code(
                "Expander::new(\"advanced\")\n\
                 \x20   .icon(IconName::Settings)\n\
                 \x20   .title(\"Advanced Diagnostics\")\n\
                 \x20   .subtitle(\"Expand to configure telemetry\")\n\
                 \x20   .expand_direction(ExpandDirection::Down)\n\
                 \x20   .expanded(is_open)\n\
                 \x20   .content(TextBlock::body(\"Expanded details\"));",
            )
            .preview(
                Expander::new("story-expander")
                    .icon(IconName::Settings)
                    .title("Advanced Configuration")
                    .subtitle("Smooth 250ms clip-height reveal and 180° chevron rotation")
                    .expand_direction(self.expander_direction)
                    .expanded(self.expander_open)
                    .disabled(self.expander_disabled)
                    .accessibility_label("Advanced Configuration Expander")
                    .accessibility_id("gallery.status.expander")
                    .on_change({
                        let view = view.clone();
                        move |next, _, cx| {
                            view.update(cx, |this, cx| {
                                this.expander_open = next;
                                cx.notify();
                            });
                        }
                    })
                    .content(
                        Surface::layer().padding(px(12.0)).child(
                            TextBlock::body(
                                "This expandable panel inherits ThemeScope, density, and reduced-motion settings.",
                            )
                            .wrap(true),
                        ),
                    ),
            )
            .option(option_choice_group(
                "ExpandDirection",
                [
                    ("Down", ExpandDirection::Down, "down"),
                    ("Up", ExpandDirection::Up, "up"),
                ]
                .into_iter()
                .map(|(label, dir, slug)| {
                    let view = view.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-exp-dir-{slug}")),
                        format!("gallery.status.opt.exp-{slug}"),
                        label,
                        self.expander_direction == dir,
                        move |_, cx| {
                            view.update(cx, |this, cx| {
                                this.expander_direction = dir;
                                cx.notify();
                            });
                        },
                    )
                }),
            ))
            .option(option_checkbox(
                "opt-exp-disabled",
                "gallery.status.opt.exp-disabled",
                "Disable Expander",
                self.expander_disabled,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.expander_disabled = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        // 6. SplitView
        let split_view_example = ControlExample::new("ex-split-view", "SplitView")
            .description("Two-part container supporting Inline, CompactInline, Overlay, and CompactOverlay pane display modes.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/split-view")
            .source_code(
                "SplitView::new(\"drawer\")\n\
                 \x20   .display_mode(SplitViewDisplayMode::CompactInline)\n\
                 \x20   .open(is_open)\n\
                 \x20   .pane(pane_content)\n\
                 \x20   .content(main_content);",
            )
            .preview(
                div().w_full().h(px(180.0)).child(
                    SplitView::new("story-splitview")
                        .display_mode(self.split_mode)
                        .pane_placement(self.split_placement)
                        .open(self.split_open)
                        .open_pane_length(px(180.0))
                        .compact_pane_length(px(48.0))
                        .accessibility_label("Showcase SplitView")
                        .accessibility_id("gallery.status.splitview")
                        .on_dismiss({
                            let view = view.clone();
                            move |_, cx| {
                                view.update(cx, |this, cx| {
                                    this.split_open = false;
                                    cx.notify();
                                });
                            }
                        })
                        .pane(
                            StackPanel::vertical()
                                .spacing(px(8.0))
                                .padding(px(10.0))
                                .child(
                                    StackPanel::horizontal()
                                        .spacing(px(8.0))
                                        .child(Icon::new(IconName::Home).size(px(16.0)))
                                        .child(TextBlock::body_strong("Pane")),
                                )
                                .child(
                                    StackPanel::horizontal()
                                        .spacing(px(8.0))
                                        .child(Icon::new(IconName::Folder).size(px(16.0)))
                                        .child(TextBlock::caption("Documents")),
                                )
                                .child(
                                    StackPanel::horizontal()
                                        .spacing(px(8.0))
                                        .child(Icon::new(IconName::Settings).size(px(16.0)))
                                        .child(TextBlock::caption("Preferences")),
                                ),
                        )
                        .content(
                            Surface::layer().padding(px(14.0)).child(
                                StackPanel::vertical()
                                    .spacing(px(6.0))
                                    .child(TextBlock::body_strong("Main Content Surface"))
                                    .child(TextBlock::caption(format!(
                                        "Mode: {:?} · Placement: {:?} · Open: {}",
                                        self.split_mode, self.split_placement, self.split_open
                                    ))),
                            ),
                        ),
                ),
            )
            .option(option_checkbox(
                "opt-split-open",
                "gallery.status.opt.split-open",
                "IsPaneOpen",
                self.split_open,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.split_open = checked;
                            cx.notify();
                        });
                    }
                },
            ))
            .option(option_choice_group(
                "DisplayMode",
                [
                    ("Inline", SplitViewDisplayMode::Inline, "inline"),
                    ("CompactInline", SplitViewDisplayMode::CompactInline, "cinline"),
                    ("Overlay", SplitViewDisplayMode::Overlay, "overlay"),
                    ("CompactOverlay", SplitViewDisplayMode::CompactOverlay, "coverlay"),
                ]
                .into_iter()
                .map(|(label, mode, slug)| {
                    let view = view.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-split-mode-{slug}")),
                        format!("gallery.status.opt.split-{slug}"),
                        label,
                        self.split_mode == mode,
                        move |_, cx| {
                            view.update(cx, |this, cx| {
                                this.split_mode = mode;
                                cx.notify();
                            });
                        },
                    )
                }),
            ))
            .option(option_choice_group(
                "PanePlacement",
                [
                    ("Start", SplitViewPanePlacement::Start, "start"),
                    ("End", SplitViewPanePlacement::End, "end"),
                ]
                .into_iter()
                .map(|(label, placement, slug)| {
                    let view = view.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-split-place-{slug}")),
                        format!("gallery.status.opt.split-place-{slug}"),
                        label,
                        self.split_placement == placement,
                        move |_, cx| {
                            view.update(cx, |this, cx| {
                                this.split_placement = placement;
                                cx.notify();
                            });
                        },
                    )
                }),
            ));

        // 7. Border, Card & Surface
        let surfaces_example = ControlExample::new("ex-surfaces", "Border, Card & Surface")
            .description("Fluent layering containers using CornerRadiusRole tokens, directional elevation borders, and interactive Card state.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/layering")
            .source_code(
                "Card::interactive(\"tile\")\n\
                 \x20   .selected(selected)\n\
                 \x20   .padding(px(14.0))\n\
                 \x20   .on_click(|_, _| { /* toggle */ });\n\n\
                 Border::new()\n\
                 \x20   .background(ColorRole::LayerFillDefault)\n\
                 \x20   .corner_radius(CornerRadiusRole::Overlay);",
            )
            .preview(density_scope(
                self.card_compact,
                WrapPanel::new()
                    .horizontal_spacing(px(12.0))
                    .vertical_spacing(px(12.0))
                    .child(
                        Card::interactive("story-interactive-card")
                            .w(px(210.0))
                            .padding(px(14.0))
                            .elevation(ElevationLevel::Card)
                            .selected(self.card_selected)
                            .accessibility_label("Interactive Card Demo")
                            .accessibility_id("gallery.status.card.interactive")
                            .on_click({
                                let view = view.clone();
                                move |_, cx| {
                                    view.update(cx, |this, cx| {
                                        this.card_clicks += 1;
                                        this.card_selected = !this.card_selected;
                                        cx.notify();
                                    });
                                }
                            })
                            .child(
                                StackPanel::vertical()
                                    .spacing(px(4.0))
                                    .child(TextBlock::body_strong("Interactive Card"))
                                    .child(TextBlock::caption(format!(
                                        "Clicks: {} · Selected: {}",
                                        self.card_clicks, self.card_selected
                                    ))),
                            ),
                    )
                    .child(
                        Border::new()
                            .background(ColorRole::LayerFillDefault)
                            .border_color_spec(ColorRole::ControlStrokeDefault)
                            .border_thickness(px(1.0))
                            .corner_radius(CornerRadiusRole::Overlay)
                            .padding_edges(LogicalEdges::all(14.0))
                            .child(
                                StackPanel::vertical()
                                    .spacing(px(4.0))
                                    .child(TextBlock::body_strong("Border (Overlay radius)"))
                                    .child(TextBlock::caption("1 epx semantic stroke + LogicalEdges")),
                            ),
                    )
                    .child(
                        Surface::layer_on_mica_alt().padding(px(14.0)).child(
                            StackPanel::vertical()
                                .spacing(px(4.0))
                                .child(TextBlock::body_strong("Surface::layer_on_mica_alt()"))
                                .child(TextBlock::caption("Layered Fluent backdrop container")),
                        ),
                    ),
            ))
            .option(option_checkbox(
                "opt-card-selected",
                "gallery.status.opt.card-selected",
                "Card selected",
                self.card_selected,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.card_selected = checked;
                            cx.notify();
                        });
                    }
                },
            ))
            .option(option_checkbox(
                "opt-card-compact",
                "gallery.status.opt.card-compact",
                "Compact density",
                self.card_compact,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.card_compact = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        story_examples(
            self.focus_control,
            vec![
                (&["info-badge"], info_badge_example),
                (&["info-bar"], info_bar_example),
                (&["progress-bar", "progress-ring"], progress_example),
                (&["tool-tip", "person-picture"], tooltip_person_example),
                (&["expander"], expander_example),
                (&["split-view"], split_view_example),
                (&["border", "card", "surface"], surfaces_example),
            ],
        )
    }
}
