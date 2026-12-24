//! `InfoBar`.
//!
//! Port of the `InfoBar` style in `controls/dev/InfoBar/InfoBar.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`) and the layout of
//! `InfoBarPanel`. The template is a `ContentRoot` border with the severity
//! background, an icon column (`IconBackground` and `StandardIcon` glyphs), an
//! `InfoBarPanel` holding the title, message, and action, and a close button that
//! uses `InfoBarCloseButtonStyle` with the `AppBarButton*` brushes. `InfoBarPanel`
//! lays its children out in a row when they fit, and stacks them otherwise.

use gpui::{
    AnyElement, App, Bounds, ClickEvent, ElementId, Entity, InteractiveElement, IntoElement,
    ParentElement, Pixels, RenderOnce, SharedString, StatefulInteractiveElement, StyleRefinement,
    Styled, Window, canvas, div, prelude::FluentBuilder as _, px,
};
use gpui_base::{StyledExt as _, TestSupportExt as _};
use gpui_winui_core::{
    paint::{BackgroundSizing, Chrome, hsla},
    text::TextSpec,
    theme,
};
use gpui_winui_icons::Glyph;
use gpui_winui_theme::{Color, ResourceKey, Theme, Thickness, keys, styles};

use crate::{
    basic_input::{Button, HyperlinkButton},
    common::{
        button_base::{ButtonChrome, ButtonKeys},
        notify_after_draw,
        pointer::track_pointer,
        presenter::chrome_layer_with_focus,
        style::{StateKeys, StyleExt, string},
    },
};

/// `InfoBarCloseButtonStyle` Margin="5".
const CLOSE_BUTTON_MARGIN: f32 = 5.0;
/// `Symbol.Cancel`, the `InfoBarCloseButtonSymbol`.
const CANCEL_SYMBOL: char = '\u{E10A}';

/// `InfoBar.Severity`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum InfoBarSeverity {
    /// `Informational`.
    #[default]
    Informational,
    /// `Success`.
    Success,
    /// `Warning`.
    Warning,
    /// `Error`.
    Error,
}

impl InfoBarSeverity {
    fn keys(self) -> (ResourceKey, ResourceKey, ResourceKey, ResourceKey) {
        match self {
            Self::Informational => (
                keys::INFO_BAR_INFORMATIONAL_SEVERITY_BACKGROUND_BRUSH,
                keys::INFO_BAR_INFORMATIONAL_SEVERITY_ICON_BACKGROUND,
                keys::INFO_BAR_INFORMATIONAL_SEVERITY_ICON_FOREGROUND,
                keys::INFO_BAR_INFORMATIONAL_ICON_GLYPH,
            ),
            Self::Success => (
                keys::INFO_BAR_SUCCESS_SEVERITY_BACKGROUND_BRUSH,
                keys::INFO_BAR_SUCCESS_SEVERITY_ICON_BACKGROUND,
                keys::INFO_BAR_SUCCESS_SEVERITY_ICON_FOREGROUND,
                keys::INFO_BAR_SUCCESS_ICON_GLYPH,
            ),
            Self::Warning => (
                keys::INFO_BAR_WARNING_SEVERITY_BACKGROUND_BRUSH,
                keys::INFO_BAR_WARNING_SEVERITY_ICON_BACKGROUND,
                keys::INFO_BAR_WARNING_SEVERITY_ICON_FOREGROUND,
                keys::INFO_BAR_WARNING_ICON_GLYPH,
            ),
            Self::Error => (
                keys::INFO_BAR_ERROR_SEVERITY_BACKGROUND_BRUSH,
                keys::INFO_BAR_ERROR_SEVERITY_ICON_BACKGROUND,
                keys::INFO_BAR_ERROR_SEVERITY_ICON_FOREGROUND,
                keys::INFO_BAR_ERROR_ICON_GLYPH,
            ),
        }
    }
}

type Handler = std::rc::Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// `InfoBar.ActionButton`: a `Button` or a `HyperlinkButton` with text content.
pub enum InfoBarAction {
    /// A `Button`.
    Button {
        /// Content.
        label: SharedString,
        /// `Click` handler.
        on_click: Option<Handler>,
    },
    /// A `HyperlinkButton` that opens `uri`.
    Hyperlink {
        /// Content.
        label: SharedString,
        /// `NavigateUri`.
        uri: SharedString,
    },
}

