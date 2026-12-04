//! Reusable WinUI-Gallery [`ControlExample`] showcase card built exclusively with `gpui-winui` controls.
//!
//! Each `ControlExample` presents:
//! - A title (`TypeRole::BodyStrong`) and optional description
//! - An interactive preview surface with an optional per-card Light/Dark [`ThemeScope`] toggle
//! - An optional right-side **Options** panel (`StackPanel`) separated by a vertical [`Divider`]
//! - A collapsible **Source code** [`Expander`] rendering Rust `gpui-winui` code in
//!   [`mono_text_style`] with a **Copy** button backed by the GPUI clipboard
//! - Optional WinUI 3 official documentation link and related-control navigation chips

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClipboardItem, ElementId, InteractiveElement, IntoElement, ParentElement,
    Pixels, RenderOnce, SharedString, StatefulInteractiveElement as _, Styled, Window, div, px,
};
use gpui_base::{LogicalStyledExt as _, TestSupportExt as _};
use gpui_winui::{
    Button, Card, ColorRole, ColorScheme, CornerRadiusRole, Direction, Divider, Expander,
    HyperlinkButton, Icon, IconName, MaterialSurface, StackPanel, Surface, TextBlock, ThemeMode,
    ThemeScope, TypeRole, WinUiTheme, WrapPanel, current_winui_theme, foundation::mono_text_style,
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
    copied_once: bool,
}

/// Authentic WinUI-Gallery interactive example card with preview surface, optional right-side
/// Options panel, per-example Light/Dark [`ThemeScope`] toggle, collapsible Rust source code
/// [`Expander`] with clipboard Copy button, WinUI 3 doc link, and related control chips.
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
    /// [`Expander`] with a clipboard Copy button.
    pub fn source_code(mut self, code: impl Into<SharedString>) -> Self {
        self.source_code = Some(code.into());
        self
    }

    /// Controls whether the **Source code** [`Expander`] starts expanded (`false` by default).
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
    next.colors = ColorScheme::baseline(mode);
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
        let copied_once = state.read(cx).copied_once;

        let a11y_prefix = self
            .accessibility_id
            .clone()
            .unwrap_or_else(|| SharedString::from(format!("gallery.example.{}", self.id)));
        let divider_color = resolve_color_role(ColorRole::DividerStrokeDefault, &current_theme);
        let code_bg = resolve_color_role(ColorRole::LayerFillAlt, &current_theme);
        let code_fg = resolve_color_role(ColorRole::TextFillPrimary, &current_theme);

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
                Button::new((self.id.clone(), "theme-toggle"))
                    .subtle()
                    .leading_icon(icon)
                    .label(label)
                    .accessibility_label(theme_a11y_label)
                    .accessibility_id(format!("{a11y_prefix}.theme-toggle"))
                    .on_click(move |_, _, cx| {
                        state_for_theme.update(cx, |s, cx| {
                            s.preview_mode_override = next_override;
                            cx.notify();
                        });
                    }),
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
        let is_rtl = current_theme.layout.direction == Direction::Rtl;
        // Nested corner radius inside the 1 epx bordered Card (`OverlayCornerRadius` 8 epx - 1 epx = 7 epx).
        let inner_radius = px((f32::from(MaterialSurface::corner_radius_pixels(
            CornerRadiusRole::Overlay,
        )) - 1.0)
            .max(0.0));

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
            if !has_options {
                el.rounded(inner_radius)
            } else if is_rtl {
                el.rounded_tr(inner_radius).rounded_br(inner_radius)
            } else {
                el.rounded_tl(inner_radius).rounded_bl(inner_radius)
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
            options_panel = if is_rtl {
                options_panel
                    .rounded_tl(inner_radius)
                    .rounded_bl(inner_radius)
            } else {
                options_panel
                    .rounded_tr(inner_radius)
                    .rounded_br(inner_radius)
            };
            let options_panel = options_panel.child(
                StackPanel::vertical()
                    .spacing(px(10.0))
                    .child(TextBlock::body_strong(self.options_title))
                    .children(self.options),
            );
            stage_row = stage_row.child(Divider::vertical()).child(options_panel);
        }

        let stage_card = Card::new()
            .padding(px(0.0))
            .w_full()
            .overflow_hidden()
            .child(stage_row);

        // Optional collapsible Rust source code Expander + Copy button.
        let source_section = self.source_code.map(|code| {
            let state_expand = state.clone();
            let state_copy = state.clone();
            let code_for_copy = code.clone();

            let copy_btn = Button::new((self.id.clone(), "copy-source"))
                .subtle()
                .leading_icon(if copied_once {
                    IconName::Checkmark
                } else {
                    IconName::Copy
                })
                .label(if copied_once { "Copied" } else { "Copy" })
                .accessibility_label(format!("Copy {} Rust source code", self.title))
                .accessibility_id(format!("{a11y_prefix}.copy"))
                .on_click(move |_, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(code_for_copy.to_string()));
                    state_copy.update(cx, |s, cx| {
                        s.copied_once = true;
                        cx.notify();
                    });
                });

            let code_surface = Surface::layer().padding(px(12.0)).child(
                div()
                    .w_full()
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
                            .child(
                                div()
                                    .flex_row_dir(cx)
                                    .items_center()
                                    .gap(px(6.0))
                                    .child(
                                        Icon::new(IconName::Code)
                                            .size(px(14.0))
                                            .color_spec(ColorRole::TextFillSecondary),
                                    )
                                    .child(TextBlock::caption("Rust (gpui-winui)")),
                            )
                            .child(copy_btn),
                    )
                    .child(
                        div()
                            .id((self.id.clone(), "source-code-block"))
                            .test_support()
                            .w_full()
                            .p(px(12.0))
                            .rounded(MaterialSurface::corner_radius_pixels(
                                CornerRadiusRole::Control,
                            ))
                            .bg(code_bg)
                            .border_1()
                            .border_color(divider_color)
                            .child(
                                mono_text_style(div().w_full(), TypeRole::Caption, window, cx)
                                    .text_color(code_fg)
                                    .whitespace_normal()
                                    .child(code),
                            ),
                    ),
            );

            Expander::new((self.id.clone(), "source-expander"))
                .icon(IconName::Code)
                .title("Source code")
                .subtitle("Rust usage snippet for gpui-winui")
                .expanded(source_expanded)
                .accessibility_label(format!("Toggle {} source code", self.title))
                .accessibility_id(format!("{a11y_prefix}.source"))
                .on_change(move |next, _, cx| {
                    state_expand.update(cx, |s, cx| {
                        s.source_expanded = Some(next);
                        cx.notify();
                    });
                })
                .content(code_surface)
        });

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
            .child(stage_card)
            .children(source_section)
            .children(related_section)
    }
}
