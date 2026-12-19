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

/// The local wall-clock time, as `Windows.Globalization.Calendar.SetToNow` reads
/// it for date and time controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalTime {
    /// The year.
    pub year: i32,
    /// The month, 1 to 12.
    pub month: u32,
    /// The day of the month, from 1.
    pub day: u32,
    /// The hour, 0 to 23.
    pub hour: u32,
    /// The minute, 0 to 59.
    pub minute: u32,
    /// The second, 0 to 59.
    pub second: u32,
}

/// Reads the local time (`GetLocalTime`). Off Windows, returns UTC.
pub fn local_time() -> LocalTime {
    imp::local_time()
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

    pub(super) fn local_time() -> LocalTime {
        // SAFETY: `GetLocalTime` only writes the returned structure.
        let time = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
        LocalTime {
            year: i32::from(time.wYear),
            month: u32::from(time.wMonth),
            day: u32::from(time.wDay),
            hour: u32::from(time.wHour),
            minute: u32::from(time.wMinute),
            second: u32::from(time.wSecond),
        }
    }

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

    pub(super) fn local_time() -> LocalTime {
        let seconds = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_secs() as i64);
        let days = seconds.div_euclid(86_400);
        let of_day = seconds.rem_euclid(86_400) as u32;
        // Howard Hinnant's `civil_from_days`.
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        let year = (yoe + era * 400 + i64::from(month <= 2)) as i32;
        LocalTime {
            year,
            month,
            day,
            hour: of_day / 3600,
            minute: of_day / 60 % 60,
            second: of_day % 60,
        }
    }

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
