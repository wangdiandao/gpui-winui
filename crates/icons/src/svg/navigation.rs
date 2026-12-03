//! Navigation and arrow Fluent 20×20 SVGs (Regular & Filled).

// ChevronUp
pub const CHEVRON_UP_REGULAR: &str = path_svg!(
    "M5.28 13.28a.75.75 0 0 1-1.06-1.06l5.25-5.25a.75.75 0 0 1 1.06 0l5.25 5.25a.75.75 0 1 1-1.06 1.06L10 8.56l-4.72 4.72Z"
);
pub const CHEVRON_UP_FILLED: &str = path_svg!(
    "M5.46 13.46a1 1 0 0 1-1.41-1.41l5.24-5.24a1 1 0 0 1 1.42 0l5.24 5.24a1 1 0 0 1-1.41 1.41L10 8.92l-4.54 4.54Z"
);

// ChevronDown
pub const CHEVRON_DOWN_REGULAR: &str = path_svg!(
    "M14.72 6.72a.75.75 0 0 1 1.06 1.06l-5.25 5.25a.75.75 0 0 1-1.06 0L4.22 7.78a.75.75 0 0 1 1.06-1.06L10 11.44l4.72-4.72Z"
);
pub const CHEVRON_DOWN_FILLED: &str = path_svg!(
    "M14.54 6.54a1 1 0 0 1 1.41 1.41l-5.24 5.24a1 1 0 0 1-1.42 0L4.05 7.95a1 1 0 0 1 1.41-1.41L10 11.08l4.54-4.54Z"
);

// ChevronLeft
pub const CHEVRON_LEFT_REGULAR: &str = path_svg!(
    "M13.28 14.72a.75.75 0 0 1-1.06 1.06l-5.25-5.25a.75.75 0 0 1 0-1.06l5.25-5.25a.75.75 0 1 1 1.06 1.06L8.56 10l4.72 4.72Z"
);
pub const CHEVRON_LEFT_FILLED: &str = path_svg!(
    "M13.46 14.54a1 1 0 0 1-1.41 1.41l-5.24-5.24a1 1 0 0 1 0-1.42l5.24-5.24a1 1 0 0 1 1.41 1.41L8.92 10l4.54 4.54Z"
);

// ChevronRight
pub const CHEVRON_RIGHT_REGULAR: &str = path_svg!(
    "M6.72 5.28a.75.75 0 0 1 1.06-1.06l5.25 5.25a.75.75 0 0 1 0 1.06l-5.25 5.25a.75.75 0 0 1-1.06-1.06L11.44 10 6.72 5.28Z"
);
pub const CHEVRON_RIGHT_FILLED: &str = path_svg!(
    "M6.54 5.46a1 1 0 0 1 1.41-1.41l5.24 5.24a1 1 0 0 1 0 1.42l-5.24 5.24a1 1 0 0 1-1.41-1.41L11.08 10 6.54 5.46Z"
);

// ArrowLeft
pub const ARROW_LEFT_REGULAR: &str = path_svg!(
    "M9.28 5.78L5.81 9.25H16.25a.75.75 0 0 1 0 1.5H5.81l3.47 3.47a.75.75 0 1 1-1.06 1.06l-4.75-4.75a.75.75 0 0 1 0-1.06l4.75-4.75a.75.75 0 0 1 1.06 1.06Z"
);
pub const ARROW_LEFT_FILLED: &str = path_svg!(
    "M9.71 5.71L6.41 9H16a1 1 0 1 1 0 2H6.41l3.3 3.29a1 1 0 0 1-1.42 1.42l-5-5a1 1 0 0 1 0-1.42l5-5a1 1 0 0 1 1.42 1.42Z"
);

// ArrowRight
pub const ARROW_RIGHT_REGULAR: &str = path_svg!(
    "M10.72 14.22l3.47-3.47H3.75a.75.75 0 0 1 0-1.5h10.44l-3.47-3.47a.75.75 0 0 1 1.06-1.06l4.75 4.75a.75.75 0 0 1 0 1.06l-4.75 4.75a.75.75 0 1 1-1.06-1.06Z"
);
pub const ARROW_RIGHT_FILLED: &str = path_svg!(
    "M10.29 14.29L13.59 11H4a1 1 0 1 1 0-2h9.59l-3.3-3.29a1 1 0 0 1 1.42-1.42l5 5a1 1 0 0 1 0 1.42l-5 5a1 1 0 0 1-1.42-1.42Z"
);

