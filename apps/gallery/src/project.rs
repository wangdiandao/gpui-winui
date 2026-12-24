//! This project's name, icon, version, and repository, and the repository files the item
//! pages link to.

use std::path::{Path, PathBuf};

use crate::samples;

/// The app name, `AppTitleName` in WinUI-Gallery.
pub const APP_TITLE_NAME: &str = "GPUI WinUI Gallery";

/// The Gallery's version, shared by every crate of the workspace.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The project name and version, in the place of `VersionHelper.WinAppSdkDetails`.
pub const PROJECT_DETAILS: &str = concat!("GPUI WinUI ", env!("CARGO_PKG_VERSION"));

/// The repository URL.
pub const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");

/// The project icon for a square of `size` logical pixels. Up to 24 device pixels it is
/// the simplified drawing, as in the executable's icon.
pub fn icon(size: f32, scale_factor: f32) -> PathBuf {
    let file = if size * scale_factor <= 24.0 {
        "gpui-winui-small.svg"
    } else {
        "gpui-winui.svg"
    };
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/icon")).join(file)
}

/// The URL of a repository file on the `main` branch.
pub fn file_url(path: &str) -> String {
    format!("{REPOSITORY}/blob/main/{path}")
}

/// The Rust source file of a registered sample page, relative to the repository root.
pub fn page_source(unique_id: &str) -> Option<String> {
    let group = samples::group(unique_id)?;
    let file = match unique_id {
        "Windowing" => "window".to_owned(),
        _ => snake_case(unique_id.strip_prefix("Accessibility").unwrap_or(unique_id)),
    };
    Some(format!("apps/gallery/src/samples/{group}/{file}.rs"))
}

/// The Rust source file of the control a registered page shows, relative to the
/// repository root. `None` for pages about a topic instead of a control.
pub fn control_source(unique_id: &str) -> Option<String> {
    let group = samples::group(unique_id)?;
    let file = match unique_id {
        "AppWindow" => return Some("crates/core/src/app_window.rs".to_owned()),
        "SystemBackdrops" => return Some("crates/core/src/root.rs".to_owned()),
        "ThemeShadow" => return Some("crates/core/src/shadow.rs".to_owned()),
        "MenuFlyout" => return Some("crates/controls/src/dialogs_flyouts/menu_flyout.rs".into()),
        "Acrylic" | "CompactSizing" | "Windowing" => return None,
        _ if matches!(group, "accessibility" | "design" | "motion" | "system") => return None,
        "GridView" => "list_view".to_owned(),
        "ItemsRepeater" => "items_view".to_owned(),
        "Line" | "Shape" => "shapes".to_owned(),
        "StandardUICommand" | "XamlUICommand" => "ui_command".to_owned(),
        "ToggleSplitButton" => "split_button".to_owned(),
        _ => snake_case(unique_id),
    };
    Some(format!("crates/controls/src/{group}/{file}.rs"))
}

/// `StandardUICommand` to `standard_ui_command`.
fn snake_case(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    let mut out = String::new();
    for (index, &c) in chars.iter().enumerate() {
        let word_start = index > 0
            && c.is_uppercase()
            && (chars[index - 1].is_lowercase()
                || chars.get(index + 1).is_some_and(|next| next.is_lowercase()));
        if word_start {
            out.push('_');
        }
        out.extend(c.to_lowercase());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_links_to_existing_files() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for (id, _) in samples::pages() {
            let page = page_source(id).expect("a registered page has a source file");
            assert!(root.join(&page).is_file(), "{id}: {page} does not exist");
            if let Some(control) = control_source(id) {
                assert!(
                    root.join(&control).is_file(),
                    "{id}: {control} does not exist"
                );
            }
        }
        for path in ["LICENSE", "THIRD_PARTY_NOTICES.md"] {
            assert!(root.join(path).is_file(), "{path} does not exist");
        }
    }

    #[test]
    fn icon_follows_the_device_size() {
        let small = icon(16.0, 1.5);
        let regular = icon(16.0, 2.0);
        assert!(small.ends_with("gpui-winui-small.svg") && small.is_file());
        assert!(regular.ends_with("gpui-winui.svg") && regular.is_file());
    }

    #[test]
    fn links_point_to_this_repository() {
        assert_eq!(
            file_url(&control_source("ToggleSplitButton").unwrap()),
            "https://github.com/wangdiandao/gpui-winui/blob/main/crates/controls/src/basic_input/split_button.rs"
        );
        assert_eq!(
            page_source("StandardUICommand").unwrap(),
            "apps/gallery/src/samples/menus_toolbars/standard_ui_command.rs"
        );
        assert_eq!(control_source("Typography"), None);
        assert_eq!(page_source("NotRegistered"), None);
    }
}
