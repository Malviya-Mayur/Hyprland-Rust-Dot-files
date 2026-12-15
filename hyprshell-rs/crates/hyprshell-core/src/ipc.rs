use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ArrowDir {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MediaCommand {
    PlayPause,
    Next,
    Previous,
    CyclePlayer,
}

/// Commands exchanged between `hyprshell-ctl` and `hyprshell-daemon` over Unix socket.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "kebab-case")]
pub enum IpcCommand {
    ToggleRing,
    RingArrow { dir: ArrowDir },
    /// Armed when Super + Alt is pressed; daemon watches cursor movement beyond deadzone.
    RingArmGesture,
    /// Disarmed when Super + Alt is released.
    RingDisarmGesture,
    ToggleSearch,
    ToggleHub,
    SwitchWorkspace { id: i32 },
    WorkspaceStep { delta: i8 },
    Media { action: MediaCommand },
    Ping,
}

/// Portable runtime socket path resolved via `$XDG_RUNTIME_DIR/hyprshell.sock`.
pub fn socket_path() -> PathBuf {
    if let Ok(runtime) = std::env::var("XDG_RUNTIME_DIR") {
        if !runtime.trim().is_empty() {
            return PathBuf::from(runtime).join("hyprshell.sock");
        }
    }
    let uid = std::env::var("UID").unwrap_or_else(|_| "1000".into());
    PathBuf::from(format!("/tmp/hyprshell-{uid}.sock"))
}
