//! Reusable WinUI-Gallery [`ControlExample`] showcase card built exclusively with `gpui-winui` controls.
//!
//! Each `ControlExample` presents:
//! - A title (`TypeRole::BodyStrong`) and optional description
//! - An interactive preview surface with an optional per-card Light/Dark [`ThemeScope`] toggle
//! - An optional right-side **Options** panel (`StackPanel`) separated by a vertical [`Divider`]
//! - A collapsible **Source code** [`gpui_winui::Expander`] rendering Rust `gpui-winui` code in
//!   [`mono_text_style`] with a **Copy** button backed by the GPUI clipboard
//! - Optional WinUI 3 official documentation link and related-control navigation chips

use std::{rc::Rc, time::Duration};

use gpui::{
    AccessibleAction, AnyElement, App, ClipboardItem, ElementId, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled, Task, Transformation, Window, div, px, radians,
};
use gpui_base::{Collapsible, LogicalStyledExt as _, TestSupportExt as _};
use gpui_winui::{
    Button, ColorRole, ColorScheme, CornerRadiusRole, Direction, Divider, EasingCurve,
    HyperlinkButton, Icon, IconName, MaterialSurface, MotionDuration, MotionSpec, StackPanel,
    TextBlock, ThemeMode, ThemeScope, ToolTip, TypeRole, WinUiTheme, WrapPanel,
    current_winui_theme,
    foundation::{animate_with_status, mono_text_style},
    resolve_color_role,
};

type RelatedClickHandler = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// A clickable related-control reference displayed at the bottom of a [`ControlExample`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RelatedControl {
    /// Target catalog/route identifier (e.g. `"toggle-button"`).
    pub id: SharedString,
    /// Visible chip label (e.g. `"ToggleButton"`).
    pub label: SharedString,
}

impl RelatedControl {
    /// Creates a new [`RelatedControl`] chip entry.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
        }
    }
}

#[derive(Default)]
struct ControlExampleState {
    preview_mode_override: Option<ThemeMode>,
    source_expanded: Option<bool>,
    copied_active: bool,
    copied_generation: u64,
    _copy_reset_task: Option<Task<()>>,
}

/// Authentic WinUI-Gallery interactive example card with preview surface, optional right-side
/// Options panel, per-example Light/Dark [`ThemeScope`] toggle, collapsible Rust source code
/// [`gpui_winui::Expander`] with clipboard Copy button, WinUI 3 doc link, and related control chips.
#[derive(IntoElement)]
pub struct ControlExample {
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    preview: Option<AnyElement>,
    options_title: SharedString,
    options_width: Pixels,
    options: Vec<AnyElement>,
    source_code: Option<SharedString>,
    source_initially_expanded: bool,
    show_theme_toggle: bool,
    doc_url: Option<SharedString>,
    doc_label: SharedString,
    related_controls: Vec<RelatedControl>,
    on_related_click: Option<RelatedClickHandler>,
    accessibility_id: Option<SharedString>,
}

