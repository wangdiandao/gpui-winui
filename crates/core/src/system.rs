//! System values WinUI reads from the operating system: accent colors, the active
//! contrast theme, and whether high contrast is on.

use gpui_winui_theme::{AccentColors, HighContrastColors, SystemInputs};

/// Reads the current system inputs. Off Windows, returns the Windows defaults.
pub fn read_system_inputs() -> SystemInputs {
    imp::read()
}

/// Whether a Windows contrast theme is active.
pub fn high_contrast_enabled() -> bool {
    imp::high_contrast()
}

#[cfg(windows)]
mod imp {
    use gpui_winui_theme::Color;
    use windows::{
        UI::ViewManagement::{UIColorType, UISettings},
        Win32::{
            Graphics::Gdi::{
                COLOR_3DFACE, COLOR_BTNTEXT, COLOR_GRAYTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT,
                COLOR_HOTLIGHT, COLOR_WINDOW, COLOR_WINDOWTEXT, GetSysColor, SYS_COLOR_INDEX,
            },
            UI::{
                Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW},
                WindowsAndMessaging::{
                    SPI_GETHIGHCONTRAST, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
                },
            },
        },
    };

    use super::*;

    pub(super) fn read() -> SystemInputs {
        let defaults = SystemInputs::default();
        SystemInputs {
            accent: accent().unwrap_or(defaults.accent),
            high_contrast: if high_contrast() {
                contrast_colors()
            } else {
                defaults.high_contrast
            },
        }
    }

    fn accent() -> Option<AccentColors> {
        let settings = UISettings::new().ok()?;
        let get = |kind: UIColorType| {
            settings.GetColorValue(kind).ok().map(|c| Color {
                a: c.A,
                r: c.R,
                g: c.G,
                b: c.B,
            })
        };
        Some(AccentColors {
            accent: get(UIColorType::Accent)?,
            light1: get(UIColorType::AccentLight1)?,
            light2: get(UIColorType::AccentLight2)?,
            light3: get(UIColorType::AccentLight3)?,
            dark1: get(UIColorType::AccentDark1)?,
            dark2: get(UIColorType::AccentDark2)?,
            dark3: get(UIColorType::AccentDark3)?,
        })
    }

    pub(super) fn high_contrast() -> bool {
        let mut info = HIGHCONTRASTW {
            cbSize: size_of::<HIGHCONTRASTW>() as u32,
            ..Default::default()
        };
        // SAFETY: `info` is a correctly sized HIGHCONTRASTW that outlives the call.
        let ok = unsafe {
            SystemParametersInfoW(
                SPI_GETHIGHCONTRAST,
                info.cbSize,
                Some((&raw mut info).cast()),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            )
        };
        ok.is_ok() && info.dwFlags.contains(HCF_HIGHCONTRASTON)
    }

    fn contrast_colors() -> HighContrastColors {
        let color = |index: SYS_COLOR_INDEX| {
            // SAFETY: GetSysColor has no preconditions.
            let bgr = unsafe { GetSysColor(index) };
            Color {
                a: 0xFF,
                r: (bgr & 0xFF) as u8,
                g: ((bgr >> 8) & 0xFF) as u8,
                b: ((bgr >> 16) & 0xFF) as u8,
            }
        };
        HighContrastColors {
            button_face: color(COLOR_3DFACE),
            button_text: color(COLOR_BTNTEXT),
            gray_text: color(COLOR_GRAYTEXT),
            highlight: color(COLOR_HIGHLIGHT),
            highlight_text: color(COLOR_HIGHLIGHTTEXT),
            hotlight: color(COLOR_HOTLIGHT),
            window: color(COLOR_WINDOW),
            window_text: color(COLOR_WINDOWTEXT),
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;

    pub(super) fn read() -> SystemInputs {
        SystemInputs {
            accent: AccentColors::default(),
            high_contrast: HighContrastColors::default(),
        }
    }

    pub(super) fn high_contrast() -> bool {
        false
    }
}
