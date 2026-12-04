//! Interactive **Motion** Design Guidance playground covering [`MotionDuration`],
//! [`EasingCurve`], [`gpui_winui::SpringTransition`], all 4 [`PageTransitionKind`]s, all 5 XAML Theme
//! Transitions, [`ConnectedAnimationService`], and `ReduceMotion` instant-snap comparison.

use gpui::{
    AnyView, App, AppContext as _, Bounds, Context, ElementId, IntoElement, ParentElement as _,
    Render, RenderOnce, SharedString, Size, Styled, Window, div, point, px,
};
use gpui_base::LogicalStyledExt as _;
use gpui_winui::{
    AddDeleteThemeTransition, Button, ColorRole, ConnectedAnimationConfig,
    ConnectedAnimationService, ContentThemeTransition, Divider, EasingCurve,
    EntranceThemeTransition, Icon, IconName, MotionDuration, MotionSpec, PageTransition,
    PageTransitionContainer, PageTransitionKind, PopupThemeTransition, ReduceMotionPreference,
    SelectorBar, SelectorBarItem, SpringSpec, StackPanel, Surface, TextBlock, ThemeScope,
    ToggleButton, ToggleSwitch, WrapPanel, animate, animate_spring, current_winui_theme,
    elevation_shadows, resolve_color_role, with_add_delete_transition, with_content_transition,
    with_entrance_transition, with_popup_transition, with_reposition_transition,
};

use crate::{
    catalog::DesignTopic,
    control_example::ControlExample,
    pages::{
        PageContext,
        design::{control_radius, navigate_related, overlay_radius, related_topics},
    },
};

/// Constructs the interactive **Motion** Design Guidance page view.
pub fn build_page(page_ctx: PageContext, _window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| MotionGuidancePage::new(page_ctx)).into()
}

/// Scoped single-lane motion specimen rendered inside a [`ThemeScope`] so `animate()` observes
/// the scoped `reduced_motion` flag.
#[derive(IntoElement)]
struct ScopedMotionTrack {
    id: ElementId,
    title: SharedString,
    subtitle: SharedString,
    target: f32,
    duration: MotionDuration,
    curve: EasingCurve,
}

