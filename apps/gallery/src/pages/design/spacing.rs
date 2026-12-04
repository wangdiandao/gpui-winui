//! Interactive **Spacing** Design Guidance page covering the 4/8 epx spatial grid,
//! [`WindowWidthClass`] responsive breakpoints (`641` / `1008 epx`), and side-by-side
//! `Density::Standard` vs `Density::Compact` live control comparison via [`ThemeScope`].

use gpui::{
    AnyView, App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render,
    SharedString, Styled, Subscription, Window, div, px,
};
use gpui_base::LogicalStyledExt as _;
use gpui_winui::{
    Button, CheckBox, CheckboxState, ColorRole, ComboBox, ComboBoxItem, Density, DensityMetrics,
    Divider, IconName, Slider, SliderEvent, SliderState, StackPanel, Surface, TextBlock, TextBox,
    TextBoxState, ThemeScope, ToggleButton, ToggleSwitch, WindowWidthClass, WrapPanel,
    current_winui_theme, resolve_color_role, theme::Spacing,
};

use crate::{
    catalog::DesignTopic,
    control_example::ControlExample,
    pages::{
        PageContext,
        design::{control_radius, navigate_related, related_topics},
    },
};

/// Constructs the interactive **Spacing** Design Guidance page view.
pub fn build_page(page_ctx: PageContext, window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| SpacingGuidancePage::new(page_ctx, window, cx))
        .into()
}

fn width_class_guidance(
    class: WindowWidthClass,
) -> (&'static str, &'static str, &'static str, &'static str) {
    match class {
        WindowWidthClass::Small => (
            "Small (<= 640 epx)",
            "NavigationView: LeftMinimal overlay",
            "Page margins: 12 epx",
            "1–2 compact columns; stack options vertically",
        ),
        WindowWidthClass::Medium => (
            "Medium (641–1007 epx)",
            "NavigationView: LeftCompact 48 epx icon rail",
            "Page margins: 24 epx",
            "2–3 adaptive columns; collapsible split panes",
        ),
        WindowWidthClass::Large => (
            "Large (>= 1008 epx)",
            "NavigationView: Left expanded 280–320 epx pane",
            "Page margins: 36 epx",
            "Multi-column cards + persistent side Options pane",
        ),
    }
}

struct SpacingGuidancePage {
    page_ctx: PageContext,
    snap_slider: Entity<SliderState>,
    width_slider: Entity<SliderState>,
    standard_input: Entity<TextBoxState>,
    compact_input: Entity<TextBoxState>,
    standard_slider: Entity<SliderState>,
    compact_slider: Entity<SliderState>,
    standard_checked: bool,
    compact_checked: bool,
    standard_toggle: bool,
    compact_toggle: bool,
    _subscriptions: Vec<Subscription>,
}

