//! Interactive **Geometry** Design Guidance page covering WinUI 3 [`CornerRadiusRole`] tokens,
//! interactive [`CornerShape::nested`] concentric radius math, and RTL corner mirroring.

use gpui::{
    AnyView, App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render,
    SharedString, Styled, Subscription, Window, div, px,
};
use gpui_base::LogicalStyledExt as _;
use gpui_winui::{
    ColorRole, CornerRadiusRole, CornerShape, Direction, MaterialSurface, SelectorBar,
    SelectorBarItem, Slider, SliderEvent, SliderState, StackPanel, Surface, TextBlock,
    ToggleButton, ToggleSwitch, WrapPanel, current_winui_theme, resolve_color_role,
};

use crate::{
    catalog::DesignTopic,
    control_example::ControlExample,
    pages::{
        PageContext,
        design::{navigate_related, related_topics},
    },
};

/// Constructs the interactive **Geometry** Design Guidance page view.
pub fn build_page(page_ctx: PageContext, window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| GeometryGuidancePage::new(page_ctx, window, cx))
        .into()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OuterShapePreset {
    Control,
    Overlay,
    Custom12,
    Custom16,
    Pill,
}

impl OuterShapePreset {
    const fn key(self) -> &'static str {
        match self {
            Self::Control => "control",
            Self::Overlay => "overlay",
            Self::Custom12 => "custom-12",
            Self::Custom16 => "custom-16",
            Self::Pill => "pill",
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Control => "Control (4 epx)",
            Self::Overlay => "Overlay (8 epx)",
            Self::Custom12 => "Custom (12 epx)",
            Self::Custom16 => "Custom (16 epx)",
            Self::Pill => "Pill (Full)",
        }
    }

    fn shape(self) -> CornerShape {
        match self {
            Self::Control => CornerRadiusRole::Control.shape(),
            Self::Overlay => CornerRadiusRole::Overlay.shape(),
            Self::Custom12 => CornerShape::uniform(12.0),
            Self::Custom16 => CornerShape::uniform(16.0),
            Self::Pill => CornerRadiusRole::Pill.shape(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LogicalEdgeShape {
    Start,
    End,
    Top,
    Bottom,
    Asymmetric,
}

impl LogicalEdgeShape {
    const fn key(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
            Self::Top => "top",
            Self::Bottom => "bottom",
            Self::Asymmetric => "asymmetric",
        }
    }

    fn shape(self) -> CornerShape {
        let overlay = CornerRadiusRole::Overlay.radius().unwrap_or(8.0);
        let control = CornerRadiusRole::Control.radius().unwrap_or(4.0);
        match self {
            Self::Start => CornerShape::start(overlay),
            Self::End => CornerShape::end(overlay),
            Self::Top => CornerShape::top(overlay),
            Self::Bottom => CornerShape::bottom(overlay),
            Self::Asymmetric => CornerShape::Radii([overlay * 2.0, control, overlay, 0.0]),
        }
    }

    const fn code_expr(self) -> &'static str {
        match self {
            Self::Start => "CornerShape::start(8.0)",
            Self::End => "CornerShape::end(8.0)",
            Self::Top => "CornerShape::top(8.0)",
            Self::Bottom => "CornerShape::bottom(8.0)",
            Self::Asymmetric => "CornerShape::Radii([16.0, 4.0, 8.0, 0.0])",
        }
    }
}

struct GeometryGuidancePage {
    page_ctx: PageContext,
    outer_preset: OuterShapePreset,
    inset_slider: Entity<SliderState>,
    rtl_direction: bool,
    logical_shape: LogicalEdgeShape,
    _subscriptions: Vec<Subscription>,
}

impl GeometryGuidancePage {
    fn new(page_ctx: PageContext, _window: &mut Window, cx: &mut Context<Self>) -> Self {
        let inset_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(16.0)
                .step(1.0)
                .default_value(4.0)
        });
        let sub = cx.subscribe(&inset_slider, |_, _, _: &SliderEvent, cx| {
            cx.notify();
        });
        Self {
            page_ctx,
            outer_preset: OuterShapePreset::Overlay,
            inset_slider,
            rtl_direction: false,
            logical_shape: LogicalEdgeShape::Start,
            _subscriptions: vec![sub],
        }
    }
}

