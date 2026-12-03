//! Interactive showcase of WinUI 3 iconography, surfaces, containers, and feedback controls:
//! `Icon`, `FontIcon`, `PathIcon`, `Surface`, `Card`, `Border`, `Divider`, `Expander`,
//! `SplitView`, `ScrollViewer`/`ScrollBar`, `PersonPicture`, `InfoBadge`, `InfoBar`,
//! `ProgressBar`, `ProgressRing`, and `ToolTip`.

use std::time::Duration;

use gpui::{
    AnyView, App, AppContext as _, Context, InteractiveElement, IntoElement, ParentElement as _,
    Render, Role, StatefulInteractiveElement, Styled, Toggled, Window, div, px,
};
use gpui_base::LogicalStyledExt as _;
use gpui_winui::{
    Border, Card, ColorRole, ControlColors, CornerRadiusRole, Divider, ElevationLevel,
    ExpandDirection, Expander, FontIcon, Icon, IconName, InfoBadge, InfoBadgeSeverity, InfoBar,
    InfoBarSeverity, LogicalEdges, PathIcon, PersonPicture, ProgressBar, ProgressRing,
    ProgressState, ScrollViewer, ScrollbarMode, SegoeGlyph, SplitView, SplitViewDisplayMode,
    SplitViewPanePlacement, Surface, TextBlock, ToolTip, TooltipPlacement, WinUiTheme,
    current_winui_theme, resolve_color_role,
};

use crate::{StoryEntry, StoryMeta};

/// Metadata and constructor for the Surfaces & Feedback Gallery story.
pub const ENTRY: StoryEntry = StoryEntry {
    meta: StoryMeta {
        id: "surfaces-feedback",
        title: "Surfaces & Feedback",
        category: "Surfaces & Feedback",
        icon: IconName::Grid,
        description: "Icons, FontIcon, PathIcon, Surface, Card, Border, Divider, Expander, SplitView, ScrollViewer, PersonPicture, InfoBadge, InfoBar, ProgressBar/Ring, and ToolTip.",
    },
    build: build_view,
};

fn build_view(_window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| SurfacesFeedbackStory::new()).into()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ProgressModeChoice {
    Determinate,
    Indeterminate,
    Paused,
    Error,
}

/// Interactive Gallery page covering all Display, Surfaces, and Feedback controls.
pub struct SurfacesFeedbackStory {
    card_clicks: usize,
    card_selected: bool,
    expander_down: bool,
    expander_up: bool,
    split_open: bool,
    split_mode: SplitViewDisplayMode,
    split_placement: SplitViewPanePlacement,
    info_open: [bool; 4],
    progress_mode: ProgressModeChoice,
    progress_value: f32,
    tooltip_preview: bool,
}

