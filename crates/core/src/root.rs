//! The window root: system backdrop, default text style, and theme sync.

use std::collections::HashMap;

use gpui::{
    AnyView, App, AppContext, Context, Entity, Global, IntoElement, ParentElement, Render, Styled,
    Subscription, Task, Window, WindowBackgroundAppearance, WindowHandle, WindowId, WindowOptions,
    div,
};
use gpui_base::Root;
use gpui_winui_theme::{ThemeVariant, keys};

use crate::{paint::hsla, text::TextSpec, theme::theme};

/// The system backdrop of a window (`Window.SystemBackdrop`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum SystemBackdrop {
    /// `MicaBackdrop` (`Kind="Base"`).
    #[default]
    Mica,
    /// `MicaBackdrop` with `Kind="BaseAlt"`.
    MicaAlt,
    /// `DesktopAcrylicBackdrop`. GPUI cannot apply it, so it is never supported and
    /// windows draw it like [`SystemBackdrop::None`].
    DesktopAcrylic,
    /// No backdrop: the window background is `SolidBackgroundFillColorBase`.
    None,
}

impl SystemBackdrop {
    /// The GPUI window background for this backdrop on the current platform.
    pub fn window_background(self) -> WindowBackgroundAppearance {
        match self {
            Self::Mica if mica_supported() => WindowBackgroundAppearance::MicaBackdrop,
            Self::MicaAlt if mica_supported() => WindowBackgroundAppearance::MicaAltBackdrop,
            _ => WindowBackgroundAppearance::Opaque,
        }
    }

    /// Whether the platform draws this backdrop (`MicaController.IsSupported`,
    /// `DesktopAcrylicController.IsSupported`).
    pub fn is_supported(self) -> bool {
        match self {
            Self::Mica | Self::MicaAlt => mica_supported(),
            Self::DesktopAcrylic => false,
            Self::None => true,
        }
    }
}

/// Backdrops set with [`WinUiRoot::set_backdrop`], by window.
#[derive(Default)]
struct WindowBackdrops(HashMap<WindowId, SystemBackdrop>);

impl Global for WindowBackdrops {}

/// Whether the platform draws Mica: Windows 11 22H2 (build 22621) or later, the
/// first build GPUI applies `DWMWA_SYSTEMBACKDROP_TYPE` on.
pub fn mica_supported() -> bool {
    #[cfg(windows)]
    {
        rtl_build() >= 22621
    }
    #[cfg(not(windows))]
    {
        false
    }
}

#[cfg(windows)]
fn rtl_build() -> u32 {
    // `RtlGetVersion` reports the real build regardless of the application manifest.
    #[repr(C)]
    struct OsVersionInfo {
        size: u32,
        major: u32,
        minor: u32,
        build: u32,
        platform: u32,
        csd: [u16; 128],
    }
    #[link(name = "ntdll")]
    unsafe extern "system" {
        fn RtlGetVersion(info: *mut OsVersionInfo) -> i32;
    }
    let mut info = OsVersionInfo {
        size: size_of::<OsVersionInfo>() as u32,
        major: 0,
        minor: 0,
        build: 0,
        platform: 0,
        csd: [0; 128],
    };
    // SAFETY: `info` is a correctly sized OSVERSIONINFOW that outlives the call.
    let status = unsafe { RtlGetVersion(&mut info) };
    if status == 0 { info.build } else { 0 }
}

/// Opens WinUI windows.
#[derive(Clone, Copy, Debug)]
pub struct WinUiRoot;

impl WinUiRoot {
    /// Opens a window whose content is `build`'s view, inside a `gpui-base` root
    /// that hosts popups and dialogs, with the given system backdrop. The backdrop
    /// replaces `options.window_background`. Call [`crate::init`] first.
    pub fn open_window<V: Render>(
        mut options: WindowOptions,
        backdrop: SystemBackdrop,
        cx: &mut App,
        build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
    ) -> Task<gpui::Result<WindowHandle<Root>>> {
        options.window_background = backdrop.window_background();
        cx.open_window(options, move |window, cx| {
            let id = window.window_handle().window_id();
            cx.default_global::<WindowBackdrops>()
                .0
                .insert(id, backdrop);
            let content = AnyView::from(build(window, cx));
            let frame = cx.new(|cx| WindowFrame::new(content, backdrop, window, cx));
            cx.new(|cx| Root::new(AnyView::from(frame), window, cx))
        })
    }

