//! `ControlExample`: the frame around every sample.
//!
//! Port of WinUI-Gallery v3.0.4 `Controls/ControlExample.xaml`: a heading, then a
//! card with the example, an optional output column, an optional options column,
//! and a "Source code" expander. The expander is drawn from the WinUI `Expander`
//! resources until the `Expander` control port is used here.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, Font, Hsla, InteractiveElement as _, IntoElement, ParentElement,
    Pixels, RenderOnce, SharedString, StatefulInteractiveElement, Styled, TextAlign, TextRun,
    Window, WindowAppearance, div, point, prelude::FluentBuilder as _, px,
};
use gpui_base::TestSupportExt as _;
use gpui_winui::{
    InfoBar, InfoBarSeverity, RequestedTheme, ScrollBarVisibility, ScrollViewHandle, ScrollViewer,
    ThemeScope, active_theme,
    common::{
        pointer::{keyboard_focused, retained_focus},
        presenter::{chrome_layer, chrome_layer_with_focus},
    },
    icons::glyphs,
    paint::{BackgroundSizing, Chrome, hsla},
    requested_theme,
    text::{TextSpec, TypeRamp},
    theme::{Brush, CornerRadius, ThemeVariant, Thickness, keys},
};

use crate::{
    catalog::SampleDefinition,
    copy_button::CopyButton,
    highlight::{HighlightedSource, Line},
    resources,
};

/// `MinWindowWidth` of `IntermediateLayout`: narrower windows show the options below
/// the example.
const OPTIONS_BESIDE_MIN_WIDTH: f32 = 740.0;

/// A sample with its heading, options, output, and source.
#[derive(IntoElement)]
pub struct ControlExample {
    id: ElementId,
    header: SharedString,
    example: Option<AnyElement>,
    output: Option<AnyElement>,
    options: Option<AnyElement>,
    source: Option<SharedString>,
    stretch: bool,
    experimental: bool,
    wide_options: bool,
}

impl ControlExample {
    /// An example whose heading and Rust source come from a WinUI-Gallery sample
    /// definition.
    pub fn new(id: impl Into<ElementId>, definition: SampleDefinition) -> Self {
        Self {
            id: id.into(),
            header: definition.header.into(),
            example: None,
            output: None,
            options: None,
            source: Some(definition.source)
                .filter(|source| !source.is_empty())
                .map(SharedString::new_static),
            stretch: false,
            experimental: false,
            wide_options: false,
        }
    }

    /// The example content (`ControlExample.Example`).
    pub fn example(mut self, example: impl IntoElement) -> Self {
        self.example = Some(example.into_any_element());
        self
    }

    /// The output content (`ControlExample.Output`).
    pub fn output(mut self, output: impl IntoElement) -> Self {
        self.output = Some(output.into_any_element());
        self
    }

    /// The options content (`ControlExample.Options`).
    pub fn options(mut self, options: impl IntoElement) -> Self {
        self.options = Some(options.into_any_element());
        self
    }

    /// `HorizontalContentAlignment="Stretch"`: the example fills the width.
    pub fn stretch(mut self) -> Self {
        self.stretch = true;
        self
    }

    /// Options that cannot shrink to the column's `MaxWidth="320"`. XAML's Grid
    /// measures the column at 320 and then gives it the content's desired width,
    /// so options of a fixed width wider than 320 keep their width.
    pub fn wide_options(mut self) -> Self {
        self.wide_options = true;
        self
    }

    /// `IsExperimental="True"`: the "EXPERIMENTAL" badge, the warning border, and
    /// the "Experimental API" InfoBar above the source.
    pub fn experimental(mut self) -> Self {
        self.experimental = true;
        self
    }

    /// The Rust source shown under "Source code", instead of the calling file.
    pub fn source(mut self, source: impl Into<SharedString>) -> Self {
        self.source = Some(source.into());
        self
    }
}

/// A horizontal `StackPanel` as the example: it fills the example's height, so
/// children with `VerticalAlignment="Center"` (most controls) center in it.
pub fn horizontal_stack() -> gpui::Div {
    div().flex_1().flex().flex_row().items_center()
}

/// `SampleCodePresenter`: the highlighted source, which scrolls horizontally, under a
/// [`CopyButton`].
#[derive(IntoElement)]
struct SampleCodePresenter {
    id: ElementId,
    source: SharedString,
}

