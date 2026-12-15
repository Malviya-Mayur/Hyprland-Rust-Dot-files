use anyhow::{Context, Result};
use serde::Deserialize;
use std::path::PathBuf;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;
use tokio::sync::mpsc;

/// Resolves Hyprland's IPC socket paths purely from runtime environment variables.
fn hypr_socket_path(socket_name: &str) -> Result<PathBuf> {
    let runtime = std::env::var("XDG_RUNTIME_DIR")
        .context("XDG_RUNTIME_DIR not set — are you running inside a Wayland session?")?;
    let sig = std::env::var("HYPRLAND_INSTANCE_SIGNATURE")
        .context("HYPRLAND_INSTANCE_SIGNATURE not set — Hyprland not detected")?;
    Ok(PathBuf::from(runtime).join("hypr").join(sig).join(socket_name))
}

/// Sends a raw IPC command to Hyprland's `.socket.sock` and returns the response string.
pub async fn send_command(cmd: &str) -> Result<String> {
    let path = hypr_socket_path(".socket.sock")?;
    let mut stream = UnixStream::connect(&path).await?;
    stream.write_all(cmd.as_bytes()).await?;
    stream.shutdown().await?;
    let mut response = String::new();
    stream.read_to_string(&mut response).await?;
    Ok(response)
}

pub async fn dispatch_workspace(id: i32) -> Result<()> {
    let clamped = id.clamp(1, 9);
    let _ = send_command(&format!("dispatch workspace {clamped}")).await?;
    Ok(())
}

pub async fn dispatch_exec(command: &str) -> Result<()> {
    let _ = send_command(&format!("dispatch exec {command}")).await?;
    Ok(())
}

pub async fn dispatch_exit() -> Result<()> {
    let _ = send_command("dispatch exit").await?;
    Ok(())
}

#[derive(Debug, Deserialize)]
struct HyprWorkspace {
    id: i32,
    windows: usize,
}

#[derive(Debug, Deserialize)]
struct HyprActiveWorkspace {
    id: i32,
}

/// Queries active workspace ID and occupied workspace list directly from Hyprland JSON IPC.
pub async fn query_workspaces() -> Result<(i32, Vec<(i32, usize)>)> {
    let active_json = send_command("j/activeworkspace").await?;
    let all_json = send_command("j/workspaces").await?;

    let active: HyprActiveWorkspace = serde_json::from_str(&active_json)?;
    let all: Vec<HyprWorkspace> = serde_json::from_str(&all_json)?;

    let occupied = all
        .into_iter()
        .filter(|w| w.id >= 1 && w.id <= 9)
        .map(|w| (w.id, w.windows))
        .collect();

    Ok((active.id, occupied))
}

#[derive(Debug, Deserialize)]
struct HyprCursorPos {
    x: f32,
    y: f32,
}

/// Queries live pointer coordinates from Hyprland for the `Super + Alt + Mouse Move` gesture.
pub async fn query_cursor_pos() -> Result<(f32, f32)> {
    let json = send_command("j/cursorpos").await?;
    let pos: HyprCursorPos = serde_json::from_str(&json)?;
    Ok((pos.x, pos.y))
}

/// Subscribes to Hyprland `.socket2.sock` real-time workspace and window events.
pub async fn listen_workspace_events(tx: mpsc::UnboundedSender<(i32, Vec<(i32, usize)>)>) -> Result<()> {
    if let Ok(snapshot) = query_workspaces().await {
        let _ = tx.send(snapshot);
    }

    let path = hypr_socket_path(".socket2.sock")?;
    let stream = UnixStream::connect(&path).await?;
    let mut lines = BufReader::new(stream).lines();

    while let Some(line) = lines.next_line().await? {
        if line.starts_with("workspace>>")
            || line.starts_with("workspacev2>>")
            || line.starts_with("createworkspace>>")
            || line.starts_with("destroyworkspace>>")
            || line.starts_with("openwindow>>")
            || line.starts_with("closewindow>>")
            || line.starts_with("movewindow>>")
        {
            if let Ok(snapshot) = query_workspaces().await {
                let _ = tx.send(snapshot);
            }
        }
    }

    Ok(())
}
