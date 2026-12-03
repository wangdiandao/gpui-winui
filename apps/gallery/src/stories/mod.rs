//! Story registry and route dispatch for all WinUI 3 Gallery interactive `ControlExample` stories.

pub mod basic_input;
pub mod collections;
pub mod color_rich_text;
pub mod date_time;
mod helpers;
pub mod layout;
pub mod media;
pub mod menus_toolbars;
pub mod motion;
pub mod navigation;
pub mod overlays;
pub mod overview;
pub mod scrolling;
pub mod settings;
pub mod surfaces_feedback;
pub mod text_inputs;
pub mod window_chrome;

use gpui::{AnyView, App, Window};

use crate::{
    StoryEntry,
    catalog::{CatalogItem, GalleryCategory},
};

/// Returns all registered Gallery stories in navigation order.
pub fn all_stories() -> &'static [StoryEntry] {
    &[
        overview::ENTRY,
        basic_input::ENTRY,
        collections::ENTRY,
        date_time::ENTRY,
        overlays::ENTRY,
        layout::ENTRY,
        media::ENTRY,
        menus_toolbars::ENTRY,
        motion::ENTRY,
        navigation::ENTRY,
        scrolling::ENTRY,
        surfaces_feedback::ENTRY,
        text_inputs::ENTRY,
        color_rich_text::ENTRY,
        settings::ENTRY,
        window_chrome::ENTRY,
    ]
}

/// Finds a registered story by case-insensitive [`crate::StoryMeta::id`], defaulting to the first story.
pub fn find_story(id: Option<&str>) -> StoryEntry {
    let stories = all_stories();
    if let Some(target) = id
        && let Some(found) = stories
            .iter()
            .copied()
            .find(|entry| entry.meta.id.eq_ignore_ascii_case(target))
    {
        return found;
    }
    stories[0]
}

/// Resolves the canonical interactive story ID for a WinUI-Gallery [`GalleryCategory`].
pub const fn story_id_for_category(category: GalleryCategory) -> &'static str {
    match category {
        GalleryCategory::DesignGuidance => "overview",
        GalleryCategory::BasicInput => "basic-input",
        GalleryCategory::Collections => "collections",
        GalleryCategory::DateAndTime => "date-time",
        GalleryCategory::DialogsAndFlyouts => "overlays",
        GalleryCategory::Layout => "layout",
        GalleryCategory::Media => "media",
        GalleryCategory::MenusAndToolbars => "menus-toolbars",
        GalleryCategory::Motion => "motion",
        GalleryCategory::Navigation => "navigation",
        GalleryCategory::Scrolling => "scrolling",
        GalleryCategory::StatusAndInfo => "surfaces-feedback",
        GalleryCategory::Text => "text-inputs",
        GalleryCategory::WindowingAndSettings => "window-chrome",
    }
}

/// Resolves the canonical interactive story ID for a specific [`CatalogItem`], routing
/// specialized controls (`ColorPicker`, `SettingsCard`, `SettingsExpander`, `ThemeScope`,
/// `ElementSoundPlayer`, etc.) directly to their dedicated `ControlExample` showcase story.
pub fn story_id_for_control(item: &CatalogItem) -> &'static str {
    match item.id {
        "color-picker" => "color-rich-text",
        "settings-card" | "settings-expander" => "settings",
        "theme-scope" => "overview",
        "sound" => "motion",
        "parallax-view" => "media",
        _ => story_id_for_category(item.category),
    }
}

/// Constructs the interactive `ControlExample` story view for `category`.
pub fn build_category_story(
    category: GalleryCategory,
    window: &mut Window,
    cx: &mut App,
) -> AnyView {
    (find_story(Some(story_id_for_category(category))).build)(window, cx)
}

/// Constructs the interactive `ControlExample` story view for a specific [`CatalogItem`].
pub fn build_control_story(item: &CatalogItem, window: &mut Window, cx: &mut App) -> AnyView {
    (find_story(Some(story_id_for_control(item))).build)(window, cx)
}