    /// Changes the system backdrop of an open window (`Window.SystemBackdrop`).
    pub fn set_backdrop(backdrop: SystemBackdrop, window: &mut Window, cx: &mut App) {
        window.set_background_appearance(backdrop.window_background());
        let id = window.window_handle().window_id();
        cx.default_global::<WindowBackdrops>()
            .0
            .insert(id, backdrop);
        window.refresh();
    }

    /// The system backdrop of a window opened with [`WinUiRoot::open_window`].
    pub fn backdrop(window: &Window, cx: &App) -> Option<SystemBackdrop> {
        cx.try_global::<WindowBackdrops>()?
            .0
            .get(&window.window_handle().window_id())
            .copied()
    }
}

/// The WinUI layer between `gpui-base`'s root and the application view.
struct WindowFrame {
    content: AnyView,
    backdrop: SystemBackdrop,
    /// The frame theme last applied to the native window, cleared when the system
    /// appearance changes because GPUI then resets the native frame to it.
    frame_dark: Option<bool>,
    _appearance: Subscription,
    _activation: Subscription,
    _release: Subscription,
}

impl WindowFrame {
    fn new(
        content: AnyView,
        backdrop: SystemBackdrop,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let appearance = cx.observe_window_appearance(window, |this, window, cx| {
            this.frame_dark = None;
            crate::theme::sync_system(window, cx);
            // The theme does not change when the application requests one, but the
            // native frame still has to be set again.
            cx.notify();
        });
        // Accent and contrast settings can change while a window is inactive.
        let activation = cx.observe_window_activation(window, |_, window, cx| {
            if window.is_window_active() {
                crate::theme::sync_system(window, cx);
            }
        });
        crate::theme::sync_system(window, cx);
        let id = window.window_handle().window_id();
        let release = cx.on_release(move |_, cx| {
            if cx.has_global::<WindowBackdrops>() {
                cx.global_mut::<WindowBackdrops>().0.remove(&id);
            }
        });
        Self {
            content,
            backdrop,
            frame_dark: None,
            _appearance: appearance,
            _activation: activation,
            _release: release,
        }
    }
}

impl Render for WindowFrame {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme(cx);
        // The backdrop and caption follow the content's theme, as `MicaBackdrop`
        // follows the `ActualTheme` of the XAML root it backs: a Light app on a
        // Dark system draws light Mica. High Contrast keeps the system frame.
        let dark = match theme.variant() {
            ThemeVariant::Light => Some(false),
            ThemeVariant::Dark => Some(true),
            ThemeVariant::HighContrast => None,
        };
        if let Some(dark) = dark
            && self.frame_dark != Some(dark)
        {
            set_frame_dark(window, dark);
            self.frame_dark = Some(dark);
        }
        let text = TextSpec::ramp(theme, crate::text::TypeRamp::Body);
        let line_height = text.line_height(window);
        let foreground = hsla(theme.color(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH));
        // A contrast theme draws no Mica; `MicaController` uses a solid color then.
        let mica = theme.variant() != ThemeVariant::HighContrast
            && window_uses_mica(WinUiRoot::backdrop(window, cx).unwrap_or(self.backdrop));
        let base = div()
            .size_full()
            .font(text.font())
            .text_size(text.size)
            .line_height(line_height)
            .text_color(foreground)
            .child(self.content.clone());
        if mica {
            base
        } else {
            base.bg(hsla(
                theme.color(keys::SOLID_BACKGROUND_FILL_COLOR_BASE_BRUSH),
            ))
        }
    }
}

/// Sets `DWMWA_USE_IMMERSIVE_DARK_MODE`, which selects the light or dark Mica and
/// caption of a window.
fn set_frame_dark(window: &Window, dark: bool) {
    #[cfg(windows)]
    {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        use windows::Win32::{
            Foundation::HWND,
            Graphics::Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute},
        };
        let Ok(handle) = HasWindowHandle::window_handle(window) else {
            return;
        };
        let RawWindowHandle::Win32(handle) = handle.as_raw() else {
            return;
        };
        let value = i32::from(dark);
        // SAFETY: `hwnd` is the live window of `window`, and `value` is a BOOL that
        // outlives the call.
        let _ = unsafe {
            DwmSetWindowAttribute(
                HWND(handle.hwnd.get() as *mut _),
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                (&raw const value).cast(),
                size_of::<i32>() as u32,
            )
        };
    }
    #[cfg(not(windows))]
    {
        let _ = (window, dark);
    }
}

fn window_uses_mica(backdrop: SystemBackdrop) -> bool {
    !matches!(
        backdrop.window_background(),
        WindowBackgroundAppearance::Opaque
    )
}

/// Refreshes every window after the theme changed.
pub(crate) fn theme_changed(cx: &mut App) {
    cx.refresh_windows();
}