impl ControlExample {
    /// Creates a new [`ControlExample`] with a stable `id` and header `title`.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            preview: None,
            options_title: SharedString::new_static("Options"),
            options_width: px(252.0),
            options: Vec::new(),
            source_code: None,
            source_initially_expanded: false,
            show_theme_toggle: true,
            doc_url: None,
            doc_label: SharedString::new_static("WinUI 3 Docs"),
            related_controls: Vec::new(),
            on_related_click: None,
            accessibility_id: None,
        }
    }

    /// Sets optional explanatory caption text beneath the example title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the interactive preview element displayed on the main example surface.
    pub fn preview(mut self, preview: impl IntoElement) -> Self {
        self.preview = Some(preview.into_any_element());
        self
    }

    /// Appends one interactive option control (e.g. `CheckBox`, `ToggleSwitch`, `ComboBox`)
    /// to the right-side **Options** panel.
    pub fn option(mut self, control: impl IntoElement) -> Self {
        self.options.push(control.into_any_element());
        self
    }

    /// Appends multiple controls to the right-side **Options** panel.
    pub fn options(mut self, controls: impl IntoIterator<Item = AnyElement>) -> Self {
        self.options.extend(controls);
        self
    }

    /// Overrides the Options panel heading (defaults to `"Options"`).
    pub fn options_title(mut self, title: impl Into<SharedString>) -> Self {
        self.options_title = title.into();
        self
    }

    /// Overrides the right-side Options panel width (defaults to `252 epx`).
    pub fn options_width(mut self, width: impl Into<Pixels>) -> Self {
        self.options_width = width.into();
        self
    }

    /// Attaches a Rust `gpui-winui` usage snippet shown inside the collapsible **Source code**
    /// [`gpui_winui::Expander`] with a clipboard Copy button.
    pub fn source_code(mut self, code: impl Into<SharedString>) -> Self {
        self.source_code = Some(code.into());
        self
    }

    /// Controls whether the **Source code** [`gpui_winui::Expander`] starts expanded (`false` by default).
    pub fn source_initially_expanded(mut self, expanded: bool) -> Self {
        self.source_initially_expanded = expanded;
        self
    }

    /// Enables or hides the per-example Light/Dark [`ThemeScope`] toggle button (`true` by default).
    pub fn theme_toggle(mut self, show: bool) -> Self {
        self.show_theme_toggle = show;
        self
    }

    /// Attaches an official WinUI 3 documentation link rendered in the example header.
    pub fn doc_url(mut self, url: impl Into<SharedString>) -> Self {
        self.doc_url = Some(url.into());
        self
    }

    /// Overrides the documentation link text (defaults to `"WinUI 3 Docs"`).
    pub fn doc_label(mut self, label: impl Into<SharedString>) -> Self {
        self.doc_label = label.into();
        self
    }

    /// Appends a related-control chip rendered beneath the example card.
    pub fn related_control(
        mut self,
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> Self {
        self.related_controls.push(RelatedControl::new(id, label));
        self
    }

    /// Appends multiple [`RelatedControl`] chips.
    pub fn related_controls(mut self, controls: impl IntoIterator<Item = RelatedControl>) -> Self {
        self.related_controls.extend(controls);
        self
    }

    /// Registers a callback invoked with the target control ID when a related-control chip is clicked.
    pub fn on_related_click(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_related_click = Some(Rc::new(handler));
        self
    }

    /// Sets a custom Windows UIA `AutomationId` prefix for this example card and its child controls.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

fn derived_theme_for_mode(base: &WinUiTheme, mode: ThemeMode) -> WinUiTheme {
    let mut next = base.clone();
    next.colors = ColorScheme::with_accent(mode, base.colors.accent());
    next
}

impl RenderOnce for ControlExample {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let current_theme = (*current_winui_theme(window, cx)).clone();
        let state = window.use_keyed_state(
            (self.id.clone(), "winui-control-example-state"),
            cx,
            |_, _| ControlExampleState::default(),
        );

        let preview_override = state.read(cx).preview_mode_override;
        let effective_preview_mode = preview_override.unwrap_or_else(|| current_theme.mode());
        let source_expanded = state
            .read(cx)
            .source_expanded
            .unwrap_or(self.source_initially_expanded);
        let copied_active = state.read(cx).copied_active;

        let a11y_prefix = self
            .accessibility_id
            .clone()
            .unwrap_or_else(|| SharedString::from(format!("gallery.example.{}", self.id)));
        let card_bg = resolve_color_role(ColorRole::CardBackgroundFillDefault, &current_theme);
        let card_stroke = resolve_color_role(ColorRole::CardStrokeDefault, &current_theme);
        let divider_color = resolve_color_role(ColorRole::DividerStrokeDefault, &current_theme);
        let code_bg = resolve_color_role(ColorRole::LayerFillAlt, &current_theme);
        let code_fg = resolve_color_role(ColorRole::TextFillPrimary, &current_theme);
        let source_header_bg =
            resolve_color_role(ColorRole::CardBackgroundFillSecondary, &current_theme);
        let source_hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, &current_theme);
        let source_active_bg = resolve_color_role(ColorRole::SubtleFillTertiary, &current_theme);
        let fg = resolve_color_role(ColorRole::TextFillPrimary, &current_theme);

        // Header row: title + optional description on start; doc link + ThemeScope toggle on end.
        let mut title_col = div().flex_1().min_w_0().flex().flex_col().gap(px(2.0));
        title_col = title_col.child(TextBlock::body_strong(self.title.clone()).wrap(true));
        if let Some(desc) = self.description {
            title_col = title_col.child(TextBlock::caption(desc).wrap(true));
        }

        let mut header_actions = div()
            .flex_row_dir(cx)
            .items_center()
            .gap(px(6.0))
            .flex_shrink_0();

        if let Some(doc_url) = self.doc_url {
            header_actions = header_actions.child(
                HyperlinkButton::new((self.id.clone(), "doc-link"), self.doc_label)
                    .href(doc_url)
                    .leading_icon(IconName::Book)
                    .trailing_icon(IconName::OpenInNew)
                    .accessibility_label(format!("Open {} documentation", self.title))
                    .accessibility_id(format!("{a11y_prefix}.doc-link"))
                    .open_with(|url, _, _, cx| {
                        cx.open_url(url);
                    }),
            );
        }

        if self.show_theme_toggle {
            let state_for_theme = state.clone();
            let surrounding_mode = current_theme.mode();
            let (icon, label, next_override) = match effective_preview_mode {
                ThemeMode::Dark | ThemeMode::HighContrast => {
                    let target = if surrounding_mode == ThemeMode::Light {
                        None
                    } else {
                        Some(ThemeMode::Light)
                    };
                    (IconName::LightTheme, "Light theme", target)
                }
                ThemeMode::Light => {
                    let target = if surrounding_mode == ThemeMode::Dark {
                        None
                    } else {
                        Some(ThemeMode::Dark)
                    };
                    (IconName::DarkTheme, "Dark theme", target)
                }
            };
            let theme_a11y_label = if self
                .title
                .trim_end()
                .to_ascii_lowercase()
                .ends_with("preview")
            {
                format!("Switch {} to {label}", self.title)
            } else {
                format!("Switch {} preview to {label}", self.title)
            };
            header_actions = header_actions.child(
                ToolTip::new(
                    (self.id.clone(), "theme-toggle-tooltip"),
                    Button::new((self.id.clone(), "theme-toggle"))
                        .subtle()
                        .leading_icon(icon)
                        .accessibility_label(theme_a11y_label)
                        .accessibility_id(format!("{a11y_prefix}.theme-toggle"))
                        .on_click(move |_, _, cx| {
                            state_for_theme.update(cx, |s, cx| {
                                s.preview_mode_override = next_override;
                                cx.notify();
                            });
                        }),
                )
                .text(format!("Switch preview to {label}")),
            );
        }

        let header = div()
            .w_full()
            .flex_row_dir(cx)
            .items_start()
            .justify_between()
            .gap(px(12.0))
            .child(title_col)
            .child(header_actions);

        // Main preview canvas (wrapped in ThemeScope when toggled locally).
        let has_options = !self.options.is_empty();
        let has_source = self.source_code.is_some();
        let is_rtl = current_theme.layout.direction == Direction::Rtl;
        let overlay_radius = MaterialSurface::corner_radius_pixels(CornerRadiusRole::Overlay);
        // Nested corner radius inside the 1 epx bordered Card (`OverlayCornerRadius` 8 epx - 1 epx = 7 epx).
        let inner_radius = px((f32::from(overlay_radius) - 1.0).max(0.0));

        let preview_inner = div()
            .id((self.id.clone(), "preview-surface"))
            .test_support()
            .w_full()
            .min_h(px(72.0))
            .p(px(20.0))
            .flex()
            .flex_col()
            .justify_center()
            .gap(px(12.0))
            .children(self.preview);

        let apply_preview_corners = |el: gpui::Div| {
            let el = el.overflow_hidden();
            match (has_options, has_source, is_rtl) {
                (false, false, _) => el.rounded(inner_radius),
                (false, true, _) => el.rounded_t(inner_radius),
                (true, false, false) => el.rounded_tl(inner_radius).rounded_bl(inner_radius),
                (true, false, true) => el.rounded_tr(inner_radius).rounded_br(inner_radius),
                (true, true, false) => el.rounded_tl(inner_radius),
                (true, true, true) => el.rounded_tr(inner_radius),
            }
        };

        let preview_pane: AnyElement = if let Some(override_mode) = preview_override {
            let scoped_theme = derived_theme_for_mode(&current_theme, override_mode);
            let scoped_bg = resolve_color_role(ColorRole::SolidBackgroundFillBase, &scoped_theme);
            let scoped_fg = resolve_color_role(ColorRole::TextFillPrimary, &scoped_theme);
            ThemeScope::new(
                apply_preview_corners(div().flex_1().min_w_0().bg(scoped_bg).text_color(scoped_fg))
                    .child(preview_inner),
            )
            .theme(scoped_theme)
            .into_any_element()
        } else {
            apply_preview_corners(div().flex_1().min_w_0())
                .child(preview_inner)
                .into_any_element()
        };

        // Optional right-side Options panel separated by a vertical Divider.
        let mut stage_row = div()
            .w_full()
            .flex_row_dir(cx)
            .items_stretch()
            .child(preview_pane);

        if has_options {
            let options_bg =
                resolve_color_role(ColorRole::CardBackgroundFillSecondary, &current_theme);
            let mut options_panel = div()
                .id((self.id.clone(), "options-panel"))
                .test_support()
                .w(self.options_width)
                .flex_shrink_0()
                .overflow_hidden()
                .bg(options_bg)
                .p(px(16.0));
            options_panel = match (has_source, is_rtl) {
                (false, false) => options_panel
                    .rounded_tr(inner_radius)
                    .rounded_br(inner_radius),
                (false, true) => options_panel
                    .rounded_tl(inner_radius)
                    .rounded_bl(inner_radius),
                (true, false) => options_panel.rounded_tr(inner_radius),
                (true, true) => options_panel.rounded_tl(inner_radius),
            };
            let options_panel = options_panel.child(
                StackPanel::vertical()
                    .spacing(px(10.0))
                    .child(TextBlock::body_strong(self.options_title))
                    .children(self.options),
            );
            stage_row = stage_row.child(Divider::vertical()).child(options_panel);
        }

        // Optional collapsible Rust source code drawer attached flush inside the unified card.
        let source_drawer = self.source_code.map(|code| {
            let state_expand_click = state.clone();
            let state_expand_a11y_click = state.clone();
            let state_expand_a11y_expand = state.clone();
            let state_expand_a11y_collapse = state.clone();
            let state_expand_key = state.clone();
            let state_copy = state.clone();
            let code_for_copy = code.clone();
            let source_focus_handle = window
                .use_keyed_state((self.id.clone(), "source-expander-focus"), cx, |_, cx| {
                    cx.focus_handle()
                })
                .read(cx)
                .clone();

            let reduced_motion = current_theme.motion.reduced_motion;
            let spec = MotionSpec::resolve(
                MotionDuration::Normal,
                EasingCurve::FastOutSlowIn,
                reduced_motion,
            );
            let progress = animate_with_status(
                (self.id.clone(), "source-expander-progress"),
                if source_expanded { 1.0 } else { 0.0 },
                spec,
                window,
                cx,
            );
            let is_open_or_animating = source_expanded || progress.is_running();
            let chevron_angle = std::f32::consts::PI * progress.value;

            let copy_btn = Button::new((self.id.clone(), "copy-source"))
                .subtle()
                .leading_icon(if copied_active {
                    IconName::Checkmark
                } else {
                    IconName::Copy
                })
                .label(if copied_active { "Copied" } else { "Copy" })
                .accessibility_label(format!("Copy {} Rust source code", self.title))
                .accessibility_id(format!("{a11y_prefix}.copy"))
                .on_click(move |_, window, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(code_for_copy.to_string()));
                    let state_for_reset = state_copy.clone();
                    let next_gen = state_copy.update(cx, |s, cx| {
                        s.copied_active = true;
                        s.copied_generation = s.copied_generation.wrapping_add(1);
                        let generation = s.copied_generation;
                        cx.notify();
                        generation
                    });
                    let task = window.spawn(cx, async move |cx| {
                        cx.background_executor().timer(Duration::from_secs(2)).await;
                        state_for_reset.update(cx, |s, cx| {
                            if s.copied_generation == next_gen && s.copied_active {
                                s.copied_active = false;
                                cx.notify();
                            }
                        });
                    });
                    state_copy.update(cx, |s, _| {
                        s._copy_reset_task = Some(task);
                    });
                });

            let source_header = div()
                .id((self.id.clone(), "source-expander"))
                .test_support()
                .track_focus(&source_focus_handle)
                .role(Role::Button)
                .aria_label(format!("Toggle {} source code", self.title))
                .aria_expanded(source_expanded)
                .accessibility_id(format!("{a11y_prefix}.source"))
                .w_full()
                .min_h(px(44.0))
                .px(px(16.0))
                .py(px(10.0))
                .border_t_1()
                .border_color(card_stroke)
                .bg(source_header_bg)
                .text_color(fg)
                .hover(move |s| s.bg(source_hover_bg))
                .active(move |s| s.bg(source_active_bg))
                .flex_row_dir(cx)
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .on_click(move |_, window, cx| {
                    state_expand_click.update(cx, |s, cx| {
                        s.source_expanded = Some(!source_expanded);
                        cx.notify();
                    });
                    window.refresh();
                })
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    state_expand_a11y_click.update(cx, |s, cx| {
                        s.source_expanded = Some(!source_expanded);
                        cx.notify();
                    });
                    window.refresh();
                })
                .on_a11y_action(AccessibleAction::Expand, move |_, window, cx| {
                    if !source_expanded {
                        state_expand_a11y_expand.update(cx, |s, cx| {
                            s.source_expanded = Some(true);
                            cx.notify();
                        });
                        window.refresh();
                    }
                })
                .on_a11y_action(AccessibleAction::Collapse, move |_, window, cx| {
                    if source_expanded {
                        state_expand_a11y_collapse.update(cx, |s, cx| {
                            s.source_expanded = Some(false);
                            cx.notify();
                        });
                        window.refresh();
                    }
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if !event.keystroke.modifiers.modified()
                        && matches!(event.keystroke.key.as_str(), "enter" | "space")
                    {
                        cx.stop_propagation();
                        state_expand_key.update(cx, |s, cx| {
                            s.source_expanded = Some(!source_expanded);
                            cx.notify();
                        });
                        window.refresh();
                    }
                })
                .child(
                    div()
                        .flex_row_dir(cx)
                        .items_center()
                        .gap(px(10.0))
                        .child(
                            Icon::new(IconName::Code)
                                .size(px(16.0))
                                .color_spec(ColorRole::TextFillSecondary),
                        )
                        .child(TextBlock::body("Source code")),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(24.0))
                        .child(
                            gpui::svg()
                                .data(IconName::ChevronDown.svg_bytes(false))
                                .size(px(12.0))
                                .text_color(fg)
                                .with_transformation(Transformation::rotate(radians(
                                    chevron_angle,
                                ))),
                        ),
                );

            let source_body = div()
                .w_full()
                .border_t_1()
                .border_color(divider_color)
                .bg(code_bg)
                .px(px(16.0))
                .py(px(12.0))
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .w_full()
                        .flex_row_dir(cx)
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .child(TextBlock::caption("Rust (gpui-winui)"))
                        .child(copy_btn),
                )
                .child(
                    div()
                        .id((self.id.clone(), "source-code-block"))
                        .test_support()
                        .w_full()
                        .py(px(4.0))
                        .child(
                            mono_text_style(div().w_full(), TypeRole::Caption, window, cx)
                                .text_color(code_fg)
                                .whitespace_normal()
                                .child(code),
                        ),
                );

            let mut collapsible = Collapsible::new()
                .open(source_expanded)
                .w_full()
                .flex()
                .flex_col()
                .overflow_hidden();
            if is_open_or_animating {
                collapsible =
                    collapsible.reveal((self.id.clone(), "source-expander-reveal"), progress.value);
            }
            collapsible.child(source_header).content(source_body)
        });

        // Unified WinUI 3 Gallery ControlExample card: stage + flush source drawer in one
        // `CardStrokeDefault`-bordered `OverlayCornerRadius` (8 epx) container.
        let unified_card = div()
            .w_full()
            .rounded(overlay_radius)
            .border_1()
            .border_color(card_stroke)
            .bg(card_bg)
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(stage_row)
            .children(source_drawer);

        // Optional related controls chips footer.
        let related_section = (!self.related_controls.is_empty()).then(|| {
            let on_related = self.on_related_click.clone();
            let chips = self.related_controls.into_iter().map(|rel| {
                let target_id = rel.id.clone();
                let cb = on_related.clone();
                let mut btn = Button::new((
                    self.id.clone(),
                    SharedString::from(format!("related-{}", rel.id)),
                ))
                .subtle()
                .leading_icon(IconName::Link)
                .label(rel.label.clone())
                .accessibility_label(format!("Open related control {}", rel.label))
                .accessibility_id(format!("{a11y_prefix}.related.{}", rel.id));
                if let Some(handler) = cb {
                    btn = btn.on_click(move |_, window, cx| {
                        handler(target_id.as_ref(), window, cx);
                    });
                }
                btn
            });
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(TextBlock::caption("Related controls"))
                .child(
                    WrapPanel::new()
                        .horizontal_spacing(px(8.0))
                        .vertical_spacing(px(6.0))
                        .children(chips),
                )
        });

        div()
            .id(self.id)
            .test_support()
            .accessibility_id(a11y_prefix)
            .w_full()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(header)
            .child(unified_card)
            .children(related_section)
    }
}
