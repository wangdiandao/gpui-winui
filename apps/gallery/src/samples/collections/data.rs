//! Sample data shared by the Collections pages: `Contact` (ListViewPage.xaml.cs),
//! `CustomDataObject` (ConnectedAnimationPage.xaml.cs), and small template helpers.

use std::path::{Path, PathBuf};

use gpui::{
    App, Div, ImageSource, Img, IntoElement, ObjectFit, ParentElement, SharedString, Styled,
    StyledImage, Window, div, img,
};
use gpui_winui::{
    active_theme,
    text::{TextSpec, TypeRamp},
};

use crate::catalog::GALLERY_ROOT;

/// `Contact`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Contact {
    pub first_name: SharedString,
    pub last_name: SharedString,
    pub company: SharedString,
}

impl Contact {
    pub fn new(first: &str, last: &str, company: &str) -> Self {
        Self {
            first_name: first.to_owned().into(),
            last_name: last.to_owned().into(),
            company: company.to_owned().into(),
        }
    }

    /// `Name`.
    pub fn name(&self) -> SharedString {
        format!("{} {}", self.first_name, self.last_name).into()
    }

    /// `Contact.GetContactsAsync`: three lines per contact in `Contacts.txt`.
    pub fn all() -> Vec<Contact> {
        let text = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../third_party/WinUI-Gallery/WinUIGallery/Assets/SampleMedia/Contacts.txt"
        ));
        let lines: Vec<&str> = text.lines().map(str::trim).collect();
        lines
            .as_chunks::<3>()
            .0
            .iter()
            .map(|chunk| Contact::new(chunk[0], chunk[1], chunk[2]))
            .collect()
    }
}

/// `CustomDataObject`.
#[derive(Clone, Debug)]
pub struct DataObject {
    pub title: SharedString,
    pub image: PathBuf,
    pub views: SharedString,
    pub likes: SharedString,
    pub description: SharedString,
}

const DUMMY_TEXTS: [&str; 8] = [
    "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Integer id facilisis lectus. Cras nec convallis ante, quis pulvinar tellus. Integer dictum accumsan pulvinar. Pellentesque eget enim sodales sapien vestibulum consequat.",
    "Nullam eget mattis metus. Donec pharetra, tellus in mattis tincidunt, magna ipsum gravida nibh, vitae lobortis ante odio vel quam.",
    "Quisque accumsan pretium ligula in faucibus. Mauris sollicitudin augue vitae lorem cursus condimentum quis ac mauris. Pellentesque quis turpis non nunc pretium sagittis. Nulla facilisi. Maecenas eu lectus ante. Proin eleifend vel lectus non tincidunt. Fusce condimentum luctus nisi, in elementum ante tincidunt nec.",
    "Aenean in nisl at elit venenatis blandit ut vitae lectus. Praesent in sollicitudin nunc. Pellentesque justo augue, pretium at sem lacinia, scelerisque semper erat. Ut cursus tortor at metus lacinia dapibus.",
    "Ut consequat magna luctus justo egestas vehicula. Integer pharetra risus libero, et posuere justo mattis et.",
    "Proin malesuada, libero vitae aliquam venenatis, diam est faucibus felis, vitae efficitur erat nunc non mauris. Suspendisse at sodales erat.",
    "Aenean vulputate, turpis non tincidunt ornare, metus est sagittis erat, id lobortis orci odio eget quam. Suspendisse ex purus, lobortis quis suscipit a, volutpat vitae turpis.",
    "Duis facilisis, quam ut laoreet commodo, elit ex aliquet massa, non varius tellus lectus et nunc. Donec vitae risus ut ante pretium semper. Phasellus consectetur volutpat orci, eu dapibus turpis. Fusce varius sapien eu mattis pharetra.",
];

