//! Story registry for the WinUI 3 Gallery showcase.

pub mod basic_input;
pub mod collections;
pub mod color_rich_text;
pub mod date_time;
pub mod menus_toolbars;
pub mod navigation;
pub mod overlays;
pub mod overview;
pub mod settings;
pub mod surfaces_feedback;
pub mod text_inputs;
pub mod window_chrome;

use crate::StoryEntry;

/// Returns all registered Gallery stories in navigation order.
pub fn all_stories() -> &'static [StoryEntry] {
    &[
        overview::ENTRY,
        basic_input::ENTRY,
        text_inputs::ENTRY,
        surfaces_feedback::ENTRY,
        overlays::ENTRY,
        navigation::ENTRY,
        collections::ENTRY,
        menus_toolbars::ENTRY,
        settings::ENTRY,
        date_time::ENTRY,
        color_rich_text::ENTRY,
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
