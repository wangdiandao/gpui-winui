//! `PersonPicture`.
//!
//! Port of `DefaultPersonPictureStyle` in `controls/dev/PersonPicture/PersonPicture.xaml`
//! with the behavior of `PersonPicture.cpp` and `InitialsGenerator.cpp`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`): an ellipse with the
//! profile picture, the initials, or a placeholder glyph. The control stays circular
//! (`OnSizeChanged` enforces equal width and height) and its text is 42% of its size.

use gpui::{
    App, ImageSource, InteractiveElement as _, IntoElement, ObjectFit, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement as _, Styled, StyledImage as _, Window, div, img, px,
};
use gpui_winui_core::{
    paint::{Chrome, hsla},
    text::TextSpec,
    theme,
};
use gpui_winui_theme::{CornerRadius, Thickness, keys};

use crate::common::{presenter::chrome_layer, style::StyleExt};

/// `NoPhotoOrInitials`: the "Contact" glyph.
const CONTACT_GLYPH: char = '\u{E77B}';
/// `Group`: the "People" glyph.
const PEOPLE_GLYPH: char = '\u{E716}';
/// `OnSizeChanged`: the initials are 42% of the control.
const FONT_SIZE_RATIO: f32 = 0.42;

/// A WinUI `PersonPicture`: a round avatar with a photo, initials, or a placeholder.
#[derive(IntoElement)]
pub struct PersonPicture {
    id: gpui::ElementId,
    width: Option<f32>,
    height: Option<f32>,
    profile_picture: Option<ImageSource>,
    display_name: Option<SharedString>,
    initials: Option<SharedString>,
    is_group: bool,
}

impl PersonPicture {
    /// A picture with no person information (the placeholder glyph).
    pub fn new(id: impl Into<gpui::ElementId>) -> Self {
        Self {
            id: id.into(),
            width: None,
            height: None,
            profile_picture: None,
            display_name: None,
            initials: None,
            is_group: false,
        }
    }

    /// Sets `Width` and `Height`.
    pub fn size(mut self, size: f32) -> Self {
        self.width = Some(size);
        self.height = Some(size);
        self
    }

    /// Sets `Width`; the control stays circular at the smaller of its width and height.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Sets `Height`; the control stays circular at the smaller of its width and height.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// `ProfilePicture`.
    pub fn profile_picture(mut self, source: impl Into<ImageSource>) -> Self {
        self.profile_picture = Some(source.into());
        self
    }

    /// `DisplayName`; its initials are shown when there is no picture.
    pub fn display_name(mut self, name: impl Into<SharedString>) -> Self {
        self.display_name = Some(name.into());
        self
    }

    /// `Initials`, which take precedence over the display name.
    pub fn initials(mut self, initials: impl Into<SharedString>) -> Self {
        self.initials = Some(initials.into());
        self
    }

    /// `IsGroup`.
    pub fn group(mut self, is_group: bool) -> Self {
        self.is_group = is_group;
        self
    }
}

/// `InitialsGenerator::InitialsFromDisplayName`.
pub fn initials_from_display_name(name: &str) -> String {
    // `GetCharacterType`: only names in the standard (alphabetic, non-symbolic) set
    // produce initials.
    let standard = name
        .chars()
        .all(|c| (c as u32) < 0x0530 || c.is_whitespace());
    if !standard {
        return String::new();
    }
    // `StripTrailingBrackets`.
    let mut name = name.trim_end().to_owned();
    for (open, close) in [('{', '}'), ('(', ')'), ('[', ']')] {
        if name.ends_with(close)
            && let Some(start) = name.rfind(open)
            && start > 0
        {
            name.truncate(start);
            break;
        }
    }
    let words: Vec<&str> = name.split(' ').filter(|w| !w.is_empty()).collect();
    let first = |word: &str| -> String {
        // `GetFirstFullCharacter`: skip ASCII punctuation, keep combining marks.
        let chars: Vec<char> = word.chars().collect();
        let mut start = chars
            .iter()
            .position(|c| !matches!(*c as u32, 0x21..=0x2F | 0x3A..=0x40 | 0x7B..=0x7E))
            .unwrap_or(0);
        if start >= chars.len() {
            start = 0;
        }
        let mut end = start + 1;
        while end < chars.len() && matches!(chars[end] as u32, 0x0300..=0x036F) {
            end += 1;
        }
        chars[start..end.min(chars.len())].iter().collect()
    };
    let result = match words.as_slice() {
        [] => String::new(),
        [only] => first(only),
        [head, .., last] => first(head) + &first(last),
    };
    result.to_uppercase()
}

