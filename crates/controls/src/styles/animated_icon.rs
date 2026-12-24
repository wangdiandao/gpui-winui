//! `AnimatedIcon`.
//!
//! Port of `controls/dev/AnimatedIcon/AnimatedIcon.cpp` (microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`): an icon that plays segments of an animated
//! visual between named markers when its `AnimatedIcon.State` changes, drawn in its
//! inherited foreground. Without a source it shows its `FallbackIconSource`.

use gpui::{
    App, Bounds, ElementId, IntoElement, ParentElement, Pixels, Refineable as _, RenderOnce,
    SharedString, StyleRefinement, Styled, Window, canvas, div, px,
};
use gpui_winui_icons::Glyph;

use super::icon_element::FontIcon;
use crate::common::{
    animated_visual::{AnimatedVisual, play},
    animated_visuals,
};

/// The animated visual sources this port provides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimatedVisualSource {
    /// `AnimatedAcceptVisualSource`.
    Accept,
    /// `AnimatedBackVisualSource`.
    Back,
    /// `AnimatedChevronDownSmallVisualSource`.
    ChevronDownSmall,
    /// `AnimatedChevronRightDownSmallVisualSource`.
    ChevronRightDownSmall,
    /// `AnimatedChevronUpDownSmallVisualSource`.
    ChevronUpDownSmall,
    /// `AnimatedFindVisualSource`.
    Find,
    /// `AnimatedGlobalNavigationButtonVisualSource`.
    GlobalNavigationButton,
    /// `AnimatedSettingsVisualSource`.
    Settings,
}

impl AnimatedVisualSource {
    pub(crate) fn visual(self) -> &'static AnimatedVisual {
        match self {
            Self::Accept => &animated_visuals::ACCEPT,
            Self::Back => &animated_visuals::BACK,
            Self::ChevronDownSmall => &animated_visuals::CHEVRON_DOWN_SMALL,
            Self::ChevronRightDownSmall => &animated_visuals::CHEVRON_RIGHT_DOWN_SMALL,
            Self::ChevronUpDownSmall => &animated_visuals::CHEVRON_UP_DOWN_SMALL,
            Self::Find => &animated_visuals::FIND,
            Self::GlobalNavigationButton => &animated_visuals::GLOBAL_NAVIGATION_BUTTON,
            Self::Settings => &animated_visuals::SETTINGS,
        }
    }
}

/// A WinUI `AnimatedIcon`: an icon that animates between the states of its control.
#[derive(IntoElement)]
pub struct AnimatedIcon {
    id: ElementId,
    style: StyleRefinement,
    source: Option<AnimatedVisualSource>,
    fallback: Option<Glyph>,
    state: SharedString,
}

impl AnimatedIcon {
    /// An icon in the `Normal` state.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            source: None,
            fallback: None,
            state: "Normal".into(),
        }
    }

    /// `Source`.
    pub fn source(mut self, source: AnimatedVisualSource) -> Self {
        self.source = Some(source);
        self
    }

    /// `FallbackIconSource`: a symbol-font glyph shown when there is no source.
    pub fn fallback(mut self, glyph: Glyph) -> Self {
        self.fallback = Some(glyph);
        self
    }

    /// `AnimatedIcon.State`, such as `"Normal"` or `"PointerOver"`.
    pub fn state(mut self, state: impl Into<SharedString>) -> Self {
        self.state = state.into();
        self
    }
}

impl Styled for AnimatedIcon {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for AnimatedIcon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Some(source) = self.source else {
            let mut icon = match self.fallback {
                Some(glyph) => FontIcon::new(glyph),
                None => FontIcon::text(""),
            };
            icon.style().refine(&self.style);
            return icon.into_any_element();
        };
        let visual = source.visual();
        let progress = play(self.id.clone(), visual, &self.state, window, cx);
        // Like an `IconElement`, the icon is 20 px unless sized.
        let mut root = div().relative().flex_none().size(px(20.0));
        root.style().refine(&self.style);
        root.child(
            canvas(
                |_, _, _| (),
                move |bounds: Bounds<Pixels>, _, window, _| {
                    let color = window.text_style().color;
                    visual.paint(progress, bounds, color, window);
                },
            )
            .absolute()
            .inset_0()
            .size_full(),
        )
        .into_any_element()
    }
}