impl SpacingGuidancePage {
    fn new(page_ctx: PageContext, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let snap_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(40.0)
                .step(1.0)
                .default_value(14.0)
        });
        let width_slider = cx.new(|_| {
            SliderState::new()
                .min(360.0)
                .max(1440.0)
                .step(8.0)
                .default_value(1080.0)
        });
        let standard_input =
            cx.new(|cx| TextBoxState::new(window, cx).placeholder("Standard 32 epx input"));
        let compact_input =
            cx.new(|cx| TextBoxState::new(window, cx).placeholder("Compact 24 epx input"));
        let standard_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(100.0)
                .step(10.0)
                .default_value(60.0)
        });
        let compact_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(100.0)
                .step(10.0)
                .default_value(60.0)
        });

        let subscriptions = vec![
            cx.subscribe(&snap_slider, |_, _, _: &SliderEvent, cx| cx.notify()),
            cx.subscribe(&width_slider, |_, _, _: &SliderEvent, cx| cx.notify()),
            cx.subscribe(&standard_slider, |_, _, _: &SliderEvent, cx| cx.notify()),
            cx.subscribe(&compact_slider, |_, _, _: &SliderEvent, cx| cx.notify()),
        ];

        Self {
            page_ctx,
            snap_slider,
            width_slider,
            standard_input,
            compact_input,
            standard_slider,
            compact_slider,
            standard_checked: true,
            compact_checked: true,
            standard_toggle: true,
            compact_toggle: true,
            _subscriptions: subscriptions,
        }
    }

    fn render_density_column(&self, density: Density, cx: &mut Context<Self>) -> impl IntoElement {
        let is_compact = density == Density::Compact;
        let (title, slug, checked, toggled, input_state, slider_state) = if is_compact {
            (
                "Density::Compact",
                "compact",
                self.compact_checked,
                self.compact_toggle,
                &self.compact_input,
                &self.compact_slider,
            )
        } else {
            (
                "Density::Standard",
                "standard",
                self.standard_checked,
                self.standard_toggle,
                &self.standard_input,
                &self.standard_slider,
            )
        };
        let metrics = density.metrics();
        let this_check = cx.entity().clone();
        let this_toggle = cx.entity().clone();

        ThemeScope::new(
            Surface::card_solid().padding(px(16.0)).child(
                div()
                    .w(px(300.0))
                    .flex()
                    .flex_col()
                    .gap(px(metrics.item_spacing))
                    .child(TextBlock::subtitle(title))
                    .child(TextBlock::caption(format!(
                        "Control {:.0} epx · List {:.0} epx · Nav {:.0} epx · Gap {:.0} epx",
                        metrics.control_height,
                        metrics.list_item_height,
                        metrics.nav_item_height,
                        metrics.item_spacing
                    )))
                    .child(Divider::horizontal())
                    .child(
                        WrapPanel::new()
                            .horizontal_spacing(px(metrics.item_spacing))
                            .vertical_spacing(px(metrics.item_spacing))
                            .child(
                                Button::new(SharedString::from(format!(
                                    "spacing-btn-accent-{slug}"
                                )))
                                .accent()
                                .leading_icon(IconName::Checkmark)
                                .label("Primary")
                                .accessibility_id(format!("gallery.design.spacing.{slug}.accent")),
                            )
                            .child(
                                Button::new(SharedString::from(format!("spacing-btn-std-{slug}")))
                                    .label("Standard")
                                    .accessibility_id(format!("gallery.design.spacing.{slug}.std")),
                            ),
                    )
                    .child(
                        TextBox::new(
                            SharedString::from(format!("spacing-textbox-{slug}")),
                            input_state,
                        )
                        .accessibility_label(format!("{title} TextBox"))
                        .accessibility_id(format!("gallery.design.spacing.{slug}.textbox")),
                    )
                    .child(
                        ComboBox::new(SharedString::from(format!("spacing-combo-{slug}")))
                            .placeholder("Choose density item")
                            .items([
                                ComboBoxItem::new("Fluent Standard"),
                                ComboBoxItem::new("Fluent Compact"),
                            ])
                            .selected_index(Some(if is_compact { 1 } else { 0 }))
                            .accessibility_label(format!("{title} ComboBox"))
                            .accessibility_id(format!("gallery.design.spacing.{slug}.combo")),
                    )
                    .child(
                        CheckBox::new(SharedString::from(format!("spacing-check-{slug}")))
                            .label("Enable spatial grid alignment")
                            .state(if checked {
                                CheckboxState::Checked
                            } else {
                                CheckboxState::Unchecked
                            })
                            .accessibility_id(format!("gallery.design.spacing.{slug}.check"))
                            .on_change(move |next, _, _, cx| {
                                this_check.update(cx, |this, cx| {
                                    let on = next == CheckboxState::Checked;
                                    if is_compact {
                                        this.compact_checked = on;
                                    } else {
                                        this.standard_checked = on;
                                    }
                                    cx.notify();
                                });
                            }),
                    )
                    .child(
                        ToggleSwitch::new(SharedString::from(format!("spacing-switch-{slug}")))
                            .checked(toggled)
                            .on_content("Active")
                            .off_content("Inactive")
                            .accessibility_label(format!("{title} ToggleSwitch"))
                            .accessibility_id(format!("gallery.design.spacing.{slug}.switch"))
                            .on_change(move |next, _, _, cx| {
                                this_toggle.update(cx, |this, cx| {
                                    if is_compact {
                                        this.compact_toggle = next;
                                    } else {
                                        this.standard_toggle = next;
                                    }
                                    cx.notify();
                                });
                            }),
                    )
                    .child(
                        Slider::new(
                            SharedString::from(format!("spacing-slider-{slug}")),
                            slider_state,
                        )
                        .length(px(220.0))
                        .accessibility_label(format!("{title} Slider"))
                        .accessibility_id(format!("gallery.design.spacing.{slug}.slider")),
                    ),
            ),
        )
        .density(density)
    }
}