/// Kept while the presenter is shown, so the source is only highlighted when it opens or
/// changes.
struct SampleCode {
    source: SharedString,
    highlighted: Rc<HighlightedSource>,
    scroll: ScrollViewHandle,
}

impl RenderOnce for SampleCodePresenter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| SampleCode {
            source: self.source.clone(),
            highlighted: Rc::new(HighlightedSource::new(&self.source)),
            scroll: ScrollViewHandle::new(),
        });
        if state.read(cx).source != self.source {
            state.update(cx, |state, _| {
                state.highlighted = Rc::new(HighlightedSource::new(&self.source));
                state.source = self.source.clone();
            });
        }
        let highlighted = state.read(cx).highlighted.clone();
        let scroll = state.read(cx).scroll.clone();

        // FontFamily="Consolas, Cascadia Code" at the default FontSize.
        let body = TextSpec::ramp(&theme, TypeRamp::Body);
        let spec = TextSpec::new("Consolas, Cascadia Code", f32::from(body.size), 400.0);
        let line_height = spec.line_height(window);
        let width = spec.measure(&highlighted.lines[highlighted.widest].text, window);
        let height = line_height * highlighted.lines.len() as f32;
        let text = highlighted.text.clone();

        let font = spec.font();
        let foreground = hsla(theme.color(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH));
        let variant = theme.variant();
        // Whole files are shown here, so only the lines in view are shaped and painted.
        let code = gpui::canvas(
            move |bounds, window, _| {
                let view = window.content_mask().bounds;
                let row = |y: Pixels| ((y - bounds.top()) / line_height).max(0.0);
                let end = (row(view.bottom()).ceil() as usize).min(highlighted.lines.len());
                let start = (row(view.top()).floor() as usize).min(end);
                highlighted.lines[start..end]
                    .iter()
                    .zip(start..)
                    .map(|(line, index)| {
                        let runs = text_runs(line, &font, foreground, variant);
                        let top = bounds.top() + line_height * index as f32;
                        let shaped = window.text_system().shape_line(
                            line.text.clone(),
                            spec.size,
                            &runs,
                            None,
                        );
                        (point(bounds.left(), top), shaped)
                    })
                    .collect::<Vec<_>>()
            },
            move |_, lines, window, cx| {
                for (origin, line) in lines {
                    // Fails only when a glyph cannot be rasterized.
                    let _ = line.paint(origin, line_height, TextAlign::Left, None, window, cx);
                }
            },
        )
        .flex_none()
        .w(width)
        .h(height);

        div()
            .relative()
            .child(
                ScrollViewer::new((self.id.clone(), "scroll"))
                    .track_scroll(&scroll)
                    .horizontal_scroll_bar_visibility(ScrollBarVisibility::Auto)
                    // The height fits the content. With both axes scrollable, a vertical
                    // wheel scrolls the page instead of the code sideways.
                    .vertical_scroll_bar_visibility(ScrollBarVisibility::Hidden)
                    .w_full()
                    .child(
                        // Padding="16,0,16,16", MinHeight="30".
                        div().px(px(16.0)).pb(px(16.0)).min_h(px(30.0)).child(code),
                    ),
            )
            .child(
                // CopyButtonBorder: Margin="0,0,8,0" at the top right.
                div()
                    .absolute()
                    .top_0()
                    .right(px(8.0))
                    .rounded(px(theme
                        .corner_radius(keys::CONTROL_CORNER_RADIUS)
                        .top_left))
                    .bg(hsla(
                        theme.color(keys::CONTROL_ON_IMAGE_FILL_COLOR_DEFAULT_BRUSH),
                    ))
                    .child(
                        CopyButton::new((self.id, "copy"), text)
                            .accessibility_label("Copy Rust Code"),
                    ),
            )
    }
}

