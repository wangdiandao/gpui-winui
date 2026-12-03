//! Reusable WinUI 3 Gallery story registry and shell harness (`gpui_winui_story`).
#![warn(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]

pub mod shell;
pub mod stories;

use gpui::{AnyView, App, Window};
use gpui_winui::IconName;

/// Static metadata describing one interactive Gallery story.
#[derive(Clone, Copy, Debug)]
pub struct StoryMeta {
    /// Stable lowercase identifier used for CLI launch (`gpui-winui-gallery <id>`) and `accessibility_id`.
    pub id: &'static str,
    /// Human-readable story title shown in the sidebar and page header.
    pub title: &'static str,
    /// Sidebar category group name (e.g. `"Fundamentals"`, `"Basic Input"`, `"Navigation"`).
    pub category: &'static str,
    /// Built-in Fluent icon displayed beside the story title.
    pub icon: IconName,
    /// Short summary rendered below the page title.
    pub description: &'static str,
}

/// Registered Gallery story entry pairing metadata with a GPUI view constructor.
#[derive(Clone, Copy)]
pub struct StoryEntry {
    /// Story metadata.
    pub meta: StoryMeta,
    /// Factory constructing the story's retained GPUI view.
    pub build: fn(&mut Window, &mut App) -> AnyView,
}