impl RenderOnce for ScopedMotionTrack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let reduced = theme.motion.reduced_motion;
        let spec = MotionSpec::resolve(self.duration, self.curve, reduced);
        let progress = animate(self.id, self.target, spec, window, cx).clamp(0.0, 1.0);
        let track_bg = resolve_color_role(ColorRole::ControlAltFillSecondary, &theme);
        let border = resolve_color_role(ColorRole::ControlStrokeDefault, &theme);
        let accent = resolve_color_role(ColorRole::AccentFillDefault, &theme);
        let thumb_offset = progress * 196.0;

        Surface::card_solid().padding(px(12.0)).child(
            div()
                .w(px(268.0))
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(TextBlock::body_strong(self.title))
                .child(TextBlock::caption(self.subtitle))
                .child(
                    div()
                        .w(px(240.0))
                        .h(px(22.0))
                        .p(px(2.0))
                        .rounded_full()
                        .bg(track_bg)
                        .border_1()
                        .border_color(border)
                        .flex()
                        .items_center()
                        .child(
                            div()
                                .ml(px(thumb_offset))
                                .w(px(38.0))
                                .h(px(16.0))
                                .rounded_full()
                                .bg(accent),
                        ),
                )
                .child(TextBlock::caption(format!(
                    "Progress: {:.0}% · Spec: {}",
                    progress * 100.0,
                    if reduced {
                        "MotionSpec::Instant"
                    } else {
                        "Tween"
                    }
                ))),
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SpringPreset {
    Snappy,
    Default,
    Gentle,
    Bouncy,
}

impl SpringPreset {
    const fn key(self) -> &'static str {
        match self {
            Self::Snappy => "snappy",
            Self::Default => "default",
            Self::Gentle => "gentle",
            Self::Bouncy => "bouncy",
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Snappy => "Snappy",
            Self::Default => "Default",
            Self::Gentle => "Gentle",
            Self::Bouncy => "Bouncy",
        }
    }

    fn spec(self) -> SpringSpec {
        match self {
            Self::Snappy => SpringSpec::SNAPPY,
            Self::Default => SpringSpec::DEFAULT,
            Self::Gentle => SpringSpec::GENTLE,
            Self::Bouncy => SpringSpec::new(260.0, 12.0, 1.0),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ConnectedPreset {
    Gravity,
    Direct,
    Basic,
}

impl ConnectedPreset {
    const fn key(self) -> &'static str {
        match self {
            Self::Gravity => "gravity",
            Self::Direct => "direct",
            Self::Basic => "basic",
        }
    }

    const fn config(self) -> ConnectedAnimationConfig {
        match self {
            Self::Gravity => ConnectedAnimationConfig::gravity(),
            Self::Direct => ConnectedAnimationConfig::direct(),
            Self::Basic => ConnectedAnimationConfig::basic(),
        }
    }
}

struct MotionGuidancePage {
    page_ctx: PageContext,
    duration: MotionDuration,
    curve_target: f32,
    spring_preset: SpringPreset,
    spring_target: f32,
    page_kind: PageTransitionKind,
    page_seq: u64,
    entrance_seq: u64,
    content_seq: u64,
    popup_entering: bool,
    reposition_swapped: bool,
    list_items: Vec<u32>,
    next_item_id: u32,
    connected_preset: ConnectedPreset,
    connected_expanded: bool,
    connected_service: ConnectedAnimationService,
    compare_target: f32,
}

impl MotionGuidancePage {
    fn new(page_ctx: PageContext) -> Self {
        Self {
            page_ctx,
            duration: MotionDuration::Normal,
            curve_target: 0.0,
            spring_preset: SpringPreset::Default,
            spring_target: 0.0,
            page_kind: PageTransitionKind::DrillIn,
            page_seq: 0,
            entrance_seq: 0,
            content_seq: 0,
            popup_entering: true,
            reposition_swapped: false,
            list_items: vec![1, 2, 3],
            next_item_id: 4,
            connected_preset: ConnectedPreset::Gravity,
            connected_expanded: false,
            connected_service: ConnectedAnimationService::new(),
            compare_target: 0.0,
        }
    }

    fn connected_bounds(expanded: bool) -> Bounds<gpui::Pixels> {
        if expanded {
            Bounds::new(point(px(210.0), px(12.0)), Size::new(px(220.0), px(96.0)))
        } else {
            Bounds::new(point(px(12.0), px(28.0)), Size::new(px(120.0), px(64.0)))
        }
    }
}

impl Render for MotionGuidancePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let reduced = cx.reduce_motion() || theme.motion.reduced_motion;
        let track_bg = resolve_color_role(ColorRole::ControlAltFillSecondary, &theme);
        let border = resolve_color_role(ColorRole::ControlStrokeDefault, &theme);
        let accent = resolve_color_role(ColorRole::AccentFillDefault, &theme);
        let accent_fg = resolve_color_role(ColorRole::TextOnAccentFillPrimary, &theme);

        // 1. MotionDuration & EasingCurve Race Track.
        let durations = [
            (MotionDuration::Faster, "Faster (83ms)", "faster"),
            (MotionDuration::Fast, "Fast (167ms)", "fast"),
            (MotionDuration::Normal, "Normal (250ms)", "normal"),
            (MotionDuration::Slow, "Slow (367ms)", "slow"),
            (MotionDuration::Slower, "Slower (500ms)", "slower"),
        ];
        let mut duration_buttons = WrapPanel::new()
            .horizontal_spacing(px(6.0))
            .vertical_spacing(px(6.0));
        for (dur, label, slug) in durations {
            let this_entity = cx.entity().clone();
            let btn = ToggleButton::new(SharedString::from(format!("motion-dur-{slug}")))
                .label(label)
                .checked(self.duration == dur)
                .accessibility_label(format!("Select {label} motion duration"))
                .accessibility_id(format!("gallery.design.motion.duration.{slug}"))
                .on_change(move |_, _, _, cx| {
                    this_entity.update(cx, |this, cx| {
                        this.duration = dur;
                        cx.notify();
                    });
                });
            duration_buttons = duration_buttons.child(btn);
        }

        let curves = [
            (
                EasingCurve::FastOutSlowIn,
                "FastOutSlowIn (Decelerate)",
                "Entrance & settling",
                "fast-out-slow-in",
            ),
            (
                EasingCurve::SlowOutFastIn,
                "SlowOutFastIn (Accelerate)",
                "Exit & dismissal",
                "slow-out-fast-in",
            ),
            (
                EasingCurve::PointToPoint,
                "PointToPoint",
                "In-place relocation",
                "point-to-point",
            ),
            (
                EasingCurve::Gravity,
                "Gravity",
                "Connected animation departure",
                "gravity",
            ),
            (
                EasingCurve::Linear,
                "Linear",
                "Constant-velocity baseline",
                "linear",
            ),
        ];

        let mut curve_lanes = StackPanel::vertical().spacing(px(8.0)).w_full();
        for (curve, label, usage, slug) in curves {
            let bez = curve.bezier();
            let spec = MotionSpec::resolve(self.duration, curve, reduced);
            let value = animate(
                SharedString::from(format!("motion-curve-{slug}")),
                self.curve_target,
                spec,
                window,
                cx,
            )
            .clamp(0.0, 1.0);
            let offset_x = value * 236.0;

            curve_lanes = curve_lanes.child(
                Surface::card_solid().padding(px(10.0)).child(
                    div()
                        .w_full()
                        .flex_row_dir(cx)
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap(px(10.0))
                        .child(
                            div()
                                .w(px(230.0))
                                .flex()
                                .flex_col()
                                .child(TextBlock::body_strong(label))
                                .child(TextBlock::caption(format!(
                                    "cubic-bezier({:.2}, {:.2}, {:.2}, {:.2}) · {usage}",
                                    bez.x1, bez.y1, bez.x2, bez.y2
                                ))),
                        )
                        .child(
                            div()
                                .w(px(280.0))
                                .h(px(22.0))
                                .p(px(2.0))
                                .rounded_full()
                                .bg(track_bg)
                                .border_1()
                                .border_color(border)
                                .flex()
                                .items_center()
                                .child(
                                    div()
                                        .ml(px(offset_x))
                                        .w(px(38.0))
                                        .h(px(16.0))
                                        .rounded_full()
                                        .bg(accent),
                                ),
                        )
                        .child(TextBlock::caption(format!("{:.0}%", value * 100.0))),
                ),
            );
        }

        let curves_example = ControlExample::new(
            "design-motion-curves",
            "MotionDuration & EasingCurve playground",
        )
        .description(
            "Compare all 5 official WinUI 3 cubic Bézier easing curves side-by-side across Faster (83ms), Fast (167ms), Normal (250ms), Slow (367ms), and Slower (500ms) durations.",
        )
        .doc_url(DesignTopic::Motion.doc_url())
        .accessibility_id("gallery.design.motion.curves")
        .source_code(format!(
            "use gpui_winui::{{EasingCurve, MotionDuration, MotionSpec, animate, current_winui_theme}};\n\n\
             let theme = current_winui_theme(window, cx);\n\
             let spec = MotionSpec::resolve(\n\
                 MotionDuration::{:?},\n\
                 EasingCurve::FastOutSlowIn,\n\
                 theme.motion.reduced_motion,\n\
             );\n\
             let progress = animate(\"my-channel\", target, spec, window, cx);",
            self.duration
        ))
        .preview(curve_lanes)
        .option(
            Button::new("design-motion-trigger-curves")
                .accent()
                .leading_icon(IconName::Play)
                .label("Trigger all 5 curves")
                .accessibility_id("gallery.design.motion.curves.trigger")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.curve_target = if this.curve_target < 0.5 { 1.0 } else { 0.0 };
                    cx.notify();
                })),
        )
        .option(TextBlock::caption(format!(
            "Duration: {:?} ({} ms, effective {} ms)",
            self.duration,
            self.duration.ms(),
            self.duration.effective_ms(reduced)
        )))
        .option(duration_buttons);

        // 2. SpringTransition Bounce Playground.
        let spring_spec = self.spring_preset.spec();
        let spring_val = animate_spring(
            "design-motion-spring-channel",
            self.spring_target,
            spring_spec,
            window,
            cx,
        );
        let spring_offset = (spring_val * 220.0).clamp(0.0, 260.0);

        let spring_example = ControlExample::new(
            "design-motion-spring",
            "SpringTransition damped-harmonic oscillator",
        )
        .description(
            "Analytical spring physics preserving velocity across mid-flight retargeting, supporting underdamped bounce and immediate ReduceMotion snap.",
        )
        .doc_url(DesignTopic::Motion.doc_url())
        .accessibility_id("gallery.design.motion.spring")
        .source_code(format!(
            "use gpui_winui::{{SpringSpec, animate_spring}};\n\n\
             let spec = SpringSpec::new({:.0}, {:.0}, {:.0}); // zeta = {:.2}\n\
             let x = animate_spring(\"spring-thumb\", target, spec, window, cx);",
            spring_spec.stiffness,
            spring_spec.damping,
            spring_spec.mass,
            spring_spec.damping_ratio()
        ))
        .preview(
            StackPanel::vertical()
                .spacing(px(10.0))
                .w_full()
                .child(
                    div()
                        .w(px(320.0))
                        .h(px(34.0))
                        .p(px(4.0))
                        .rounded_full()
                        .bg(track_bg)
                        .border_1()
                        .border_color(border)
                        .flex()
                        .items_center()
                        .child(
                            div()
                                .ml(px(spring_offset))
                                .size(px(24.0))
                                .rounded_full()
                                .bg(accent),
                        ),
                )
                .child(TextBlock::caption(format!(
                    "Preset: {} · k={:.0}, c={:.0}, m={:.0} · damping ratio ζ={:.2} · position={:.3}",
                    self.spring_preset.label(),
                    spring_spec.stiffness,
                    spring_spec.damping,
                    spring_spec.mass,
                    spring_spec.damping_ratio(),
                    spring_val
                ))),
        )
        .option(
            Button::new("design-motion-spring-trigger")
                .accent()
                .leading_icon(IconName::Play)
                .label("Bounce spring")
                .accessibility_id("gallery.design.motion.spring.trigger")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.spring_target = if this.spring_target < 0.5 { 1.0 } else { 0.0 };
                    cx.notify();
                })),
        )
        .option(
            SelectorBar::new("design-motion-spring-preset")
                .selected_key(self.spring_preset.key())
                .accessibility_label("Choose SpringSpec preset")
                .accessibility_id("gallery.design.motion.spring.preset")
                .item(
                    SelectorBarItem::new("snappy", "Snappy")
                        .accessibility_id("gallery.design.motion.spring.preset.snappy"),
                )
                .item(
                    SelectorBarItem::new("default", "Default")
                        .accessibility_id("gallery.design.motion.spring.preset.default"),
                )
                .item(
                    SelectorBarItem::new("gentle", "Gentle")
                        .accessibility_id("gallery.design.motion.spring.preset.gentle"),
                )
                .item(
                    SelectorBarItem::new("bouncy", "Bouncy")
                        .accessibility_id("gallery.design.motion.spring.preset.bouncy"),
                )
                .on_select(cx.listener(|this, key: &SharedString, _, cx| {
                    this.spring_preset = match key.as_ref() {
                        "snappy" => SpringPreset::Snappy,
                        "gentle" => SpringPreset::Gentle,
                        "bouncy" => SpringPreset::Bouncy,
                        _ => SpringPreset::Default,
                    };
                    cx.notify();
                })),
        );

        // 3. All 4 PageTransitionKinds.
        let page_kinds = [
            (PageTransitionKind::DrillIn, "DrillIn", "drill-in"),
            (PageTransitionKind::Entrance, "Entrance", "entrance"),
            (PageTransitionKind::Slide, "Slide", "slide"),
            (PageTransitionKind::Suppress, "Suppress", "suppress"),
        ];
        let mut page_kind_buttons = WrapPanel::new()
            .horizontal_spacing(px(6.0))
            .vertical_spacing(px(6.0));
        for (kind, label, slug) in page_kinds {
            let this_entity = cx.entity().clone();
            let btn = ToggleButton::new(SharedString::from(format!("motion-page-kind-{slug}")))
                .label(label)
                .checked(self.page_kind == kind)
                .accessibility_label(format!("Trigger {label} page transition"))
                .accessibility_id(format!("gallery.design.motion.page.{slug}"))
                .on_change(move |_, _, _, cx| {
                    this_entity.update(cx, |this, cx| {
                        this.page_kind = kind;
                        this.page_seq = this.page_seq.wrapping_add(1);
                        cx.notify();
                    });
                });
            page_kind_buttons = page_kind_buttons.child(btn);
        }

        let page_key = SharedString::from(format!("{:?}#{}", self.page_kind, self.page_seq));
        let page_is_alt = self.page_seq % 2 == 1;
        let page_card = Surface::card_solid().padding(px(16.0)).child(
            div()
                .w_full()
                .flex_row_dir(cx)
                .items_center()
                .gap(px(12.0))
                .child(
                    Icon::new(if page_is_alt {
                        IconName::Sparkle
                    } else {
                        IconName::Layers
                    })
                    .size(px(24.0))
                    .color_spec(ColorRole::AccentTextFillPrimary),
                )
                .child(
                    StackPanel::vertical()
                        .spacing(px(2.0))
                        .child(TextBlock::body_strong(format!(
                            "Page {} — PageTransitionKind::{:?}",
                            if page_is_alt { "B" } else { "A" },
                            self.page_kind
                        )))
                        .child(TextBlock::caption(format!(
                            "Transition #{} · Click any kind or Replay to animate.",
                            self.page_seq
                        ))),
                ),
        );

        let page_example = ControlExample::new(
            "design-motion-page-transitions",
            "All 4 PageTransitionKind navigation transitions",
        )
        .description(
            "DrillIn (hierarchical detail), Entrance (top-level switch), Slide (RTL-aware sibling), and Suppress (instant).",
        )
        .doc_url(DesignTopic::Motion.doc_url())
        .accessibility_id("gallery.design.motion.page")
        .source_code(format!(
            "use gpui_winui::{{PageTransition, PageTransitionContainer, PageTransitionKind}};\n\n\
             PageTransitionContainer::new(\n\
                 \"page-host\",\n\
                 route_key,\n\
                 PageTransition::from_kind(PageTransitionKind::{:?}),\n\
                 page_view,\n\
             )",
            self.page_kind
        ))
        .preview(
            div().w_full().min_h(px(88.0)).overflow_hidden().child(
                PageTransitionContainer::new(
                    "design-motion-page-container",
                    page_key,
                    PageTransition::from_kind(self.page_kind),
                    page_card,
                )
                .animate_on_mount(false)
                .w_full(),
            ),
        )
        .option(page_kind_buttons)
        .option(
            Button::new("design-motion-page-replay")
                .leading_icon(IconName::Refresh)
                .label("Replay active transition")
                .accessibility_id("gallery.design.motion.page.replay")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.page_seq = this.page_seq.wrapping_add(1);
                    cx.notify();
                })),
        );

        // 4. All 5 Official WinUI 3 Theme Transitions.
        let entrance_el = with_entrance_transition(
            SharedString::from(format!("design-motion-entrance-{}", self.entrance_seq)),
            EntranceThemeTransition::new(),
            Surface::card_solid()
                .padding(px(10.0))
                .child(TextBlock::caption("1. EntranceThemeTransition (250ms)")),
        );
        let content_el = with_content_transition(
            "design-motion-content",
            SharedString::from(format!("content-{}", self.content_seq)),
            ContentThemeTransition::new(),
            Surface::card_solid()
                .padding(px(10.0))
                .child(TextBlock::caption(format!(
                    "2. ContentThemeTransition (167ms · v{})",
                    self.content_seq + 1
                ))),
        );
        let popup_el = with_popup_transition(
            "design-motion-popup",
            PopupThemeTransition::new().with_entering(self.popup_entering),
            Surface::card_solid()
                .padding(px(10.0))
                .child(TextBlock::caption(if self.popup_entering {
                    "3. PopupThemeTransition (Entering 167ms)"
                } else {
                    "3. PopupThemeTransition (Exiting 83ms)"
                })),
        );
        let repo_pos = if self.reposition_swapped {
            point(px(96.0), px(0.0))
        } else {
            point(px(0.0), px(0.0))
        };
        let reposition_el = div().w(px(260.0)).child(
            div().ml(repo_pos.x).child(with_reposition_transition(
                "design-motion-reposition",
                repo_pos,
                Surface::card_solid()
                    .padding(px(10.0))
                    .child(TextBlock::caption("4. RepositionThemeTransition")),
            )),
        );
        let add_delete_row = WrapPanel::new()
            .horizontal_spacing(px(6.0))
            .vertical_spacing(px(6.0))
            .children(self.list_items.iter().copied().map(|id| {
                with_add_delete_transition(
                    SharedString::from(format!("design-motion-item-{id}")),
                    AddDeleteThemeTransition::add(),
                    Surface::card_solid()
                        .padding(px(8.0))
                        .child(TextBlock::caption(format!("Item #{id}"))),
                )
            }));

        let theme_transitions_example = ControlExample::new(
            "design-motion-theme-transitions",
            "All 5 XAML Theme Transitions",
        )
        .description(
            "EntranceThemeTransition, ContentThemeTransition, PopupThemeTransition, RepositionThemeTransition, and AddDeleteThemeTransition.",
        )
        .doc_url(DesignTopic::Motion.doc_url())
        .accessibility_id("gallery.design.motion.theme-transitions")
        .source_code(
            "use gpui_winui::{\n\
                 EntranceThemeTransition, ContentThemeTransition, PopupThemeTransition,\n\
                 AddDeleteThemeTransition, with_entrance_transition, with_reposition_transition,\n\
             };\n\n\
             with_entrance_transition(\"card\", EntranceThemeTransition::new(), child)",
        )
        .preview(
            StackPanel::vertical()
                .spacing(px(10.0))
                .w_full()
                .child(entrance_el)
                .child(content_el)
                .child(popup_el)
                .child(reposition_el)
                .child(
                    StackPanel::vertical()
                        .spacing(px(4.0))
                        .child(TextBlock::caption("5. AddDeleteThemeTransition (167ms):"))
                        .child(add_delete_row),
                ),
        )
        .option(
            Button::new("motion-tt-entrance")
                .label("Replay Entrance")
                .accessibility_id("gallery.design.motion.tt.entrance")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.entrance_seq = this.entrance_seq.wrapping_add(1);
                    cx.notify();
                })),
        )
        .option(
            Button::new("motion-tt-content")
                .label("Swap Content")
                .accessibility_id("gallery.design.motion.tt.content")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.content_seq = this.content_seq.wrapping_add(1);
                    cx.notify();
                })),
        )
        .option(
            Button::new("motion-tt-popup")
                .label(if self.popup_entering {
                    "Exit Popup"
                } else {
                    "Enter Popup"
                })
                .accessibility_id("gallery.design.motion.tt.popup")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.popup_entering = !this.popup_entering;
                    cx.notify();
                })),
        )
        .option(
            Button::new("motion-tt-reposition")
                .label("Reposition Tile")
                .accessibility_id("gallery.design.motion.tt.reposition")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.reposition_swapped = !this.reposition_swapped;
                    cx.notify();
                })),
        )
        .option(
            WrapPanel::new()
                .horizontal_spacing(px(6.0))
                .vertical_spacing(px(6.0))
                .child(
                    Button::new("motion-tt-add")
                        .leading_icon(IconName::Add)
                        .label("Add")
                        .accessibility_id("gallery.design.motion.tt.add")
                        .on_click(cx.listener(|this, _, _, cx| {
                            if this.list_items.len() < 8 {
                                this.list_items.push(this.next_item_id);
                                this.next_item_id += 1;
                                cx.notify();
                            }
                        })),
                )
                .child(
                    Button::new("motion-tt-remove")
                        .leading_icon(IconName::Delete)
                        .label("Remove")
                        .accessibility_id("gallery.design.motion.tt.remove")
                        .on_click(cx.listener(|this, _, _, cx| {
                            if this.list_items.len() > 1 {
                                this.list_items.pop();
                                cx.notify();
                            }
                        })),
                ),
        );

        // 5. ConnectedAnimationService Demo.
        let now = cx.background_executor().now();
        let active_frame = self.connected_service.sample("hero", now, reduced);
        if active_frame.is_some_and(|f| f.is_running()) && window.is_visible() {
            window.request_animation_frame();
        }
        let rested_bounds = Self::connected_bounds(self.connected_expanded);
        let hero_bounds = active_frame.map_or(rested_bounds, |f| f.bounds);
        let hero_elev = active_frame.and_then(|f| f.elevation);
        let hero_progress = active_frame.map_or(1.0, |f| f.progress);
        let stage_bg = resolve_color_role(ColorRole::LayerFillDefault, &theme);

        let mut hero_tile = div()
            .absolute()
            .left(hero_bounds.origin.x)
            .top(hero_bounds.origin.y)
            .w(hero_bounds.size.width)
            .h(hero_bounds.size.height)
            .rounded(overlay_radius())
            .bg(accent)
            .p(px(10.0))
            .flex()
            .flex_col()
            .justify_center()
            .child(
                TextBlock::body_strong(if self.connected_expanded {
                    "Detail Hero"
                } else {
                    "Thumbnail"
                })
                .color_hsla(accent_fg),
            )
            .child(
                TextBlock::caption(format!("{:.0}%", hero_progress * 100.0)).color_hsla(accent_fg),
            );
        if let Some(level) = hero_elev {
            hero_tile = hero_tile.shadow(elevation_shadows(level, theme.mode()));
        }

        let connected_example = ControlExample::new(
            "design-motion-connected",
            "ConnectedAnimationService hero transition",
        )
        .description(
            "Coordinates smooth hero element flights between source and destination bounds using Gravity (with curved arc + flight shadow), Direct, or Basic configurations.",
        )
        .doc_url(DesignTopic::Motion.doc_url())
        .accessibility_id("gallery.design.motion.connected")
        .source_code(
            "use gpui_winui::{ConnectedAnimationConfig, ConnectedAnimationService};\n\n\
             service.prepare_with_config(\"hero\", src_bounds, ConnectedAnimationConfig::gravity(), now);\n\
             let frame = service.try_start(\"hero\", dst_bounds, now, reduced_motion);",
        )
        .preview(
            StackPanel::vertical()
                .spacing(px(8.0))
                .w_full()
                .child(
                    div()
                        .relative()
                        .w(px(448.0))
                        .h(px(124.0))
                        .rounded(control_radius())
                        .bg(stage_bg)
                        .border_1()
                        .border_color(border)
                        .child(hero_tile),
                )
                .child(TextBlock::caption(format!(
                    "Config: {:?} ({} ms) · Flight bounds: ({:.0}, {:.0}) {:.0}×{:.0}",
                    self.connected_preset.config(),
                    self.connected_preset.config().duration().ms(),
                    f32::from(hero_bounds.origin.x),
                    f32::from(hero_bounds.origin.y),
                    f32::from(hero_bounds.size.width),
                    f32::from(hero_bounds.size.height),
                ))),
        )
        .option(
            Button::new("design-motion-connected-trigger")
                .accent()
                .leading_icon(IconName::Animation)
                .label(if self.connected_expanded {
                    "Fly back to Thumbnail"
                } else {
                    "Fly to Detail Hero"
                })
                .accessibility_id("gallery.design.motion.connected.trigger")
                .on_click(cx.listener(|this, _, window, cx| {
                    let now = cx.background_executor().now();
                    let theme = current_winui_theme(window, cx);
                    let reduced = cx.reduce_motion() || theme.motion.reduced_motion;
                    let src = Self::connected_bounds(this.connected_expanded);
                    this.connected_expanded = !this.connected_expanded;
                    let dst = Self::connected_bounds(this.connected_expanded);
                    this.connected_service.prepare_with_config(
                        "hero",
                        src,
                        this.connected_preset.config(),
                        now,
                    );
                    let _ = this.connected_service.try_start("hero", dst, now, reduced);
                    cx.notify();
                })),
        )
        .option(
            SelectorBar::new("design-motion-connected-config")
                .selected_key(self.connected_preset.key())
                .accessibility_label("Choose ConnectedAnimationConfig")
                .accessibility_id("gallery.design.motion.connected.config")
                .item(
                    SelectorBarItem::new("gravity", "Gravity")
                        .accessibility_id("gallery.design.motion.connected.config.gravity"),
                )
                .item(
                    SelectorBarItem::new("direct", "Direct")
                        .accessibility_id("gallery.design.motion.connected.config.direct"),
                )
                .item(
                    SelectorBarItem::new("basic", "Basic")
                        .accessibility_id("gallery.design.motion.connected.config.basic"),
                )
                .on_select(cx.listener(|this, key: &SharedString, _, cx| {
                    this.connected_preset = match key.as_ref() {
                        "direct" => ConnectedPreset::Direct,
                        "basic" => ConnectedPreset::Basic,
                        _ => ConnectedPreset::Gravity,
                    };
                    cx.notify();
                })),
        );

        // 6. ReduceMotion instant-snap comparison.
        let full_motion_theme = theme.clone().reduced_motion(false);
        let reduced_motion_theme = theme.clone().reduced_motion(true);
        let app_state_motion = self.page_ctx.app_state.clone();
        let app_reduced = app_state_motion.read(cx).is_reduced_motion();

        let reduce_motion_example = ControlExample::new(
            "design-motion-reduce-motion",
            "ReduceMotion instant-snap comparison",
        )
        .description(
            "When ReduceMotion is active (via OS settings or WinUiTheme::reduced_motion(true)), MotionSpec collapses to MotionSpec::Instant and animations settle without travel.",
        )
        .doc_url(DesignTopic::Motion.doc_url())
        .accessibility_id("gallery.design.motion.reduce-motion")
        .source_code(
            "use gpui_winui::{ReduceMotionPreference, set_reduce_motion_preference};\n\n\
             set_reduce_motion_preference(ReduceMotionPreference::Reduce, cx);",
        )
        .related_controls(related_topics(&[
            DesignTopic::Accessibility,
            DesignTopic::Elevation,
            DesignTopic::Materials,
        ]))
        .on_related_click(navigate_related(&self.page_ctx))
        .preview(
            WrapPanel::new()
                .horizontal_spacing(px(14.0))
                .vertical_spacing(px(14.0))
                .child(
                    ThemeScope::new(ScopedMotionTrack {
                        id: "motion-compare-full".into(),
                        title: SharedString::new_static("Standard motion (reduced_motion: false)"),
                        subtitle: SharedString::new_static("Slow 367 ms · FastOutSlowIn"),
                        target: self.compare_target,
                        duration: MotionDuration::Slow,
                        curve: EasingCurve::FastOutSlowIn,
                    })
                    .theme(full_motion_theme),
                )
                .child(
                    ThemeScope::new(ScopedMotionTrack {
                        id: "motion-compare-reduced".into(),
                        title: SharedString::new_static("ReduceMotion (reduced_motion: true)"),
                        subtitle: SharedString::new_static("0 ms · MotionSpec::Instant"),
                        target: self.compare_target,
                        duration: MotionDuration::Slow,
                        curve: EasingCurve::FastOutSlowIn,
                    })
                    .theme(reduced_motion_theme),
                ),
        )
        .option(
            Button::new("design-motion-compare-trigger")
                .accent()
                .leading_icon(IconName::Play)
                .label("Compare full vs reduced")
                .accessibility_id("gallery.design.motion.compare.trigger")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.compare_target = if this.compare_target < 0.5 { 1.0 } else { 0.0 };
                    cx.notify();
                })),
        )
        .option(Divider::horizontal())
        .option(
            ToggleSwitch::new("design-motion-app-reduced")
                .header("Gallery-wide ReduceMotion")
                .checked(app_reduced)
                .on_content("Reduced")
                .off_content("Full")
                .accessibility_label("Toggle Gallery-wide ReduceMotion")
                .accessibility_id("gallery.design.motion.app-reduced")
                .on_change(move |on, _, _, cx| {
                    app_state_motion.update(cx, |s, cx| {
                        s.set_reduce_motion(if on {
                            ReduceMotionPreference::Reduce
                        } else {
                            ReduceMotionPreference::Allow
                        });
                        s.apply(cx);
                        cx.notify();
                    });
                }),
        );

        StackPanel::vertical()
            .spacing(px(20.0))
            .w_full()
            .child(curves_example)
            .child(spring_example)
            .child(page_example)
            .child(theme_transitions_example)
            .child(connected_example)
            .child(reduce_motion_example)
    }
}
