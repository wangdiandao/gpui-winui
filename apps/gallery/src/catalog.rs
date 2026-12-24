//! The WinUI-Gallery catalog (`SampleSupport/Data/ControlInfoData.json`) and sample
//! definitions (`Samples/**/*.txt`), read from the vendored WinUI-Gallery v3.0.4.

use std::sync::OnceLock;

use serde::Deserialize;

/// Root of the vendored WinUI-Gallery project.
pub const GALLERY_ROOT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../third_party/WinUI-Gallery/WinUIGallery"
);

const CONTROL_INFO: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../third_party/WinUI-Gallery/WinUIGallery/SampleSupport/Data/ControlInfoData.json"
));

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Data {
    groups: Vec<Group>,
}

/// A catalog group, such as "Basic input".
#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Group {
    /// Identifier.
    pub unique_id: String,
    /// Display title.
    pub title: String,
    /// Segoe Fluent Icons glyph for the navigation item.
    #[serde(default)]
    pub icon_glyph: Option<String>,
    /// Whether the group is a special section (shown above "Controls").
    #[serde(default)]
    pub is_special_section: bool,
    /// Items in catalog order.
    #[serde(default)]
    pub items: Vec<Item>,
}

/// A documentation link.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Doc {
    /// Link title.
    pub title: String,
    /// Link target.
    pub uri: String,
}

/// A catalog item: one control or topic page.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Item {
    /// Identifier, used for navigation and deep links.
    pub unique_id: String,
    /// Display title.
    pub title: String,
    /// One-line subtitle.
    #[serde(default)]
    pub subtitle: String,
    /// Page description.
    #[serde(default)]
    pub description: String,
    /// `ms-appx:///Assets/...` image path.
    #[serde(default)]
    pub image_path: String,
    /// The API namespace shown in the page header.
    #[serde(default)]
    pub api_namespace: String,
    /// Base classes shown in the page header.
    #[serde(default)]
    pub base_classes: Vec<String>,
    /// Documentation links.
    #[serde(default)]
    pub docs: Vec<Doc>,
    /// Related control identifiers.
    #[serde(default)]
    pub related_controls: Vec<String>,
    /// Search tags.
    #[serde(default)]
    pub tags: Vec<String>,
    /// Marked "New".
    #[serde(default)]
    pub is_new: bool,
    /// Marked "Updated".
    #[serde(default)]
    pub is_updated: bool,
    /// Marked "Preview".
    #[serde(default)]
    pub is_preview: bool,
    /// Uses an experimental Windows App SDK API.
    #[serde(default)]
    pub is_experimental: bool,
    /// Path of the control's source in the WinUI repository, relative to
    /// `controls/dev` (`PageHeader.SetControlSourceLink`).
    #[serde(default)]
    pub source_path: String,
}

impl Item {
    /// The local file for `ImagePath`.
    pub fn image_file(&self) -> Option<std::path::PathBuf> {
        let relative = self.image_path.strip_prefix("ms-appx:///")?;
        Some(std::path::Path::new(GALLERY_ROOT).join(relative))
    }
}

/// The catalog, parsed once.
pub fn groups() -> &'static [Group] {
    static DATA: OnceLock<Vec<Group>> = OnceLock::new();
    DATA.get_or_init(|| {
        let data: Data = serde_json::from_str(CONTROL_INFO.trim_start_matches('\u{feff}'))
            .expect("vendored ControlInfoData.json parses");
        data.groups
    })
}

/// Finds an item by its identifier.
pub fn item(unique_id: &str) -> Option<&'static Item> {
    groups()
        .iter()
        .flat_map(|group| &group.items)
        .find(|item| item.unique_id == unique_id)
}

/// Includes a vendored sample definition (`Samples/<path>`) at compile time, with the
/// calling file as the example's Rust source.
#[macro_export]
macro_rules! sample_definition {
    ($path:literal) => {
        $crate::catalog::SampleDefinition::parse(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../third_party/WinUI-Gallery/WinUIGallery/Samples/",
            $path
        )))
        // `file!()` is the file of the macro call, relative to the workspace root.
        .with_source(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../",
            file!()
        )))
    };
}

/// The sections of a WinUI-Gallery sample definition file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SampleDefinition {
    /// The `--- header` section: the example's heading.
    pub header: String,
    /// The `--- xaml` section.
    pub xaml: String,
    /// The `--- c#` section.
    pub csharp: String,
    /// The Rust file that ports the example.
    pub source: &'static str,
}

impl SampleDefinition {
    /// Parses `--- header`, `--- xaml`, and `--- c#` sections.
    pub fn parse(text: &str) -> Self {
        let mut definition = Self::default();
        let mut current: Option<&mut String> = None;
        for line in text.trim_start_matches('\u{feff}').lines() {
            match line.trim_end() {
                "--- header" => current = Some(&mut definition.header),
                "--- xaml" => current = Some(&mut definition.xaml),
                "--- c#" => current = Some(&mut definition.csharp),
                _ => {
                    if let Some(section) = current.as_deref_mut() {
                        if !section.is_empty() {
                            section.push('\n');
                        }
                        section.push_str(line);
                    }
                }
            }
        }
        definition.header = definition.header.trim().to_owned();
        definition
    }

    /// Sets the Rust source.
    pub fn with_source(mut self, source: &'static str) -> Self {
        self.source = source;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_parses_and_finds_items() {
        assert!(groups().iter().any(|group| group.title == "Basic input"));
        let button = item("Button").expect("Button item");
        assert_eq!(button.title, "Button");
        assert!(button.image_file().is_some_and(|path| path.exists()));
    }

    #[test]
    fn sample_definitions_split_sections() {
        let definition = sample_definition!("Button/ButtonSimple.txt");
        assert_eq!(definition.header, "A simple Button with text content.");
        assert!(definition.xaml.contains("<Button"));
        // The source is the file that calls the macro: this one.
        assert_eq!(definition.source, include_str!("catalog.rs"));
    }
}
