//! Interactive **Accessibility** Design Guidance page covering two-layer keyboard [`FocusVisual`],
//! all 4 Windows 11 High Contrast themes (`Aquatic`, `Desert`, `Dusk`, `NightSky`) via
//! [`ThemeScope`], live `TextScale` + `ReduceMotion` + `RTL` demos, and UIA / AccessKit contracts.

use gpui::{
    AnyView, App, AppContext as _, Context, Corners, Entity, IntoElement, ParentElement as _,
    Render, RenderOnce, SharedString, Styled, Subscription, Window, canvas, div, px,
};
use gpui_base::LogicalStyledExt as _;
use gpui_winui::{
    Button, CheckBox, CheckboxState, ColorRole, ColorScheme, CornerRadiusRole, Direction, Divider,
    FocusVisual, HighContrastPalette, HyperlinkButton, IconName, MaterialSurface,
    ReduceMotionPreference, Slider, SliderEvent, SliderState, StackPanel, Surface, TextBlock,
    TextBox, TextBoxState, ThemeMode, ThemeScope, ToggleSwitch, WinUiTheme, WrapPanel,
    argb_to_hsla, current_winui_theme, resolve_color_role, theme::HighContrastRole,
};

use crate::{
    catalog::DesignTopic,
    control_example::ControlExample,
    pages::{
        PageContext,
        design::{
            control_radius, format_argb_hex, navigate_related, overlay_radius, related_topics,
        },
    },
};

/// Constructs the interactive **Accessibility** Design Guidance page view.
pub fn build_page(page_ctx: PageContext, window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| AccessibilityGuidancePage::new(page_ctx, window, cx))
        .into()
}

/// Paints WinUI 3's signature two-layer keyboard focus visual (`FocusStrokeOuter` 2 epx +
/// `FocusStrokeInner` 1 epx at 2 epx outward offset) around a sample control inside `ThemeScope`.
#[derive(IntoElement)]
struct FocusRingSpecimen {
    title: SharedString,
}

impl RenderOnce for FocusRingSpecimen {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let focus_visual = FocusVisual::from_theme(&theme);
        let canvas_bg = resolve_color_role(ColorRole::SolidBackgroundFillBase, &theme);
        let card_border = resolve_color_role(ColorRole::CardStrokeDefault, &theme);
        let btn_bg = resolve_color_role(ColorRole::AccentFillDefault, &theme);
        let btn_fg = resolve_color_role(ColorRole::TextOnAccentFillPrimary, &theme);
        let radius = MaterialSurface::corner_radius_pixels(CornerRadiusRole::Control);
        let corners = Corners::all(radius);

        div()
            .w(px(210.0))
            .p(px(14.0))
            .rounded(overlay_radius())
            .bg(canvas_bg)
            .border_1()
            .border_color(card_border)
            .flex()
            .flex_col()
            .items_center()
            .gap(px(10.0))
            .child(TextBlock::caption(self.title))
            .child(
                div().p(px(6.0)).child(
                    div()
                        .relative()
                        .px(px(18.0))
                        .py(px(8.0))
                        .rounded(radius)
                        .bg(btn_bg)
                        .child(TextBlock::body_strong("Keyboard Focused").color_hsla(btn_fg))
                        .child(
                            canvas(
                                |bounds, _, _| bounds,
                                move |bounds, _, window, _| {
                                    focus_visual.paint(bounds, corners, window);
                                },
                            )
                            .absolute()
                            .inset_0()
                            .size_full(),
                        ),
                ),
            )
            .child(TextBlock::caption(format!(
                "Outer {} · Inner {}",
                format_argb_hex(theme.color(ColorRole::FocusStrokeOuter)),
                format_argb_hex(theme.color(ColorRole::FocusStrokeInner)),
            )))
    }
}

struct AccessibilityGuidancePage {
    page_ctx: PageContext,
    focus_input: Entity<TextBoxState>,
    focus_checked: bool,
    focus_toggled: bool,
    scale_slider: Entity<SliderState>,
    demo_rtl: bool,
    demo_reduced_motion: bool,
    _subscriptions: Vec<Subscription>,
}

impl AccessibilityGuidancePage {
    fn new(page_ctx: PageContext, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_input = cx
            .new(|cx| TextBoxState::new(window, cx).placeholder("Press Tab to focus controls..."));
        let scale_slider = cx.new(|_| {
            SliderState::new()
                .min(1.0)
                .max(2.0)
                .step(0.1)
                .default_value(1.25)
        });
        let sub = cx.subscribe(&scale_slider, |_, _, _: &SliderEvent, cx| cx.notify());
        Self {
            page_ctx,
            focus_input,
            focus_checked: true,
            focus_toggled: true,
            scale_slider,
            demo_rtl: false,
            demo_reduced_motion: true,
            _subscriptions: vec![sub],
        }
    }