impl InfoBarAction {
    /// A `Button` action.
    pub fn button(
        label: impl Into<SharedString>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self::Button {
            label: label.into(),
            on_click: Some(std::rc::Rc::new(on_click)),
        }
    }

    /// A `HyperlinkButton` action.
    pub fn hyperlink(label: impl Into<SharedString>, uri: impl Into<SharedString>) -> Self {
        Self::Hyperlink {
            label: label.into(),
            uri: uri.into(),
        }
    }

    /// The laid-out width and the element, with the `InfoBar`-scoped style.
    fn build(self, id: ElementId, theme: &Theme, window: &Window) -> (f32, AnyElement) {
        let text = TextSpec::control(theme);
        match self {
            Self::Button { label, on_click } => {
                let style = theme.control_style("Button", Some(styles::DEFAULT_BUTTON_STYLE));
                let padding = style.thickness("Padding").unwrap_or_default();
                let border = style.thickness("BorderThickness").unwrap_or_default();
                let width = f32::from(text.measure(&label, window))
                    + padding.left
                    + padding.right
                    + border.left
                    + border.right;
                let mut button = Button::new(id).content(label);
                if let Some(on_click) = on_click {
                    button =
                        button.on_click(move |_: &ClickEvent, window, cx| on_click(window, cx));
                }
                (width, button.into_any_element())
            }
            Self::Hyperlink { label, uri } => {
                // The ActionButton presenter scopes HyperlinkButton to
                // InfoBarHyperlinkButtonMargin and InfoBarHyperlinkButtonForeground.
                let margin = theme.thickness(keys::INFO_BAR_HYPERLINK_BUTTON_MARGIN);
                let style = theme.control_style("HyperlinkButton", None);
                let padding = style.thickness("Padding").unwrap_or_default();
                let border = style.thickness("BorderThickness").unwrap_or_default();
                let width = f32::from(text.measure(&label, window))
                    + padding.left
                    + padding.right
                    + border.left
                    + border.right
                    + margin.left
                    + margin.right;
                let link = HyperlinkButton::new(id)
                    .content(label)
                    .navigate_uri(uri)
                    .ml(px(margin.left))
                    .mr(px(margin.right));
                (width, link.into_any_element())
            }
        }
    }
}

/// A WinUI `InfoBar`: an inline, app-wide status message.
///
/// # Examples
///
/// ```
/// use gpui_winui_controls::status_info::{InfoBar, InfoBarSeverity};
///
/// fn offline(open: bool) -> InfoBar {
///     InfoBar::new("offline")
///         .is_open(open)
///         .severity(InfoBarSeverity::Warning)
///         .title("You are offline")
///         .message("Changes are sent when the connection returns.")
///         // Set the `is_open` state to false here.
///         .on_close(|_window, _cx| {})
/// }
/// ```
#[derive(IntoElement)]
pub struct InfoBar {
    id: ElementId,
    title: SharedString,
    message: SharedString,
    severity: InfoBarSeverity,
    is_open: bool,
    closable: bool,
    icon_visible: bool,
    action: Option<InfoBarAction>,
    icon: Option<Glyph>,
    foreground: Option<Color>,
    content: Option<AnyElement>,
    on_close: Option<Handler>,
    style: StyleRefinement,
}

impl InfoBar {
    /// Creates an open, closable, informational bar.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            title: SharedString::default(),
            message: SharedString::default(),
            severity: InfoBarSeverity::Informational,
            is_open: true,
            closable: true,
            icon_visible: true,
            action: None,
            icon: None,
            foreground: None,
            content: None,
            on_close: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets `Title`.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// Sets `Message`.
    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        self.message = message.into();
        self
    }

    /// Sets `Severity`.
    pub fn severity(mut self, severity: InfoBarSeverity) -> Self {
        self.severity = severity;
        self
    }

    /// Sets `IsOpen`; a closed bar renders nothing.
    pub fn is_open(mut self, open: bool) -> Self {
        self.is_open = open;
        self
    }

    /// Sets `IsClosable`.
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// Sets `IsIconVisible`.
    pub fn icon_visible(mut self, visible: bool) -> Self {
        self.icon_visible = visible;
        self
    }

    /// Sets `ActionButton`.
    pub fn action(mut self, action: InfoBarAction) -> Self {
        self.action = Some(action);
        self
    }

    /// Sets `IconSource` to a font icon, shown instead of the severity icon
    /// (`UserIconVisible`) in the bar's foreground.
    pub fn icon(mut self, glyph: Glyph) -> Self {
        self.icon = Some(glyph);
        self
    }

    /// Sets `Foreground`, inherited by the user icon and the content.
    pub fn foreground(mut self, color: Color) -> Self {
        self.foreground = Some(color);
        self
    }

    /// Sets `Content`, shown below the title and message (`ContentArea`).
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Handles the close button: the caller sets `IsOpen` to false.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(std::rc::Rc::new(handler));
        self
    }
}