// ArrowUp
pub const ARROW_UP_REGULAR: &str = path_svg!(
    "M5.78 9.28L9.25 5.81V16.25a.75.75 0 0 0 1.5 0V5.81l3.47 3.47a.75.75 0 1 0 1.06-1.06l-4.75-4.75a.75.75 0 0 0-1.06 0L4.72 8.22a.75.75 0 0 0 1.06 1.06Z"
);
pub const ARROW_UP_FILLED: &str = path_svg!(
    "M5.71 9.71L9 6.41V16a1 1 0 1 0 2 0V6.41l3.29 3.3a1 1 0 0 0 1.42-1.42l-5-5a1 1 0 0 0-1.42 0l-5 5a1 1 0 0 0 1.42 1.42Z"
);

// ArrowDown
pub const ARROW_DOWN_REGULAR: &str = path_svg!(
    "M14.22 10.72l-3.47 3.47V3.75a.75.75 0 0 0-1.5 0v10.44l-3.47-3.47a.75.75 0 0 0-1.06 1.06l4.75 4.75a.75.75 0 0 0 1.06 0l4.75-4.75a.75.75 0 1 0-1.06-1.06Z"
);
pub const ARROW_DOWN_FILLED: &str = path_svg!(
    "M14.29 10.29L11 13.59V4a1 1 0 1 0-2 0v9.59l-3.29-3.3a1 1 0 0 0-1.42 1.42l5 5a1 1 0 0 0 1.42 0l5-5a1 1 0 0 0-1.42-1.42Z"
);

// Back (WinUI 3 navigation back arrow)
pub const BACK_REGULAR: &str = path_svg!(
    "M8.78 6.28L5.81 9.25H16.25a.75.75 0 0 1 0 1.5H5.81l2.97 2.97a.75.75 0 1 1-1.06 1.06l-4.25-4.25a.75.75 0 0 1 0-1.06l4.25-4.25a.75.75 0 0 1 1.06 1.06Z"
);
pub const BACK_FILLED: &str = path_svg!(
    "M9.21 6.21L6.41 9H16a1 1 0 1 1 0 2H6.41l2.8 2.79a1 1 0 0 1-1.42 1.42l-4.5-4.5a1 1 0 0 1 0-1.42l4.5-4.5a1 1 0 0 1 1.42 1.42Z"
);

// Forward (WinUI 3 navigation forward arrow)
pub const FORWARD_REGULAR: &str = path_svg!(
    "M11.22 13.72l2.97-2.97H3.75a.75.75 0 0 1 0-1.5h10.44l-2.97-2.97a.75.75 0 0 1 1.06-1.06l4.25 4.25a.75.75 0 0 1 0 1.06l-4.25 4.25a.75.75 0 1 1-1.06-1.06Z"
);
pub const FORWARD_FILLED: &str = path_svg!(
    "M10.79 13.79L13.59 11H4a1 1 0 1 1 0-2h9.59l-2.8-2.79a1 1 0 0 1 1.42-1.42l4.5 4.5a1 1 0 0 1 0 1.42l-4.5 4.5a1 1 0 0 1-1.42-1.42Z"
);

// Home
pub const HOME_REGULAR: &str = path_svg!(
    "M8.76 2.58a2 2 0 0 1 2.48 0l5.5 4.4A2 2 0 0 1 17.5 8.54V16a2 2 0 0 1-2 2h-2.75a1.25 1.25 0 0 1-1.25-1.25V12.5a.5.5 0 0 0-.5-.5H9a.5.5 0 0 0-.5.5v4.25A1.25 1.25 0 0 1 7.25 18H4.5a2 2 0 0 1-2-2V8.54a2 2 0 0 1 .76-1.56l5.5-4.4Zm1.55 1.17a.5.5 0 0 0-.62 0l-5.5 4.4A.5.5 0 0 0 4 8.54V16a.5.5 0 0 0 .5.5H7v-4a2 2 0 0 1 2-2h2a2 2 0 0 1 2 2v4h2.5a.5.5 0 0 0 .5-.5V8.54a.5.5 0 0 0-.19-.39l-5.5-4.4Z"
);
pub const HOME_FILLED: &str = path_svg!(
    "M8.76 2.58a2 2 0 0 1 2.48 0l5.5 4.4A2 2 0 0 1 17.5 8.54V16a2 2 0 0 1-2 2h-2.5a1 1 0 0 1-1-1v-4.5a1 1 0 0 0-1-1H9a1 1 0 0 0-1 1V17a1 1 0 0 1-1 1H4.5a2 2 0 0 1-2-2V8.54a2 2 0 0 1 .76-1.56l5.5-4.4Z"
);

