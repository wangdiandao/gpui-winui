use gpui::{
    App, ElementId, ImageSource, InteractiveElement, IntoElement, ObjectFit, ParentElement, Pixels,
    RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, StyledImage as _, Window,
    div, img, px,
};
use gpui_base::{Avatar, AvatarFallback, TestSupportExt as _};
use gpui_winui_foundation::{
    ColorRole, Direction, TypeRole, current_winui_theme, resolve_color_role, text_style,
};
use gpui_winui_icons::IconName;

use crate::{display::Icon, feedback::InfoBadge};

fn derive_initials(name: &str) -> Option<SharedString> {
    let words: Vec<&str> = name.split_whitespace().filter(|w| !w.is_empty()).collect();
    match words.as_slice() {
        [] => None,
        [single] => single
            .chars()
            .next()
            .map(|c| SharedString::from(c.to_uppercase().to_string())),
        [first, .., last] => {
            let mut out = String::new();
            if let Some(c) = first.chars().next() {
                out.extend(c.to_uppercase());
            }
            if let Some(c) = last.chars().next() {
                out.extend(c.to_uppercase());
            }
            (!out.is_empty()).then(|| SharedString::from(out))
        }
    }
}

/// Circular WinUI 3 contact/user avatar (`24`–`96 epx`) backed by `gpui_base::Avatar`.
///
/// Renders in priority order: image (`ObjectFit::Cover`) → explicit/derived initials → default
/// person silhouette, with an optional anchored [`InfoBadge`] and `Role::Image` semantics.
#[derive(IntoElement)]
pub struct PersonPicture {
    id: ElementId,
    size: Pixels,
    image: Option<ImageSource>,
    display_name: Option<SharedString>,
    initials: Option<SharedString>,
    badge: Option<InfoBadge>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
}

impl PersonPicture {
    /// Creates a [`PersonPicture`] with a stable [`ElementId`] and default `48 epx` diameter.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            size: px(48.0),
            image: None,
            display_name: None,
            initials: None,
            badge: None,
            accessibility_label: None,
            accessibility_id: None,
        }
    }

    /// Sets the circular diameter clamped to WinUI 3's `24..=96 epx` range (defaults to `48 epx`).
    pub fn size(mut self, diameter: impl Into<Pixels>) -> Self {
        let clamped = f32::from(diameter.into()).clamp(24.0, 96.0);
        self.size = px(clamped);
        self
    }

    /// Sets the profile photo rendered with `ObjectFit::Cover`.
    pub fn image(mut self, source: impl Into<ImageSource>) -> Self {
        self.image = Some(source.into());
        self
    }

    /// Sets the contact's display name (used to derive initials and default accessible label).
    pub fn display_name(mut self, name: impl Into<SharedString>) -> Self {
        self.display_name = Some(name.into());
        self
    }

    /// Explicitly overrides the fallback initials (for example, `"AL"`).
    pub fn initials(mut self, initials: impl Into<SharedString>) -> Self {
        self.initials = Some(initials.into());
        self
    }

    /// Attaches an optional status or count [`InfoBadge`] at the bottom-end corner.
    pub fn badge(mut self, badge: InfoBadge) -> Self {
        self.badge = Some(badge);
        self
    }

    /// Sets the accessible name exposed to Windows UIA / AccessKit (`Role::Image`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` exposed via AccessKit `author_id`.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

impl RenderOnce for PersonPicture {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let diameter = self.size;
        let bg = resolve_color_role(ColorRole::ControlFillSecondary, &theme);
        let border = resolve_color_role(ColorRole::CardStrokeDefault, &theme);
        let fg = resolve_color_role(ColorRole::TextFillPrimary, &theme);
        let icon_fg = resolve_color_role(ColorRole::TextFillSecondary, &theme);

        let effective_label = self
            .accessibility_label
            .or_else(|| self.display_name.clone())
            .unwrap_or_else(|| SharedString::new_static("Person picture"));

        let resolved_initials = self
            .initials
            .filter(|s| !s.trim().is_empty())
            .or_else(|| self.display_name.as_deref().and_then(derive_initials));

        let circle_content = if let Some(source) = self.image {
            div()
                .size_full()
                .rounded_full()
                .overflow_hidden()
                .child(img(source).size_full().object_fit(ObjectFit::Cover))
                .into_any_element()
        } else {
            let fallback_inner = if let Some(initials) = resolved_initials {
                let font_size = px((f32::from(diameter) * 0.38).clamp(10.0, 36.0));
                text_style(
                    div().flex().items_center().justify_center().size_full(),
                    TypeRole::BodyStrong,
                    window,
                    cx,
                )
                .text_size(font_size)
                .line_height(font_size)
                .text_color(fg)
                .child(initials)
                .into_any_element()
            } else {
                let icon_size = px((f32::from(diameter) * 0.5).clamp(14.0, 48.0));
                Icon::new(IconName::Person)
                    .size(icon_size)
                    .color(icon_fg)
                    .into_any_element()
            };

            Avatar::new()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .fallback(
                    AvatarFallback::new()
                        .size_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(fallback_inner),
                )
                .into_any_element()
        };

        let mut host = div()
            .id(self.id)
            .test_support()
            .role(Role::Image)
            .aria_label(effective_label)
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .size(diameter);

        if let Some(a11y_id) = self.accessibility_id {
            host = host.accessibility_id(a11y_id);
        }

        let circle = div()
            .size(diameter)
            .rounded_full()
            .overflow_hidden()
            .bg(bg)
            .border_1()
            .border_color(border)
            .flex()
            .items_center()
            .justify_center()
            .child(circle_content);

        host = host.child(circle);

        if let Some(badge) = self.badge {
            let mut badge_anchor = div().absolute().bottom(px(-2.0));
            badge_anchor = match theme.layout.direction {
                Direction::Ltr => badge_anchor.right(px(-2.0)),
                Direction::Rtl => badge_anchor.left(px(-2.0)),
            };
            host = host.child(badge_anchor.child(badge));
        }

        host
    }
}