impl Styled for InfoBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn margin_div(margin: Thickness) -> gpui::Div {
    div()
        .ml(px(margin.left))
        .mt(px(margin.top))
        .mr(px(margin.right))
        .mb(px(margin.bottom))
}

fn close_button(
    id: ElementId,
    theme: &Theme,
    on_close: Option<Handler>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    // `CloseButton` overrides the Button* brushes with the AppBarButton* ones.
    let keys = ButtonKeys {
        target_type: "Button",
        style: Some(styles::INFO_BAR_CLOSE_BUTTON_STYLE),
        background: StateKeys::named("AppBarButtonBackground"),
        border: StateKeys::named("AppBarButtonBorderBrush"),
        foreground: StateKeys::named("AppBarButtonForeground"),
        background_sizing: None,
    };
    let chrome = ButtonChrome::resolve(&id, &keys, false, None, window, cx);
    let size = theme.double(keys::INFO_BAR_CLOSE_BUTTON_SIZE) as f32;
    let glyph = theme.double(keys::INFO_BAR_CLOSE_BUTTON_GLYPH_SIZE) as f32;
    let symbol = TextSpec::symbol(theme, glyph);
    let mut button = gpui_base::Button::new(id)
        .accessibility_label("Close")
        .track_focus(&chrome.focus);
    if let Some(on_close) = on_close {
        button = button.on_click(move |_, window, cx| on_close(window, cx));
    }
    let button = track_pointer(button, &chrome.pointer);
    chrome
        .presenter
        .apply(button, theme, window)
        .flex_none()
        .size(px(size))
        .m(px(CLOSE_BUTTON_MARGIN))
        .child(
            div()
                .font(symbol.font())
                .text_size(symbol.size)
                .line_height(px(glyph))
                .child(CANCEL_SYMBOL.to_string()),
        )
}