    fn render_hc_theme_card(
        name: &'static str,
        slug: &'static str,
        palette: HighContrastPalette,
        cx: &App,
    ) -> impl IntoElement {
        let scheme = ColorScheme::high_contrast_with_palette(palette);
        let hc_theme = WinUiTheme::high_contrast().colors(scheme);
        let win_bg = argb_to_hsla(palette.color(HighContrastRole::Window));
        let border = argb_to_hsla(palette.color(HighContrastRole::WindowText));

        let roles = [
            ("Win", HighContrastRole::Window),
            ("Text", HighContrastRole::WindowText),
            ("Hi", HighContrastRole::Highlight),
            ("HiTxt", HighContrastRole::HighlightText),
            ("Btn", HighContrastRole::ButtonFace),
            ("BtnTxt", HighContrastRole::ButtonText),
            ("Gray", HighContrastRole::GrayText),
            ("Link", HighContrastRole::Hotlight),
        ];

        let swatches = roles.into_iter().map(|(label, role)| {
            let argb = palette.color(role);
            div()
                .flex_row_dir(cx)
                .items_center()
                .gap(px(4.0))
                .child(
                    div()
                        .size(px(12.0))
                        .rounded(control_radius())
                        .bg(argb_to_hsla(argb))
                        .border_1()
                        .border_color(border),
                )
                .child(TextBlock::caption(label))
        });

        ThemeScope::new(
            div()
                .w(px(236.0))
                .p(px(14.0))
                .rounded(overlay_radius())
                .bg(win_bg)
                .border_1()
                .border_color(border)
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(TextBlock::body_strong(format!("High Contrast: {name}")))
                .child(
                    WrapPanel::new()
                        .horizontal_spacing(px(6.0))
                        .vertical_spacing(px(6.0))
                        .child(
                            Button::new(SharedString::from(format!("a11y-hc-{slug}-accent")))
                                .accent()
                                .label("Accent")
                                .accessibility_id(format!("gallery.design.a11y.hc.{slug}.accent")),
                        )
                        .child(
                            Button::new(SharedString::from(format!("a11y-hc-{slug}-std")))
                                .label("Button")
                                .accessibility_id(format!("gallery.design.a11y.hc.{slug}.std")),
                        ),
                )
                .child(
                    CheckBox::new(SharedString::from(format!("a11y-hc-{slug}-check")))
                        .label("Checked option")
                        .state(CheckboxState::Checked)
                        .accessibility_id(format!("gallery.design.a11y.hc.{slug}.check")),
                )
                .child(
                    ToggleSwitch::new(SharedString::from(format!("a11y-hc-{slug}-switch")))
                        .checked(true)
                        .on_content("On")
                        .off_content("Off")
                        .accessibility_label(format!("{name} ToggleSwitch"))
                        .accessibility_id(format!("gallery.design.a11y.hc.{slug}.switch")),
                )
                .child(
                    HyperlinkButton::new(
                        SharedString::from(format!("a11y-hc-{slug}-link")),
                        "Hotlight link",
                    )
                    .accessibility_id(format!("gallery.design.a11y.hc.{slug}.link")),
                )
                .child(TextBlock::caption("Disabled text").color(ColorRole::TextFillDisabled))
                .child(Divider::horizontal())
                .child(
                    WrapPanel::new()
                        .horizontal_spacing(px(8.0))
                        .vertical_spacing(px(4.0))
                        .children(swatches),
                ),
        )
        .theme(hc_theme)
    }
}