impl Render for SpacingGuidancePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let accent_bg = resolve_color_role(ColorRole::AccentFillDefault, &theme);
        let accent_subtle = resolve_color_role(ColorRole::SystemFillAttentionBackground, &theme);
        let border_color = resolve_color_role(ColorRole::ControlStrokeDefault, &theme);

        // 1. 4/8 epx Spatial Grid Visualizer.
        let tokens = [
            (
                "Spacing::XS",
                Spacing::XS,
                "1 unit (4 epx) · tight icon/label gap",
            ),
            (
                "Spacing::SM",
                Spacing::SM,
                "2 units (8 epx) · sibling control spacing",
            ),
            (
                "Spacing::MD",
                Spacing::MD,
                "3 units (12 epx) · card grid gutter & section gap",
            ),
            (
                "Spacing::LG",
                Spacing::LG,
                "4 units (16 epx) · standard card padding",
            ),
            (
                "Spacing::XL",
                Spacing::XL,
                "5 units (20 epx) · dialog & panel padding",
            ),
            (
                "Spacing::XXL",
                Spacing::XXL,
                "6 units (24 epx) · page section rhythm",
            ),
            (
                "Spacing::XXXL",
                Spacing::XXXL,
                "8 units (32 epx) · hero & major group separation",
            ),
        ];

        let mut grid_rows = StackPanel::vertical().spacing(px(8.0)).w_full();
        for (name, val, usage) in tokens {
            let units = (val / Spacing::UNIT).round() as u32;
            grid_rows = grid_rows.child(
                div()
                    .w_full()
                    .flex_row_dir(cx)
                    .items_center()
                    .gap(px(12.0))
                    .child(
                        div()
                            .w(px(116.0))
                            .flex_shrink_0()
                            .whitespace_nowrap()
                            .child(TextBlock::body_strong(name)),
                    )
                    .child(
                        div()
                            .w(px(180.0))
                            .flex_shrink_0()
                            .h(px(20.0))
                            .rounded(control_radius())
                            .bg(accent_subtle)
                            .border_1()
                            .border_color(border_color)
                            .flex()
                            .items_center()
                            .child(
                                div()
                                    .w(px(val * 5.0))
                                    .h_full()
                                    .rounded(control_radius())
                                    .bg(accent_bg),
                            ),
                    )
                    .child(
                        div().flex_1().min_w_0().child(
                            TextBlock::caption(format!("{val:.0} epx ({units}×4) — {usage}"))
                                .wrap(true),
                        ),
                    ),
            );
        }

        let raw_snap = self.snap_slider.read(cx).value().end();
        let snapped = Spacing::snap(raw_snap);

        let grid_example = ControlExample::new(
            "design-spacing-grid",
            "4 / 8 epx spatial grid & Spacing::snap()",
        )
        .description(
            "WinUI 3 aligns every margin, padding, control height, and gutter to multiples of the 4 epx base unit (8 epx primary cadence).",
        )
        .doc_url(DesignTopic::Spacing.doc_url())
        .accessibility_id("gallery.design.spacing.grid")
        .source_code(format!(
            "use gpui_winui::theme::Spacing;\n\n\
             let unit = Spacing::UNIT; // 4.0 epx\n\
             let gutter = Spacing::MD; // 12.0 epx\n\
             let snapped = Spacing::snap({raw_snap:.1}); // {snapped:.1} epx"
        ))
        .preview(grid_rows)
        .option(
            Slider::new("design-spacing-snap-slider", &self.snap_slider)
                .header(format!("Input: {raw_snap:.0} epx -> Snapped: {snapped:.0} epx"))
                .tick_frequency(4.0)
                .value_formatter(|v| SharedString::from(format!("{:.0} epx", v.round())))
                .accessibility_label("Test Spacing snap value")
                .accessibility_id("gallery.design.spacing.snap.slider"),
        )
        .option(
            TextBlock::caption(format!(
                "Spacing::grid({}) = {:.0} epx",
                (snapped / Spacing::UNIT).round() as u16,
                snapped
            )),
        );

        // 2. WindowWidthClass breakpoints guide.
        let sim_width = self.width_slider.read(cx).value().end().round();
        let sim_class = WindowWidthClass::from_width(sim_width);
        let live_width = f32::from(window.viewport_size().width);
        let live_class = WindowWidthClass::from_width(live_width);

        let breakpoint_cards = [
            WindowWidthClass::Small,
            WindowWidthClass::Medium,
            WindowWidthClass::Large,
        ]
        .into_iter()
        .map(|cls| {
            let (title, nav, margin, layout) = width_class_guidance(cls);
            let is_active = cls == sim_class;
            Surface::card_solid().padding(px(12.0)).child(
                div()
                    .w(px(236.0))
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .flex_row_dir(cx)
                            .items_center()
                            .justify_between()
                            .child(TextBlock::body_strong(title))
                            .children(is_active.then(|| {
                                TextBlock::caption("Active").color(ColorRole::AccentTextFillPrimary)
                            })),
                    )
                    .child(TextBlock::caption(nav))
                    .child(TextBlock::caption(margin))
                    .child(TextBlock::caption(layout).wrap(true)),
            )
        });

        let width_bar_fill = ((sim_width / 1440.0).clamp(0.1, 1.0)) * 420.0;
        let breakpoints_example = ControlExample::new(
            "design-spacing-breakpoints",
            "WindowWidthClass responsive breakpoints",
        )
        .description(
            "Official Windows responsive width classes drive NavigationView adaptive pane modes and page margins.",
        )
        .doc_url(DesignTopic::Spacing.doc_url())
        .accessibility_id("gallery.design.spacing.breakpoints")
        .source_code(format!(
            "use gpui_winui::WindowWidthClass;\n\n\
             let class = WindowWidthClass::from_width({sim_width:.1}); // WindowWidthClass::{sim_class:?}"
        ))
        .preview(
            StackPanel::vertical()
                .spacing(px(12.0))
                .w_full()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(TextBlock::body_strong(format!(
                            "Simulated viewport: {sim_width:.0} epx -> WindowWidthClass::{sim_class:?}"
                        )))
                        .child(TextBlock::caption(format!(
                            "Current Gallery window: {live_width:.0} epx -> WindowWidthClass::{live_class:?}"
                        )))
                        .child(
                            div()
                                .w(px(420.0))
                                .h(px(14.0))
                                .rounded(control_radius())
                                .bg(accent_subtle)
                                .border_1()
                                .border_color(border_color)
                                .child(
                                    div()
                                        .w(px(width_bar_fill))
                                        .h_full()
                                        .rounded(control_radius())
                                        .bg(accent_bg),
                                ),
                        ),
                )
                .child(
                    WrapPanel::new()
                        .horizontal_spacing(px(10.0))
                        .vertical_spacing(px(10.0))
                        .children(breakpoint_cards),
                ),
        )
        .option(
            Slider::new("design-spacing-width-slider", &self.width_slider)
                .header(format!("Simulated width: {sim_width:.0} epx"))
                .tick_frequency(180.0)
                .value_formatter(|v| SharedString::from(format!("{:.0} epx", v.round())))
                .accessibility_label("Simulated window width in epx")
                .accessibility_id("gallery.design.spacing.width.slider"),
        )
        .option(
            WrapPanel::new()
                .horizontal_spacing(px(6.0))
                .vertical_spacing(px(6.0))
                .children(
                    [("480 (Small)", 480.0_f32), ("800 (Medium)", 800.0), ("1280 (Large)", 1280.0)]
                        .into_iter()
                        .map(|(label, val)| {
                            let slider = self.width_slider.clone();
                            let w = val as u32;
                            let target_class = WindowWidthClass::from_width(val);
                            ToggleButton::new(SharedString::from(format!(
                                "spacing-width-preset-{w}"
                            )))
                            .label(label)
                            .checked(sim_class == target_class)
                            .accessibility_label(format!("Set simulated viewport width to {label}"))
                            .accessibility_id(format!("gallery.design.spacing.width.{w}"))
                            .on_change(move |_, _, window, cx| {
                                slider.update(cx, |s, cx| s.set_value(val, window, cx));
                            })
                        }),
                ),
        );

        // 3. Side-by-side Density::Standard vs Density::Compact live ThemeScope comparison.
        let std_m = DensityMetrics::STANDARD;
        let cmp_m = DensityMetrics::COMPACT;

        let density_example = ControlExample::new(
            "design-spacing-density",
            "Side-by-side Density::Standard vs Density::Compact (ThemeScope)",
        )
        .description(
            "Wrap any subtree in ThemeScope::new(...).density(Density::Compact) to apply WinUI 3 Compact.xaml sizing (24 epx controls, 32 epx list rows) without mutating global app state.",
        )
        .doc_url(DesignTopic::Spacing.doc_url())
        .accessibility_id("gallery.design.spacing.density")
        .source_code(
            "use gpui_winui::{Button, Density, ThemeScope};\n\n\
             ThemeScope::new(\n\
                 Button::new(\"compact-save\").accent().label(\"Save\")\n\
             ).density(Density::Compact)",
        )
        .related_controls(related_topics(&[
            DesignTopic::Geometry,
            DesignTopic::Typography,
            DesignTopic::Accessibility,
        ]))
        .on_related_click(navigate_related(&self.page_ctx))
        .preview(
            StackPanel::vertical()
                .spacing(px(14.0))
                .w_full()
                .child(
                    WrapPanel::new()
                        .horizontal_spacing(px(16.0))
                        .vertical_spacing(px(16.0))
                        .child(self.render_density_column(Density::Standard, cx))
                        .child(self.render_density_column(Density::Compact, cx)),
                )
                .child(
                    Surface::layer().padding(px(12.0)).child(
                        TextBlock::caption(format!(
                            "DensityMetrics delta — control_height: {:.0} vs {:.0} epx · list_item_height: {:.0} vs {:.0} epx · expander_header: {:.0} vs {:.0} epx · checkbox: {:.0} vs {:.0} epx",
                            std_m.control_height,
                            cmp_m.control_height,
                            std_m.list_item_height,
                            cmp_m.list_item_height,
                            std_m.expander_header_height,
                            cmp_m.expander_header_height,
                            std_m.checkbox_size,
                            cmp_m.checkbox_size,
                        ))
                        .wrap(true),
                    ),
                ),
        );

        StackPanel::vertical()
            .spacing(px(20.0))
            .w_full()
            .child(grid_example)
            .child(breakpoints_example)
            .child(density_example)
    }
}