/// The text runs of `line`: its tokens and the plain text between them.
fn text_runs(line: &Line, font: &Font, foreground: Hsla, variant: ThemeVariant) -> Vec<TextRun> {
    let run = |len, color| TextRun {
        len,
        font: font.clone(),
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let mut runs = Vec::with_capacity(line.tokens.len() * 2 + 1);
    let mut end = 0;
    for token in &line.tokens {
        if token.range.start > end {
            runs.push(run(token.range.start - end, foreground));
        }
        let color = token.kind.color(variant).map_or(foreground, hsla);
        runs.push(run(token.range.len(), color));
        end = token.range.end;
    }
    if line.text.len() > end {
        runs.push(run(line.text.len() - end, foreground));
    }
    runs
}

/// The app's theme: what the page shows outside the `ThemeScope` of its theme button.
fn page_theme(window: &Window, cx: &App) -> RequestedTheme {
    match (requested_theme(cx), window.appearance()) {
        (RequestedTheme::Default, WindowAppearance::Dark | WindowAppearance::VibrantDark) => {
            RequestedTheme::Dark
        }
        (RequestedTheme::Default, _) => RequestedTheme::Light,
        (requested, _) => requested,
    }
}

impl RenderOnce for ControlExample {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let body = TextSpec::ramp(&theme, TypeRamp::Body);
        let page_theme = page_theme(window, cx);
        let overlay = theme.corner_radius(keys::OVERLAY_CORNER_RADIUS).top_left;
        let display = resources::control_example_display(&theme);
        // The expander below has the bottom corners.
        let bottom = if self.source.is_some() { 0.0 } else { overlay };

        // SampleThemeListener: only the example is in the theme of the page's theme button.
        // ExampleContainer: GalleryTileGridStyle with CornerRadius="8,8,0,0".
        let tile = Chrome {
            background: resources::gallery_background(&theme),
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: resources::gallery_border(&theme),
            border_thickness: Thickness::uniform(1.0),
            corner_radius: CornerRadius::new(overlay, overlay, bottom, bottom),
        };
        let border = resources::control_example_display_border(&theme);
        // Grid lays its children out inside its 1px border.
        // PhoneLayout: the options move to a second row.
        let narrow = window.viewport_size().width < px(OPTIONS_BESIDE_MIN_WIDTH);
        let container = div()
            .relative()
            .flex()
            .when(narrow, |container| container.flex_col())
            .p(px(1.0))
            .text_color(hsla(theme.color(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH)))
            .child(chrome_layer(tile));
        let mut row = div().min_w_0().flex().flex_row();
        if !narrow {
            row = row.flex_1();
        }
        // ControlPresenter: Padding="12", ControlExampleDisplayBrush, CornerRadius="8,8,0,0".
        row = row.child(
            div()
                .relative()
                .flex_1()
                .min_w_0()
                .p(px(12.0 + border))
                // HorizontalContentAlignment defaults to Left: content keeps its own width.
                .flex()
                .flex_col()
                .when(!self.stretch, |el| el.items_start())
                .child(chrome_layer(Chrome {
                    background: display.clone(),
                    background_sizing: BackgroundSizing::InnerBorderEdge,
                    border_brush: theme.brush(keys::CARD_STROKE_COLOR_DEFAULT_BRUSH),
                    border_thickness: Thickness::uniform(border),
                    corner_radius: CornerRadius::new(overlay, overlay, bottom, bottom),
                }))
                .children(self.example),
        );
        // Output: Margin="0,12,12,12" Padding="16", CornerRadius="8", "Output:".
        if let Some(output) = self.output {
            row = row.child(
                div()
                    .relative()
                    .flex_none()
                    .max_w(px(320.0))
                    .mt(px(12.0))
                    .mb(px(12.0))
                    .mr(px(12.0))
                    .p(px(16.0))
                    .child(chrome_layer(Chrome {
                        background: display,
                        background_sizing: BackgroundSizing::InnerBorderEdge,
                        border_brush: Brush::Solid(Default::default()),
                        border_thickness: Thickness::default(),
                        corner_radius: CornerRadius::uniform(overlay),
                    }))
                    .child(div().child("Output:"))
                    .child(output),
            );
        }
        // Options: Padding="16", CardBackgroundFillColorDefaultBrush, CornerRadius="0,8,0,0", and a
        // left divider; in PhoneLayout Margin="0,24,0,0" and a top divider.
        let mut container = container.child(row);
        if let Some(options) = self.options {
            container = container.child(
                div()
                    .relative()
                    .flex_none()
                    .id((self.id.clone(), "options"))
                    .test_support()
                    .p(px(16.0))
                    .map(|pane| {
                        if narrow {
                            pane.mt(px(24.0))
                                .pt(px(16.0 + 1.0))
                                .flex()
                                .flex_col()
                                .items_start()
                        } else {
                            pane.when(!self.wide_options, |pane| pane.max_w(px(320.0)))
                                .pl(px(16.0 + 1.0))
                        }
                    })
                    .child(chrome_layer(Chrome {
                        background: theme.brush(keys::CARD_BACKGROUND_FILL_COLOR_DEFAULT_BRUSH),
                        background_sizing: BackgroundSizing::InnerBorderEdge,
                        border_brush: theme.brush(keys::DIVIDER_STROKE_COLOR_DEFAULT_BRUSH),
                        border_thickness: if narrow {
                            Thickness::new(0.0, 1.0, 0.0, 0.0)
                        } else {
                            Thickness::new(1.0, 0.0, 0.0, 0.0)
                        },
                        corner_radius: if narrow {
                            CornerRadius::new(0.0, 0.0, bottom, bottom)
                        } else {
                            CornerRadius::new(0.0, overlay, bottom, 0.0)
                        },
                    }))
                    .child(options),
            );
        }

        div()
            .mt(px(16.0))
            .flex()
            .flex_col()
            .font(body.font())
            .text_size(body.size)
            .line_height(body.line_height(window))
            .child(
                ThemeScope::new(ExampleHeading {
                    header: self.header,
                    experimental: self.experimental,
                })
                .requested_theme(page_theme),
            )
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .child(container)
                    .children(self.source.map(|source| {
                        ThemeScope::new(SourceExpander {
                            id: self.id,
                            source,
                            experimental: self.experimental,
                        })
                        .requested_theme(page_theme)
                    }))
                    .when(self.experimental, |body| {
                        body.child(ThemeScope::new(ExperimentalBorder).requested_theme(page_theme))
                    }),
            )
    }
}

