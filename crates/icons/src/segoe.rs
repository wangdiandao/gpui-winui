//! Unicode codepoint constants for the Windows `Segoe Fluent Icons` font.
//!
//! These constants allow Windows applications using `FontIcon` to reference
//! OS-installed Fluent glyphs without bundling any proprietary font files.
//! On non-Windows platforms—or whenever consistent cross-platform vector
//! rendering is preferred—use [`crate::IconName`] SVG assets instead.
//!
//! Codepoints follow Microsoft's official Segoe Fluent Icons specification:
//! <https://learn.microsoft.com/en-us/windows/apps/design/style/segoe-fluent-icons-font>.

/// Recommended Windows 11 system glyph font family name.
pub const FONT_FAMILY: &str = "Segoe Fluent Icons";

/// Legacy Windows 10 fallback glyph font family name.
pub const FALLBACK_FONT_FAMILY: &str = "Segoe MDL2 Assets";

// --- Navigation & arrows ---

/// Global navigation / hamburger menu (`E700`).
pub const GLOBAL_NAV: char = '\u{E700}';
/// Chevron pointing down (`E70D`).
pub const CHEVRON_DOWN: char = '\u{E70D}';
/// Chevron pointing up (`E70E`).
pub const CHEVRON_UP: char = '\u{E70E}';
/// Chevron pointing left (`E76B`).
pub const CHEVRON_LEFT: char = '\u{E76B}';
/// Chevron pointing right (`E76C`).
pub const CHEVRON_RIGHT: char = '\u{E76C}';
/// Forward / right arrow (`E72A`).
pub const FORWARD: char = '\u{E72A}';
/// Back / left arrow (`E72B`).
pub const BACK: char = '\u{E72B}';
/// Up arrow (`E74A`).
pub const UP: char = '\u{E74A}';
/// Down arrow (`E74B`).
pub const DOWN: char = '\u{E74B}';
/// Home (`E80F`).
pub const HOME: char = '\u{E80F}';
/// Horizontal overflow ellipsis (`E712`).
pub const MORE: char = '\u{E712}';
/// Open in new window (`E8A7`).
pub const OPEN_IN_NEW: char = '\u{E8A7}';

// --- Actions & editing ---

/// Add / plus (`E710`).
pub const ADD: char = '\u{E710}';
/// Remove / subtract / minus (`E738`).
pub const REMOVE: char = '\u{E738}';
/// Cancel / dismiss (`E711`).
pub const CANCEL: char = '\u{E711}';
/// Checkmark (`E73E`).
pub const CHECK_MARK: char = '\u{E73E}';
/// Indeterminate checkbox dash (`E73C`).
pub const CHECKBOX_INDETERMINATE: char = '\u{E73C}';
/// Search / magnifying glass (`E721`).
pub const SEARCH: char = '\u{E721}';
/// Edit / pencil (`E70F`).
pub const EDIT: char = '\u{E70F}';
/// Delete / trash can (`E74D`).
pub const DELETE: char = '\u{E74D}';
/// Copy (`E8C8`).
pub const COPY: char = '\u{E8C8}';
/// Cut / scissors (`E8C6`).
pub const CUT: char = '\u{E8C6}';
/// Paste / clipboard (`E77F`).
pub const PASTE: char = '\u{E77F}';
/// Save / floppy disk (`E74E`).
pub const SAVE: char = '\u{E74E}';
/// Undo (`E7A7`).
pub const UNDO: char = '\u{E7A7}';
/// Redo (`E7A6`).
pub const REDO: char = '\u{E7A6}';
/// Refresh (`E72C`).
pub const REFRESH: char = '\u{E72C}';
/// Sync (`E895`).
pub const SYNC: char = '\u{E895}';
/// Share (`E72D`).
pub const SHARE: char = '\u{E72D}';
/// Download (`E896`).
pub const DOWNLOAD: char = '\u{E896}';
/// Upload (`E898`).
pub const UPLOAD: char = '\u{E898}';
/// Filter (`E71C`).
pub const FILTER: char = '\u{E71C}';
/// Sort (`E8CB`).
pub const SORT: char = '\u{E8CB}';
/// Settings / gear (`E713`).
pub const SETTING: char = '\u{E713}';
/// Zoom in (`E8A3`).
pub const ZOOM_IN: char = '\u{E8A3}';
/// Zoom out (`E71F`).
pub const ZOOM_OUT: char = '\u{E71F}';
/// Send (`E724`).
pub const SEND: char = '\u{E724}';
/// Attach / paperclip (`E723`).
pub const ATTACH: char = '\u{E723}';

