use std::{mem::size_of, sync::Arc};

use gpui::Window;
use gpui_winui_theme::{AccentPalette, Argb, HighContrastPalette};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::{
    Foundation::TypedEventHandler,
    UI::ViewManagement::{UIColorType, UISettings},
    Win32::{
        Foundation::HWND,
        Graphics::{
            Dwm::{
                DWM_WINDOW_CORNER_PREFERENCE, DWMWA_SYSTEMBACKDROP_TYPE,
                DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
                DwmSetWindowAttribute,
            },
            Gdi::{
                COLOR_BTNFACE, COLOR_BTNTEXT, COLOR_GRAYTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT,
                COLOR_HOTLIGHT, COLOR_WINDOW, COLOR_WINDOWTEXT, GetSysColor,
            },
        },
        UI::{
            Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW},
            Input::KeyboardAndMouse::GetCapture,
            WindowsAndMessaging::{
                SPI_GETHIGHCONTRAST, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
            },
        },
    },
    core::{BOOL, IInspectable},
};

use super::system_sync::{clamp_text_scale, high_contrast_palette_from_win32_colorrefs};

fn window_hwnd(window: &Window) -> Option<HWND> {
    let handle = HasWindowHandle::window_handle(window).ok()?;
    let RawWindowHandle::Win32(handle) = handle.as_raw() else {
        return None;
    };
    Some(HWND(handle.hwnd.get() as *mut _))
}

/// Synchronizes `DWMWA_USE_IMMERSIVE_DARK_MODE` on the window's native `HWND`
/// so Mica / Mica Alt backdrops tint correctly when the app overrides Light/Dark mode.
///
/// Returns `true` when the attribute was applied to a live Win32 `HWND`.
pub(crate) fn set_immersive_dark_mode(window: &Window, dark: bool) -> bool {
    let Some(hwnd) = window_hwnd(window) else {
        return false;
    };
    let enabled = BOOL::from(dark);
    // SAFETY: `hwnd` is a live window handle and `enabled` outlives the DWM call.
    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&raw const enabled).cast(),
            size_of::<BOOL>() as u32,
        )
        .is_ok()
    }
}

/// Requests Windows 11 rounded window corners (`DWMWA_WINDOW_CORNER_PREFERENCE = DWMWCP_ROUND`)
/// on the window's native `HWND`.
///
/// Silently ignored on Windows 10 where `DWMWA_WINDOW_CORNER_PREFERENCE` is unsupported.
pub(crate) fn set_rounded_window_corners(window: &Window) -> bool {
    let Some(hwnd) = window_hwnd(window) else {
        return false;
    };
    let preference: DWM_WINDOW_CORNER_PREFERENCE = DWMWCP_ROUND;
    // SAFETY: `hwnd` is a live window handle and `preference` outlives the DWM call.
    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&raw const preference).cast(),
            size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
        )
        .is_ok()
    }
}

/// Resets `DWMWA_SYSTEMBACKDROP_TYPE` to `DWMSBT_NONE` (`1`) when falling back to opaque rendering.
pub(crate) fn reset_system_backdrop_none(window: &Window) {
    let Some(hwnd) = window_hwnd(window) else {
        return;
    };
    let dwmsbt_none: u32 = 1;
    // SAFETY: `hwnd` is a live window handle and `dwmsbt_none` is a stack `u32`.
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            (&raw const dwmsbt_none).cast(),
            size_of::<u32>() as u32,
        );
    }
}

/// Queries Windows `SPI_GETHIGHCONTRAST` to detect whether a High Contrast theme is active.
pub(crate) fn is_high_contrast_enabled() -> bool {
    let mut info = HIGHCONTRASTW {
        cbSize: size_of::<HIGHCONTRASTW>() as u32,
        ..Default::default()
    };
    // SAFETY: `cbSize` is initialized and `info` outlives the call.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            info.cbSize,
            Some((&raw mut info).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    }
    .is_ok();
    ok && (info.dwFlags & HCF_HIGHCONTRASTON) == HCF_HIGHCONTRASTON
}