impl Render for AccessibilityGuidancePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let accent = self.page_ctx.app_state.read(cx).accent;

        // 1. Interactive FocusVisual demo (FocusStrokeOuter 2 epx + FocusStrokeInner 1 epx).
        let this_check = cx.entity().clone();
        let this_toggle = cx.entity().clone();
        let focus_example = ControlExample::new(
            "design-a11y-focus-visual",
            "Two-layer keyboard FocusVisual (FocusStrokeOuter + FocusStrokeInner)",
        )
        .description(
            "WinUI 3 displays a high-contrast 2 epx outer + 1 epx inner ring at a 2 epx outward offset exclusively on keyboard focus (Tab / Arrow keys), never on pointer clicks.",
        )
        .doc_url(DesignTopic::Accessibility.doc_url())
        .theme_toggle(false)
        .accessibility_id("gallery.design.a11y.focus")
        .source_code(
            "use gpui_winui::{FocusVisual, current_winui_theme};\n\n\
             let focus = FocusVisual::from_theme(&current_winui_theme(window, cx));\n\
             focus.paint(bounds, corners, window);",
        )
        .preview(
            StackPanel::vertical()
                .spacing(px(14.0))
                .w_full()
                .child(
                    WrapPanel::new()
                        .horizontal_spacing(px(12.0))
                        .vertical_spacing(px(12.0))
                        .child(
                            ThemeScope::new(FocusRingSpecimen {
                                title: SharedString::new_static("Light"),
                            })
                            .theme(WinUiTheme::with_accent(ThemeMode::Light, accent)),
                        )
                        .child(
                            ThemeScope::new(FocusRingSpecimen {
                                title: SharedString::new_static("Dark"),
                            })
                            .theme(WinUiTheme::with_accent(ThemeMode::Dark, accent)),
                        )
                        .child(
                            ThemeScope::new(FocusRingSpecimen {
                                title: SharedString::new_static("High Contrast"),
                            })
                            .theme(WinUiTheme::high_contrast()),
                        ),
                )
                .child(Divider::horizontal())
                .child(TextBlock::caption(
                    "Interactive Tab-stop playground (press Tab / Shift+Tab to observe live keyboard-only focus rings):",
                ))
                .child(
                    WrapPanel::new()
                        .horizontal_spacing(px(10.0))
                        .vertical_spacing(px(10.0))
                        .child(
                            Button::new("a11y-tab-btn-1")
                                .accent()
                                .label("First Tab Stop")
                                .accessibility_id("gallery.design.a11y.tab.btn1"),
                        )
                        .child(
                            Button::new("a11y-tab-btn-2")
                                .label("Second Tab Stop")
                                .accessibility_id("gallery.design.a11y.tab.btn2"),
                        )
                        .child(
                            CheckBox::new("a11y-tab-check")
                                .label("Space toggles CheckBox")
                                .state(if self.focus_checked {
                                    CheckboxState::Checked
                                } else {
                                    CheckboxState::Unchecked
                                })
                                .accessibility_id("gallery.design.a11y.tab.check")
                                .on_change(move |next, _, _, cx| {
                                    this_check.update(cx, |this, cx| {
                                        this.focus_checked = next == CheckboxState::Checked;
                                        cx.notify();
                                    });
                                }),
                        )
                        .child(
                            ToggleSwitch::new("a11y-tab-switch")
                                .checked(self.focus_toggled)
                                .accessibility_label("Keyboard focus ToggleSwitch")
                                .accessibility_id("gallery.design.a11y.tab.switch")
                                .on_change(move |next, _, _, cx| {
                                    this_toggle.update(cx, |this, cx| {
                                        this.focus_toggled = next;
                                        cx.notify();
                                    });
                                }),
                        )
                        .child(
                            div().w(px(240.0)).child(
                                TextBox::new("a11y-tab-input", &self.focus_input)
                                    .accessibility_label("Keyboard focus TextBox")
                                    .accessibility_id("gallery.design.a11y.tab.input"),
                            ),
                        ),
                ),
        );

        // 2. High Contrast 4-theme side-by-side preview via ThemeScope.
        let hc_example = ControlExample::new(
            "design-a11y-high-contrast",
            "Windows 11 High Contrast themes (4 presets via ThemeScope)",
        )
        .description(
            "Aquatic, Desert, Dusk, and Night Sky map every semantic ColorRole strictly onto opaque SystemColor pairs (Window, WindowText, Highlight, HighlightText, ButtonFace, ButtonText, GrayText, Hotlight).",
        )
        .doc_url(DesignTopic::Accessibility.doc_url())
        .theme_toggle(false)
        .accessibility_id("gallery.design.a11y.hc")
        .source_code(
            "use gpui_winui::{ColorScheme, HighContrastPalette, ThemeScope, WinUiTheme};\n\n\
             let desert = WinUiTheme::high_contrast()\n\
                 .colors(ColorScheme::high_contrast_with_palette(HighContrastPalette::DESERT));\n\
             ThemeScope::new(content).theme(desert)",
        )
        .preview(
            WrapPanel::new()
                .horizontal_spacing(px(12.0))
                .vertical_spacing(px(12.0))
                .child(Self::render_hc_theme_card(
                    "Aquatic",
                    "aquatic",
                    HighContrastPalette::AQUATIC,
                    cx,
                ))
                .child(Self::render_hc_theme_card(
                    "Desert",
                    "desert",
                    HighContrastPalette::DESERT,
                    cx,
                ))
                .child(Self::render_hc_theme_card(
                    "Dusk",
                    "dusk",
                    HighContrastPalette::DUSK,
                    cx,
                ))
                .child(Self::render_hc_theme_card(
                    "Night Sky",
                    "night-sky",
                    HighContrastPalette::NIGHT_SKY,
                    cx,
                )),
        );

        // 3. Combined TextScale + ReduceMotion + RTL live ThemeScope demo.
        let demo_scale = self.scale_slider.read(cx).value().end().clamp(1.0, 2.0);
        let demo_pct = (demo_scale * 100.0).round() as u32;
        let demo_dir = if self.demo_rtl {
            Direction::Rtl
        } else {
            Direction::Ltr
        };
        let scoped_a11y_theme = theme
            .clone()
            .text_scale(demo_scale)
            .direction(demo_dir)
            .reduced_motion(self.demo_reduced_motion);

        let this_rtl = cx.entity().clone();
        let this_rm = cx.entity().clone();
        let app_state_apply = self.page_ctx.app_state.clone();
        let apply_reduced = self.demo_reduced_motion;

        let prefs_example = ControlExample::new(
            "design-a11y-preferences",
            "TextScale, ReduceMotion & RTL bidirectionality preview",
        )
        .theme_toggle(true)
        .description(
            "Test Windows Ease of Access preferences locally inside a ThemeScope before applying them across the application.",
        )
        .doc_url(DesignTopic::Accessibility.doc_url())
        .accessibility_id("gallery.design.a11y.prefs")
        .source_code(format!(
            "use gpui_winui::{{Direction, ThemeScope, WinUiTheme}};\n\n\
             let accessible = WinUiTheme::dark()\n\
                 .text_scale({demo_scale:.2})\n\
                 .direction(Direction::{demo_dir:?})\n\
                 .reduced_motion({});\n\
             ThemeScope::new(content).theme(accessible)",
            self.demo_reduced_motion
        ))
        .preview(
            ThemeScope::new(
                Surface::card_solid().padding(px(16.0)).child(
                    StackPanel::vertical()
                        .spacing(px(8.0))
                        .w_full()
                        .child(TextBlock::subtitle("Accessible UI Preview"))
                        .child(
                            TextBlock::body(
                                "Directional icons, logical padding, text sizing, and animation settling adapt automatically from WinUiTheme.",
                            )
                            .wrap(true),
                        )
                        .child(
                            WrapPanel::new()
                                .horizontal_spacing(px(8.0))
                                .vertical_spacing(px(8.0))
                                .child(
                                    Button::new("a11y-prefs-back")
                                        .leading_icon(IconName::Back)
                                        .label("Back")
                                        .accessibility_id("gallery.design.a11y.prefs.back"),
                                )
                                .child(
                                    Button::new("a11y-prefs-send")
                                        .accent()
                                        .trailing_icon(IconName::Send)
                                        .label("Send")
                                        .accessibility_id("gallery.design.a11y.prefs.send"),
                                ),
                        )
                        .child(TextBlock::caption(format!(
                            "Active scope: TextScale {demo_pct}% · Direction::{demo_dir:?} · reduced_motion: {}",
                            self.demo_reduced_motion
                        ))),
                ),
            )
            .theme(scoped_a11y_theme),
        )
        .option(
            Slider::new("design-a11y-scale-slider", &self.scale_slider)
                .header(format!("TextScale: {demo_pct}%"))
                .tick_frequency(0.25)
                .value_formatter(|v| SharedString::from(format!("{}%", (v * 100.0).round() as u32)))
                .accessibility_label("Accessibility demo TextScale")
                .accessibility_id("gallery.design.a11y.scale.slider"),
        )
        .option(
            ToggleSwitch::new("design-a11y-rtl")
                .header("RTL Direction")
                .checked(self.demo_rtl)
                .on_content("RTL")
                .off_content("LTR")
                .accessibility_label("Toggle Accessibility demo RTL")
                .accessibility_id("gallery.design.a11y.rtl")
                .on_change(move |rtl, _, _, cx| {
                    this_rtl.update(cx, |this, cx| {
                        this.demo_rtl = rtl;
                        cx.notify();
                    });
                }),
        )
        .option(
            ToggleSwitch::new("design-a11y-reduced-motion")
                .header("ReduceMotion")
                .checked(self.demo_reduced_motion)
                .on_content("Reduced")
                .off_content("Full")
                .accessibility_label("Toggle Accessibility demo ReduceMotion")
                .accessibility_id("gallery.design.a11y.reduced-motion")
                .on_change(move |rm, _, _, cx| {
                    this_rm.update(cx, |this, cx| {
                        this.demo_reduced_motion = rm;
                        cx.notify();
                    });
                }),
        )
        .option(
            Button::new("design-a11y-apply")
                .accent()
                .label("Apply to Gallery")
                .accessibility_id("gallery.design.a11y.apply")
                .on_click(move |_, _, cx| {
                    app_state_apply.update(cx, |s, cx| {
                        s.set_text_scale(demo_scale);
                        s.set_direction(demo_dir);
                        s.set_reduce_motion(if apply_reduced {
                            ReduceMotionPreference::Reduce
                        } else {
                            ReduceMotionPreference::Allow
                        });
                        s.apply(cx);
                        cx.notify();
                    });
                }),
        );

        // 4. UIA / AccessKit Keyboard & Role Contract Summary.
        let contracts = [
            (
                "Button / ToggleButton / HyperlinkButton",
                "Role::Button / Role::Link",
                "Enter or Space activates; Tab / Shift+Tab moves focus; Toggled state exposed on ToggleButton.",
            ),
            (
                "CheckBox / RadioButtons / ToggleSwitch",
                "Role::CheckBox / Role::RadioButton / Role::Switch",
                "Space toggles CheckBox & Switch; Arrow keys rove within RadioButtons; Tri-state Mixed reported.",
            ),
            (
                "Slider / NumberBox",
                "Role::Slider / Role::SpinButton",
                "Arrow keys step, PageUp/PageDown large step, Home/End min/max, Escape cancels drag.",
            ),
            (
                "NavigationView / SelectorBar / TabView / Pivot",
                "Role::Navigation / Role::TabList / Role::Tab",
                "Roving Left/Right or Up/Down arrows + Home/End; selected tab & aria_selected synced.",
            ),
            (
                "ContentDialog / Flyout / MenuFlyout / TeachingTip",
                "Role::Dialog / Role::Menu / Role::MenuItem",
                "Focus traps inside modal dialogs, Escape dismisses and restores focus to the trigger control.",
            ),
            (
                "InfoBar / ProgressBar / ProgressRing",
                "Role::Status / Role::Alert / Role::ProgressIndicator",
                "Informational/Success map to Status; Warning/Error escalate to Alert for screen readers.",
            ),
            (
                "Windows UIA AutomationId",
                ".accessibility_id(\"gallery.<area>.<control>\")",
                "Every interactive control carries a stable AccessKit author_id mapped to UIA AutomationId.",
            ),
        ];

        let mut contract_rows = StackPanel::vertical().spacing(px(8.0)).w_full();
        for (controls, role, keys) in contracts {
            contract_rows = contract_rows.child(
                Surface::card_solid().padding(px(10.0)).child(
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .flex_row_dir(cx)
                                .flex_wrap()
                                .items_center()
                                .justify_between()
                                .gap(px(8.0))
                                .child(TextBlock::body_strong(controls))
                                .child(
                                    TextBlock::caption(role)
                                        .color(ColorRole::AccentTextFillPrimary),
                                ),
                        )
                        .child(TextBlock::caption(keys).wrap(true)),
                ),
            );
        }

        let contract_example = ControlExample::new(
            "design-a11y-uia-contract",
            "Windows UIA / AccessKit roles & keyboard contract",
        )
        .description(
            "Every gpui-winui control exposes semantic AccessKit roles, names, disabled/selected/toggled states, and stable UIA AutomationIds.",
        )
        .doc_url(DesignTopic::Accessibility.doc_url())
        .theme_toggle(false)
        .accessibility_id("gallery.design.a11y.contract")
        .source_code(
            "use gpui_winui::{Button, IconName};\n\n\
             Button::new(\"save-btn\")\n\
                 .accent()\n\
                 .leading_icon(IconName::Save)\n\
                 .label(\"Save\")\n\
                 .accessibility_label(\"Save document\")\n\
                 .accessibility_id(\"app.editor.save\")",
        )
        .related_controls(related_topics(&[
            DesignTopic::Color,
            DesignTopic::Typography,
            DesignTopic::Motion,
        ]))
        .on_related_click(navigate_related(&self.page_ctx))
        .preview(contract_rows);

        StackPanel::vertical()
            .spacing(px(20.0))
            .w_full()
            .child(focus_example)
            .child(hc_example)
            .child(prefs_example)
            .child(contract_example)
    }
}