// Navigation (hamburger)
pub const NAVIGATION_REGULAR: &str = path_svg!(
    "M2.75 4.25h14.5a.75.75 0 0 1 0 1.5H2.75a.75.75 0 0 1 0-1.5Zm0 5h14.5a.75.75 0 0 1 0 1.5H2.75a.75.75 0 0 1 0-1.5Zm0 5h14.5a.75.75 0 0 1 0 1.5H2.75a.75.75 0 0 1 0-1.5Z"
);
pub const NAVIGATION_FILLED: &str = path_svg!(
    "M3 4h14a1 1 0 1 1 0 2H3a1 1 0 0 1 0-2Zm0 5h14a1 1 0 1 1 0 2H3a1 1 0 1 1 0-2Zm0 5h14a1 1 0 1 1 0 2H3a1 1 0 1 1 0-2Z"
);

// MoreHorizontal
pub const MORE_HORIZONTAL_REGULAR: &str = path_svg!(
    "M4.5 8.65a1.35 1.35 0 1 0 0 2.7 1.35 1.35 0 0 0 0-2.7Zm5.5 0a1.35 1.35 0 1 0 0 2.7 1.35 1.35 0 0 0 0-2.7Zm5.5 0a1.35 1.35 0 1 0 0 2.7 1.35 1.35 0 0 0 0-2.7Z"
);
pub const MORE_HORIZONTAL_FILLED: &str = path_svg!(
    "M4.25 8.25a1.75 1.75 0 1 0 0 3.5 1.75 1.75 0 0 0 0-3.5Zm5.75 0a1.75 1.75 0 1 0 0 3.5 1.75 1.75 0 0 0 0-3.5Zm5.75 0a1.75 1.75 0 1 0 0 3.5 1.75 1.75 0 0 0 0-3.5Z"
);

// MoreVertical
pub const MORE_VERTICAL_REGULAR: &str = path_svg!(
    "M10 3.15a1.35 1.35 0 1 0 0 2.7 1.35 1.35 0 0 0 0-2.7Zm0 5.5a1.35 1.35 0 1 0 0 2.7 1.35 1.35 0 0 0 0-2.7Zm0 5.5a1.35 1.35 0 1 0 0 2.7 1.35 1.35 0 0 0 0-2.7Z"
);
pub const MORE_VERTICAL_FILLED: &str = path_svg!(
    "M10 2.5a1.75 1.75 0 1 0 0 3.5 1.75 1.75 0 0 0 0-3.5Zm0 5.75a1.75 1.75 0 1 0 0 3.5 1.75 1.75 0 0 0 0-3.5Zm0 5.75a1.75 1.75 0 1 0 0 3.5 1.75 1.75 0 0 0 0-3.5Z"
);

// OpenInNew
pub const OPEN_IN_NEW_REGULAR: &str = path_svg!(
    "M5.5 4.5A2.5 2.5 0 0 0 3 7v7.5A2.5 2.5 0 0 0 5.5 17H13a2.5 2.5 0 0 0 2.5-2.5V12a.75.75 0 0 0-1.5 0v2.5a1 1 0 0 1-1 1H5.5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1H8a.75.75 0 0 0 0-1.5H5.5Zm5.75-1.5a.75.75 0 0 0 0 1.5h3.19l-5.72 5.72a.75.75 0 1 0 1.06 1.06l5.72-5.72v3.19a.75.75 0 0 0 1.5 0v-5a.75.75 0 0 0-.75-.75h-5Z"
);
pub const OPEN_IN_NEW_FILLED: &str = path_svg!(
    "M5.5 4.5A2.5 2.5 0 0 0 3 7v7.5A2.5 2.5 0 0 0 5.5 17H13a2.5 2.5 0 0 0 2.5-2.5v-2.25a1 1 0 1 0-2 0v2.25a.5.5 0 0 1-.5.5H5.5a.5.5 0 0 1-.5-.5V7a.5.5 0 0 1 .5-.5h2.25a1 1 0 1 0 0-2H5.5ZM11 3a1 1 0 1 0 0 2h2.59l-5.3 5.29a1 1 0 1 0 1.42 1.42L15 6.41V9a1 1 0 1 0 2 0V4a1 1 0 0 0-1-1h-5Z"
);
