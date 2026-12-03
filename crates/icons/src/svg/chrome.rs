//! Windows 11 WinUI 3 window chrome caption SVGs (Regular & Filled).
//!
//! Styled after Segoe Fluent Icons chrome glyphs (`E921`–`E923`, `E8BB`):
//! crisp, optically balanced geometry centered in the 20×20 viewport so caption
//! buttons remain razor-sharp at standard 10–16 epx icon sizes.

// WindowMinimize
pub const WINDOW_MINIMIZE_REGULAR: &str =
    path_svg!("M4.6 9.4h10.8a.6.6 0 0 1 0 1.2H4.6a.6.6 0 0 1 0-1.2Z");
pub const WINDOW_MINIMIZE_FILLED: &str =
    path_svg!("M4.5 9.1h11a.9.9 0 0 1 0 1.8h-11a.9.9 0 0 1 0-1.8Z");

// WindowMaximize
pub const WINDOW_MAXIMIZE_REGULAR: &str = path_svg!(
    evenodd,
    "M5.5 4h9A1.5 1.5 0 0 1 16 5.5v9a1.5 1.5 0 0 1-1.5 1.5h-9A1.5 1.5 0 0 1 4 14.5v-9A1.5 1.5 0 0 1 5.5 4Zm0 1.2a.3.3 0 0 0-.3.3v9a.3.3 0 0 0 .3.3h9a.3.3 0 0 0 .3-.3v-9a.3.3 0 0 0-.3-.3h-9Z"
);
pub const WINDOW_MAXIMIZE_FILLED: &str = path_svg!(
    evenodd,
    "M5.5 4h9A1.5 1.5 0 0 1 16 5.5v9a1.5 1.5 0 0 1-1.5 1.5h-9A1.5 1.5 0 0 1 4 14.5v-9A1.5 1.5 0 0 1 5.5 4Zm.3 1.8v8.4h8.4V5.8H5.8Z"
);

// WindowRestore
pub const WINDOW_RESTORE_REGULAR: &str = path_svg!(
    evenodd,
    "M7.5 3.5h7A2 2 0 0 1 16.5 5.5v7a2 2 0 0 1-2 2h-.8v-1.2h.8a.8.8 0 0 0 .8-.8v-7a.8.8 0 0 0-.8-.8h-7a.8.8 0 0 0-.8.8v.8H5.5v-.8a2 2 0 0 1 2-2ZM5.5 6.5h7A1.5 1.5 0 0 1 14 8v6.5A1.5 1.5 0 0 1 12.5 16h-7A1.5 1.5 0 0 1 4 14.5V8A1.5 1.5 0 0 1 5.5 6.5Zm0 1.2a.3.3 0 0 0-.3.3v6.5a.3.3 0 0 0 .3.3h7a.3.3 0 0 0 .3-.3V8a.3.3 0 0 0-.3-.3h-7Z"
);
pub const WINDOW_RESTORE_FILLED: &str = path_svg!(
    evenodd,
    "M7.5 3.5h7A2 2 0 0 1 16.5 5.5v7a2 2 0 0 1-2 2H14v-1.7h.5a.3.3 0 0 0 .3-.3v-7a.3.3 0 0 0-.3-.3h-7a.3.3 0 0 0-.3.3V6H5.5v-.5a2 2 0 0 1 2-2ZM5.5 6.5h7A1.5 1.5 0 0 1 14 8v6.5A1.5 1.5 0 0 1 12.5 16h-7A1.5 1.5 0 0 1 4 14.5V8A1.5 1.5 0 0 1 5.5 6.5Zm.2 1.7v6.1h6.6V8.2H5.7Z"
);

// WindowClose
pub const WINDOW_CLOSE_REGULAR: &str = path_svg!(
    "M5.08 4.23a.6.6 0 0 0-.85.85L9.15 10l-4.92 4.92a.6.6 0 1 0 .85.85L10 10.85l4.92 4.92a.6.6 0 1 0 .85-.85L10.85 10l4.92-4.92a.6.6 0 1 0-.85-.85L10 9.15 5.08 4.23Z"
);
pub const WINDOW_CLOSE_FILLED: &str = path_svg!(
    "M5.35 4.08a.9.9 0 0 0-1.27 1.27L8.73 10l-4.65 4.65a.9.9 0 1 0 1.27 1.27L10 11.27l4.65 4.65a.9.9 0 1 0 1.27-1.27L11.27 10l4.65-4.65a.9.9 0 1 0-1.27-1.27L10 8.73 5.35 4.08Z"
);
