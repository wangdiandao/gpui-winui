//! Unicode codepoint constants for the Windows `Segoe Fluent Icons` font.
//!
//! These constants allow Windows applications using `FontIcon` or `SymbolIcon` to
//! reference OS-installed Fluent glyphs without bundling any proprietary font files.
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
/// Vertical overflow ellipsis fallback aliasing horizontal [`MORE`] (`E712`).
///
/// `Segoe Fluent Icons` does not ship a distinct vertical three-dot ellipsis codepoint;
/// callers requiring a true vertical ellipsis should render [`crate::IconName::MoreVertical`]
/// using the embedded Fluent SVG instead.
pub const MORE_VERTICAL: char = '\u{E712}';
/// Open in new window (`E8A7`).
pub const OPEN_IN_NEW: char = '\u{E8A7}';
/// All apps / 3×3 launcher (`E71D`).
pub const ALL_APPS: char = '\u{E71D}';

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
/// Save As (`E792`).
pub const SAVE_AS: char = '\u{E792}';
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
/// Send mirrored for RTL (`EA63`).
pub const SEND_MIRRORED: char = '\u{EA63}';
/// Attach / paperclip (`E723`).
pub const ATTACH: char = '\u{E723}';
/// Print (`E749`).
pub const PRINT: char = '\u{E749}';
/// Rename (`E8AC`).
pub const RENAME: char = '\u{E8AC}';
/// Select all (`E8B3`).
pub const SELECT_ALL: char = '\u{E8B3}';
/// New folder (`E8F4`).
pub const NEW_FOLDER: char = '\u{E8F4}';
/// New window (`E78B`).
pub const NEW_WINDOW: char = '\u{E78B}';
/// Archive / package (`E7B8`).
pub const ARCHIVE: char = '\u{E7B8}';
/// Bookmarks (`E8A4`).
pub const BOOKMARKS: char = '\u{E8A4}';
/// History (`E81C`).
pub const HISTORY: char = '\u{E81C}';
/// Unpin (`E77A`).
pub const UNPIN: char = '\u{E77A}';

// --- RichEdit & text formatting ---

/// Bold (`E8DD`).
pub const BOLD: char = '\u{E8DD}';
/// Italic (`E8DB`).
pub const ITALIC: char = '\u{E8DB}';
/// Underline (`E8DC`).
pub const UNDERLINE: char = '\u{E8DC}';
/// Strikethrough (`EDE0`).
pub const STRIKETHROUGH: char = '\u{EDE0}';
/// Align left (`E8E4`).
pub const ALIGN_LEFT: char = '\u{E8E4}';
/// Align center (`E8E3`).
pub const ALIGN_CENTER: char = '\u{E8E3}';
/// Align right (`E8E2`).
pub const ALIGN_RIGHT: char = '\u{E8E2}';
/// Bulleted list (`E8FD`).
pub const BULLET_LIST: char = '\u{E8FD}';
/// Bulleted list mirrored for RTL (`EA42`).
pub const BULLETED_LIST_MIRRORED: char = '\u{EA42}';
/// Text bullet list square / numbered list fallback (`E9A4`).
pub const TEXT_BULLET_LIST_SQUARE: char = '\u{E9A4}';
/// Dock left / decrease indent (`E90C`).
pub const DOCK_LEFT: char = '\u{E90C}';
/// Dock right / increase indent (`E90D`).
pub const DOCK_RIGHT: char = '\u{E90D}';
/// Font (`E8D2`).
pub const FONT: char = '\u{E8D2}';
/// Font size (`E8E9`).
pub const FONT_SIZE: char = '\u{E8E9}';
/// Highlight (`E7E6`).
pub const HIGHLIGHT: char = '\u{E7E6}';
/// Font color (`E8D3`).
pub const FONT_COLOR: char = '\u{E8D3}';
/// Clear selection / formatting (`E8E6`).
pub const CLEAR_SELECTION: char = '\u{E8E6}';