impl Render for GeometryGuidancePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let accent_bg = resolve_color_role(ColorRole::AccentFillDefault, &theme);
        let accent_fg = resolve_color_role(ColorRole::TextOnAccentFillPrimary, &theme);
        let control_bg = resolve_color_role(ColorRole::ControlFillDefault, &theme);
        let stroke = resolve_color_role(ColorRole::ControlStrongStrokeDefault, &theme);
        let card_bg = resolve_color_role(ColorRole::CardBackgroundFillSecondary, &theme);
        let subtle_stroke = resolve_color_role(ColorRole::CardStrokeDefault, &theme);

        // 1. Live CornerRadiusRole showcase.
        let roles_meta = [
            (
                CornerRadiusRole::None,
                "None",
                "0 epx",
                "Full-bleed canvases, crisp dividers, flush panes",
            ),
            (
                CornerRadiusRole::Control,
                "Control",
                "4 epx · ControlCornerRadius",
                "Button, TextBox, CheckBox, ComboBox, list items",
            ),
            (
                CornerRadiusRole::Overlay,
                "Overlay",
                "8 epx · OverlayCornerRadius",
                "Card, Expander, Flyout, MenuFlyout, ContentDialog",
            ),
            (
                CornerRadiusRole::Pill,
                "Pill",
                "Full (50% min side)",
                "ToggleSwitch track, InfoBadge, selection indicator pill",
            ),
        ];

        let role_cards = roles_meta.into_iter().map(|(role, title, spec, usage)| {
            let r_px = MaterialSurface::corner_radius_pixels(role);
            Surface::card_solid().padding(px(14.0)).child(
                div()
                    .w(px(210.0))
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .w_full()
                            .h(px(56.0))
                            .rounded(r_px)
                            .bg(accent_bg)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(TextBlock::body_strong(title).color_hsla(accent_fg)),
                    )
                    .child(TextBlock::body_strong(format!("CornerRadiusRole::{title}")))
                    .child(TextBlock::caption(spec))
                    .child(TextBlock::caption(usage).wrap(true)),
            )
        });

        let roles_example = ControlExample::new(
            "design-geometry-roles",
            "WinUI 3 CornerRadiusRole hierarchy",
        )
        .description(
            "Windows 11 uses a two-tier corner hierarchy—4 epx for in-page controls and 8 epx for floating overlays and grouping cards—plus sharp 0 epx and full stadium Pill shapes.",
        )
        .doc_url(DesignTopic::Geometry.doc_url())
        .accessibility_id("gallery.design.geometry.roles")
        .source_code(
            "use gpui_winui::{CornerRadiusRole, MaterialSurface};\n\n\
             let ctrl_r = MaterialSurface::corner_radius_pixels(CornerRadiusRole::Control); // 4 epx\n\
             let card_r = MaterialSurface::corner_radius_pixels(CornerRadiusRole::Overlay); // 8 epx",
        )
        .preview(
            WrapPanel::new()
                .horizontal_spacing(px(12.0))
                .vertical_spacing(px(12.0))
                .children(role_cards),
        );

        // 2. Interactive CornerShape::nested(inset) concentric calculator & visualizer.
        let inset = self.inset_slider.read(cx).value().end().round();
        let outer_shape = self.outer_preset.shape();
        let nested_shape = outer_shape.nested(inset);
        let [o_tl, o_tr, o_br, o_bl] = outer_shape.radii(240.0, 112.0, Direction::Ltr);
        let [i_tl, i_tr, i_br, i_bl] = nested_shape.radii(
            (240.0 - inset * 2.0).max(16.0),
            (112.0 - inset * 2.0).max(16.0),
            Direction::Ltr,
        );

        let outer_radius_text = match outer_shape {
            CornerShape::Full => "Full (50%)".to_owned(),
            CornerShape::Radii([r, _, _, _]) => format!("{r:.0} epx"),
        };
        let inner_radius_text = match nested_shape {
            CornerShape::Full => "Full (50%)".to_owned(),
            CornerShape::Radii([r, _, _, _]) => format!("{r:.0} epx"),
        };

        let nested_preview = StackPanel::vertical()
            .spacing(px(12.0))
            .w_full()
            .child(
                div()
                    .flex_row_dir(cx)
                    .flex_wrap()
                    .items_center()
                    .gap(px(20.0))
                    .child(
                        // Concentric visual box
                        div()
                            .w(px(240.0))
                            .h(px(112.0))
                            .p(px(inset))
                            .rounded_tl(px(o_tl))
                            .rounded_tr(px(o_tr))
                            .rounded_br(px(o_br))
                            .rounded_bl(px(o_bl))
                            .bg(card_bg)
                            .border_2()
                            .border_color(stroke)
                            .child(
                                div()
                                    .size_full()
                                    .rounded_tl(px(i_tl))
                                    .rounded_tr(px(i_tr))
                                    .rounded_br(px(i_br))
                                    .rounded_bl(px(i_bl))
                                    .bg(accent_bg)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        TextBlock::body_strong(format!("Inner: {inner_radius_text}"))
                                            .color_hsla(accent_fg),
                                    ),
                            ),
                    )
                    .child(
                        StackPanel::vertical()
                            .spacing(px(6.0))
                            .child(TextBlock::body_strong("Concentric corner math"))
                            .child(TextBlock::body(format!(
                                "Outer shape: {} ({outer_radius_text})",
                                self.outer_preset.label()
                            )))
                            .child(TextBlock::body(format!("Container inset: {inset:.0} epx")))
                            .child(TextBlock::body_strong(format!(
                                "outer.nested({inset:.0}) -> {inner_radius_text}"
                            )))
                            .child(
                                TextBlock::caption(
                                    "Formula: inner_radius = max(0, outer_radius - inset). Pill (Full) adapts automatically.",
                                )
                                .wrap(true),
                            ),
                    ),
            );

        let outer_presets = [
            OuterShapePreset::Control,
            OuterShapePreset::Overlay,
            OuterShapePreset::Custom12,
            OuterShapePreset::Custom16,
            OuterShapePreset::Pill,
        ];
        let mut preset_buttons = WrapPanel::new()
            .horizontal_spacing(px(6.0))
            .vertical_spacing(px(6.0));
        for preset in outer_presets {
            let this_entity = cx.entity().clone();
            let btn = ToggleButton::new(SharedString::from(format!("geom-outer-{}", preset.key())))
                .label(preset.label())
                .checked(self.outer_preset == preset)
                .accessibility_label(format!("Select outer shape {}", preset.label()))
                .accessibility_id(format!("gallery.design.geometry.outer.{}", preset.key()))
                .on_change(move |_, _, _, cx| {
                    this_entity.update(cx, |this, cx| {
                        this.outer_preset = preset;
                        cx.notify();
                    });
                });
            preset_buttons = preset_buttons.child(btn);
        }

        let nested_example = ControlExample::new(
            "design-geometry-nested",
            "Interactive CornerShape::nested(inset) concentric visualizer",
        )
        .description(
            "Nested surfaces maintain optical concentricity when inner corner radii shrink by the parent's inset padding.",
        )
        .doc_url(DesignTopic::Geometry.doc_url())
        .accessibility_id("gallery.design.geometry.nested")
        .source_code(format!(
            "use gpui_winui::{{CornerRadiusRole, CornerShape}};\n\n\
             let outer = CornerRadiusRole::Overlay.shape(); // 8 epx\n\
             let inner = outer.nested({inset:.1}); // {inner_radius_text}"
        ))
        .preview(nested_preview)
        .option(TextBlock::caption("Outer CornerShape:"))
        .option(preset_buttons)
        .option(
            Slider::new("design-geometry-inset-slider", &self.inset_slider)
                .header(format!("Inset padding: {inset:.0} epx"))
                .tick_frequency(4.0)
                .value_formatter(|v| SharedString::from(format!("{:.0} epx", v.round())))
                .accessibility_label("Nested corner inset in epx")
                .accessibility_id("gallery.design.geometry.inset.slider"),
        );

        // 3. RTL corner mirroring specimen.
        let dir = if self.rtl_direction {
            Direction::Rtl
        } else {
            Direction::Ltr
        };
        let logical = self.logical_shape.shape();
        let [tl, tr, br, bl] = logical.radii(260.0, 96.0, dir);
        let this_rtl = cx.entity().clone();

        let rtl_example = ControlExample::new(
            "design-geometry-rtl",
            "Logical CornerShape & RTL corner mirroring",
        )
        .description(
            "Logical corner shapes store [top_start, top_end, bottom_end, bottom_start] radii and mirror horizontally into physical [top_left, top_right, bottom_right, bottom_left] pixels under Direction::Rtl.",
        )
        .doc_url(DesignTopic::Geometry.doc_url())
        .accessibility_id("gallery.design.geometry.rtl")
        .source_code(format!(
            "use gpui_winui::{{CornerShape, Direction}};\n\n\
             let shape = {};\n\
             let physical = shape.radii(260.0, 96.0, Direction::{dir:?});\n\
             // [tl={tl:.0}, tr={tr:.0}, br={br:.0}, bl={bl:.0}]",
            self.logical_shape.code_expr()
        ))
        .related_controls(related_topics(&[
            DesignTopic::Spacing,
            DesignTopic::Elevation,
            DesignTopic::Accessibility,
        ]))
        .on_related_click(navigate_related(&self.page_ctx))
        .preview(
            div()
                .flex_row_dir(cx)
                .flex_wrap()
                .items_center()
                .gap(px(20.0))
                .child(
                    div()
                        .w(px(260.0))
                        .h(px(96.0))
                        .rounded_tl(px(tl))
                        .rounded_tr(px(tr))
                        .rounded_br(px(br))
                        .rounded_bl(px(bl))
                        .bg(control_bg)
                        .border_2()
                        .border_color(accent_bg)
                        .p(px(12.0))
                        .flex()
                        .flex_col()
                        .justify_between()
                        .child(
                            div()
                                .w_full()
                                .flex()
                                .flex_row()
                                .justify_between()
                                .child(TextBlock::caption(format!("TL: {tl:.0} epx")))
                                .child(TextBlock::caption(format!("TR: {tr:.0} epx"))),
                        )
                        .child(
                            div()
                                .w_full()
                                .flex()
                                .justify_center()
                                .child(TextBlock::body_strong(format!("Direction::{dir:?}"))),
                        )
                        .child(
                            div()
                                .w_full()
                                .flex()
                                .flex_row()
                                .justify_between()
                                .child(TextBlock::caption(format!("BL: {bl:.0} epx")))
                                .child(TextBlock::caption(format!("BR: {br:.0} epx"))),
                        ),
                )
                .child(
                    Surface::card_solid()
                        .padding(px(12.0))
                        .child(
                            StackPanel::vertical()
                                .spacing(px(4.0))
                                .child(TextBlock::body_strong(self.logical_shape.code_expr()))
                                .child(TextBlock::caption(format!(
                                    "Physical [TL, TR, BR, BL] = [{tl:.0}, {tr:.0}, {br:.0}, {bl:.0}]"
                                )))
                                .child(
                                    div()
                                        .mt(px(4.0))
                                        .pt(px(4.0))
                                        .border_t_1()
                                        .border_color(subtle_stroke)
                                        .child(TextBlock::caption(
                                            "Adjacent radii also scale proportionally whenever their sum exceeds an edge length.",
                                        ).wrap(true)),
                                ),
                        ),
                ),
        )
        .option(
            ToggleSwitch::new("design-geometry-rtl-toggle")
                .header("Layout Direction")
                .on_content("RTL (Mirrored)")
                .off_content("LTR (Default)")
                .checked(self.rtl_direction)
                .accessibility_label("Toggle RTL corner mirroring")
                .accessibility_id("gallery.design.geometry.rtl.toggle")
                .on_change(move |rtl, _, _, cx| {
                    this_rtl.update(cx, |this, cx| {
                        this.rtl_direction = rtl;
                        cx.notify();
                    });
                }),
        )
        .option(TextBlock::caption("Logical corner shape:"))
        .option(
            SelectorBar::new("design-geometry-logical-shape")
                .selected_key(self.logical_shape.key())
                .accessibility_label("Choose logical corner shape")
                .accessibility_id("gallery.design.geometry.logical")
                .item(
                    SelectorBarItem::new("start", "Start")
                        .accessibility_id("gallery.design.geometry.logical.start"),
                )
                .item(
                    SelectorBarItem::new("end", "End")
                        .accessibility_id("gallery.design.geometry.logical.end"),
                )
                .item(
                    SelectorBarItem::new("top", "Top")
                        .accessibility_id("gallery.design.geometry.logical.top"),
                )
                .item(
                    SelectorBarItem::new("bottom", "Bottom")
                        .accessibility_id("gallery.design.geometry.logical.bottom"),
                )
                .item(
                    SelectorBarItem::new("asymmetric", "Mixed")
                        .accessibility_id("gallery.design.geometry.logical.asymmetric"),
                )
                .on_select(cx.listener(|this, key: &SharedString, _, cx| {
                    this.logical_shape = match key.as_ref() {
                        "end" => LogicalEdgeShape::End,
                        "top" => LogicalEdgeShape::Top,
                        "bottom" => LogicalEdgeShape::Bottom,
                        "asymmetric" => LogicalEdgeShape::Asymmetric,
                        _ => LogicalEdgeShape::Start,
                    };
                    cx.notify();
                })),
        );

        StackPanel::vertical()
            .spacing(px(20.0))
            .w_full()
            .child(roles_example)
            .child(nested_example)
            .child(rtl_example)
    }
}
