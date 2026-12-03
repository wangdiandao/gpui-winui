use std::rc::Rc;

use gpui::{App, Global, Window};
use gpui_winui_theme::{
    ElementSoundKind, ElementSoundPlayerState, ElementSpatialAudioMode, SoundSettings,
};

use crate::{current_winui_theme, winui_theme};

/// Event delivered to a registered [`ElementSoundPlayer`] audio sink when a UI sound is audible.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundPlaybackEvent {
    /// Semantic WinUI 3 interaction sound requested (`Focus`, `Invoke`, `Show`, `Hide`, etc.).
    pub kind: ElementSoundKind,
    /// Normalized playback volume in `0.0..=1.0` (strictly greater than `0.0` when dispatched).
    pub volume: f32,
    /// Active WinUI spatial audio preference (`Off`, `Auto`, or `On`).
    pub spatial_audio_mode: ElementSpatialAudioMode,
    /// Whether spatial audio is active on desktop (`spatial_audio_mode != Off`).
    pub spatial_audio_enabled: bool,
}

/// Pluggable audio backend callback registered via [`ElementSoundPlayer::set_sink`].
pub type SoundSink = Rc<dyn Fn(SoundPlaybackEvent)>;

#[derive(Default)]
struct SoundPlayerGlobal {
    settings: SoundSettings,
    last_synced_theme_sound: Option<SoundSettings>,
    sink: Option<SoundSink>,
}

impl Global for SoundPlayerGlobal {}

fn active_theme_sound(cx: &App) -> Option<SoundSettings> {
    cx.has_global::<gpui_base::Theme>()
        .then(|| winui_theme(cx).sound)
}

fn ensure_global(cx: &mut App) {
    if !cx.has_global::<SoundPlayerGlobal>() {
        let theme_sound = active_theme_sound(cx);
        cx.set_global(SoundPlayerGlobal {
            settings: theme_sound.unwrap_or_default(),
            last_synced_theme_sound: theme_sound,
            sink: None,
        });
    }
}

fn sync_from_theme_if_changed(player: &mut SoundPlayerGlobal, theme_sound: Option<SoundSettings>) {
    if let Some(ts) = theme_sound
        && player.last_synced_theme_sound != Some(ts)
    {
        player.settings = ts;
        player.last_synced_theme_sound = Some(ts);
    }
}

fn resolve_settings(cx: &App) -> SoundSettings {
    let theme_sound = active_theme_sound(cx);
    match cx.try_global::<SoundPlayerGlobal>() {
        Some(player) => {
            if let Some(ts) = theme_sound
                && player.last_synced_theme_sound != Some(ts)
            {
                return ts;
            }
            player.settings
        }
        None => theme_sound.unwrap_or_default(),
    }
}

fn resolve_window_settings(window: &Window, cx: &App) -> SoundSettings {
    let global_theme_sound = active_theme_sound(cx);
    if global_theme_sound.is_some() {
        let scoped = current_winui_theme(window, cx).sound;
        if Some(scoped) != global_theme_sound {
            return scoped;
        }
    }
    resolve_settings(cx)
}

fn dispatch_event(
    kind: ElementSoundKind,
    settings: SoundSettings,
    sink: Option<&SoundSink>,
) -> bool {
    if !settings.is_audible_on_desktop() {
        return false;
    }
    let Some(sink) = sink else {
        return false;
    };
    sink(SoundPlaybackEvent {
        kind,
        volume: settings.volume(),
        spatial_audio_mode: settings.spatial_audio_mode,
        spatial_audio_enabled: settings.spatial_audio_enabled_on_desktop(),
    });
    true
}

/// Runtime global WinUI 3 `ElementSoundPlayer` synced with [`SoundSettings`].
///
/// Mirrors WinUI 3's static `ElementSoundPlayer` (`State`, `Volume`, `SpatialAudioMode`, `Play`):
/// - Defaults to silent no-op on cross-platform desktop (`state = Off`, `volume = 1.0`,
///   `spatial_audio_mode = Off`, no audio sink).
/// - Automatically stays in sync with `WinUiTheme::sound` whenever the active theme's
///   [`SoundSettings`] changes, while also supporting direct runtime mutations via
///   [`Self::set_state`], [`Self::set_volume`], [`Self::set_spatial_audio_mode`], and
///   [`Self::set_settings`].
/// - Applications that want audible UI feedback opt into [`ElementSoundPlayerState::On`] and
///   install a platform/audio sink via [`Self::set_sink`].
pub struct ElementSoundPlayer;

impl ElementSoundPlayer {
    /// Returns the effective [`SoundSettings`] synced with the active [`crate::WinUiTheme`].
    pub fn settings(cx: &App) -> SoundSettings {
        resolve_settings(cx)
    }