/// The heading above the example.
#[derive(IntoElement)]
struct ExampleHeading {
    header: SharedString,
    experimental: bool,
}

impl RenderOnce for ExampleHeading {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let strong = TextSpec::ramp(&theme, TypeRamp::BodyStrong);

        // Header: StackPanel Margin="0,12" with a BodyStrongTextBlockStyle TextBlock,
        // collapsed when the header text is empty.
        let warning = hsla(theme.color(keys::INFO_BAR_WARNING_SEVERITY_ICON_BACKGROUND));
        let badge_symbol = TextSpec::symbol(&theme, 10.0);
        div()
            .text_color(hsla(theme.color(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH)))
            .py(px(12.0))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .children((!self.header.is_empty()).then(|| {
                div()
                    .font(strong.font())
                    .text_size(strong.size)
                    .line_height(strong.line_height(window))
                    .child(self.header.clone())
            }))
            .when(self.experimental, |header| {
                // Border Padding="8,2" CornerRadius="8" with a FontSize="10" icon and text.
                header.child(
                    div()
                        .relative()
                        .px(px(8.0 + 1.0))
                        .py(px(2.0 + 1.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(4.0))
                        .text_size(px(10.0))
                        .text_color(warning)
                        .child(chrome_layer(Chrome {
                            background: theme
                                .brush(keys::INFO_BAR_WARNING_SEVERITY_BACKGROUND_BRUSH),
                            background_sizing: BackgroundSizing::InnerBorderEdge,
                            border_brush: theme
                                .brush(keys::INFO_BAR_WARNING_SEVERITY_ICON_BACKGROUND),
                            border_thickness: Thickness::uniform(1.0),
                            corner_radius: CornerRadius::uniform(8.0),
                        }))
                        .child(
                            div()
                                .font(badge_symbol.font())
                                .text_size(badge_symbol.size)
                                .child(glyphs::WARNING.char().to_string()),
                        )
                        .child("EXPERIMENTAL"),
                )
            })
    }
}

/// The warning border around an experimental example.
#[derive(IntoElement)]
struct ExperimentalBorder;

impl RenderOnce for ExperimentalBorder {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = active_theme(cx);
        chrome_layer(Chrome {
            background: Brush::Solid(Default::default()),
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: theme.brush(keys::INFO_BAR_WARNING_SEVERITY_ICON_BACKGROUND),
            border_thickness: Thickness::uniform(1.0),
            corner_radius: CornerRadius::uniform(
                theme.corner_radius(keys::OVERLAY_CORNER_RADIUS).top_left,
            ),
        })
    }
}

/// The "Source code" expander: an `Expander` with
/// `Background="{ThemeResource CardBackgroundFillColorSecondaryBrush}"` and
/// `CornerRadius="0,0,8,8"`, which the `Expander` control has no setters for.
#[derive(IntoElement)]
struct SourceExpander {
    id: ElementId,
    source: SharedString,
    experimental: bool,
}

