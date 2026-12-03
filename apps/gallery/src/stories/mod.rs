//! Story registry for the WinUI 3 Gallery showcase.

pub mod color_rich_text;
pub mod date_time;
pub mod overview;
pub mod window_chrome;

use crate::StoryEntry;

/// Returns all registered Gallery stories in navigation order.
pub fn all_stories() -> &'static [StoryEntry] {
    &[
        overview::ENTRY,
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
