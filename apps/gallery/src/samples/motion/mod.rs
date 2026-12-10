//! "Motion" sample pages.

use super::PageFn;

mod connected_animation;
mod easing_function;
mod implicit_transition;
mod page_transition;
mod parallax_view;
mod support;
mod theme_transition;

/// Pages in this group.
pub const PAGES: &[(&str, PageFn)] = &[
    ("ConnectedAnimation", connected_animation::page),
    ("EasingFunction", easing_function::page),
    ("ImplicitTransition", implicit_transition::page),
    ("PageTransition", page_transition::page),
    ("ParallaxView", parallax_view::page),
    ("ThemeTransition", theme_transition::page),
];