impl RenderOnce for SourceExpander {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let overlay = theme.corner_radius(keys::OVERLAY_CORNER_RADIUS).top_left;
        let expanded =
            window.use_keyed_state((self.id.clone(), "source-expanded"), cx, |_, _| false);
        let is_expanded = *expanded.read(cx);
        let focus = retained_focus((self.id.clone(), "source-focus"), window, cx);

        let min_height = theme.double(keys::EXPANDER_MIN_HEIGHT) as f32;
        let header_padding = theme.thickness(keys::EXPANDER_HEADER_PADDING);
        let chevron_size = theme.double(keys::EXPANDER_CHEVRON_BUTTON_SIZE) as f32;
        let glyph_size = theme.double(keys::EXPANDER_CHEVRON_GLYPH_SIZE) as f32;
        let symbol = TextSpec::symbol(&theme, glyph_size);
        let toggle = expanded.clone();
        let bottom = if is_expanded { 0.0 } else { overlay };
        let source_header = gpui_base::Button::new((self.id.clone(), "source-header"))
            .track_focus(&focus)
            .accessibility_label("Source code")
            .aria_expanded(is_expanded)
            .relative()
            .w_full()
            .flex()
            .items_center()
            .min_h(px(min_height))
            .pl(px(header_padding.left + 1.0))
            .pr(px(8.0))
            .cursor_pointer()
            .child(chrome_layer_with_focus(
                Chrome {
                    background: theme.brush(keys::CARD_BACKGROUND_FILL_COLOR_SECONDARY_BRUSH),
                    background_sizing: BackgroundSizing::InnerBorderEdge,
                    border_brush: theme.brush(keys::EXPANDER_HEADER_BORDER_BRUSH),
                    border_thickness: Thickness::new(1.0, 0.0, 1.0, 1.0),
                    corner_radius: CornerRadius::new(0.0, 0.0, bottom, bottom),
                },
                keyboard_focused(&focus, window).then_some(Thickness::default()),
                &theme,
            ))
            .child(div().flex_1().child("Source code"))
            .child(
                div()
                    .size(px(chevron_size))
                    .flex()
                    .items_center()
                    .justify_center()
                    .font(symbol.font())
                    .text_size(symbol.size)
                    .child(if is_expanded {
                        glyphs::CHEVRON_UP.char().to_string()
                    } else {
                        glyphs::CHEVRON_DOWN.char().to_string()
                    }),
            )
            .on_click(move |_, _, cx| {
                toggle.update(cx, |open, cx| {
                    *open = !*open;
                    cx.notify();
                })
            });
        let source_body = is_expanded.then(|| {
            // Expander Padding="0"; the content is inside the 1px border.
            div()
                .relative()
                .px(px(1.0))
                .pb(px(1.0))
                .child(chrome_layer(Chrome {
                    background: theme.brush(keys::EXPANDER_CONTENT_BACKGROUND),
                    background_sizing: BackgroundSizing::InnerBorderEdge,
                    border_brush: theme.brush(keys::EXPANDER_CONTENT_BORDER_BRUSH),
                    border_thickness: Thickness::new(1.0, 0.0, 1.0, 1.0),
                    corner_radius: CornerRadius::new(0.0, 0.0, overlay, overlay),
                }))
                .when(self.experimental, |body| {
                    body.child(
                        InfoBar::new((self.id.clone(), "experimental"))
                            .title("Experimental API")
                            .message(
                                "This example uses an experimental API that may change before release.",
                            )
                            .severity(InfoBarSeverity::Warning)
                            .closable(false)
                            .w_full()
                            .is_open(true),
                    )
                })
                // Grid RowSpacing="16" above the presenter.
                .child(div().pt(px(16.0)).child(SampleCodePresenter {
                    id: (self.id, "source-code").into(),
                    source: self.source,
                }))
        });

        div()
            .text_color(hsla(theme.color(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH)))
            .child(source_header)
            .children(source_body)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use gpui::{
        AppContext as _, Context, KeyDownEvent, KeyUpEvent, Keystroke, Render, Role,
        TestAppContext, VisualTestContext,
    };
    use gpui_base::{Root, test_support};
    use gpui_winui::set_requested_theme;