impl RenderOnce for PersonPicture {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let style = theme.control_style("PersonPicture", None);
        // `OnSizeChanged`: both dimensions take the smaller one.
        let width = self
            .width
            .or_else(|| style.number("Width").map(|w| w as f32))
            .unwrap_or_default();
        let height = self
            .height
            .or_else(|| style.number("Height").map(|h| h as f32))
            .unwrap_or_default();
        let size = width.min(height);
        let radius = CornerRadius::uniform(size / 2.0);
        let initials = self
            .initials
            .map(|i| i.to_string())
            .filter(|i| !i.is_empty())
            .or_else(|| {
                self.display_name
                    .as_deref()
                    .map(initials_from_display_name)
                    .filter(|i| !i.is_empty())
            });
        let font_size = (size * FONT_SIZE_RATIO).max(1.0);
        // `CommonStates`: Group, Photo, Initials, or NoPhotoOrInitials.
        let (text, spec) = if self.is_group {
            (
                PEOPLE_GLYPH.to_string(),
                TextSpec::symbol(&theme, font_size),
            )
        } else if let Some(initials) = initials {
            let weight = style
                .get("FontWeight")
                .and_then(|v| v.font_weight())
                .map_or(600.0, |w| f32::from(w.0));
            let family = match theme.resolve(keys::CONTENT_CONTROL_THEME_FONT_FAMILY) {
                gpui_winui_theme::ResourceValue::FontFamily(family) => family,
                _ => "XamlAutoFontFamily",
            };
            (initials, TextSpec::new(family, font_size, weight))
        } else {
            (
                CONTACT_GLYPH.to_string(),
                TextSpec::symbol(&theme, font_size),
            )
        };
        let label: SharedString = self.display_name.clone().unwrap_or_else(|| "Person".into());
        let mut root = div()
            .id(self.id)
            .role(gpui::Role::Image)
            .aria_label(label)
            .relative()
            .flex_none()
            .size(px(size))
            .flex()
            .items_center()
            .justify_center()
            .child(chrome_layer(Chrome {
                background: style
                    .brush("Background")
                    .unwrap_or_else(|| theme.brush(keys::PERSON_PICTURE_ELLIPSE_FILL_THEME_BRUSH)),
                background_sizing: Default::default(),
                border_brush: style
                    .brush("BorderBrush")
                    .unwrap_or_else(|| theme.brush(keys::PERSON_PICTURE_ELLIPSE_FILL_STROKE_BRUSH)),
                border_thickness: style
                    .thickness("BorderThickness")
                    .unwrap_or_else(|| Thickness::uniform(0.0)),
                corner_radius: radius,
            }))
            .child(
                div()
                    .font(spec.font())
                    .text_size(spec.size)
                    .line_height(spec.line_height(window))
                    .text_color(hsla(
                        style
                            .brush("Foreground")
                            .map(|b| b.representative_color())
                            .unwrap_or_else(|| {
                                theme.color(keys::PERSON_PICTURE_FOREGROUND_THEME_BRUSH)
                            }),
                    ))
                    .child(text),
            );
        if let Some(picture) = self.profile_picture {
            // `Photo`: an `ImageBrush` with `Stretch="UniformToFill"` over the ellipse.
            root = root.child(
                img(picture)
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Cover)
                    .rounded(px(size / 2.0)),
            );
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::initials_from_display_name;

    #[test]
    fn initials_follow_initials_generator() {
        assert_eq!(initials_from_display_name("Jane Doe"), "JD");
        assert_eq!(initials_from_display_name("jordan"), "J");
        assert_eq!(initials_from_display_name("John Smith (OSG)"), "JS");
        assert_eq!(initials_from_display_name("John -Smith"), "JS");
        assert_eq!(initials_from_display_name("   "), "");
        assert_eq!(initials_from_display_name("王小明"), "");
    }
}