// --- Input, media & status ---

/// Reveal / eye (`E7B3`).
pub const RED_EYE: char = '\u{E7B3}';
/// Hide / eye off (`ED1A`).
pub const HIDE: char = '\u{ED1A}';
/// Informational circle (`E946`).
pub const INFO: char = '\u{E946}';
/// Completed / checkmark circle (`E930`).
pub const COMPLETED: char = '\u{E930}';
/// Warning triangle (`E7BA`).
pub const WARNING: char = '\u{E7BA}';
/// Error badge (`EA39`).
pub const ERROR_BADGE: char = '\u{EA39}';
/// Help / question (`E897`).
pub const HELP: char = '\u{E897}';
/// Favorite star outline (`E734`).
pub const FAVORITE_STAR: char = '\u{E734}';
/// Favorite star filled (`E735`).
pub const FAVORITE_STAR_FILL: char = '\u{E735}';
/// Heart outline (`EB51`).
pub const HEART: char = '\u{EB51}';
/// Heart filled (`EB52`).
pub const HEART_FILL: char = '\u{EB52}';
/// Flag (`E7C1`).
pub const FLAG: char = '\u{E7C1}';
/// Pin (`E718`).
pub const PIN: char = '\u{E718}';
/// Lock (`E72E`).
pub const LOCK: char = '\u{E72E}';
/// Unlock (`E785`).
pub const UNLOCK: char = '\u{E785}';
/// Mail (`E715`).
pub const MAIL: char = '\u{E715}';
/// Ringer / notification bell (`EA8F`).
pub const RINGER: char = '\u{EA8F}';
/// Calendar (`E787`).
pub const CALENDAR: char = '\u{E787}';
/// Clock / recent (`E823`).
pub const CLOCK: char = '\u{E823}';
/// Color palette (`E790`).
pub const COLOR: char = '\u{E790}';
/// Contact / person (`E77B`).
pub const CONTACT: char = '\u{E77B}';
/// People / group (`E716`).
pub const PEOPLE: char = '\u{E716}';
/// Folder (`E8B7`).
pub const FOLDER: char = '\u{E8B7}';
/// Open folder (`E838`).
pub const FOLDER_OPEN: char = '\u{E838}';
/// Document / page (`E8A5`).
pub const DOCUMENT: char = '\u{E8A5}';
/// Photo / image (`EB9F`).
pub const PHOTO: char = '\u{EB9F}';
/// Code brackets (`E943`).
pub const CODE: char = '\u{E943}';
/// Globe / world (`E774`).
pub const GLOBE: char = '\u{E774}';
/// Link / chain (`E71B`).
pub const LINK: char = '\u{E71B}';
/// Tag (`E8EC`).
pub const TAG: char = '\u{E8EC}';
/// Book / dictionary (`E82D`).
pub const BOOK: char = '\u{E82D}';
/// Library (`E8F1`).
pub const LIBRARY: char = '\u{E8F1}';
/// Design / sparkle (`EB3C`).
pub const DESIGN: char = '\u{EB3C}';
/// Quiet hours / dark theme moon (`E708`).
pub const QUIET_HOURS: char = '\u{E708}';
/// Brightness / light theme sun (`E706`).
pub const BRIGHTNESS: char = '\u{E706}';
/// Contrast (`E7A1`).
pub const CONTRAST: char = '\u{E7A1}';
/// Play (`E768`).
pub const PLAY: char = '\u{E768}';
/// Pause (`E769`).
pub const PAUSE: char = '\u{E769}';
/// Volume (`E767`).
pub const VOLUME: char = '\u{E767}';
/// Mute (`E74F`).
pub const MUTE: char = '\u{E74F}';
/// Bulleted list (`EA37`).
pub const BULLETED_LIST: char = '\u{EA37}';
/// Grid view (`F0E2`).
pub const GRID_VIEW: char = '\u{F0E2}';

// --- Window chrome caption glyphs ---

/// Window chrome minimize (`E921`).
pub const CHROME_MINIMIZE: char = '\u{E921}';
/// Window chrome maximize (`E922`).
pub const CHROME_MAXIMIZE: char = '\u{E922}';
/// Window chrome restore (`E923`).
pub const CHROME_RESTORE: char = '\u{E923}';
/// Window chrome close (`E8BB`).
pub const CHROME_CLOSE: char = '\u{E8BB}';

