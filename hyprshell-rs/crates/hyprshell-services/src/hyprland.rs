use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::path::PathBuf;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;
use tokio::sync::mpsc;

pub const RING_NAMESPACE: &str = "hyprshell-ring";
pub const ISLAND_NAMESPACE: &str = "hyprshell-island";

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

/// New Hyprland releases accept Lua dispatchers. Retry only the explicit syntax
/// rejection, so a command that already ran is never executed twice.
async fn dispatch(legacy: &str, lua: &str) -> Result<()> {
    let mut response = send_command(legacy).await?;
    if response.contains("dispatch in lua") {
        response = send_command(&format!("dispatch {lua}")).await?;
    }
    if response.trim() != "ok" {
        bail!("Hyprland rejected dispatcher: {}", response.trim());
    }
    Ok(())
}

/// Use a Lua long string with a delimiter absent from the command itself.
fn lua_string(value: &str) -> String {
    let mut equals = String::new();
    while value.contains(&format!("]{equals}]")) {
        equals.push('=');
    }
    // Lua discards the first newline after a long-string opener.
    format!("[{equals}[\n{value}]{equals}]")
}

pub async fn dispatch_workspace(id: i32) -> Result<()> {
    let clamped = id.clamp(1, 9);
    dispatch(
        &format!("dispatch workspace {clamped}"),
        &format!("hl.dsp.focus({{workspace=\"{clamped}\"}})"),
    )
    .await
}

pub async fn dispatch_exec(command: &str) -> Result<()> {
    dispatch(
        &format!("dispatch exec {command}"),
        &format!("hl.dsp.exec_cmd({})", lua_string(command)),
    )
    .await
}

pub async fn dispatch_exit() -> Result<()> {
    dispatch("dispatch exit", "hl.dsp.exit()").await
}

pub async fn active_window_address() -> Result<Option<String>> {
    let json = send_command("j/activewindow").await?;
    let window: serde_json::Value = serde_json::from_str(&json)?;
    Ok(window
        .get("address")
        .and_then(|value| value.as_str())
        .filter(|address| !address.is_empty() && *address != "0x0")
        .map(str::to_owned))
}

pub async fn restore_window_focus(address: &str) -> Result<()> {
    let json = send_command("j/clients").await?;
    let windows: Vec<serde_json::Value> = serde_json::from_str(&json)?;
    if !windows
        .iter()
        .any(|window| window.get("address").and_then(|value| value.as_str()) == Some(address))
    {
        return Ok(());
    }
    let selector = format!("address:{address}");
    dispatch(
        &format!("dispatch focuswindow {selector}"),
        &format!("hl.dsp.focus({{window={}}})", lua_string(&selector)),
    )
    .await
}

/// Use the mapped ring's logical bounds so this also works with scaled and
/// offset monitors. Warping happens after the layer surface has opened.
pub async fn center_ring_cursor() -> Result<()> {
    #[derive(Deserialize)]
    struct Layer {
        namespace: String,
        pid: u32,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
    }

    #[derive(Deserialize)]
    struct Output {
        levels: std::collections::HashMap<String, Vec<Layer>>,
    }

    // The UI's Opened event can precede the compositor's first layer commit.
    for _ in 0..20 {
        let json = send_command("j/layers").await?;
        let outputs: std::collections::HashMap<String, Output> = serde_json::from_str(&json)?;
        let ring = outputs
            .into_values()
            .flat_map(|output| output.levels.into_values().flatten())
            .find(|layer| layer.namespace == RING_NAMESPACE && layer.pid == std::process::id());
        if let Some(ring) = ring {
            let x = (ring.x + ring.w / 2.0).round() as i32;
            let y = (ring.y + ring.h / 2.0).round() as i32;
            return dispatch(
                &format!("dispatch movecursor {x} {y}"),
                &format!("hl.dsp.cursor.move({{x={x},y={y}}})"),
            )
            .await;
        }
        tokio::time::sleep(std::time::Duration::from_millis(16)).await;
    }
    bail!("Ring surface was not mapped in time")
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
