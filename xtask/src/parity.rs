//! `cargo xtask parity <item-id>... [--theme light|dark|system] [--size WxH] [--keep]`:
//! opens the same item page in this repository's Gallery and in the installed WinUI 3
//! Gallery, sizes both windows identically, captures them with `agent-desktop`, and
//! writes `ours.png`, `winui.png`, `side-by-side.png`, and `diff.png` to a temporary
//! directory per item and theme.
//!
//! `--theme` passes `--theme` to this repository's Gallery and sets the WinUI 3
//! Gallery's own Settings > App theme before the items are captured; the WinUI 3
//! Gallery keeps that setting, so finish with `--theme system` to restore its default.

use std::{
    env, fs,
    path::PathBuf,
    process::{Child, Command, Stdio},
    thread,
    time::Duration,
};

use image::{Rgba, RgbaImage};
use serde_json::Value;

use crate::Result;

const OUR_APP: &str = "gpui-winui-gallery.exe";
const WINUI_APP: &str = "WinUIGallery.exe";

const WINUI_AUMID: &str = "shell:AppsFolder\\Microsoft.WinUI3ControlsGallery_8wekyb3d8bbwe!App";

const USAGE: &str =
    "usage: cargo xtask parity <item-id>... [--theme light|dark|system] [--size WxH] [--keep]";

#[derive(Clone, Copy, Debug, PartialEq)]
enum Theme {
    Light,
    Dark,
    System,
}

impl Theme {
    fn parse(value: &str) -> Result<Self> {
        match value {
            "light" => Ok(Self::Light),
            "dark" => Ok(Self::Dark),
            "system" => Ok(Self::System),
            _ => Err("--theme needs light, dark, or system".into()),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::System => "system",
        }
    }

    /// The `themeMode` ComboBox item in the WinUI 3 Gallery's `SettingsPage.xaml`.
    fn winui_option(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Dark => "Dark",
            Self::System => "Use system setting",
        }
    }
}

#[derive(Debug, PartialEq)]
struct Options {
    items: Vec<String>,
    size: (u32, u32),
    keep: bool,
    theme: Option<Theme>,
}

impl Options {
    fn parse(args: &[&str]) -> Result<Self> {
        let mut options = Self {
            items: Vec::new(),
            size: (1400, 900),
            keep: false,
            theme: None,
        };
        let mut iter = args.iter();
        while let Some(arg) = iter.next() {
            match *arg {
                "--size" => {
                    let value = iter.next().ok_or("--size needs WxH")?;
                    let (w, h) = value.split_once('x').ok_or("--size needs WxH")?;
                    options.size = (w.parse()?, h.parse()?);
                }
                "--theme" => {
                    let value = iter.next().ok_or("--theme needs a value")?;
                    options.theme = Some(Theme::parse(value)?);
                }
                "--keep" => options.keep = true,
                flag if flag.starts_with('-') => {
                    return Err(format!("unknown option {flag}\n{USAGE}").into());
                }
                item => options.items.push(item.to_owned()),
            }
        }
        if options.items.is_empty() && options.theme.is_none() {
            return Err(USAGE.into());
        }
        Ok(options)
    }
}