// --- Input, media, status & system ---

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
/// Help mirrored for RTL (`EA51`).
pub const HELP_MIRRORED: char = '\u{EA51}';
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
/// Stop (`E71A`).
pub const STOP: char = '\u{E71A}';
/// Previous track (`E892`).
pub const PREVIOUS: char = '\u{E892}';
/// Next track (`E893`).
pub const NEXT: char = '\u{E893}';
/// Fast forward (`EB9D`).
pub const FAST_FORWARD: char = '\u{EB9D}';
/// Rewind (`EB9E`).
pub const REWIND: char = '\u{EB9E}';
/// Shuffle (`E8B1`).
pub const SHUFFLE: char = '\u{E8B1}';
/// Repeat all (`E8EE`).
pub const REPEAT_ALL: char = '\u{E8EE}';
/// Repeat one (`E8ED`).
pub const REPEAT_ONE: char = '\u{E8ED}';
/// Full screen (`E740`).
pub const FULL_SCREEN: char = '\u{E740}';
/// Exit full screen / back to window (`E73F`).
pub const BACK_TO_WINDOW: char = '\u{E73F}';
/// Camera (`E722`).
pub const CAMERA: char = '\u{E722}';
/// Video (`E714`).
pub const VIDEO: char = '\u{E714}';
/// Microphone (`E720`).
pub const MICROPHONE: char = '\u{E720}';
/// Closed caption / CC (`E7F0`).
pub const CLOSED_CAPTION: char = '\u{E7F0}';
/// Volume (`E767`).
pub const VOLUME: char = '\u{E767}';
/// Mute (`E74F`).
pub const MUTE: char = '\u{E74F}';
/// List (`EA37`, retained as `BULLETED_LIST` for backwards compatibility).
pub const BULLETED_LIST: char = '\u{EA37}';
/// List (`EA37`).
pub const LIST: char = '\u{EA37}';
/// List mirrored for RTL (`EA55`).
pub const LIST_MIRRORED: char = '\u{EA55}';
/// Grid view (`F0E2`).
pub const GRID_VIEW: char = '\u{F0E2}';
/// Cloud (`E753`).
pub const CLOUD: char = '\u{E753}';
/// Wi-Fi (`E701`).
pub const WIFI: char = '\u{E701}';
/// Bluetooth (`E702`).
pub const BLUETOOTH: char = '\u{E702}';
/// Ease of access / accessibility (`E776`).
pub const EASE_OF_ACCESS: char = '\u{E776}';
/// View all / table (`E8A9`).
pub const VIEW_ALL: char = '\u{E8A9}';
/// Lightning bolt / animation (`E945`).
pub const LIGHTNING_BOLT: char = '\u{E945}';
/// Map layers / layers (`E81E`).
pub const MAP_LAYERS: char = '\u{E81E}';
/// View dashboard / layout (`F246`).
pub const VIEW_DASHBOARD: char = '\u{F246}';
/// Keyboard classic (`E765`).
pub const KEYBOARD_CLASSIC: char = '\u{E765}';
/// Shield (`EA18`).
pub const SHIELD: char = '\u{EA18}';
/// Calculator (`E8EF`).
pub const CALCULATOR: char = '\u{E8EF}';
/// Command prompt / terminal (`E756`).
pub const COMMAND_PROMPT: char = '\u{E756}';
/// Headphone (`E7F6`).
pub const HEADPHONE: char = '\u{E7F6}';
/// Battery full (`E83F`).
pub const BATTERY_10: char = '\u{E83F}';
/// Map pin / location (`E81D`).
pub const MAP_PIN: char = '\u{E81D}';
/// Phone (`E717`).
pub const PHONE: char = '\u{E717}';
/// Message / chat (`E8BD`).
pub const MESSAGE: char = '\u{E8BD}';
/// Power button (`E7E8`).
pub const POWER_BUTTON: char = '\u{E7E8}';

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
    /// Vertical overflow ellipsis fallback aliasing horizontal [`Self::MORE`] (`E712`).
    ///
    /// `Segoe Fluent Icons` has no dedicated vertical-ellipsis codepoint; use
    /// [`crate::IconName::MoreVertical`] SVG rendering when vertical dots are required.
    pub const MORE_VERTICAL: char = MORE_VERTICAL;
    /// Open in new window (`E8A7`).
    pub const OPEN_IN_NEW: char = OPEN_IN_NEW;
    /// All apps / 3×3 launcher (`E71D`).
    pub const ALL_APPS: char = ALL_APPS;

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
    /// Save As (`E792`).
    pub const SAVE_AS: char = SAVE_AS;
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
    /// Send mirrored for RTL (`EA63`).
    pub const SEND_MIRRORED: char = SEND_MIRRORED;
    /// Attach / paperclip (`E723`).
    pub const ATTACH: char = ATTACH;
    /// Print (`E749`).
    pub const PRINT: char = PRINT;
    /// Rename (`E8AC`).
    pub const RENAME: char = RENAME;
    /// Select all (`E8B3`).
    pub const SELECT_ALL: char = SELECT_ALL;
    /// New folder (`E8F4`).
    pub const NEW_FOLDER: char = NEW_FOLDER;
    /// New window (`E78B`).
    pub const NEW_WINDOW: char = NEW_WINDOW;
    /// Archive / package (`E7B8`).
    pub const ARCHIVE: char = ARCHIVE;
    /// Bookmarks (`E8A4`).
    pub const BOOKMARKS: char = BOOKMARKS;
    /// History (`E81C`).
    pub const HISTORY: char = HISTORY;
    /// Unpin (`E77A`).
    pub const UNPIN: char = UNPIN;

    /// Bold (`E8DD`).
    pub const BOLD: char = BOLD;
    /// Italic (`E8DB`).
    pub const ITALIC: char = ITALIC;
    /// Underline (`E8DC`).
    pub const UNDERLINE: char = UNDERLINE;
    /// Strikethrough (`EDE0`).
    pub const STRIKETHROUGH: char = STRIKETHROUGH;
    /// Align left (`E8E4`).
    pub const ALIGN_LEFT: char = ALIGN_LEFT;
    /// Align center (`E8E3`).
    pub const ALIGN_CENTER: char = ALIGN_CENTER;
    /// Align right (`E8E2`).
    pub const ALIGN_RIGHT: char = ALIGN_RIGHT;
    /// Bulleted list (`E8FD`).
    pub const BULLET_LIST: char = BULLET_LIST;
    /// Bulleted list mirrored for RTL (`EA42`).
    pub const BULLETED_LIST_MIRRORED: char = BULLETED_LIST_MIRRORED;
    /// Text bullet list square / numbered list fallback (`E9A4`).
    pub const TEXT_BULLET_LIST_SQUARE: char = TEXT_BULLET_LIST_SQUARE;
    /// Dock left / decrease indent (`E90C`).
    pub const DOCK_LEFT: char = DOCK_LEFT;
    /// Dock right / increase indent (`E90D`).
    pub const DOCK_RIGHT: char = DOCK_RIGHT;
    /// Font (`E8D2`).
    pub const FONT: char = FONT;
    /// Font size (`E8E9`).
    pub const FONT_SIZE: char = FONT_SIZE;
    /// Highlight (`E7E6`).
    pub const HIGHLIGHT: char = HIGHLIGHT;
    /// Font color (`E8D3`).
    pub const FONT_COLOR: char = FONT_COLOR;
    /// Clear selection / formatting (`E8E6`).
    pub const CLEAR_SELECTION: char = CLEAR_SELECTION;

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
    /// Help mirrored for RTL (`EA51`).
    pub const HELP_MIRRORED: char = HELP_MIRRORED;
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
    /// Stop (`E71A`).
    pub const STOP: char = STOP;
    /// Previous track (`E892`).
    pub const PREVIOUS: char = PREVIOUS;
    /// Next track (`E893`).
    pub const NEXT: char = NEXT;
    /// Fast forward (`EB9D`).
    pub const FAST_FORWARD: char = FAST_FORWARD;
    /// Rewind (`EB9E`).
    pub const REWIND: char = REWIND;
    /// Shuffle (`E8B1`).
    pub const SHUFFLE: char = SHUFFLE;
    /// Repeat all (`E8EE`).
    pub const REPEAT_ALL: char = REPEAT_ALL;
    /// Repeat one (`E8ED`).
    pub const REPEAT_ONE: char = REPEAT_ONE;
    /// Full screen (`E740`).
    pub const FULL_SCREEN: char = FULL_SCREEN;
    /// Exit full screen / back to window (`E73F`).
    pub const BACK_TO_WINDOW: char = BACK_TO_WINDOW;
    /// Camera (`E722`).
    pub const CAMERA: char = CAMERA;
    /// Video (`E714`).
    pub const VIDEO: char = VIDEO;
    /// Microphone (`E720`).
    pub const MICROPHONE: char = MICROPHONE;
    /// Closed caption / CC (`E7F0`).
    pub const CLOSED_CAPTION: char = CLOSED_CAPTION;
    /// Volume (`E767`).
    pub const VOLUME: char = VOLUME;
    /// Mute (`E74F`).
    pub const MUTE: char = MUTE;
    /// List (`EA37`, retained as `BULLETED_LIST` for backwards compatibility).
    pub const BULLETED_LIST: char = BULLETED_LIST;
    /// List (`EA37`).
    pub const LIST: char = LIST;
    /// List mirrored for RTL (`EA55`).
    pub const LIST_MIRRORED: char = LIST_MIRRORED;
    /// Grid view (`F0E2`).
    pub const GRID_VIEW: char = GRID_VIEW;
    /// Cloud (`E753`).
    pub const CLOUD: char = CLOUD;
    /// Wi-Fi (`E701`).
    pub const WIFI: char = WIFI;
    /// Bluetooth (`E702`).
    pub const BLUETOOTH: char = BLUETOOTH;
    /// Ease of access / accessibility (`E776`).
    pub const EASE_OF_ACCESS: char = EASE_OF_ACCESS;
    /// View all / table (`E8A9`).
    pub const VIEW_ALL: char = VIEW_ALL;
    /// Lightning bolt / animation (`E945`).
    pub const LIGHTNING_BOLT: char = LIGHTNING_BOLT;
    /// Map layers / layers (`E81E`).
    pub const MAP_LAYERS: char = MAP_LAYERS;
    /// View dashboard / layout (`F246`).
    pub const VIEW_DASHBOARD: char = VIEW_DASHBOARD;
    /// Keyboard classic (`E765`).
    pub const KEYBOARD_CLASSIC: char = KEYBOARD_CLASSIC;
    /// Shield (`EA18`).
    pub const SHIELD: char = SHIELD;
    /// Calculator (`E8EF`).
    pub const CALCULATOR: char = CALCULATOR;
    /// Command prompt / terminal (`E756`).
    pub const COMMAND_PROMPT: char = COMMAND_PROMPT;
    /// Headphone (`E7F6`).
    pub const HEADPHONE: char = HEADPHONE;
    /// Battery full (`E83F`).
    pub const BATTERY_10: char = BATTERY_10;
    /// Map pin / location (`E81D`).
    pub const MAP_PIN: char = MAP_PIN;
    /// Phone (`E717`).
    pub const PHONE: char = PHONE;
    /// Message / chat (`E8BD`).
    pub const MESSAGE: char = MESSAGE;
    /// Power button (`E7E8`).
    pub const POWER_BUTTON: char = POWER_BUTTON;

    /// Window chrome minimize (`E921`).
    pub const CHROME_MINIMIZE: char = CHROME_MINIMIZE;
    /// Window chrome maximize (`E922`).
    pub const CHROME_MAXIMIZE: char = CHROME_MAXIMIZE;
    /// Window chrome restore (`E923`).
    pub const CHROME_RESTORE: char = CHROME_RESTORE;
    /// Window chrome close (`E8BB`).
    pub const CHROME_CLOSE: char = CHROME_CLOSE;

    /// Returns the official mirrored `Segoe Fluent Icons` Unicode codepoint for
    /// right-to-left (RTL) layouts when one exists.
    ///
    /// Covers both symmetric directional glyph pairs (such as [`Self::BACK`] ↔
    /// [`Self::FORWARD`], [`Self::CHEVRON_LEFT`] ↔ [`Self::CHEVRON_RIGHT`],
    /// [`Self::PREVIOUS`] ↔ [`Self::NEXT`], [`Self::UNDO`] ↔ [`Self::REDO`]) and
    /// dedicated WinUI RTL mirrored glyphs (such as [`Self::BULLET_LIST`] ↔
    /// [`Self::BULLETED_LIST_MIRRORED`], [`Self::LIST`] ↔ [`Self::LIST_MIRRORED`],
    /// [`Self::SEND`] ↔ [`Self::SEND_MIRRORED`], [`Self::HELP`] ↔
    /// [`Self::HELP_MIRRORED`]).
    #[must_use]
    pub const fn mirrored_rtl(glyph: char) -> Option<char> {
        Some(match glyph {
            Self::BACK => Self::FORWARD,
            Self::FORWARD => Self::BACK,
            Self::CHEVRON_LEFT => Self::CHEVRON_RIGHT,
            Self::CHEVRON_RIGHT => Self::CHEVRON_LEFT,
            Self::PREVIOUS => Self::NEXT,
            Self::NEXT => Self::PREVIOUS,
            Self::FAST_FORWARD => Self::REWIND,
            Self::REWIND => Self::FAST_FORWARD,
            Self::UNDO => Self::REDO,
            Self::REDO => Self::UNDO,
            Self::ALIGN_LEFT => Self::ALIGN_RIGHT,
            Self::ALIGN_RIGHT => Self::ALIGN_LEFT,
            Self::DOCK_LEFT => Self::DOCK_RIGHT,
            Self::DOCK_RIGHT => Self::DOCK_LEFT,
            Self::BULLET_LIST => Self::BULLETED_LIST_MIRRORED,
            Self::BULLETED_LIST_MIRRORED => Self::BULLET_LIST,
            Self::LIST => Self::LIST_MIRRORED,
            Self::LIST_MIRRORED => Self::LIST,
            Self::SEND => Self::SEND_MIRRORED,
            Self::SEND_MIRRORED => Self::SEND,
            Self::HELP => Self::HELP_MIRRORED,
            Self::HELP_MIRRORED => Self::HELP,
            _ => return None,
        })
    }
}
