//! `cargo xtask parity <item-id> [--size WxH] [--keep]`: opens the same item page in
//! this repository's Gallery and in the installed WinUI 3 Gallery, sizes both
//! windows identically, captures them with `agent-desktop`, and writes
//! `ours.png`, `winui.png`, `side-by-side.png`, and `diff.png` to a temporary directory.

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

pub(crate) fn run(args: &[&str]) -> Result {
    let mut item = None;
    let mut size = (1400u32, 900u32);
    let mut keep = false;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match *arg {
            "--size" => {
                let value = iter.next().ok_or("--size needs WxH")?;
                let (w, h) = value.split_once('x').ok_or("--size needs WxH")?;
                size = (w.parse()?, h.parse()?);
            }
            "--keep" => keep = true,
            other => item = Some(other.to_owned()),
        }
    }
    let item = item.ok_or("usage: cargo xtask parity <item-id> [--size WxH] [--keep]")?;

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

    let _ = Command::new("taskkill")
        .args(["/IM", OUR_APP, "/F"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let mut ours: Child = Command::new(&exe)
        .args(["--item", &item, "--size", &format!("{}x{}", size.0, size.1)])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    // Each deep link starts a new WinUI 3 Gallery instance; close old ones so the
    // captured window shows this item.
    let _ = Command::new("taskkill")
        .args(["/IM", WINUI_APP, "/F"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    thread::sleep(Duration::from_millis(500));
    // `Home` opens the start page: launch the app instead of deep-linking an item.
    let target = if item == "Home" {
        "shell:AppsFolder\\Microsoft.WinUI3ControlsGallery_8wekyb3d8bbwe!App".to_owned()
    } else {
        format!("winui3gallery://item/{item}")
    };
    Command::new("explorer.exe")
        .arg(target)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;
    thread::sleep(Duration::from_secs(6));

    let out = env::temp_dir().join("gpui-winui-parity").join(&item);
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
    println!("{}", out.display());
    println!("differing pixels: {:.1}%", ratio * 100.0);
    Ok(())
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