pub(crate) fn run(args: &[&str]) -> Result {
    let Options {
        items,
        size,
        keep,
        theme,
    } = Options::parse(args)?;

    if let Some(theme) = theme {
        set_winui_theme(theme)?;
    }
    if items.is_empty() {
        return Ok(());
    }

    let status = Command::new(env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .args(["build", "-q", "-p", "gpui-winui-gallery"])
        .status()?;
    if !status.success() {
        return Err("building the Gallery failed".into());
    }
    let target = env::var("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("target"));
    let exe = target.join("debug").join(OUR_APP);

    let last = items.len() - 1;
    let mut failed = Vec::new();
    for (index, item) in items.iter().enumerate() {
        match capture(&exe, item, size, theme, keep && index == last) {
            Ok((out, ratio)) => {
                println!(
                    "{item}: {:.1}% differing pixels, {}",
                    ratio * 100.0,
                    out.display()
                );
            }
            Err(error) => {
                eprintln!("{item}: failed: {error}");
                failed.push(item.as_str());
            }
        }
    }
    if !failed.is_empty() {
        return Err(format!("no comparison for {}", failed.join(", ")).into());
    }
    Ok(())
}

fn capture(
    exe: &PathBuf,
    item: &str,
    size: (u32, u32),
    theme: Option<Theme>,
    keep: bool,
) -> Result<(PathBuf, f64)> {
    kill(OUR_APP);
    let mut command = Command::new(exe);
    command.args(["--item", item, "--size", &format!("{}x{}", size.0, size.1)]);
    if let Some(theme @ (Theme::Light | Theme::Dark)) = theme {
        command.args(["--theme", theme.name()]);
    }
    let mut ours: Child = command
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    // Each deep link starts a new WinUI 3 Gallery instance; close old ones so the
    // captured window shows this item.
    kill(WINUI_APP);
    thread::sleep(Duration::from_millis(500));
    // `Home` opens the start page: launch the app instead of deep-linking an item.
    let link = if item == "Home" {
        WINUI_AUMID.to_owned()
    } else {
        format!("winui3gallery://item/{item}")
    };
    Command::new("explorer.exe")
        .arg(link)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;
    thread::sleep(Duration::from_secs(6));

    let folder = match theme {
        Some(theme) => format!("{item}-{}", theme.name()),
        None => item.to_owned(),
    };
    let out = env::temp_dir().join("gpui-winui-parity").join(folder);
    fs::create_dir_all(&out)?;
    let mut shots = Vec::new();
    for (app, name) in [(OUR_APP, "ours.png"), (WINUI_APP, "winui.png")] {
        let id = window_id(app)?;
        // A maximized window ignores size changes until it is restored.
        let _ = desktop(&["restore", "--window-id", &id]);
        desktop(&[
            "resize-window",
            "--window-id",
            &id,
            "--width",
            &size.0.to_string(),
            "--height",
            &size.1.to_string(),
        ])?;
        thread::sleep(Duration::from_millis(1500));
        let path = out.join(name);
        desktop(&["screenshot", "--window-id", &id, &path.to_string_lossy()])?;
        shots.push(path);
    }
    if !keep {
        let _ = ours.kill();
    }

    let ours_image = image::open(&shots[0])?.to_rgba8();
    let winui_image = image::open(&shots[1])?.to_rgba8();
    side_by_side(&ours_image, &winui_image).save(out.join("side-by-side.png"))?;
    let (diff, ratio) = difference(&ours_image, &winui_image);
    diff.save(out.join("diff.png"))?;
    Ok((out, ratio))
}

fn kill(app: &str) {
    let _ = Command::new("taskkill")
        .args(["/IM", app, "/F"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

/// Opens the WinUI 3 Gallery's Settings page and selects the App theme, which the
/// Gallery stores in its local settings and applies to later launches.
fn set_winui_theme(theme: Theme) -> Result {
    kill(WINUI_APP);
    thread::sleep(Duration::from_millis(500));
    Command::new("explorer.exe")
        .arg(WINUI_AUMID)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;
    let settings = wait_for_ref("option", "Settings")?;
    desktop(&["select", &settings, "Settings"])?;
    let combo = wait_for_ref("combobox", "App theme")?;
    desktop(&["select", &combo, theme.winui_option()])?;
    thread::sleep(Duration::from_millis(1000));
    kill(WINUI_APP);
    Ok(())
}

fn wait_for_ref(role: &str, name: &str) -> Result<String> {
    for _ in 0..60 {
        if let Ok(found) = desktop(&["find", "--app", WINUI_APP, "--role", role, "--name", name])
            && let Some(id) = found["data"]["matches"]
                .as_array()
                .into_iter()
                .flatten()
                .find_map(|m| m["ref_id"].as_str())
        {
            return Ok(id.to_owned());
        }
        thread::sleep(Duration::from_millis(500));
    }
    Err(format!("no {role} named {name} in {WINUI_APP}").into())
}

fn desktop(args: &[&str]) -> Result<Value> {
    // npm installs agent-desktop as a .cmd shim on Windows.
    let program = if cfg!(windows) {
        "agent-desktop.cmd"
    } else {
        "agent-desktop"
    };
    let output = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .output()?;
    let text = String::from_utf8_lossy(&output.stdout);
    let value: Value = serde_json::from_str(text.trim())
        .map_err(|e| format!("agent-desktop {}: {e}: {text}", args[0]))?;
    if value["ok"] != Value::Bool(true) {
        return Err(format!("agent-desktop {} failed: {text}", args[0]).into());
    }
    Ok(value)
}

fn window_id(app: &str) -> Result<String> {
    let windows = desktop(&["list-windows"])?;
    windows["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|window| window["app_name"] == app && window["minimized"] == Value::Bool(false))
        .filter(|window| window["bounds"]["x"].as_f64().is_some_and(|x| x > -10000.0))
        .max_by_key(|window| window["bounds"]["width"].as_f64().unwrap_or(0.0) as i64)
        .and_then(|window| window["id"].as_str())
        .map(str::to_owned)
        .ok_or_else(|| format!("no window for {app}").into())
}

fn side_by_side(left: &RgbaImage, right: &RgbaImage) -> RgbaImage {
    let gap = 16;
    let mut out = RgbaImage::from_pixel(
        left.width() + gap + right.width(),
        left.height().max(right.height()),
        Rgba([255, 0, 255, 255]),
    );
    image::imageops::overlay(&mut out, left, 0, 0);
    image::imageops::overlay(&mut out, right, i64::from(left.width() + gap), 0);
    out
}

/// Pixels that differ by more than a small tolerance are drawn red over a dimmed
/// copy of our capture.
fn difference(ours: &RgbaImage, winui: &RgbaImage) -> (RgbaImage, f64) {
    let width = ours.width().min(winui.width());
    let height = ours.height().min(winui.height());
    let mut out = RgbaImage::new(width, height);
    let mut differing = 0u64;
    for y in 0..height {
        for x in 0..width {
            let a = ours.get_pixel(x, y).0;
            let b = winui.get_pixel(x, y).0;
            let delta = (0..3)
                .map(|i| i32::from(a[i]).abs_diff(i32::from(b[i])))
                .max()
                .unwrap_or(0);
            if delta > 24 {
                differing += 1;
                out.put_pixel(x, y, Rgba([255, 0, 0, 255]));
            } else {
                let dim = |v: u8| v / 3;
                out.put_pixel(x, y, Rgba([dim(a[0]), dim(a[1]), dim(a[2]), 255]));
            }
        }
    }
    let total = (u64::from(width) * u64::from(height)).max(1);
    (out, differing as f64 / total as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_reject_unknown_flags_and_missing_items() {
        let options = Options::parse(&["Button", "--size", "800x600", "--theme", "dark"]).unwrap();
        assert_eq!(options.items, ["Button"]);
        assert_eq!(options.size, (800, 600));
        assert_eq!(options.theme, Some(Theme::Dark));
        assert!(Options::parse(&["Button", "--kepp"]).is_err());
        assert!(Options::parse(&["--keep"]).is_err());
        assert!(Options::parse(&["Button", "--size", "800"]).is_err());
    }
}
