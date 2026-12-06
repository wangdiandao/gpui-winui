//! WinUI 3 (Fluent Design System) GPUI adapters, theming, surfaces, motion, and accessibility helpers.
#![warn(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]

pub mod a11y;
mod input;
mod interaction;
mod motion;
mod overlay;
mod range;
mod root;
mod sound;
mod strings;
mod surface;
mod theme_scope;
mod transitions;
mod typography;

#[cfg(feature = "test-support")]
pub mod test;

pub use a11y::{A11yDisabledExt, apply_control_a11y, apply_role_and_label};
pub use gpui_base::{Root, Theme as BaseTheme};
pub use gpui_winui_theme::{
    AccentPalette, Argb, ColorRole, ColorScheme, ColorSpec, CornerRadiusRole, CornerShape,
    CubicBezier, Density, DensityMetrics, Direction, EasingCurve, ElementSoundKind,
    ElementSoundPlayerState, ElementSpatialAudioMode, ElevationBorderRole, ElevationBorderSpec,
    ElevationLevel, FontFamilies, HighContrastPalette, LayoutPolicy, LogicalEdges,
    MaterialBackdrop, MaterialContext, MaterialFallback, MotionDuration, MotionPolicy, MotionSpec,
    OpticalRamp, PageTransitionKind, ShadowLayerSpec, SoundSettings, SpringSpec, TextStyleSpec,
    ThemeMode, ThemeTransitionKind, TypeRole, Typography, WinUiStrings, WinUiTheme,
    WindowWidthClass,
};
pub use input::{DragCapture, has_pointer_capture, move_roving_focus};
pub use interaction::{
    CheckboxState, InteractionSource, InteractionState, InteractionTracker, InteractionUpdate,
    TooltipPlacement,
};
pub use motion::{
    KeyframeTrack, LoopClock, MotionKeyframe, MotionSample, MotionStatus, RetargetTransition,
    SpringTransition, animate, animate_spring, animate_spring_with_status, animate_with_status,
    is_bounds_visible, sample_easing,
};
pub use overlay::{Scrim, isolated_scroll, logical_anchor};
pub use range::{RangeThumb, range_semantics, value_label};
pub use root::{
    ReduceMotionPreference, SystemThemeSnapshot, SystemThemeTracker, SystemThemeUpdate, WinUiRoot,
    apply_window_backdrop, argb_from_win32_colorref, clamp_text_scale,
    high_contrast_palette_from_win32_colorrefs, observe_system_theme, observe_window_system_theme,
    project_base_theme, set_reduce_motion_preference, set_window_winui_theme, set_winui_theme,
    sync_system_reduce_motion, system_accent_palette, system_high_contrast,
    system_high_contrast_palette, system_text_scale, system_theme, system_theme_mode,
    system_transparency_enabled, theme_prefers_dark_chrome, window_winui_theme, winui_theme,
};
pub use sound::{ElementSoundPlayer, SoundPlaybackEvent, SoundSink};
pub use strings::{set_winui_strings, winui_strings};
pub use surface::{
    Backdrop, ControlBorder, ControlColors, ControlElevations, ElevationBorder,
    FOCUS_STROKE_INNER_WIDTH, FOCUS_STROKE_OUTER_OFFSET, FOCUS_STROKE_OUTER_WIDTH, FocusVisual,
    FocusVisualLayers, MaterialSurface, ResolvedBackdrop, argb_to_hsla, elevation_shadow_pair,
    elevation_shadows, hsla_to_argb, resolve_color_role, resolve_color_spec, resolve_corners,
    resolve_edges, scrim_color,
};
pub use theme_scope::{ThemeScope, current_base_theme, current_winui_strings, current_winui_theme};
pub use transitions::{
    AddDeleteKind, AddDeleteThemeTransition, AddDeleteTransitionElement, ConnectedAnimationConfig,
    ConnectedAnimationFrame, ConnectedAnimationService, ContentThemeTransition,
    ContentTransitionElement, EntranceThemeTransition, EntranceTransitionElement, PageTransition,
    PageTransitionContainer, PageTransitionFrame, PopupThemeTransition, PopupTransitionElement,
    RepositionThemeTransition, RepositionTransitionElement, RepositionTransitionState,
    ThemeTransitionFrame, sample_page_transition, sample_reposition_transition,
    with_add_delete_transition, with_content_transition, with_entrance_transition,
    with_page_transition, with_popup_transition, with_reposition_transition,
};
#[doc(hidden)]
pub use typography::font_cache_revision;
pub use typography::{
    ShapedText, font_for_role, font_for_style, has_segoe_fluent_icons, is_font_installed,
    mono_font_for_role, mono_font_for_style, mono_text_style, optical_font_family, shape_text,
    system_icon_font_family, text_style, wrapped_text,
};
pub use web_time::Instant;