impl RenderOnce for InfoBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if !self.is_open {
            return div().id(self.id).into_any_element();
        }
        let theme = theme(cx).clone();
        let style = theme.control_style("InfoBar", None);
        let (background_key, icon_background, icon_foreground, glyph) = self.severity.keys();
        let min_height = theme.double(keys::INFO_BAR_MIN_HEIGHT) as f32;
        let border = style
            .thickness("BorderThickness")
            .unwrap_or_else(|| theme.thickness(keys::INFO_BAR_BORDER_THICKNESS));
        let mut root_padding = theme.thickness(keys::INFO_BAR_CONTENT_ROOT_PADDING);
        // The grid sits inside the ContentRoot border.
        root_padding.left += border.left;
        root_padding.top += border.top;
        root_padding.right += border.right;
        root_padding.bottom += border.bottom;
        let panel_margin = theme.thickness(keys::INFO_BAR_PANEL_MARGIN);
        let primary = TextSpec::control(&theme);
        let title_text = primary
            .clone()
            .with_size(theme.double(keys::INFO_BAR_TITLE_FONT_SIZE) as f32)
            .with_weight(f32::from(
                theme.font_weight(keys::INFO_BAR_TITLE_FONT_WEIGHT).0,
            ));
        let message_text = primary
            .clone()
            .with_size(theme.double(keys::INFO_BAR_MESSAGE_FONT_SIZE) as f32)
            .with_weight(f32::from(
                theme.font_weight(keys::INFO_BAR_MESSAGE_FONT_WEIGHT).0,
            ));

        // The width the bar may take, from the previous frame, decides
        // InfoBarPanel's orientation: the panel gets what the icon, the close
        // button, and the margins leave.
        let bar_width: Entity<Option<Pixels>> =
            window.use_keyed_state((self.id.clone(), "available"), cx, |_, _| None);
        let icon_extent = if self.icon_visible {
            let margin = theme.thickness(keys::INFO_BAR_ICON_MARGIN);
            theme.double(keys::INFO_BAR_ICON_FONT_SIZE) as f32 + margin.left + margin.right
        } else {
            0.0
        };
        let close_extent = if self.closable {
            theme.double(keys::INFO_BAR_CLOSE_BUTTON_SIZE) as f32 + 2.0 * CLOSE_BUTTON_MARGIN
        } else {
            0.0
        };
        let available = bar_width.read(cx).map(|width| {
            width
                - px(root_padding.left
                    + root_padding.right
                    + icon_extent
                    + close_extent
                    + panel_margin.left
                    + panel_margin.right)
        });
        let action = self
            .action
            .map(|action| action.build((self.id.clone(), "action").into(), &theme, window));

        // InfoBarPanel::MeasureOverride.
        let mut widths = Vec::new();
        if !self.title.is_empty() {
            widths.push((
                f32::from(title_text.measure(&self.title, window)),
                theme.thickness(keys::INFO_BAR_TITLE_HORIZONTAL_ORIENTATION_MARGIN),
            ));
        }
        if !self.message.is_empty() {
            widths.push((
                f32::from(message_text.measure(&self.message, window)),
                theme.thickness(keys::INFO_BAR_MESSAGE_HORIZONTAL_ORIENTATION_MARGIN),
            ));
        }
        if let Some((width, _)) = &action {
            widths.push((
                *width,
                theme.thickness(keys::INFO_BAR_ACTION_HORIZONTAL_ORIENTATION_MARGIN),
            ));
        }
        let count = widths.len();
        let total: f32 = widths
            .iter()
            .enumerate()
            .map(|(index, (width, margin))| {
                width
                    + if index > 0 { margin.left } else { 0.0 }
                    + if index + 1 < count { margin.right } else { 0.0 }
            })
            .sum();
        let vertical = count == 1 || available.is_none_or(|available| total > f32::from(available));

        let padding = theme.thickness(if vertical {
            keys::INFO_BAR_PANEL_VERTICAL_ORIENTATION_PADDING
        } else {
            keys::INFO_BAR_PANEL_HORIZONTAL_ORIENTATION_PADDING
        });
        let orientation_margin =
            |horizontal: ResourceKey, vertical_key: ResourceKey, first: bool| {
                let mut margin = theme.thickness(if vertical { vertical_key } else { horizontal });
                // The first child ignores its leading margin.
                if first {
                    if vertical {
                        margin.top = 0.0;
                    } else {
                        margin.left = 0.0;
                    }
                }
                margin
            };
        let mut panel = div()
            .flex()
            .min_w_0()
            .ml(px(panel_margin.left))
            .mr(px(panel_margin.right))
            .pl(px(padding.left))
            .pt(px(padding.top))
            .pr(px(padding.right))
            .pb(px(padding.bottom));
        panel = if vertical {
            panel.flex_col().items_start()
        } else {
            panel.flex_row().items_start()
        };
        let mut first = true;
        if !self.title.is_empty() {
            let margin = orientation_margin(
                keys::INFO_BAR_TITLE_HORIZONTAL_ORIENTATION_MARGIN,
                keys::INFO_BAR_TITLE_VERTICAL_ORIENTATION_MARGIN,
                first,
            );
            first = false;
            panel = panel.child(
                margin_div(margin)
                    .flex_none()
                    .font(title_text.font())
                    .text_size(title_text.size)
                    .line_height(title_text.line_height(window))
                    .text_color(hsla(theme.color(keys::INFO_BAR_TITLE_FOREGROUND)))
                    .child(self.title.clone()),
            );
        }
        if !self.message.is_empty() {
            let margin = orientation_margin(
                keys::INFO_BAR_MESSAGE_HORIZONTAL_ORIENTATION_MARGIN,
                keys::INFO_BAR_MESSAGE_VERTICAL_ORIENTATION_MARGIN,
                first,
            );
            first = false;
            panel = panel.child(
                margin_div(margin)
                    .min_w_0()
                    .font(message_text.font())
                    .text_size(message_text.size)
                    .line_height(message_text.line_height(window))
                    .text_color(hsla(theme.color(keys::INFO_BAR_MESSAGE_FOREGROUND)))
                    .child(self.message.clone()),
            );
        }
        if let Some((_, action)) = action {
            let margin = orientation_margin(
                keys::INFO_BAR_ACTION_HORIZONTAL_ORIENTATION_MARGIN,
                keys::INFO_BAR_ACTION_VERTICAL_ORIENTATION_MARGIN,
                first,
            );
            panel = panel.child(margin_div(margin).flex_none().child(action));
        }
        let icon = self.icon_visible.then(|| {
            let size = theme.double(keys::INFO_BAR_ICON_FONT_SIZE) as f32;
            let margin = theme.thickness(keys::INFO_BAR_ICON_MARGIN);
            let symbol = TextSpec::symbol(&theme, size);
            let glyph_div = |text: &'static str, color: Color| {
                div()
                    .absolute()
                    .inset_0()
                    .text_color(hsla(color))
                    .child(text)
            };
            let icon_box = margin_div(margin)
                .relative()
                .flex_none()
                .size(px(size))
                .font(symbol.font())
                .text_size(symbol.size)
                .line_height(px(size));
            // `UserIconVisible`: the `IconSource` element replaces the severity glyphs.
            if let Some(user_icon) = self.icon {
                let mut glyph = div()
                    .absolute()
                    .inset_0()
                    .child(user_icon.char().to_string());
                if let Some(foreground) = self.foreground {
                    glyph = glyph.text_color(hsla(foreground));
                }
                return icon_box.child(glyph);
            }
            icon_box
                .child(glyph_div(
                    string(&theme, keys::INFO_BAR_ICON_BACKGROUND_GLYPH),
                    theme.color(icon_background),
                ))
                .child(glyph_div(
                    string(&theme, glyph),
                    theme.color(icon_foreground),
                ))
        });

        let close = if self.closable {
            Some(close_button(
                (self.id.clone(), "close").into(),
                &theme,
                self.on_close.clone(),
                window,
                cx,
            ))
        } else {
            None
        };
        let line_height = primary.line_height(window);

        let bar = div()
            .id(self.id.clone())
            .test_support()
            .role(gpui::Role::Alert)
            .aria_label(match (self.title.is_empty(), self.message.is_empty()) {
                (_, true) => self.title.clone(),
                (true, _) => self.message.clone(),
                _ => format!("{} {}", self.title, self.message).into(),
            })
            .relative()
            .flex()
            .flex_row()
            .items_start()
            .min_h(px(min_height))
            .pl(px(root_padding.left))
            .pt(px(root_padding.top))
            .pr(px(root_padding.right))
            .pb(px(root_padding.bottom))
            .font(primary.font())
            .text_size(primary.size)
            .line_height(line_height)
            .when_some(self.foreground, |bar, foreground| {
                bar.text_color(hsla(foreground))
            })
            .child(chrome_layer_with_focus(
                Chrome {
                    background: theme.brush(background_key),
                    background_sizing: BackgroundSizing::InnerBorderEdge,
                    border_brush: style
                        .brush("BorderBrush")
                        .unwrap_or_else(|| theme.brush(keys::INFO_BAR_BORDER_BRUSH)),
                    border_thickness: border,
                    corner_radius: style.corner_radius("CornerRadius").unwrap_or_default(),
                },
                None,
                &theme,
            ))
            .children(icon)
            // Column 1: the panel, and `ContentArea` in the second row.
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(panel)
                    .children(self.content),
            )
            .children(close)
            .max_w_full()
            .refine_style(&self.style);
        let measure = bar_width.clone();
        div()
            .w_full()
            .relative()
            .flex()
            .child(
                canvas(
                    move |bounds: Bounds<Pixels>, window, cx| {
                        if *measure.read(cx) != Some(bounds.size.width) {
                            measure.update(cx, |width, _| *width = Some(bounds.size.width));
                            notify_after_draw(&measure, window, cx);
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .child(bar)
            .into_any_element()
    }
}
