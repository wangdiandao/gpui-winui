/// Global WinUI 3 `ElementSoundPlayer` playback state (`ElementSoundPlayerState`).
///
/// On desktop platforms (Windows PC, macOS, Linux), both [`Self::Off`] and [`Self::Auto`]
/// resolve to silent by default, matching WinUI 3's desktop PC guidance where UI sound
/// feedback is opt-in and 10-foot/Xbox experiences enable audio automatically.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ElementSoundPlayerState {
    /// Platform-decided playback (silent on desktop mouse/keyboard, audible on 10-foot devices).
    Auto,
    /// Explicitly enabled UI sound feedback.
    On,
    /// Explicitly disabled UI sound feedback (default on cross-platform desktop).
    #[default]
    Off,
}

impl ElementSoundPlayerState {
    /// Returns `true` when UI sounds should play on desktop platforms (`Self::On`).
    pub const fn is_audible_on_desktop(self) -> bool {
        matches!(self, Self::On)
    }
}

/// Official WinUI 3 semantic UI interaction sounds (`ElementSoundKind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ElementSoundKind {
    /// Control receives keyboard/gamepad focus.
    Focus,
    /// Control is invoked (button click, item activation).
    Invoke,
    /// Overlay or dialog is shown (`Flyout`, `ContentDialog`, `TeachingTip`).
    Show,
    /// Overlay or dialog is dismissed.
    Hide,
    /// Navigating to a previous item or page.
    MovePrevious,
    /// Navigating to a next item or page.
    MoveNext,
    /// Navigating back in the navigation stack.
    GoBack,
}

impl ElementSoundKind {
    /// All seven official WinUI 3 `ElementSoundKind` variants.
    pub const ALL: [Self; 7] = [
        Self::Focus,
        Self::Invoke,
        Self::Show,
        Self::Hide,
        Self::MovePrevious,
        Self::MoveNext,
        Self::GoBack,
    ];
}

/// Spatial (3D) audio preference for WinUI 3 UI sounds (`ElementSpatialAudioMode`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ElementSpatialAudioMode {
    /// Enable spatial audio automatically when sound playback is active.
    Auto,
    /// Always prefer spatial audio when sound playback is active.
    On,
    /// Disable spatial audio (default on cross-platform desktop).
    #[default]
    Off,
}

/// Pure-value WinUI 3 UI sound and spatial audio policy carried by [`crate::WinUiTheme`].
///
/// Defaults to silent (`state = ElementSoundPlayerState::Off`,
/// `spatial_audio_mode = ElementSpatialAudioMode::Off`, `volume = 1.0`) for cross-platform
/// desktop applications.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SoundSettings {
    /// Global sound playback state (`Off`, `Auto`, or `On`).
    #[cfg_attr(feature = "serde", serde(default))]
    pub state: ElementSoundPlayerState,
    /// Spatial audio mode (`Off`, `Auto`, or `On`).
    #[cfg_attr(feature = "serde", serde(default))]
    pub spatial_audio_mode: ElementSpatialAudioMode,
    #[cfg_attr(
        feature = "serde",
        serde(default = "default_volume", deserialize_with = "deserialize_volume")
    )]
    volume: f32,
}

impl Default for SoundSettings {
    fn default() -> Self {
        Self {
            state: ElementSoundPlayerState::Off,
            spatial_audio_mode: ElementSpatialAudioMode::Off,
            volume: default_volume(),
        }
    }
}

impl SoundSettings {
    /// Creates silent desktop-default [`SoundSettings`].
    pub const fn silent() -> Self {
        Self {
            state: ElementSoundPlayerState::Off,
            spatial_audio_mode: ElementSpatialAudioMode::Off,
            volume: 1.0,
        }
    }

    /// Sets [`Self::state`].
    pub const fn with_state(mut self, state: ElementSoundPlayerState) -> Self {
        self.state = state;
        self
    }

    /// Sets [`Self::spatial_audio_mode`].
    pub const fn with_spatial_audio_mode(mut self, mode: ElementSpatialAudioMode) -> Self {
        self.spatial_audio_mode = mode;
        self
    }

    /// Sets playback volume, clamped to `0.0..=1.0` (`NaN` falls back to `1.0`).
    pub fn with_volume(mut self, volume: f32) -> Self {
        self.volume = normalize_volume(volume);
        self
    }

    /// Returns the normalized playback volume in `0.0..=1.0`.
    pub const fn volume(self) -> f32 {
        self.volume
    }

    /// Returns `true` when sound playback is audible on desktop (`state == On` and `volume > 0.0`).
    pub const fn is_audible_on_desktop(self) -> bool {
        self.state.is_audible_on_desktop() && self.volume > 0.0
    }

    /// Returns `true` when both desktop playback is audible and spatial audio is not [`ElementSpatialAudioMode::Off`].
    pub const fn spatial_audio_enabled_on_desktop(self) -> bool {
        self.is_audible_on_desktop()
            && !matches!(self.spatial_audio_mode, ElementSpatialAudioMode::Off)
    }
}

fn default_volume() -> f32 {
    1.0
}

fn normalize_volume(volume: f32) -> f32 {
    if volume.is_nan() {
        default_volume()
    } else {
        volume.clamp(0.0, 1.0)
    }
}

#[cfg(feature = "serde")]
fn deserialize_volume<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<f32, D::Error> {
    <f32 as serde::Deserialize>::deserialize(deserializer).map(normalize_volume)
}
