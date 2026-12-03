use std::mem::size_of;

use gpui::Window;
use gpui_winui_theme::{AccentPalette, Argb};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::{
    UI::ViewManagement::{UIColorType, UISettings},
    Win32::{
        Foundation::HWND,
        Graphics::Dwm::{
            DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute,
        },
        UI::{
            Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW},
            Input::KeyboardAndMouse::GetCapture,
            WindowsAndMessaging::{
                SPI_GETHIGHCONTRAST, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
            },
        },
    },
    core::BOOL,
};

fn window_hwnd(window: &Window) -> Option<HWND> {
    let handle = HasWindowHandle::window_handle(window).ok()?;
    let RawWindowHandle::Win32(handle) = handle.as_raw() else {
        return None;
    };
    Some(HWND(handle.hwnd.get() as *mut _))
}

/// Synchronizes `DWMWA_USE_IMMERSIVE_DARK_MODE` on the window's native `HWND`
/// so Mica / Mica Alt backdrops tint correctly when the app overrides Light/Dark mode.
pub(crate) fn set_immersive_dark_mode(window: &Window, dark: bool) {
    let Some(hwnd) = window_hwnd(window) else {
        return;
    };
    let enabled = BOOL::from(dark);
    // SAFETY: `hwnd` is a live window handle and `enabled` outlives the DWM call.
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&raw const enabled).cast(),
            size_of::<BOOL>() as u32,
        );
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

/// Returns whether the calling UI thread currently owns Win32 pointer capture.
pub(crate) fn has_win32_pointer_capture() -> bool {
    // SAFETY: `GetCapture` is a thread-local query with no pointer arguments.
    let hwnd = unsafe { GetCapture() };
    !hwnd.is_invalid()
}