    /// Returns the effective [`ElementSoundPlayerState`] (`Off`, `Auto`, or `On`).
    pub fn state(cx: &App) -> ElementSoundPlayerState {
        resolve_settings(cx).state
    }

    /// Returns the normalized playback volume in `0.0..=1.0`.
    pub fn volume(cx: &App) -> f32 {
        resolve_settings(cx).volume()
    }

    /// Returns the effective [`ElementSpatialAudioMode`] (`Off`, `Auto`, or `On`).
    pub fn spatial_audio_mode(cx: &App) -> ElementSpatialAudioMode {
        resolve_settings(cx).spatial_audio_mode
    }

    /// Replaces the player's [`SoundSettings`] (`state`, `volume`, `spatial_audio_mode`).
    pub fn set_settings(settings: SoundSettings, cx: &mut App) {
        ensure_global(cx);
        let theme_sound = active_theme_sound(cx);
        let player = cx.global_mut::<SoundPlayerGlobal>();
        player.settings = settings;
        player.last_synced_theme_sound = theme_sound;
    }

    /// Sets [`SoundSettings::state`] (`Off`, `Auto`, or `On`).
    pub fn set_state(state: ElementSoundPlayerState, cx: &mut App) {
        ensure_global(cx);
        let theme_sound = active_theme_sound(cx);
        let player = cx.global_mut::<SoundPlayerGlobal>();
        sync_from_theme_if_changed(player, theme_sound);
        player.settings = player.settings.with_state(state);
    }

    /// Sets playback volume, clamped to `0.0..=1.0` (`NaN` falls back to `1.0`).
    pub fn set_volume(volume: f32, cx: &mut App) {
        ensure_global(cx);
        let theme_sound = active_theme_sound(cx);
        let player = cx.global_mut::<SoundPlayerGlobal>();
        sync_from_theme_if_changed(player, theme_sound);
        player.settings = player.settings.with_volume(volume);
    }

    /// Sets [`SoundSettings::spatial_audio_mode`] (`Off`, `Auto`, or `On`).
    pub fn set_spatial_audio_mode(mode: ElementSpatialAudioMode, cx: &mut App) {
        ensure_global(cx);
        let theme_sound = active_theme_sound(cx);
        let player = cx.global_mut::<SoundPlayerGlobal>();
        sync_from_theme_if_changed(player, theme_sound);
        player.settings = player.settings.with_spatial_audio_mode(mode);
    }

    /// Explicitly synchronizes the player with `WinUiTheme::sound` if initialized.
    pub fn sync_with_theme(cx: &mut App) {
        if let Some(theme_sound) = active_theme_sound(cx) {
            ensure_global(cx);
            let player = cx.global_mut::<SoundPlayerGlobal>();
            player.settings = theme_sound;
            player.last_synced_theme_sound = Some(theme_sound);
        }
    }

    /// Installs a pluggable audio sink invoked whenever [`Self::play`] or
    /// [`Self::play_in_window`] resolves to an audible sound on desktop.
    pub fn set_sink(sink: impl Fn(SoundPlaybackEvent) + 'static, cx: &mut App) {
        ensure_global(cx);
        cx.global_mut::<SoundPlayerGlobal>().sink = Some(Rc::new(sink));
    }

    /// Removes any installed audio sink, restoring the silent no-op desktop default.
    pub fn clear_sink(cx: &mut App) {
        if cx.has_global::<SoundPlayerGlobal>() {
            cx.global_mut::<SoundPlayerGlobal>().sink = None;
        }
    }

    /// Requests playback of `kind` using the active global [`SoundSettings`].
    ///
    /// Returns `true` if the sound is audible on desktop (`state == On` and `volume > 0.0`)
    /// and a registered sink was invoked; returns `false` on silent no-op (`Off`, `Auto`,
    /// `volume == 0.0`, or no sink installed).
    pub fn play(kind: ElementSoundKind, cx: &App) -> bool {
        let settings = resolve_settings(cx);
        let sink = cx
            .try_global::<SoundPlayerGlobal>()
            .and_then(|player| player.sink.as_ref());
        dispatch_event(kind, settings, sink)
    }

    /// Requests playback of `kind` respecting any window or [`crate::ThemeScope`] sound override.
    ///
    /// Returns `true` if audible on desktop and delivered to a registered sink, `false` otherwise.
    pub fn play_in_window(kind: ElementSoundKind, window: &Window, cx: &App) -> bool {
        let settings = resolve_window_settings(window, cx);
        let sink = cx
            .try_global::<SoundPlayerGlobal>()
            .and_then(|player| player.sink.as_ref());
        dispatch_event(kind, settings, sink)
    }
}