impl SurfacesFeedbackStory {
    fn new() -> Self {
        Self {
            card_clicks: 0,
            card_selected: false,
            expander_down: true,
            expander_up: false,
            split_open: true,
            split_mode: SplitViewDisplayMode::Inline,
            split_placement: SplitViewPanePlacement::Start,
            info_open: [true, true, true, true],
            progress_mode: ProgressModeChoice::Determinate,
            progress_value: 0.65,
            tooltip_preview: false,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn pill_button(
        id: &'static str,
        a11y_id: &'static str,
        a11y_label: &'static str,
        text: &'static str,
        active: bool,
        theme: &WinUiTheme,
        on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        let colors = if active {
            ControlColors::accent(theme, false, false, false)
        } else {
            ControlColors::standard(theme, false, false, false)
        };
        let hover = if active {
            ControlColors::accent(theme, true, false, false)
        } else {
            ControlColors::standard(theme, true, false, false)
        };
        let height = px(theme.layout.metrics().control_height);

        div()
            .id(id)
            .role(Role::Button)
            .aria_label(a11y_label)
            .accessibility_id(a11y_id)
            .aria_toggled(if active {
                Toggled::True
            } else {
                Toggled::False
            })
            .focusable()
            .cursor_pointer()
            .h(height)
            .px(px(10.0))
            .rounded(px(4.0))
            .bg(colors.background)
            .text_color(colors.foreground)
            .border(colors.border.stroke_width)
            .border_color(colors.border.top)
            .hover(move |s| s.bg(hover.background))
            .flex()
            .items_center()
            .justify_center()
            .on_click(on_click)
            .child(text)
    }
}

impl Render for SurfacesFeedbackStory {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let subtle_bg = resolve_color_role(ColorRole::SubtleFillSecondary, &theme);

        let progress_state = match self.progress_mode {
            ProgressModeChoice::Determinate => ProgressState::Determinate(self.progress_value),
            ProgressModeChoice::Indeterminate => ProgressState::Indeterminate,
            ProgressModeChoice::Paused => ProgressState::Paused,
            ProgressModeChoice::Error => ProgressState::Error,
        };

        let view_card = cx.entity().clone();
        let view_exp_down = cx.entity().clone();
        let view_exp_up = cx.entity().clone();
        let view_split_dismiss = cx.entity().clone();
        let view_info_0 = cx.entity().clone();
        let view_info_1 = cx.entity().clone();
        let view_info_2 = cx.entity().clone();
        let view_info_3 = cx.entity().clone();

        let dismissed_count = self.info_open.iter().filter(|&&open| !open).count();

        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .w_full()
            // 1. Live state readout
            .child(
                Card::new().elevation(ElevationLevel::Card).child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(TextBlock::subtitle("Live Surfaces & Feedback State"))
                        .child(
                            div()
                                .p(px(10.0))
                                .rounded(px(4.0))
                                .bg(subtle_bg)
                                .flex()
                                .flex_col()
                                .gap(px(4.0))
                                .child(TextBlock::caption(format!(
                                    "Card clicks: {} (selected: {}) · Expander Down: {} · Expander Up: {}",
                                    self.card_clicks,
                                    self.card_selected,
                                    self.expander_down,
                                    self.expander_up,
                                )))
                                .child(TextBlock::caption(format!(
                                    "SplitView: {:?} ({:?}, open={}) · InfoBars dismissed: {dismissed_count}/4 · Progress: {:?} ({:.0}%)",
                                    self.split_mode,
                                    self.split_placement,
                                    self.split_open,
                                    self.progress_mode,
                                    self.progress_value * 100.0,
                                ))),
                        ),
                ),
            )
            // 2. Icon, FontIcon, PathIcon
            .child(
                Card::new().child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(12.0))
                        .child(TextBlock::subtitle("Icon, FontIcon & PathIcon"))
                        .child(
                            div()
                                .flex_row_dir(cx)
                                .flex_wrap()
                                .items_center()
                                .gap(px(16.0))
                                .child(
                                    div()
                                        .flex_row_dir(cx)
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(
                                            Icon::new(IconName::Sparkle)
                                                .filled(true)
                                                .size(px(20.0))
                                                .color_spec(ColorRole::AccentTextFillPrimary)
                                                .label("story-svg-icon", "Fluent SVG Sparkle Icon")
                                                .accessibility_id("gallery.surfaces-feedback.icon.svg"),
                                        )
                                        .child(TextBlock::body("Icon (SVG)")),
                                )
                                .child(
                                    div()
                                        .flex_row_dir(cx)
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(
                                            FontIcon::new(SegoeGlyph::SETTING)
                                                .size(px(20.0))
                                                .color_spec(ColorRole::TextFillPrimary)
                                                .label("story-font-icon", "Segoe Fluent Settings Glyph")
                                                .accessibility_id("gallery.surfaces-feedback.icon.font"),
                                        )
                                        .child(FontIcon::new(SegoeGlyph::HOME).size(px(20.0)))
                                        .child(TextBlock::body("FontIcon (SegoeGlyph)")),
                                )
                                .child(
                                    div()
                                        .flex_row_dir(cx)
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(
                                            PathIcon::polygon([
                                                (0.5, 0.05),
                                                (0.95, 0.5),
                                                (0.5, 0.95),
                                                (0.05, 0.5),
                                            ])
                                            .size(px(20.0))
                                            .color_spec(ColorRole::AccentFillDefault)
                                            .label("story-path-icon", "Custom Diamond PathIcon")
                                            .accessibility_id("gallery.surfaces-feedback.icon.path"),
                                        )
                                        .child(TextBlock::body("PathIcon (GPUI Path)")),
                                ),
                        ),
                ),
            )
            // 3. Surface, Card, Border, Divider
            .child(
                Card::new().child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(12.0))
                        .child(TextBlock::subtitle("Surface, Card, Border & Divider"))
                        .child(
                            div()
                                .flex_row_dir(cx)
                                .flex_wrap()
                                .gap(px(12.0))
                                .child(
                                    Card::interactive("story-clickable-card")
                                        .selected(self.card_selected)
                                        .elevation(ElevationLevel::Card)
                                        .accessibility_label("Interactive Sample Card")
                                        .accessibility_id("gallery.surfaces-feedback.clickable-card")
                                        .on_click(move |_, cx| {
                                            view_card.update(cx, |this, cx| {
                                                this.card_clicks += 1;
                                                this.card_selected = !this.card_selected;
                                                cx.notify();
                                            });
                                        })
                                        .child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .gap(px(4.0))
                                                .child(TextBlock::body_strong("Clickable Card"))
                                                .child(TextBlock::caption(format!(
                                                    "Clicks: {} · Selected: {}",
                                                    self.card_clicks, self.card_selected
                                                ))),
                                        ),
                                )
                                .child(
                                    Border::new()
                                        .background(ColorRole::LayerFillAlt)
                                        .border_color_spec(ColorRole::ControlStrokeDefault)
                                        .corner_radius(CornerRadiusRole::Overlay)
                                        .padding_edges(LogicalEdges::symmetric(14.0, 10.0))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .gap(px(4.0))
                                                .child(TextBlock::body_strong("Border Frame"))
                                                .child(TextBlock::caption(
                                                    "LogicalEdges padding + 8px Overlay radius",
                                                )),
                                        ),
                                )
                                .child(
                                    Surface::acrylic()
                                        .padding(px(12.0))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .gap(px(4.0))
                                                .child(TextBlock::body_strong("Acrylic Surface"))
                                                .child(TextBlock::caption("Flyout elevation tier")),
                                        ),
                                ),
                        )
                        .child(Divider::horizontal().inset(px(8.0)))
                        .child(
                            div()
                                .flex_row_dir(cx)
                                .items_center()
                                .gap(px(12.0))
                                .h(px(24.0))
                                .child(TextBlock::caption("Start section"))
                                .child(Divider::vertical())
                                .child(TextBlock::caption("Middle section"))
                                .child(Divider::vertical())
                                .child(TextBlock::caption("End section")),
                        ),
                ),
            )
            // 4. Expander (Down & Up)
            .child(
                Card::new().child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(12.0))
                        .child(TextBlock::subtitle("Expander · Down & Up Directions"))
                        .child(
                            Expander::new("story-expander-down")
                                .expand_direction(ExpandDirection::Down)
                                .expanded(self.expander_down)
                                .icon(IconName::Settings)
                                .title("Release Notes (Expand Down)")
                                .subtitle("Click header or press Enter/Space to toggle 250ms reveal")
                                .accessibility_label("Release Notes Expander")
                                .accessibility_id("gallery.surfaces-feedback.expander-down")
                                .on_change(move |next, _, cx| {
                                    view_exp_down.update(cx, |this, cx| {
                                        this.expander_down = next;
                                        cx.notify();
                                    });
                                })
                                .child(
                                    TextBlock::body(
                                        "Expanded content panel backed by gpui_base::Collapsible with smooth WinUI 3 FastOutSlowIn motion.",
                                    )
                                    .wrap(true),
                                ),
                        )
                        .child(
                            Expander::new("story-expander-up")
                                .expand_direction(ExpandDirection::Up)
                                .expanded(self.expander_up)
                                .icon(IconName::Info)
                                .title("Diagnostics Details (Expand Up)")
                                .subtitle("Reveals panel above the header")
                                .accessibility_label("Upward Details Expander")
                                .accessibility_id("gallery.surfaces-feedback.expander-up")
                                .on_change(move |next, _, cx| {
                                    view_exp_up.update(cx, |this, cx| {
                                        this.expander_up = next;
                                        cx.notify();
                                    });
                                })
                                .child(
                                    TextBlock::body(
                                        "Upward-expanding body panel with rotated chevron and accessible aria_expanded state.",
                                    )
                                    .wrap(true),
                                ),
                        ),
                ),
            )
            // 5. SplitView
            .child(
                Card::new().child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(12.0))
                        .child(TextBlock::subtitle("SplitView · Display Modes & Pane Placement"))
                        .child(
                            div()
                                .flex_row_dir(cx)
                                .flex_wrap()
                                .gap(px(8.0))
                                .child(Self::pill_button(
                                    "sv-toggle-open",
                                    "gallery.surfaces-feedback.splitview.toggle",
                                    "Toggle SplitView Pane",
                                    if self.split_open { "Close Pane" } else { "Open Pane" },
                                    self.split_open,
                                    &theme,
                                    cx.listener(|this, _, _, cx| {
                                        this.split_open = !this.split_open;
                                        cx.notify();
                                    }),
                                ))
                                .child(Self::pill_button(
                                    "sv-mode-inline",
                                    "gallery.surfaces-feedback.splitview.mode.inline",
                                    "SplitView Mode Inline",
                                    "Inline",
                                    self.split_mode == SplitViewDisplayMode::Inline,
                                    &theme,
                                    cx.listener(|this, _, _, cx| {
                                        this.split_mode = SplitViewDisplayMode::Inline;
                                        cx.notify();
                                    }),
                                ))
                                .child(Self::pill_button(
                                    "sv-mode-overlay",
                                    "gallery.surfaces-feedback.splitview.mode.overlay",
                                    "SplitView Mode Overlay",
                                    "Overlay",
                                    self.split_mode == SplitViewDisplayMode::Overlay,
                                    &theme,
                                    cx.listener(|this, _, _, cx| {
                                        this.split_mode = SplitViewDisplayMode::Overlay;
                                        cx.notify();
                                    }),
                                ))
                                .child(Self::pill_button(
                                    "sv-mode-compact-inline",
                                    "gallery.surfaces-feedback.splitview.mode.compact-inline",
                                    "SplitView Mode CompactInline",
                                    "CompactInline",
                                    self.split_mode == SplitViewDisplayMode::CompactInline,
                                    &theme,
                                    cx.listener(|this, _, _, cx| {
                                        this.split_mode = SplitViewDisplayMode::CompactInline;
                                        cx.notify();
                                    }),
                                ))
                                .child(Self::pill_button(
                                    "sv-mode-compact-overlay",
                                    "gallery.surfaces-feedback.splitview.mode.compact-overlay",
                                    "SplitView Mode CompactOverlay",
                                    "CompactOverlay",
                                    self.split_mode == SplitViewDisplayMode::CompactOverlay,
                                    &theme,
                                    cx.listener(|this, _, _, cx| {
                                        this.split_mode = SplitViewDisplayMode::CompactOverlay;
                                        cx.notify();
                                    }),
                                ))
                                .child(Self::pill_button(
                                    "sv-placement",
                                    "gallery.surfaces-feedback.splitview.placement",
                                    "Toggle SplitView Pane Placement",
                                    if self.split_placement == SplitViewPanePlacement::Start {
                                        "Placement: Start"
                                    } else {
                                        "Placement: End"
                                    },
                                    self.split_placement == SplitViewPanePlacement::End,
                                    &theme,
                                    cx.listener(|this, _, _, cx| {
                                        this.split_placement = match this.split_placement {
                                            SplitViewPanePlacement::Start => {
                                                SplitViewPanePlacement::End
                                            }
                                            SplitViewPanePlacement::End => {
                                                SplitViewPanePlacement::Start
                                            }
                                        };
                                        cx.notify();
                                    }),
                                )),
                        )
                        .child(
                            Border::new()
                                .corner_radius(CornerRadiusRole::Control)
                                .child(
                                    SplitView::new("story-splitview")
                                        .h(px(140.0))
                                        .display_mode(self.split_mode)
                                        .pane_placement(self.split_placement)
                                        .open(self.split_open)
                                        .open_pane_length(px(180.0))
                                        .compact_pane_length(px(48.0))
                                        .accessibility_label("Demo SplitView Container")
                                        .accessibility_id("gallery.surfaces-feedback.splitview")
                                        .on_dismiss(move |_, cx| {
                                            view_split_dismiss.update(cx, |this, cx| {
                                                this.split_open = false;
                                                cx.notify();
                                            });
                                        })
                                        .pane(
                                            div()
                                                .p(px(12.0))
                                                .flex()
                                                .flex_col()
                                                .gap(px(8.0))
                                                .child(
                                                    div()
                                                        .flex_row_dir(cx)
                                                        .items_center()
                                                        .gap(px(8.0))
                                                        .child(Icon::new(IconName::Folder).size(px(16.0)))
                                                        .child(TextBlock::body_strong("Pane")),
                                                )
                                                .child(TextBlock::caption("Navigation / Tools")),
                                        )
                                        .content(
                                            div()
                                                .p(px(16.0))
                                                .flex()
                                                .flex_col()
                                                .gap(px(4.0))
                                                .child(TextBlock::body_strong("Main Content Area"))
                                                .child(
                                                    TextBlock::caption(
                                                        "Switch between Inline, Overlay, CompactInline, and CompactOverlay modes above.",
                                                    )
                                                    .wrap(true),
                                                ),
                                        ),
                                ),
                        ),
                ),
            )
            // 6. ScrollViewer & ScrollBar
            .child(
                Card::new().child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .child(TextBlock::subtitle("ScrollViewer & WinUI 3 ScrollBar"))
                        .child(TextBlock::caption(
                            "2px thin panning indicator smoothly expands to a 12px interactive track on hover.",
                        ))
                        .child(
                            Border::new().child(
                                ScrollViewer::new("story-scroll-viewer")
                                    .h(px(150.0))
                                    .w_full()
                                    .mode(ScrollbarMode::Always)
                                    .isolated(true)
                                    .accessibility_label("Sample Scrollable List")
                                    .accessibility_id("gallery.surfaces-feedback.scroll-viewer")
                                    .child(
                                        div().flex().flex_col().gap(px(4.0)).p(px(8.0)).children(
                                            (1..=16).map(|row| {
                                                div()
                                                    .px(px(10.0))
                                                    .py(px(6.0))
                                                    .rounded(px(4.0))
                                                    .bg(subtle_bg)
                                                    .child(TextBlock::body(format!(
                                                        "ScrollViewer Item #{row:02} — Fluent panning indicator"
                                                    )))
                                            }),
                                        ),
                                    ),
                            ),
                        ),
                ),
            )
            // 7. PersonPicture & InfoBadge
            .child(
                Card::new().child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(12.0))
                        .child(TextBlock::subtitle("PersonPicture & InfoBadge"))
                        .child(
                            div()
                                .flex_row_dir(cx)
                                .flex_wrap()
                                .items_center()
                                .gap(px(16.0))
                                .child(
                                    PersonPicture::new("story-person-ada")
                                        .size(px(48.0))
                                        .display_name("Ada Lovelace")
                                        .accessibility_id("gallery.surfaces-feedback.person.ada"),
                                )
                                .child(
                                    PersonPicture::new("story-person-badged")
                                        .size(px(56.0))
                                        .display_name("Grace Hopper")
                                        .initials("GH")
                                        .badge(
                                            InfoBadge::value(5)
                                                .severity(InfoBadgeSeverity::Critical),
                                        )
                                        .accessibility_id("gallery.surfaces-feedback.person.grace"),
                                )
                                .child(
                                    PersonPicture::new("story-person-silhouette")
                                        .size(px(40.0))
                                        .accessibility_label("Guest Silhouette Avatar")
                                        .badge(
                                            InfoBadge::dot().severity(InfoBadgeSeverity::Success),
                                        )
                                        .accessibility_id("gallery.surfaces-feedback.person.guest"),
                                )
                                .child(Divider::vertical())
                                .child(
                                    InfoBadge::dot()
                                        .id("badge-dot")
                                        .severity(InfoBadgeSeverity::Attention)
                                        .accessibility_label("Attention Dot Badge")
                                        .accessibility_id("gallery.surfaces-feedback.badge.dot"),
                                )
                                .child(
                                    InfoBadge::icon(IconName::Checkmark)
                                        .id("badge-icon")
                                        .severity(InfoBadgeSeverity::Success)
                                        .accessibility_label("Success Checkmark Badge")
                                        .accessibility_id("gallery.surfaces-feedback.badge.icon"),
                                )
                                .child(
                                    InfoBadge::value(12)
                                        .id("badge-caution")
                                        .severity(InfoBadgeSeverity::Caution)
                                        .accessibility_label("Caution Count Badge")
                                        .accessibility_id("gallery.surfaces-feedback.badge.caution"),
                                )
                                .child(
                                    InfoBadge::value(128)
                                        .id("badge-critical")
                                        .severity(InfoBadgeSeverity::Critical)
                                        .accessibility_label("Critical Overflow Badge")
                                        .accessibility_id("gallery.surfaces-feedback.badge.critical"),
                                )
                                .child(
                                    InfoBadge::value(3)
                                        .severity(InfoBadgeSeverity::Informational)
                                        .anchor_to(
                                            div()
                                                .p(px(8.0))
                                                .rounded(px(4.0))
                                                .bg(subtle_bg)
                                                .child(Icon::new(IconName::Bell).size(px(18.0))),
                                        ),
                                ),
                        ),
                ),
            )
            // 8. InfoBar (all 4 severities + closable + reopen)
            .child(
                Card::new().child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(
                            div()
                                .flex_row_dir(cx)
                                .items_center()
                                .justify_between()
                                .child(TextBlock::subtitle("InfoBar · All 4 Severities"))
                                .child(Self::pill_button(
                                    "infobar-reopen",
                                    "gallery.surfaces-feedback.infobar.reopen",
                                    "Reopen All InfoBars",
                                    "Reopen All",
                                    dismissed_count > 0,
                                    &theme,
                                    cx.listener(|this, _, _, cx| {
                                        this.info_open = [true, true, true, true];
                                        cx.notify();
                                    }),
                                )),
                        )
                        .child(
                            InfoBar::new("story-infobar-info")
                                .severity(InfoBarSeverity::Informational)
                                .open(self.info_open[0])
                                .title("Informational Update")
                                .message("A new Windows 11 design token pack is ready to apply.")
                                .accessibility_label("Informational Update Banner")
                                .accessibility_id("gallery.surfaces-feedback.infobar.info")
                                .on_close(move |_, cx| {
                                    view_info_0.update(cx, |this, cx| {
                                        this.info_open[0] = false;
                                        cx.notify();
                                    });
                                }),
                        )
                        .child(
                            InfoBar::new("story-infobar-success")
                                .severity(InfoBarSeverity::Success)
                                .open(self.info_open[1])
                                .title("Sync Complete")
                                .message("All settings and theme preferences are synchronized.")
                                .accessibility_label("Sync Complete Banner")
                                .accessibility_id("gallery.surfaces-feedback.infobar.success")
                                .on_close(move |_, cx| {
                                    view_info_1.update(cx, |this, cx| {
                                        this.info_open[1] = false;
                                        cx.notify();
                                    });
                                }),
                        )
                        .child(
                            InfoBar::new("story-infobar-warning")
                                .severity(InfoBarSeverity::Warning)
                                .open(self.info_open[2])
                                .title("Low Disk Space")
                                .message("Less than 2 GB remaining on the local cache volume.")
                                .accessibility_label("Low Disk Space Warning Banner")
                                .accessibility_id("gallery.surfaces-feedback.infobar.warning")
                                .on_close(move |_, cx| {
                                    view_info_2.update(cx, |this, cx| {
                                        this.info_open[2] = false;
                                        cx.notify();
                                    });
                                }),
                        )
                        .child(
                            InfoBar::new("story-infobar-error")
                                .severity(InfoBarSeverity::Error)
                                .open(self.info_open[3])
                                .title("Connection Lost")
                                .message("Unable to reach the update service. Retry when online.")
                                .accessibility_label("Connection Lost Error Banner")
                                .accessibility_id("gallery.surfaces-feedback.infobar.error")
                                .on_close(move |_, cx| {
                                    view_info_3.update(cx, |this, cx| {
                                        this.info_open[3] = false;
                                        cx.notify();
                                    });
                                }),
                        ),
                ),
            )
            // 9. ProgressBar & ProgressRing
            .child(
                Card::new().child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(12.0))
                        .child(TextBlock::subtitle("ProgressBar & ProgressRing"))
                        .child(
                            div()
                                .flex_row_dir(cx)
                                .flex_wrap()
                                .gap(px(8.0))
                                .child(Self::pill_button(
                                    "prog-det",
                                    "gallery.surfaces-feedback.progress.mode.determinate",
                                    "Progress Mode Determinate",
                                    "Determinate",
                                    self.progress_mode == ProgressModeChoice::Determinate,
                                    &theme,
                                    cx.listener(|this, _, _, cx| {
                                        this.progress_mode = ProgressModeChoice::Determinate;
                                        cx.notify();
                                    }),
                                ))
                                .child(Self::pill_button(
                                    "prog-indet",
                                    "gallery.surfaces-feedback.progress.mode.indeterminate",
                                    "Progress Mode Indeterminate",
                                    "Indeterminate",
                                    self.progress_mode == ProgressModeChoice::Indeterminate,
                                    &theme,
                                    cx.listener(|this, _, _, cx| {
                                        this.progress_mode = ProgressModeChoice::Indeterminate;
                                        cx.notify();
                                    }),
                                ))
                                .child(Self::pill_button(
                                    "prog-paused",
                                    "gallery.surfaces-feedback.progress.mode.paused",
                                    "Progress Mode Paused",
                                    "Paused",
                                    self.progress_mode == ProgressModeChoice::Paused,
                                    &theme,
                                    cx.listener(|this, _, _, cx| {
                                        this.progress_mode = ProgressModeChoice::Paused;
                                        cx.notify();
                                    }),
                                ))
                                .child(Self::pill_button(
                                    "prog-error",
                                    "gallery.surfaces-feedback.progress.mode.error",
                                    "Progress Mode Error",
                                    "Error",
                                    self.progress_mode == ProgressModeChoice::Error,
                                    &theme,
                                    cx.listener(|this, _, _, cx| {
                                        this.progress_mode = ProgressModeChoice::Error;
                                        cx.notify();
                                    }),
                                ))
                                .child(Self::pill_button(
                                    "prog-dec",
                                    "gallery.surfaces-feedback.progress.dec",
                                    "Decrease Progress 10 Percent",
                                    "-10%",
                                    false,
                                    &theme,
                                    cx.listener(|this, _, _, cx| {
                                        this.progress_value = (this.progress_value - 0.1).max(0.0);
                                        this.progress_mode = ProgressModeChoice::Determinate;
                                        cx.notify();
                                    }),
                                ))
                                .child(Self::pill_button(
                                    "prog-inc",
                                    "gallery.surfaces-feedback.progress.inc",
                                    "Increase Progress 10 Percent",
                                    "+10%",
                                    false,
                                    &theme,
                                    cx.listener(|this, _, _, cx| {
                                        this.progress_value = (this.progress_value + 0.1).min(1.0);
                                        this.progress_mode = ProgressModeChoice::Determinate;
                                        cx.notify();
                                    }),
                                )),
                        )
                        .child(
                            div()
                                .flex_row_dir(cx)
                                .items_center()
                                .gap(px(20.0))
                                .child(
                                    div().flex_1().child(
                                        ProgressBar::new("story-progress-bar")
                                            .value(self.progress_value)
                                            .state(progress_state)
                                            .accessibility_label("Download ProgressBar")
                                            .accessibility_id("gallery.surfaces-feedback.progress-bar"),
                                    ),
                                )
                                .child(
                                    ProgressRing::new("story-progress-ring")
                                        .size(px(36.0))
                                        .value(self.progress_value)
                                        .state(progress_state)
                                        .accessibility_label("Download ProgressRing")
                                        .accessibility_id("gallery.surfaces-feedback.progress-ring"),
                                ),
                        ),
                ),
            )
            // 10. ToolTip
            .child(
                Card::new().child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(12.0))
                        .child(TextBlock::subtitle("ToolTip · Text & Rich Content"))
                        .child(
                            div()
                                .flex_row_dir(cx)
                                .flex_wrap()
                                .items_center()
                                .gap(px(12.0))
                                .child(
                                    ToolTip::new(
                                        "story-tooltip-plain",
                                        Self::pill_button(
                                            "tooltip-plain-trigger",
                                            "gallery.surfaces-feedback.tooltip.plain",
                                            "Hover Plain ToolTip Trigger",
                                            "Hover for Plain ToolTip",
                                            false,
                                            &theme,
                                            |_, _, _| {},
                                        ),
                                    )
                                    .text("WinUI 3 elevated tooltip (depth 16, 4px radius)")
                                    .placement(TooltipPlacement::Top)
                                    .show_delay(Duration::from_millis(150))
                                    .accessibility_id("gallery.surfaces-feedback.tooltip.plain.popup"),
                                )
                                .child(
                                    ToolTip::new(
                                        "story-tooltip-rich",
                                        Self::pill_button(
                                            "tooltip-rich-trigger",
                                            "gallery.surfaces-feedback.tooltip.rich",
                                            "Toggle Rich ToolTip Preview",
                                            if self.tooltip_preview {
                                                "Hide Rich ToolTip"
                                            } else {
                                                "Preview Rich ToolTip"
                                            },
                                            self.tooltip_preview,
                                            &theme,
                                            cx.listener(|this, _, _, cx| {
                                                this.tooltip_preview = !this.tooltip_preview;
                                                cx.notify();
                                            }),
                                        ),
                                    )
                                    .open(self.tooltip_preview)
                                    .placement(TooltipPlacement::Bottom)
                                    .accessibility_id("gallery.surfaces-feedback.tooltip.rich.popup")
                                    .content(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(px(2.0))
                                            .child(TextBlock::body_strong("Rich ToolTip"))
                                            .child(TextBlock::caption(
                                                "Supports arbitrary WinUI 3 content and ThemeScope.",
                                            )),
                                    ),
                                ),
                        ),
                ),
            )
    }
}
