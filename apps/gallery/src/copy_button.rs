//! Port of WinUI-Gallery `Controls/CopyButton.xaml` (`DefaultCopyButtonStyle`): a
//! glyph button that copies a text to the clipboard and plays
//! `CopyToClipboardSuccessAnimation`, a check mark that replaces the glyph for a
//! moment.

use std::time::{Duration, Instant};

use gpui::{
    App, ClipboardItem, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, px,
};
use gpui_winui::{
    ToolTip, ToolTipExt, active_theme,
    common::{
        button_base::{ButtonChrome, ButtonKeys},
        pointer::track_pointer,
        style::StateKeys,
    },
    text::TextSpec,
    theme::{Brush, Color, Thickness, keys, styles},
    visual_state::CommonState,
};

/// `Content="&#xE8C8;"` (Copy).
const COPY_GLYPH: &str = "\u{E8C8}";
/// `CopySuccessGlyph`: `Glyph="&#xE73E;"` (CheckMark).
const SUCCESS_GLYPH: &str = "\u{E73E}";
/// `Padding` setter.
const PADDING: f32 = 6.0;
/// `FontSize` setter.
const FONT_SIZE: f32 = 16.0;
/// `CopyToClipboardSuccessAnimation`: the longest timeline (`ContentPresenter` opacity).
const SUCCESS_DURATION: Duration = Duration::from_millis(1433);

/// A WinUI-Gallery `CopyButton`.
#[derive(IntoElement)]
pub struct CopyButton {
    id: ElementId,
    text: SharedString,
    label: SharedString,
    tooltip: SharedString,
    foreground: Option<Color>,
    transparent: bool,
    padding: Thickness,
    height: Option<f32>,
    content: Option<SharedString>,
}

impl CopyButton {
    /// A button that copies `text`.
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            // `AutomationProperties.Name` setter.
            label: "Copy to clipboard".into(),
            // `ToolTipService.ToolTip` setter.
            tooltip: "Copy to clipboard".into(),
            foreground: None,
            transparent: false,
            padding: Thickness::uniform(PADDING),
            height: None,
            content: None,
        }
    }

    /// `Content`: the glyph shown before the success check mark (`PageHeader`'s
    /// `CopyLinkButton` uses `&#xE71B;`).
    pub fn content(mut self, glyph: impl Into<SharedString>) -> Self {
        self.content = Some(glyph.into());
        self
    }

    /// `Padding`, replacing the style's.
    pub fn padding(mut self, padding: Thickness) -> Self {
        self.padding = padding;
        self
    }

    /// `Height`; the button sizes to its content by default.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// `AutomationProperties.Name`.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// `ToolTipService.ToolTip`.
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = tooltip.into();
        self
    }

    /// `Foreground`, also used for the `PointerOver` and `Pressed` foregrounds
    /// (`CopyButtonPointerOverForegroundBrush` / `CopyButtonPressedForegroundBrush`
    /// overrides, as `ColorTile` does).
    pub fn foreground(mut self, color: Color) -> Self {
        self.foreground = Some(color);
        self
    }

    /// `Background="Transparent" BorderBrush="Transparent"` at rest.
    pub fn transparent(mut self) -> Self {
        self.transparent = true;
        self
    }
}

/// `SplineDoubleKeyFrame` between `from` and `to` over `[start, end]` seconds,
/// held outside it. The key splines of the storyboard are close to linear at this
/// length, so the frames interpolate linearly.
fn segment(t: f32, start: f32, end: f32, from: f32, to: f32) -> f32 {
    if t <= start {
        from
    } else if t >= end {
        to
    } else {
        from + (to - from) * (t - start) / (end - start)
    }
}

/// Opacity of `ContentPresenter` and `CopySuccessGlyph` `t` seconds into
/// `CopyToClipboardSuccessAnimation`.
fn success_opacities(t: f32) -> (f32, f32) {
    let content = if t < 1.3 {
        segment(t, 0.0, 0.133, 1.0, 0.0)
    } else {
        segment(t, 1.3, 1.433, 0.0, 1.0)
    };
    let success = if t < 0.133 {
        0.0
    } else if t < 1.167 {
        segment(t, 0.133, 0.267, 0.0, 1.0)
    } else {
        segment(t, 1.167, 1.3, 1.0, 0.0)
    };
    (content, success)
}

impl RenderOnce for CopyButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let button_keys = ButtonKeys {
            target_type: "Button",
            style: Some(styles::DEFAULT_BUTTON_STYLE),
            background: StateKeys::named("ButtonBackground"),
            border: StateKeys::named("ButtonBorderBrush"),
            foreground: StateKeys::named("ButtonForeground"),
            background_sizing: None,
        };
        let mut chrome = ButtonChrome::resolve(
            &self.id,
            &button_keys,
            false,
            Some(self.padding),
            window,
            cx,
        );
        chrome.presenter.chrome.corner_radius = theme.corner_radius(keys::CONTROL_CORNER_RADIUS);
        if self.transparent && chrome.state == CommonState::Normal {
            chrome.presenter.chrome.background = Brush::Solid(Color::TRANSPARENT);
            chrome.presenter.chrome.border_brush = Brush::Solid(Color::TRANSPARENT);
        }
        if let Some(foreground) = self.foreground {
            chrome.presenter.foreground = foreground;
        }
        chrome.presenter.text = TextSpec::symbol(&theme, FONT_SIZE);

        let copied =
            window.use_keyed_state((self.id.clone(), "copied"), cx, |_, _| None::<Instant>);
        let elapsed = copied
            .read(cx)
            .map(|start| start.elapsed())
            .filter(|elapsed| *elapsed < SUCCESS_DURATION);
        let (content_opacity, success_opacity) = match elapsed {
            Some(elapsed) if !cx.reduce_motion() => {
                window.request_animation_frame();
                success_opacities(elapsed.as_secs_f32())
            }
            _ => (1.0, 0.0),
        };

        let tooltip = ToolTip::new(self.tooltip.clone());
        let tooltip_id = (self.id.clone(), "tooltip");
        let text = self.text.clone();
        let button = gpui_base::Button::new(self.id.clone())
            .track_focus(&chrome.focus)
            .accessibility_label(self.label)
            .on_click(move |_, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
                copied.update(cx, |copied, cx| {
                    *copied = Some(Instant::now());
                    cx.notify();
                });
            });
        let button = track_pointer(button, &chrome.pointer);
        let button = chrome.presenter.apply(button, &theme, window).flex_none();
        let button = match self.height {
            Some(height) => button.h(px(height)),
            None => button,
        };
        button
            .child(
                div()
                    .relative()
                    .child(
                        div()
                            .opacity(content_opacity)
                            .child(self.content.unwrap_or_else(|| COPY_GLYPH.into())),
                    )
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .opacity(success_opacity)
                            .child(SUCCESS_GLYPH),
                    )
                    .w(px(FONT_SIZE)),
            )
            .tool_tip(tooltip_id, tooltip)
    }
}

#[cfg(test)]
mod tests {
    use super::success_opacities;

    #[test]
    fn success_animation_swaps_the_glyphs() {
        assert_eq!(success_opacities(0.0), (1.0, 0.0));
        assert_eq!(success_opacities(0.5), (0.0, 1.0));
        assert_eq!(success_opacities(1.433), (1.0, 0.0));
    }
}
