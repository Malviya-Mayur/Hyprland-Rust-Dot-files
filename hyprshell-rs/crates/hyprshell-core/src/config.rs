use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Portable user configuration loaded via XDG directories (zero hardcoded usernames).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShellConfig {
    #[serde(default)]
    pub apps: DefaultAppsConfig,
    #[serde(default)]
    pub gesture: GestureConfig,
    #[serde(default)]
    pub workspaces: WorkspaceConfig,
    #[serde(default)]
    pub notifications: NotificationConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DefaultAppsConfig {
    pub terminal: String,
    pub browser: String,
    pub file_manager: String,
    pub editor: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GestureConfig {
    /// Minimum cursor movement in pixels while holding Super + Alt to summon the Radial Ring.
    pub mouse_deadzone_px: f32,
    /// Polling cadence in milliseconds while Super + Alt is actively held.
    pub poll_interval_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceConfig {
    /// Number of workspaces shown in the right-edge indicator (default 9 for Super + 1..9).
    pub count: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationConfig {
    /// Supported backends: "mako", "swaync", or "internal".
    pub dnd_backend: String,
}

impl Default for DefaultAppsConfig {
    fn default() -> Self {
        Self {
            terminal: "ghostty".into(),
            browser: "firefox".into(),
            file_manager: "thunar".into(),
            editor: "nvim".into(),
        }
    }
}

impl Default for GestureConfig {
    fn default() -> Self {
        Self {
            mouse_deadzone_px: 14.0,
            poll_interval_ms: 16,
        }
    }
}

impl Default for WorkspaceConfig {
    fn default() -> Self {
        Self { count: 9 }
    }
}

impl Default for NotificationConfig {
    fn default() -> Self {
        Self {
            dnd_backend: "mako".into(),
        }
    }
}

impl Default for ShellConfig {
    fn default() -> Self {
        Self {
            apps: DefaultAppsConfig::default(),
            gesture: GestureConfig::default(),
            workspaces: WorkspaceConfig::default(),
            notifications: NotificationConfig::default(),
        }
    }
}

impl ShellConfig {
    /// Resolves `$XDG_CONFIG_HOME/hyprshell/config.toml` (falling back to `$HOME/.config/hyprshell/config.toml`).
    pub fn config_path() -> Option<PathBuf> {
        if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
            if !xdg.trim().is_empty() {
                return Some(PathBuf::from(xdg).join("hyprshell").join("config.toml"));
            }
        }
        ProjectDirs::from("org", "hyprshell", "hyprshell")
            .map(|dirs| dirs.config_dir().join("config.toml"))
    }

    pub fn load_or_default() -> Self {
        let Some(path) = Self::config_path() else {
            return Self::default();
        };
        match std::fs::read_to_string(path) {
            Ok(raw) => toml::from_str(&raw).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }
}