/// Reads the live 8-color Windows High Contrast `SystemColor` palette via Win32 `GetSysColor`.
///
/// Returns `None` when High Contrast is not currently enabled on Windows so callers do not
/// accidentally ingest non-high-contrast classic GDI colors.
pub(crate) fn read_system_high_contrast_palette() -> Option<HighContrastPalette> {
    if !is_high_contrast_enabled() {
        return None;
    }
    // SAFETY: `GetSysColor` takes valid `SYS_COLOR_INDEX` constants and has no pointer arguments.
    let raw = unsafe {
        [
            GetSysColor(COLOR_WINDOW),
            GetSysColor(COLOR_WINDOWTEXT),
            GetSysColor(COLOR_HIGHLIGHT),
            GetSysColor(COLOR_HIGHLIGHTTEXT),
            GetSysColor(COLOR_BTNFACE),
            GetSysColor(COLOR_BTNTEXT),
            GetSysColor(COLOR_GRAYTEXT),
            GetSysColor(COLOR_HOTLIGHT),
        ]
    };
    Some(high_contrast_palette_from_win32_colorrefs(raw))
}

/// Queries Windows Settings → Transparency effects via WinRT `UISettings::AdvancedEffectsEnabled`.
pub(crate) fn is_transparency_enabled() -> bool {
    UISettings::new()
        .and_then(|settings| settings.AdvancedEffectsEnabled())
        .unwrap_or(true)
}

/// Reads the live 7-step Windows accent ramp from WinRT `UISettings`.
pub(crate) fn read_system_accent_palette() -> Option<AccentPalette> {
    let settings = UISettings::new().ok()?;
    let read = |kind: UIColorType| -> Option<Argb> {
        let c = settings.GetColorValue(kind).ok()?;
        Some(Argb::from_rgb(c.R, c.G, c.B))
    };
    Some(AccentPalette::new(
        read(UIColorType::AccentLight3)?,
        read(UIColorType::AccentLight2)?,
        read(UIColorType::AccentLight1)?,
        read(UIColorType::Accent)?,
        read(UIColorType::AccentDark1)?,
        read(UIColorType::AccentDark2)?,
        read(UIColorType::AccentDark3)?,
    ))
}

/// Queries Windows Settings → Accessibility → Text size via WinRT `UISettings::TextScaleFactor`.
pub(crate) fn read_system_text_scale() -> Option<f32> {
    let settings = UISettings::new().ok()?;
    let factor = settings.TextScaleFactor().ok()?;
    Some(clamp_text_scale(factor))
}

/// RAII handle keeping live WinRT `UISettings` event subscriptions registered until dropped.
pub(crate) struct UiSettingsWatcher {
    settings: UISettings,
    color_token: Option<i64>,
    text_scale_token: Option<i64>,
    effects_token: Option<i64>,
}

impl Drop for UiSettingsWatcher {
    fn drop(&mut self) {
        if let Some(token) = self.color_token.take() {
            let _ = self.settings.RemoveColorValuesChanged(token);
        }
        if let Some(token) = self.text_scale_token.take() {
            let _ = self.settings.RemoveTextScaleFactorChanged(token);
        }
        if let Some(token) = self.effects_token.take() {
            let _ = self.settings.RemoveAdvancedEffectsEnabledChanged(token);
        }
    }
}

/// Subscribes to live Windows `UISettings` notifications for color/accent/High Contrast changes,
/// text scale factor changes, and transparency effect toggles.
pub(crate) fn watch_ui_settings(
    on_change: impl Fn() + Send + Sync + 'static,
) -> Option<UiSettingsWatcher> {
    let settings = UISettings::new().ok()?;
    let callback = Arc::new(on_change);
    let make_handler = || {
        let cb = callback.clone();
        TypedEventHandler::<UISettings, IInspectable>::new(move |_, _| {
            cb();
            Ok(())
        })
    };
    let color_token = settings.ColorValuesChanged(&make_handler()).ok();
    let text_scale_token = settings.TextScaleFactorChanged(&make_handler()).ok();
    let effects_token = settings.AdvancedEffectsEnabledChanged(&make_handler()).ok();
    if color_token.is_none() && text_scale_token.is_none() && effects_token.is_none() {
        return None;
    }
    Some(UiSettingsWatcher {
        settings,
        color_token,
        text_scale_token,
        effects_token,
    })
}

/// Returns whether the calling UI thread currently owns Win32 pointer capture.
pub(crate) fn has_win32_pointer_capture() -> bool {
    // SAFETY: `GetCapture` is a thread-local query with no pointer arguments.
    let hwnd = unsafe { GetCapture() };
    !hwnd.is_invalid()
}
