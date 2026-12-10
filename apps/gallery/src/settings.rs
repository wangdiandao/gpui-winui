//! Port of WinUI-Gallery `Helpers/SettingsHelper`: recently visited and favorite
//! samples, the app theme, and the navigation style, kept in a JSON file in the
//! user's local application data directory.

use std::path::PathBuf;

use gpui::{App, Global};
use gpui_winui::{RequestedTheme, set_requested_theme};
use serde::{Deserialize, Serialize};

/// `SettingsHelper.MaxRecentlyVisitedSamples`.
pub const MAX_RECENTLY_VISITED_SAMPLES: usize = 7;

/// The persisted settings.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Identifiers of recently visited items, most recent first.
    pub recently_visited: Vec<String>,
    /// Identifiers of favorite items.
    pub favorites: Vec<String>,
    /// `ThemeHelper.RootTheme`: `Light`, `Dark`, or `Default`.
    pub theme: String,
    /// `NavigationOrientationHelper.IsLeftMode` inverted: the pane is at the top.
    pub navigation_top: bool,
}

impl Global for Settings {}

impl Settings {
    /// The requested theme.
    pub fn requested_theme(&self) -> RequestedTheme {
        match self.theme.as_str() {
            "Light" => RequestedTheme::Light,
            "Dark" => RequestedTheme::Dark,
            _ => RequestedTheme::Default,
        }
    }
}

fn path() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("XDG_DATA_HOME").map(PathBuf::from))
        .or_else(|| {
            std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"))
        })?;
    Some(base.join("gpui-winui-gallery").join("settings.json"))
}

/// Loads the settings into a global and applies the theme.
pub fn init(cx: &mut App) {
    let settings: Settings = path()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    set_requested_theme(settings.requested_theme(), cx);
    cx.set_global(settings);
}

/// The current settings.
pub fn get(cx: &App) -> &Settings {
    cx.global::<Settings>()
}

/// Changes the settings and saves them.
pub fn update(cx: &mut App, change: impl FnOnce(&mut Settings)) {
    if !cx.has_global::<Settings>() {
        cx.set_global(Settings::default());
    }
    let settings = cx.global_mut::<Settings>();
    change(settings);
    let text = serde_json::to_string_pretty(settings);
    if let (Some(path), Ok(text)) = (path(), text) {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(path, text);
    }
}

/// `UpdateRecentlyVisited(items => items.AddAsFirst(id, MaxRecentlyVisitedSamples))`.
pub fn visit(unique_id: &str, cx: &mut App) {
    update(cx, |settings| {
        settings.recently_visited.retain(|id| id != unique_id);
        settings.recently_visited.insert(0, unique_id.to_owned());
        settings
            .recently_visited
            .truncate(MAX_RECENTLY_VISITED_SAMPLES);
    });
}

/// Whether the item is a favorite.
pub fn is_favorite(unique_id: &str, cx: &App) -> bool {
    cx.try_global::<Settings>()
        .is_some_and(|settings| settings.favorites.iter().any(|id| id == unique_id))
}

/// Adds or removes a favorite.
pub fn set_favorite(unique_id: &str, favorite: bool, cx: &mut App) {
    update(cx, |settings| {
        settings.favorites.retain(|id| id != unique_id);
        if favorite {
            settings.favorites.push(unique_id.to_owned());
        }
    });
}
