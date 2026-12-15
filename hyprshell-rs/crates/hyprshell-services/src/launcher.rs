use hyprshell_core::{LauncherEntry, LauncherKind, ShellConfig};
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

/// Scans standard XDG application directories relative to `$XDG_DATA_HOME` / `$HOME`
/// with zero hardcoded user paths, plus registers built-in HyprShell commands.
pub fn scan_entries(config: &ShellConfig) -> Vec<LauncherEntry> {
    let mut entries = builtin_commands(config);
    let mut seen_names = HashSet::new();

    for dir in desktop_dirs() {
        let Ok(read) = fs::read_dir(dir) else {
            continue;
        };
        for item in read.flatten() {
            let path = item.path();
            if path.extension().and_then(|s| s.to_str()) != Some("desktop") {
                continue;
            }
            if let Some(entry) = parse_desktop_file(&path) {
                if seen_names.insert(entry.name.to_lowercase()) {
                    entries.push(entry);
                }
            }
        }
    }

    entries.sort_by(|a, b| {
        let rank = |k: LauncherKind| match k {
            LauncherKind::Calculator => 0,
            LauncherKind::App => 1,
            LauncherKind::Command => 2,
        };
        rank(a.kind)
            .cmp(&rank(b.kind))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    entries
}

fn desktop_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![
        PathBuf::from("/usr/share/applications"),
        PathBuf::from("/usr/local/share/applications"),
    ];

    if let Ok(xdg_data) = std::env::var("XDG_DATA_HOME") {
        if !xdg_data.trim().is_empty() {
            dirs.push(PathBuf::from(xdg_data).join("applications"));
        }
    } else if let Ok(home) = std::env::var("HOME") {
        dirs.push(PathBuf::from(home).join(".local/share/applications"));
    }

    dirs
}

fn parse_desktop_file(path: &std::path::Path) -> Option<LauncherEntry> {
    let content = fs::read_to_string(path).ok()?;
    let mut in_entry = false;
    let mut name = None;
    let mut comment = None;
    let mut exec = None;
    let mut hidden = false;

    for line in content.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_entry {
            continue;
        }
        if let Some(val) = line.strip_prefix("NoDisplay=") {
            if val.eq_ignore_ascii_case("true") {
                hidden = true;
            }
        } else if let Some(val) = line.strip_prefix("Hidden=") {
            if val.eq_ignore_ascii_case("true") {
                hidden = true;
            }
        } else if let Some(val) = line.strip_prefix("Name=") {
            name = Some(val.to_string());
        } else if let Some(val) = line.strip_prefix("Comment=") {
            comment = Some(val.to_string());
        } else if let Some(val) = line.strip_prefix("Exec=") {
            // Strip freedesktop field codes (%u, %U, %f, %F)
            let cleaned = val
                .split_whitespace()
                .filter(|tok| !tok.starts_with('%'))
                .collect::<Vec<_>>()
                .join(" ");
            exec = Some(cleaned);
        }
    }

    if hidden {
        return None;
    }

    let name = name?;
    let exec = exec?;
    let id = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("app")
        .to_string();

    Some(LauncherEntry {
        id,
        kind: LauncherKind::App,
        name,
        description: comment.unwrap_or_else(|| "Wayland application".into()),
        exec: exec.clone(),
        shortcut_hint: exec.split_whitespace().next().unwrap_or("").to_string(),
    })
}

fn builtin_commands(config: &ShellConfig) -> Vec<LauncherEntry> {
    vec![
        LauncherEntry {
            id: "cmd-ring".into(),
            kind: LauncherKind::Command,
            name: "Toggle Radial Control Ring".into(),
            description: "Wi-Fi, Bluetooth, Volume, Brightness & Power".into(),
            exec: "internal:toggle-ring".into(),
            shortcut_hint: "Super + Alt".into(),
        },
        LauncherEntry {
            id: "cmd-terminal".into(),
            kind: LauncherKind::Command,
            name: format!("Open Terminal ({})", config.apps.terminal),
            description: "Default configured terminal emulator".into(),
            exec: config.apps.terminal.clone(),
            shortcut_hint: "Super + Return".into(),
        },
        LauncherEntry {
            id: "cmd-browser".into(),
            kind: LauncherKind::Command,
            name: format!("Open Web Browser ({})", config.apps.browser),
            description: "Default configured web browser".into(),
            exec: config.apps.browser.clone(),
            shortcut_hint: "Super + W".into(),
        },
        LauncherEntry {
            id: "cmd-shot-region".into(),
            kind: LauncherKind::Command,
            name: "Screenshot Region".into(),
            description: "grim + slurp -> copy to clipboard via wl-copy".into(),
            exec: "sh -c 'grim -g \"$(slurp)\" - | wl-copy'".into(),
            shortcut_hint: "Print".into(),
        },
        LauncherEntry {
            id: "cmd-shot-full".into(),
            kind: LauncherKind::Command,
            name: "Screenshot Fullscreen".into(),
            description: "grim -> copy full output to wl-copy".into(),
            exec: "sh -c 'grim - | wl-copy'".into(),
            shortcut_hint: "Shift + Print".into(),
        },
        LauncherEntry {
            id: "cmd-media".into(),
            kind: LauncherKind::Command,
            name: "Toggle Media Playback".into(),
            description: "Play / Pause active browser or native player".into(),
            exec: "internal:media-toggle".into(),
            shortcut_hint: "Media".into(),
        },
        LauncherEntry {
            id: "cmd-lock".into(),
            kind: LauncherKind::Command,
            name: "Lock Screen".into(),
            description: "Lock Wayland session via hyprlock".into(),
            exec: "hyprlock".into(),
            shortcut_hint: "Super + L".into(),
        },
    ]
}
