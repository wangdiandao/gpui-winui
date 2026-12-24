//! `AppBarSeparator`.
//!
//! Port of `DefaultAppBarSeparatorStyle` in
//! `controls/dev/CommonStyles/AppBarSeparator_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`): a `Rectangle`
//! `AppBarSeparatorWidth` wide that fills the bar's height inside the
//! `Padding`, `AppBarThemeCompactHeight` tall in the `Compact` state, and a
//! horizontal line `AppBarOverflowSeparatorHeight` tall in the `Overflow` state.

use gpui::{
    App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_winui_core::{paint::hsla, theme};
use gpui_winui_theme::keys;

use crate::common::style::StyleExt;

/// The `ApplicationViewStates` of a separator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum SeparatorState {
    /// `FullSize`: as tall as the bar.
    #[default]
    FullSize,
    /// `Compact`: `AppBarThemeCompactHeight` tall.
    Compact,
    /// `Overflow`: a horizontal line.
    Overflow,
}

/// A WinUI `AppBarSeparator`: a line between groups of app bar commands.
#[derive(IntoElement)]
pub struct AppBarSeparator {
    id: ElementId,
    pub(crate) state: SeparatorState,
}

impl AppBarSeparator {
    /// A separator keyed by `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            state: SeparatorState::FullSize,
        }
    }

    /// `IsCompact`.
    pub fn compact(mut self, compact: bool) -> Self {
        self.state = if compact {
            SeparatorState::Compact
        } else {
            SeparatorState::FullSize
        };
        self
    }
}

impl RenderOnce for AppBarSeparator {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx);
        let style = theme.control_style("AppBarSeparator", None);
        let fill = style.brush("Foreground").map_or_else(
            || theme.color(keys::APP_BAR_SEPARATOR_FOREGROUND),
            |b| b.representative_color(),
        );
        let radius = theme.double(keys::APP_BAR_SEPARATOR_CORNER_RADIUS) as f32;
        let rectangle = div().bg(hsla(fill)).rounded(px(radius));
        let root = div()
            .id(self.id)
            .role(gpui::Role::Splitter)
            .flex()
            .flex_none();
        match self.state {
            SeparatorState::Overflow => {
                let margin = theme.thickness(keys::APP_BAR_OVERFLOW_SEPARATOR_MARGIN);
                let height = theme.double(keys::APP_BAR_OVERFLOW_SEPARATOR_HEIGHT) as f32;
                root.w_full().child(
                    rectangle
                        .flex_1()
                        .h(px(height))
                        .ml(px(margin.left))
                        .mt(px(margin.top))
                        .mr(px(margin.right))
                        .mb(px(margin.bottom)),
                )
            }
            state => {
                let padding = style
                    .thickness("Padding")
                    .unwrap_or_else(|| theme.thickness(keys::APP_BAR_SEPARATOR_MARGIN));
                let width = theme.double(keys::APP_BAR_SEPARATOR_WIDTH) as f32;
                let root = if state == SeparatorState::Compact {
                    root.h(px(theme.double(keys::APP_BAR_THEME_COMPACT_HEIGHT) as f32))
                } else {
                    root.self_stretch()
                };
                root.child(
                    rectangle
                        .w(px(width))
                        .ml(px(padding.left))
                        .mt(px(padding.top))
                        .mr(px(padding.right))
                        .mb(px(padding.bottom)),
                )
            }
        }
    }
}