/// Namespace struct exposing all WinUI 3 `Segoe Fluent Icons` Unicode codepoints
/// as associated constants (e.g., `SegoeGlyph::SETTING`, `SegoeGlyph::HOME`,
/// `SegoeGlyph::GLOBAL_NAV`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SegoeGlyph;

impl SegoeGlyph {
    /// Recommended Windows 11 system glyph font family name.
    pub const FONT_FAMILY: &'static str = FONT_FAMILY;
    /// Legacy Windows 10 fallback glyph font family name.
    pub const FALLBACK_FONT_FAMILY: &'static str = FALLBACK_FONT_FAMILY;

    /// Global navigation / hamburger menu (`E700`).
    pub const GLOBAL_NAV: char = GLOBAL_NAV;
    /// Chevron pointing down (`E70D`).
    pub const CHEVRON_DOWN: char = CHEVRON_DOWN;
    /// Chevron pointing up (`E70E`).
    pub const CHEVRON_UP: char = CHEVRON_UP;
    /// Chevron pointing left (`E76B`).
    pub const CHEVRON_LEFT: char = CHEVRON_LEFT;
    /// Chevron pointing right (`E76C`).
    pub const CHEVRON_RIGHT: char = CHEVRON_RIGHT;
    /// Forward / right arrow (`E72A`).
    pub const FORWARD: char = FORWARD;
    /// Back / left arrow (`E72B`).
    pub const BACK: char = BACK;
    /// Up arrow (`E74A`).
    pub const UP: char = UP;
    /// Down arrow (`E74B`).
    pub const DOWN: char = DOWN;
    /// Home (`E80F`).
    pub const HOME: char = HOME;
    /// Horizontal overflow ellipsis (`E712`).
    pub const MORE: char = MORE;
    /// Open in new window (`E8A7`).
    pub const OPEN_IN_NEW: char = OPEN_IN_NEW;

    /// Add / plus (`E710`).
    pub const ADD: char = ADD;
    /// Remove / subtract / minus (`E738`).
    pub const REMOVE: char = REMOVE;
    /// Cancel / dismiss (`E711`).
    pub const CANCEL: char = CANCEL;
    /// Checkmark (`E73E`).
    pub const CHECK_MARK: char = CHECK_MARK;
    /// Indeterminate checkbox dash (`E73C`).
    pub const CHECKBOX_INDETERMINATE: char = CHECKBOX_INDETERMINATE;
    /// Search / magnifying glass (`E721`).
    pub const SEARCH: char = SEARCH;
    /// Edit / pencil (`E70F`).
    pub const EDIT: char = EDIT;
    /// Delete / trash can (`E74D`).
    pub const DELETE: char = DELETE;
    /// Copy (`E8C8`).
    pub const COPY: char = COPY;
    /// Cut / scissors (`E8C6`).
    pub const CUT: char = CUT;
    /// Paste / clipboard (`E77F`).
    pub const PASTE: char = PASTE;
    /// Save / floppy disk (`E74E`).
    pub const SAVE: char = SAVE;
    /// Undo (`E7A7`).
    pub const UNDO: char = UNDO;
    /// Redo (`E7A6`).
    pub const REDO: char = REDO;
    /// Refresh (`E72C`).
    pub const REFRESH: char = REFRESH;
    /// Sync (`E895`).
    pub const SYNC: char = SYNC;
    /// Share (`E72D`).
    pub const SHARE: char = SHARE;
    /// Download (`E896`).
    pub const DOWNLOAD: char = DOWNLOAD;
    /// Upload (`E898`).
    pub const UPLOAD: char = UPLOAD;
    /// Filter (`E71C`).
    pub const FILTER: char = FILTER;
    /// Sort (`E8CB`).
    pub const SORT: char = SORT;
    /// Settings / gear (`E713`).
    pub const SETTING: char = SETTING;
    /// Zoom in (`E8A3`).
    pub const ZOOM_IN: char = ZOOM_IN;
    /// Zoom out (`E71F`).
    pub const ZOOM_OUT: char = ZOOM_OUT;
    /// Send (`E724`).
    pub const SEND: char = SEND;
    /// Attach / paperclip (`E723`).
    pub const ATTACH: char = ATTACH;

