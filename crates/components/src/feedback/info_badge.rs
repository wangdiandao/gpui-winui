use gpui::{
    App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_base::TestSupportExt as _;
use gpui_winui_foundation::{
    ColorRole, Direction, TypeRole, current_winui_theme, resolve_color_role, text_style,
};
use gpui_winui_icons::IconName;

use crate::display::Icon;

/// Semantic severity style of a WinUI 3 [`InfoBadge`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum InfoBadgeSeverity {
    /// Accent highlight badge (`AccentFillDefault`, default).
    #[default]
    Attention,
    /// Neutral informational badge (`SystemFillSolidNeutral`).
    Informational,
    /// Positive success badge (`SystemFillSuccess`).
    Success,
    /// Caution / warning badge (`SystemFillCaution`).
    Caution,
    /// Critical / error badge (`SystemFillCritical`).
    Critical,
}

/// Content variant rendered inside a WinUI 3 [`InfoBadge`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum InfoBadgeContent {
    /// Minimal `10 × 10 epx` circular indicator dot (default).
    #[default]
    Dot,
    /// `16 × 16 epx` circular badge containing a Fluent glyph icon.
    Icon(IconName),
    /// Numeric pill badge displaying an integer count (clamped to non-negative; displays `99+` over 99).
    Value(i32),
}

/// WinUI 3 notification indicator in `Dot`, `Icon`, or `Value(i32)` form across five semantic
/// [`InfoBadgeSeverity`] styles, usable standalone or anchored to another control.
#[derive(IntoElement)]
pub struct InfoBadge {
    id: Option<ElementId>,
    content: InfoBadgeContent,
    severity: InfoBadgeSeverity,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
}

impl InfoBadge {
    /// Creates a `Dot` [`InfoBadge`] with [`InfoBadgeSeverity::Attention`].
    pub fn dot() -> Self {
        Self {
            id: None,
            content: InfoBadgeContent::Dot,
            severity: InfoBadgeSeverity::Attention,
            accessibility_label: None,
            accessibility_id: None,
        }
    }

    /// Creates an `Icon` [`InfoBadge`] displaying `icon`.
    pub fn icon(icon: IconName) -> Self {
        Self {
            content: InfoBadgeContent::Icon(icon),
            ..Self::dot()
        }
    }

    /// Creates a numeric `Value` [`InfoBadge`] displaying `value`.
    pub fn value(value: i32) -> Self {
        Self {
            content: InfoBadgeContent::Value(value),
            ..Self::dot()
        }
    }

    /// Creates an [`InfoBadge`] from an explicit [`InfoBadgeContent`].
    pub fn new(content: InfoBadgeContent) -> Self {
        Self {
            content,
            ..Self::dot()
        }
    }

    /// Sets a stable [`ElementId`] (required when attaching accessibility metadata).
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the semantic [`InfoBadgeSeverity`].
    pub fn severity(mut self, severity: InfoBadgeSeverity) -> Self {
        self.severity = severity;
        self
    }

    /// Sets the accessible status name exposed to Windows UIA / AccessKit.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` exposed via AccessKit `author_id`.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Anchors this badge onto the top-end corner of `target` (mirroring automatically in RTL).
    pub fn anchor_to(self, target: impl IntoElement) -> impl IntoElement {
        AnchoredInfoBadge {
            target: target.into_any_element(),
            badge: self,
        }
    }
}

#[derive(IntoElement)]
struct AnchoredInfoBadge {
    target: gpui::AnyElement,
    badge: InfoBadge,
}

impl RenderOnce for AnchoredInfoBadge {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let mut badge_wrap = div().absolute().top(px(-4.0));
        badge_wrap = match theme.layout.direction {
            Direction::Ltr => badge_wrap.right(px(-4.0)),
            Direction::Rtl => badge_wrap.left(px(-4.0)),
        };
        div()
            .relative()
            .flex()
            .child(self.target)
            .child(badge_wrap.child(self.badge))
    }
}

impl RenderOnce for InfoBadge {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let (bg_role, fg_role) = match self.severity {
            InfoBadgeSeverity::Attention => (
                ColorRole::AccentFillDefault,
                ColorRole::TextOnAccentFillPrimary,
            ),
            InfoBadgeSeverity::Informational => (
                ColorRole::SystemFillSolidNeutral,
                ColorRole::TextFillInverse,
            ),
            InfoBadgeSeverity::Success => (
                ColorRole::SystemFillSuccess,
                ColorRole::TextOnAccentFillPrimary,
            ),
            InfoBadgeSeverity::Caution => (
                ColorRole::SystemFillCaution,
                ColorRole::TextOnAccentFillPrimary,
            ),
            InfoBadgeSeverity::Critical => (
                ColorRole::SystemFillCritical,
                ColorRole::TextOnAccentFillPrimary,
            ),
        };
        let bg = resolve_color_role(bg_role, &theme);
        let fg = resolve_color_role(fg_role, &theme);

        let badge = match self.content {
            InfoBadgeContent::Dot => div().size(px(10.0)).rounded_full().flex_shrink_0().bg(bg),
            InfoBadgeContent::Icon(icon) => div()
                .size(px(16.0))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .bg(bg)
                .text_color(fg)
                .child(Icon::new(icon).size(px(10.0)).color(fg)),
            InfoBadgeContent::Value(raw) => {
                let text = if raw < 0 {
                    SharedString::new_static("0")
                } else if raw > 99 {
                    SharedString::new_static("99+")
                } else {
                    SharedString::from(raw.to_string())
                };
                text_style(
                    div()
                        .min_w(px(16.0))
                        .h(px(16.0))
                        .px(px(4.0))
                        .rounded_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                        .bg(bg),
                    TypeRole::Caption,
                    window,
                    cx,
                )
                .text_size(px(11.0))
                .line_height(px(14.0))
                .text_color(fg)
                .child(text)
            }
        };

        if let Some(id) = self.id {
            let mut host = div()
                .id(id)
                .test_support()
                .flex()
                .role(Role::Status)
                .child(badge);
            if let Some(label) = self.accessibility_label {
                host = host.aria_label(label);
            }
            if let Some(a11y_id) = self.accessibility_id {
                host = host.accessibility_id(a11y_id);
            }
            host.into_any_element()
        } else {
            badge.into_any_element()
        }
    }
}
