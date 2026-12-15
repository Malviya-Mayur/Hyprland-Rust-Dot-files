use anyhow::Result;
use tokio::process::Command;

/// PipeWire / WirePlumber volume backend (`wpctl`).
/// Abstracted cleanly so native `libpipewire` can be swapped in later without touching UI crates.
pub async fn get_volume() -> Result<(u8, bool)> {
    let out = Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SINK@"])
        .output()
        .await?;

    let text = String::from_utf8_lossy(&out.stdout);
    let muted = text.contains("[MUTED]");
    let pct = text
        .split_whitespace()
        .nth(1)
        .and_then(|v| v.parse::<f32>().ok())
        .map(|f| (f * 100.0).round().clamp(0.0, 100.0) as u8)
        .unwrap_or(50);

    Ok((pct, muted))
}

pub async fn set_volume(pct: u8) -> Result<()> {
    let clamped = pct.clamp(0, 100);
    let _ = Command::new("wpctl")
        .args(["set-mute", "@DEFAULT_AUDIO_SINK@", "0"])
        .status()
        .await;
    let _ = Command::new("wpctl")
        .args(["set-volume", "@DEFAULT_AUDIO_SINK@", &format!("{clamped}%")])
        .status()
        .await?;
    Ok(())
}

pub async fn toggle_mute() -> Result<()> {
    let _ = Command::new("wpctl")
        .args(["set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"])
        .status()
        .await?;
    Ok(())
}
