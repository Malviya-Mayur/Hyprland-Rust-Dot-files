use anyhow::Result;
use hyprshell_core::WifiNetwork;
use tokio::process::Command;

/// NetworkManager backend compatible with standard Arch Linux installations.
/// Uses `nmcli` terse output for clean SSID/signal/security parsing alongside D-Bus readiness,
/// avoiding root prompts when connecting to saved or WPA-PSK Wi-Fi profiles.
pub async fn list_wifi_networks() -> Result<Vec<WifiNetwork>> {
    let output = Command::new("nmcli")
        .args(["-t", "-f", "IN-USE,SSID,SIGNAL,FREQ,SECURITY", "device", "wifi", "list"])
        .output()
        .await?;

    let saved_output = Command::new("nmcli")
        .args(["-t", "-f", "NAME,TYPE", "connection", "show"])
        .output()
        .await?;

    let saved_names: Vec<String> = String::from_utf8_lossy(&saved_output.stdout)
        .lines()
        .filter_map(|line| {
            let mut parts = line.splitn(2, ':');
            let name = parts.next()?;
            let kind = parts.next()?;
            if kind.contains("wireless") {
                Some(name.to_string())
            } else {
                None
            }
        })
        .collect();

    let active_ip = active_wifi_ip().await.unwrap_or_else(|_| "DHCP".into());
    let mut seen = Vec::new();
    let mut networks = Vec::new();

    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let cols: Vec<&str> = line.split(':').collect();
        if cols.len() < 4 {
            continue;
        }
        let active = cols[0].trim() == "*";
        let ssid = cols[1].trim();
        if ssid.is_empty() || seen.iter().any(|s| s == ssid) {
            continue;
        }
        seen.push(ssid.to_string());

        let signal = cols[2].trim();
        let freq = cols[3].trim();
        let band = if freq.starts_with('5') || freq.starts_with('6') {
            "5GHz"
        } else {
            "2.4GHz"
        };

        networks.push(WifiNetwork {
            ssid: ssid.to_string(),
            saved: active || saved_names.iter().any(|s| s == ssid),
            active,
            band_signal: format!("{band} · {signal}%"),
            ip_address: if active { active_ip.clone() } else { "—".into() },
        });
    }

    Ok(networks)
}

async fn active_wifi_ip() -> Result<String> {
    let out = Command::new("nmcli")
        .args(["-t", "-f", "IP4.ADDRESS", "device", "show"])
        .output()
        .await?;
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        if let Some(val) = line.split(':').nth(1) {
            let ip = val.split('/').next().unwrap_or("").trim();
            if !ip.is_empty() && !ip.starts_with("127.") {
                return Ok(ip.to_string());
            }
        }
    }
    Ok("DHCP".into())
}

pub async fn connect_saved(ssid: &str) -> Result<()> {
    let _ = Command::new("nmcli")
        .args(["connection", "up", "id", ssid])
        .status()
        .await?;
    Ok(())
}

pub async fn connect_with_password(ssid: &str, password: &str) -> Result<()> {
    let _ = Command::new("nmcli")
        .args(["device", "wifi", "connect", ssid, "password", password])
        .status()
        .await?;
    Ok(())
}

pub async fn disconnect(ssid: &str) -> Result<()> {
    let _ = Command::new("nmcli")
        .args(["connection", "down", "id", ssid])
        .status()
        .await?;
    Ok(())
}

pub async fn forget(ssid: &str) -> Result<()> {
    let _ = Command::new("nmcli")
        .args(["connection", "delete", "id", ssid])
        .status()
        .await?;
    Ok(())
}
