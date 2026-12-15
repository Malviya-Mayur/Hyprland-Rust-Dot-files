use anyhow::Result;
use hyprshell_core::PowerAction;
use tokio::process::Command;
use zbus::{Connection, proxy};

#[proxy(
    interface = "org.freedesktop.login1.Manager",
    default_service = "org.freedesktop.login1",
    default_path = "/org/freedesktop/login1"
)]
trait LoginManagerProxy {
    fn suspend(&self, interactive: bool) -> zbus::Result<()>;
    fn reboot(&self, interactive: bool) -> zbus::Result<()>;
    fn power_off(&self, interactive: bool) -> zbus::Result<()>;
}

pub async fn execute_power_action(system_conn: &Connection, action: PowerAction) -> Result<()> {
    match action {
        PowerAction::Lock => {
            let _ = Command::new("hyprlock").spawn()?;
        }
        PowerAction::Logout => {
            crate::hyprland::dispatch_exit().await?;
        }
        PowerAction::Sleep => {
            let mgr = LoginManagerProxy::new(system_conn).await?;
            mgr.suspend(false).await?;
        }
        PowerAction::Restart => {
            let mgr = LoginManagerProxy::new(system_conn).await?;
            mgr.reboot(false).await?;
        }
        PowerAction::Shutdown => {
            let mgr = LoginManagerProxy::new(system_conn).await?;
            mgr.power_off(false).await?;
        }
    }
    Ok(())
}

pub async fn set_dnd(backend: &str, enabled: bool) -> Result<()> {
    match backend {
        "mako" => {
            let mode = if enabled { "add" } else { "remove" };
            let _ = Command::new("makoctl")
                .args(["mode", mode, "do-not-disturb"])
                .status()
                .await;
        }
        "swaync" => {
            let flag = if enabled { "-dn" } else { "-df" };
            let _ = Command::new("swaync-client").arg(flag).status().await;
        }
        _ => {}
    }
    Ok(())
}

pub async fn copy_to_clipboard(value: &str) -> Result<()> {
    let mut child = Command::new("wl-copy")
        .stdin(std::process::Stdio::piped())
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        use tokio::io::AsyncWriteExt;
        stdin.write_all(value.as_bytes()).await?;
    }
    let _ = child.wait().await;
    Ok(())
}
