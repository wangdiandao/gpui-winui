//! Story registry for the WinUI 3 Gallery showcase.

pub mod basic_input;
pub mod navigation;
pub mod overlays;
pub mod overview;
pub mod surfaces_feedback;
pub mod text_inputs;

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
