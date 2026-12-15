use anyhow::Result;
use std::fs;
use std::path::PathBuf;
use tokio::process::Command;

fn first_backlight_dir() -> Option<PathBuf> {
    let mut entries: Vec<PathBuf> = fs::read_dir("/sys/class/backlight")
        .ok()?
        .filter_map(|e| e.ok().map(|entry| entry.path()))
        .collect();
    entries.sort();
    entries.into_iter().next()
}

/// Reads display brightness percentage directly from Linux sysfs (`/sys/class/backlight/*`).
pub fn get_brightness_pct() -> Result<u8> {
    let Some(dir) = first_backlight_dir() else {
        return Ok(75);
    };
    let cur: f32 = fs::read_to_string(dir.join("brightness"))?.trim().parse()?;
    let max: f32 = fs::read_to_string(dir.join("max_brightness"))?.trim().parse()?;
    if max <= 0.0 {
        return Ok(75);
    }
    Ok(((cur / max) * 100.0).round().clamp(0.0, 100.0) as u8)
}

/// Writes brightness via sysfs if writable, falling back cleanly to `brightnessctl` for non-root users.
pub async fn set_brightness_pct(pct: u8) -> Result<()> {
    let clamped = pct.clamp(1, 100);
    if let Some(dir) = first_backlight_dir() {
        if let Ok(max_str) = fs::read_to_string(dir.join("max_brightness")) {
            if let Ok(max) = max_str.trim().parse::<f32>() {
                let raw = ((clamped as f32 / 100.0) * max).round() as u32;
                if fs::write(dir.join("brightness"), raw.to_string()).is_ok() {
                    return Ok(());
                }
            }
        }
    }

    let _ = Command::new("brightnessctl")
        .args(["set", &format!("{clamped}%")])
        .status()
        .await?;
    Ok(())
}
