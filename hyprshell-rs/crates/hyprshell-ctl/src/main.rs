use hyprshell_core::{ArrowDir, IpcCommand, MediaCommand, socket_path};
use std::io::Write;
use std::os::unix::net::UnixStream;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = match args.first().map(String::as_str) {
        Some("toggle-ring") => IpcCommand::ToggleRing,
        Some("ring-arrow") => {
            let dir = match args.get(1).map(String::as_str) {
                Some("up") => ArrowDir::Up,
                Some("down") => ArrowDir::Down,
                Some("left") => ArrowDir::Left,
                _ => ArrowDir::Right,
            };
            IpcCommand::RingArrow { dir }
        }
        Some("ring-arm") => IpcCommand::RingArmGesture,
        Some("ring-disarm") => IpcCommand::RingDisarmGesture,
        Some("toggle-search") => IpcCommand::ToggleSearch,
        Some("toggle-hub") => IpcCommand::ToggleHub,
        Some("workspace") => {
            let id = args
                .get(1)
                .and_then(|s| s.parse::<i32>().ok())
                .unwrap_or(1)
                .clamp(1, 9);
            IpcCommand::SwitchWorkspace { id }
        }
        Some("workspace-step") => {
            let delta = match args.get(1).map(String::as_str) {
                Some("prev") => -1,
                _ => 1,
            };
            IpcCommand::WorkspaceStep { delta }
        }
        Some("media") => {
            let action = match args.get(1).map(String::as_str) {
                Some("next") => MediaCommand::Next,
                Some("prev") | Some("previous") => MediaCommand::Previous,
                Some("cycle-player") => MediaCommand::CyclePlayer,
                _ => MediaCommand::PlayPause,
            };
            IpcCommand::Media { action }
        }
        _ => {
            eprintln!(
                "Usage: hyprshell-ctl <toggle-ring | ring-arrow <up|down|left|right> | ring-arm | ring-disarm | toggle-search | toggle-hub | workspace <1-9> | workspace-step <prev|next> | media <play-pause|next|prev|cycle-player>>"
            );
            std::process::exit(1);
        }
    };

    let sock = socket_path();
    let mut stream = match UnixStream::connect(&sock) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("Could not connect to hyprshell-daemon at {:?}: {err}", sock);
            std::process::exit(1);
        }
    };

    if let Ok(mut payload) = serde_json::to_string(&cmd) {
        payload.push('\n');
        let _ = stream.write_all(payload.as_bytes());
    }
}