impl DataObject {
    /// `CustomDataObject.GetDataObjects(includeAllItems)`. Views and likes are random
    /// upstream; a fixed sequence keeps the page stable.
    pub fn all(include_all_items: bool) -> Vec<DataObject> {
        let count = if include_all_items { 13 } else { 8 };
        let mut seed: u32 = 0x2545_F491;
        let mut next = |low: u32, high: u32| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            low + seed % (high - low)
        };
        (0..count)
            .map(|i| DataObject {
                title: format!("Item {}", i + 1).into(),
                image: media(&format!("LandscapeImage{}.jpg", i + 1)),
                views: next(100, 999).to_string().into(),
                likes: next(10, 99).to_string().into(),
                description: DUMMY_TEXTS[i % DUMMY_TEXTS.len()].into(),
            })
            .collect()
    }

    /// The image's width / height.
    pub fn aspect_ratio(&self) -> f32 {
        image_size(&self.image)
            .map(|(w, h)| w as f32 / h.max(1) as f32)
            .unwrap_or(1.5)
    }
}

/// A file under `Assets/SampleMedia`.
pub fn media(name: &str) -> PathBuf {
    Path::new(GALLERY_ROOT)
        .join("Assets/SampleMedia")
        .join(name)
}

/// An `Image` with `Stretch="UniformToFill"`.
pub fn fill_image(path: impl Into<ImageSource>) -> Img {
    img(path).object_fit(ObjectFit::Cover)
}

/// A `TextBlock` with a type ramp style.
pub fn text(ramp: TypeRamp, content: impl Into<SharedString>, window: &Window, cx: &App) -> Div {
    let spec = TextSpec::ramp(active_theme(cx), ramp);
    div()
        .font(spec.font())
        .text_size(spec.size)
        .line_height(spec.line_height(window))
        .child(content.into())
}

/// `OutputTextBlockStyle`: `BodyTextBlockStyle` with `Margin="8,8,0,0"`.
pub fn output(content: impl Into<SharedString>, window: &Window, cx: &App) -> impl IntoElement {
    text(TypeRamp::Body, content, window, cx)
        .mt(gpui::px(8.0))
        .ml(gpui::px(8.0))
}

/// A `RichTextBlock` `Paragraph` that may start with a `Bold` run.
pub fn paragraph(bold: Option<&'static str>, rest: &'static str) -> impl IntoElement {
    let text = match bold {
        Some(bold) => format!("{bold} {rest}"),
        None => rest.to_owned(),
    };
    let highlights = bold.map(|bold| {
        (
            0..bold.len(),
            gpui::HighlightStyle {
                font_weight: Some(gpui::FontWeight::BOLD),
                ..Default::default()
            },
        )
    });
    div().child(gpui::StyledText::new(text).with_highlights(highlights))
}

/// Reads the pixel size of a JPEG or PNG file from its header.
pub fn image_size(path: &Path) -> Option<(u32, u32)> {
    let bytes = std::fs::read(path).ok()?;
    if bytes.starts_with(b"\x89PNG") && bytes.len() >= 24 {
        let w = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
        let h = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
        return Some((w, h));
    }
    let mut i = 2;
    while i + 9 < bytes.len() {
        if bytes[i] != 0xFF {
            return None;
        }
        let marker = bytes[i + 1];
        let length = u16::from_be_bytes([bytes[i + 2], bytes[i + 3]]) as usize;
        if (0xC0..=0xCF).contains(&marker) && !matches!(marker, 0xC4 | 0xC8 | 0xCC) {
            let h = u16::from_be_bytes([bytes[i + 5], bytes[i + 6]]) as u32;
            let w = u16::from_be_bytes([bytes[i + 7], bytes[i + 8]]) as u32;
            return Some((w, h));
        }
        i += 2 + length;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contacts_and_images_load() {
        let contacts = Contact::all();
        assert!(contacts.len() > 20);
        assert_eq!(contacts[0].name(), "Kendall Collins");
        let objects = DataObject::all(true);
        assert_eq!(objects.len(), 13);
        assert!(image_size(&objects[0].image).is_some());
    }
}