    use super::*;

    /// An example in a light app whose page shows its examples dark.
    struct Page {
        definition: SampleDefinition,
        /// The theme of the example, and the page theme its heading and source use.
        themes: Themes,
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let themes = self.themes.clone();
            let example = gpui::canvas(
                move |_, window, cx| {
                    themes.set(Some((active_theme(cx).variant(), page_theme(window, cx))));
                },
                |_, _, _, _| {},
            );
            ThemeScope::new(
                ControlExample::new("sample", self.definition.clone())
                    .example(example)
                    .options(div().w(px(200.0)).h(px(50.0))),
            )
            .requested_theme(RequestedTheme::Dark)
        }
    }

    type Themes = Rc<Cell<Option<(ThemeVariant, RequestedTheme)>>>;

    fn open(
        cx: &mut TestAppContext,
        definition: SampleDefinition,
    ) -> (Themes, &mut VisualTestContext) {
        cx.update(gpui_winui::init);
        cx.update(|cx| set_requested_theme(RequestedTheme::Light, cx));
        let themes = Themes::default();
        let page_themes = themes.clone();
        let (_, cx) = cx.add_window_view(|window, cx| {
            let page = cx.new(|_| Page {
                definition,
                themes: page_themes,
            });
            Root::new(page, window, cx)
        });
        cx.update(|window, cx| {
            window.activate_window();
            window.draw(cx).clear(cx);
        });
        (themes, cx)
    }

    fn find(
        cx: &mut VisualTestContext,
        name: &'static str,
    ) -> Option<test_support::ElementSnapshot> {
        let id = ElementId::from((ElementId::from("sample"), name));
        cx.update(|window, _| test_support::find(window, &[], &id))
    }

    #[gpui::test]
    fn source_header_is_an_expandable_button(cx: &mut TestAppContext) {
        let (_, cx) = open(cx, crate::sample_definition!("Button/ButtonSimple.txt"));
        let header = find(cx, "source-header").expect("the definition has a source");
        assert_eq!(header.role(), Some(Role::Button));
        assert_eq!(header.label(), Some("Source code"));
        assert_eq!(header.expanded(), Some(false));

        cx.simulate_keystrokes("tab");
        for (key, expanded) in [("enter", true), ("space", false)] {
            let keystroke =
                cx.update(|_, cx| Keystroke::parse_with_os(key, cx.platform_info().os).unwrap());
            cx.simulate_event(KeyDownEvent {
                keystroke: keystroke.clone(),
                is_held: false,
                prefer_character_input: false,
            });
            cx.simulate_event(KeyUpEvent { keystroke });
            cx.update(|window, cx| window.draw(cx).clear(cx));
            let header = find(cx, "source-header").unwrap();
            assert_eq!(header.focused(), Some(true));
            assert_eq!(header.expanded(), Some(expanded), "{key}");
        }

        cx.simulate_click(header.bounds().center(), gpui::Modifiers::none());
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(find(cx, "source-header").unwrap().expanded(), Some(true));
    }

    #[gpui::test]
    fn options_move_below_the_example_in_narrow_windows(cx: &mut TestAppContext) {
        let (_, cx) = open(cx, crate::sample_definition!("Button/ButtonSimple.txt"));
        let mut options = |width: f32| {
            cx.simulate_resize(gpui::size(px(width), px(600.0)));
            cx.update(|window, cx| window.draw(cx).clear(cx));
            find(cx, "options").expect("options").bounds()
        };
        let beside = options(740.0);
        assert_eq!(beside.right(), px(740.0 - 1.0));
        let below = options(739.0);
        assert_eq!(below.left(), px(1.0));
        assert_eq!(below.right(), px(739.0 - 1.0));
        assert!(below.top() > beside.top());
    }

    #[gpui::test]
    fn no_expander_without_a_source(cx: &mut TestAppContext) {
        let (themes, cx) = open(cx, SampleDefinition::parse("--- header\nHeading"));
        assert!(themes.get().is_some(), "the example is shown");
        assert!(find(cx, "source-header").is_none());
    }

    #[gpui::test]
    fn page_theme_ignores_the_example_theme(cx: &mut TestAppContext) {
        let (themes, _) = open(cx, SampleDefinition::default());
        assert_eq!(
            themes.get(),
            Some((ThemeVariant::Dark, RequestedTheme::Light))
        );
    }
}
