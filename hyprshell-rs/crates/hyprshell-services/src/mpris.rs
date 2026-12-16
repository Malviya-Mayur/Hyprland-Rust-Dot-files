use anyhow::Result;
use hyprshell_core::{MediaCommand, MprisPlayer, PlaybackState};
use std::collections::HashMap;
use zbus::zvariant::OwnedValue;
use zbus::{Connection, proxy};

#[proxy(
    interface = "org.mpris.MediaPlayer2.Player",
    default_path = "/org/mpris/MediaPlayer2"
)]
trait MprisMediaPlayer {
    fn play_pause(&self) -> zbus::Result<()>;
    fn next(&self) -> zbus::Result<()>;
    fn previous(&self) -> zbus::Result<()>;

    #[zbus(property)]
    fn playback_status(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn metadata(&self) -> zbus::Result<HashMap<String, OwnedValue>>;

    #[zbus(property)]
    fn position(&self) -> zbus::Result<i64>;
}

/// Normalizes dynamic browser & media player MPRIS bus names into clean human labels.
/// Web browsers spawn PID-suffixed bus names such as:
///   - `org.mpris.MediaPlayer2.firefox.instance_1_42`
///   - `org.mpris.MediaPlayer2.chromium.instance12345`
///   - `org.mpris.MediaPlayer2.chrome.instance9981`
///   - `org.mpris.MediaPlayer2.brave.instance5102`
///   - `org.mpris.MediaPlayer2.zen.instance_1_19`
pub fn friendly_source_label(bus_name: &str) -> String {
    let suffix = bus_name
        .strip_prefix("org.mpris.MediaPlayer2.")
        .unwrap_or(bus_name)
        .to_lowercase();

    if suffix.starts_with("firefox") {
        "Firefox".into()
    } else if suffix.starts_with("zen") {
        "Zen Browser".into()
    } else if suffix.starts_with("brave") {
        "Brave".into()
    } else if suffix.starts_with("vivaldi") {
        "Vivaldi".into()
    } else if suffix.starts_with("chromium") {
        "Chromium".into()
    } else if suffix.starts_with("chrome") || suffix.starts_with("google-chrome") {
        "Chrome".into()
    } else if suffix.starts_with("edge") || suffix.starts_with("msedge") {
        "Edge".into()
    } else if suffix.starts_with("librewolf") {
        "LibreWolf".into()
    } else if suffix.starts_with("spotify") {
        "Spotify".into()
    } else if suffix.starts_with("mpv") {
        "MPV".into()
    } else if suffix.starts_with("vlc") {
        "VLC".into()
    } else {
        let base = suffix.split('.').next().unwrap_or("Media");
        let mut chars = base.chars();
        match chars.next() {
            Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            None => "Media".into(),
        }
    }
}

/// Scans ALL active `org.mpris.MediaPlayer2.*` bus names across browsers and native apps,
/// sorting currently Playing sessions first so browser tabs take focus seamlessly.
pub async fn list_players(conn: &Connection) -> Result<Vec<MprisPlayer>> {
    let dbus = zbus::fdo::DBusProxy::new(conn).await?;
    let names = dbus.list_names().await?;

    let mut players = Vec::new();
    for bus in names {
        let bus_str = bus.as_str();
        if !bus_str.starts_with("org.mpris.MediaPlayer2.") {
            continue;
        }

        let Ok(proxy) = MprisMediaPlayerProxy::builder(conn)
            .destination(bus_str.to_string())?
            .build()
            .await
        else {
            continue;
        };

        let status_str = proxy.playback_status().await.unwrap_or_default();
        let status = match status_str.as_str() {
            "Playing" => PlaybackState::Playing,
            "Paused" => PlaybackState::Paused,
            _ => PlaybackState::Stopped,
        };

        let metadata = proxy.metadata().await.unwrap_or_default();
        let title = metadata
            .get("xesam:title")
            .and_then(|v| <&str>::try_from(v).ok())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("Untitled Media")
            .to_string();

        let artist = metadata
            .get("xesam:artist")
            .and_then(|v| <Vec<String>>::try_from(v.clone()).ok())
            .map(|list| list.join(", "))
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| friendly_source_label(bus_str));

        let duration_us = metadata
            .get("mpris:length")
            .and_then(|v| i64::try_from(v).ok().or_else(|| u64::try_from(v).ok().map(|u| u as i64)))
            .unwrap_or(0);

        let pos_us = proxy.position().await.unwrap_or(0).max(0);

        players.push(MprisPlayer {
            bus_name: bus_str.to_string(),
            source_label: friendly_source_label(bus_str),
            title,
            artist,
            status,
            position_secs: (pos_us / 1_000_000) as u64,
            duration_secs: (duration_us.max(0) / 1_000_000) as u64,
        });
    }

    // Prioritize Playing > Paused > Stopped so active browser media is always first.
    players.sort_by_key(|p| match p.status {
        PlaybackState::Playing => 0,
        PlaybackState::Paused => 1,
        PlaybackState::Stopped => 2,
    });

    Ok(players)
}

pub async fn control_player(conn: &Connection, bus_name: &str, action: MediaCommand) -> Result<()> {
    let proxy = MprisMediaPlayerProxy::builder(conn)
        .destination(bus_name.to_string())?
        .build()
        .await?;

    match action {
        MediaCommand::PlayPause => proxy.play_pause().await?,
        MediaCommand::Next => proxy.next().await?,
        MediaCommand::Previous => proxy.previous().await?,
        MediaCommand::CyclePlayer => {}
    }

    Ok(())
}