    /// Reveal / eye (`E7B3`).
    pub const RED_EYE: char = RED_EYE;
    /// Hide / eye off (`ED1A`).
    pub const HIDE: char = HIDE;
    /// Informational circle (`E946`).
    pub const INFO: char = INFO;
    /// Completed / checkmark circle (`E930`).
    pub const COMPLETED: char = COMPLETED;
    /// Warning triangle (`E7BA`).
    pub const WARNING: char = WARNING;
    /// Error badge (`EA39`).
    pub const ERROR_BADGE: char = ERROR_BADGE;
    /// Help / question (`E897`).
    pub const HELP: char = HELP;
    /// Favorite star outline (`E734`).
    pub const FAVORITE_STAR: char = FAVORITE_STAR;
    /// Favorite star filled (`E735`).
    pub const FAVORITE_STAR_FILL: char = FAVORITE_STAR_FILL;
    /// Heart outline (`EB51`).
    pub const HEART: char = HEART;
    /// Heart filled (`EB52`).
    pub const HEART_FILL: char = HEART_FILL;
    /// Flag (`E7C1`).
    pub const FLAG: char = FLAG;
    /// Pin (`E718`).
    pub const PIN: char = PIN;
    /// Lock (`E72E`).
    pub const LOCK: char = LOCK;
    /// Unlock (`E785`).
    pub const UNLOCK: char = UNLOCK;
    /// Mail (`E715`).
    pub const MAIL: char = MAIL;
    /// Ringer / notification bell (`EA8F`).
    pub const RINGER: char = RINGER;
    /// Calendar (`E787`).
    pub const CALENDAR: char = CALENDAR;
    /// Clock / recent (`E823`).
    pub const CLOCK: char = CLOCK;
    /// Color palette (`E790`).
    pub const COLOR: char = COLOR;
    /// Contact / person (`E77B`).
    pub const CONTACT: char = CONTACT;
    /// People / group (`E716`).
    pub const PEOPLE: char = PEOPLE;
    /// Folder (`E8B7`).
    pub const FOLDER: char = FOLDER;
    /// Open folder (`E838`).
    pub const FOLDER_OPEN: char = FOLDER_OPEN;
    /// Document / page (`E8A5`).
    pub const DOCUMENT: char = DOCUMENT;
    /// Photo / image (`EB9F`).
    pub const PHOTO: char = PHOTO;
    /// Code brackets (`E943`).
    pub const CODE: char = CODE;
    /// Globe / world (`E774`).
    pub const GLOBE: char = GLOBE;
    /// Link / chain (`E71B`).
    pub const LINK: char = LINK;
    /// Tag (`E8EC`).
    pub const TAG: char = TAG;
    /// Book / dictionary (`E82D`).
    pub const BOOK: char = BOOK;
    /// Library (`E8F1`).
    pub const LIBRARY: char = LIBRARY;
    /// Design / sparkle (`EB3C`).
    pub const DESIGN: char = DESIGN;
    /// Quiet hours / dark theme moon (`E708`).
    pub const QUIET_HOURS: char = QUIET_HOURS;
    /// Brightness / light theme sun (`E706`).
    pub const BRIGHTNESS: char = BRIGHTNESS;
    /// Contrast (`E7A1`).
    pub const CONTRAST: char = CONTRAST;
    /// Play (`E768`).
    pub const PLAY: char = PLAY;
    /// Pause (`E769`).
    pub const PAUSE: char = PAUSE;
    /// Volume (`E767`).
    pub const VOLUME: char = VOLUME;
    /// Mute (`E74F`).
    pub const MUTE: char = MUTE;
    /// Bulleted list (`EA37`).
    pub const BULLETED_LIST: char = BULLETED_LIST;
    /// Grid view (`F0E2`).
    pub const GRID_VIEW: char = GRID_VIEW;

    /// Window chrome minimize (`E921`).
    pub const CHROME_MINIMIZE: char = CHROME_MINIMIZE;
    /// Window chrome maximize (`E922`).
    pub const CHROME_MAXIMIZE: char = CHROME_MAXIMIZE;
    /// Window chrome restore (`E923`).
    pub const CHROME_RESTORE: char = CHROME_RESTORE;
    /// Window chrome close (`E8BB`).
    pub const CHROME_CLOSE: char = CHROME_CLOSE;
}
