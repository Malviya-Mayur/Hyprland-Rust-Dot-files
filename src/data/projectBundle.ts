import JSZip from 'jszip';

// Single source of truth: read every real Rust, TOML, Hyprland, systemd, and Bash file from /hyprshell-rs/
const rawProjectFiles = import.meta.glob('/hyprshell-rs/**/*', {
  query: '?raw',
  import: 'default',
  eager: true,
}) as Record<string, string>;

export interface ProjectFile {
  path: string; // relative path inside hyprshell-rs/
  name: string;
  group: 'Workspace Root' | 'Rust Crates' | 'Hyprland & Shell Configs' | 'Systemd & Scripts';
  crateName?: string;
  language: 'rust' | 'toml' | 'conf' | 'lua' | 'bash' | 'systemd' | 'markdown';
  content: string;
  summary: string;
}

export interface KeybindPreferences {
  terminal: string;
  browser: string;
  fileManager: string;
  editor: string;
  closeKey: string;
  terminalKey: string;
  browserKey: string;
  mouseDeadzonePx: number;
}

export const DEFAULT_KEYBIND_PREFS: KeybindPreferences = {
  terminal: 'ghostty',
  browser: 'firefox',
  fileManager: 'thunar',
  editor: 'nvim',
  closeKey: 'Q',
  terminalKey: 'Return',
  browserKey: 'W',
  mouseDeadzonePx: 14,
};

const FILE_SUMMARIES: Record<string, string> = {
  'Cargo.toml': 'Root Cargo workspace declaring all 8 modular crates and release LTO profile.',
  'README.md': 'Quickstart overview, default shortcut reference, and Arch Linux installation guide.',
  'crates/hyprshell-theme/Cargo.toml': 'Manifest for shared Matte Dark palette and iced widget styling.',
  'crates/hyprshell-theme/src/lib.rs': 'Matte Dark palette (#1A1B1E, #232428, #8FA895), transparent Wayland surface style, and custom progress bars.',
  'crates/hyprshell-core/Cargo.toml': 'Manifest for shared state, IPC schema, XDG config, and math evaluator.',
  'crates/hyprshell-core/src/lib.rs': 'Public exports for core domain types across daemon, CLI, and UI crates.',
  'crates/hyprshell-core/src/config.rs': 'Portable XDG config loader resolving $XDG_CONFIG_HOME/hyprshell/config.toml.',
  'crates/hyprshell-core/src/ipc.rs': 'Unix socket JSON protocol ($XDG_RUNTIME_DIR/hyprshell.sock) between CLI and daemon.',
  'crates/hyprshell-core/src/math.rs': 'Zero-dependency recursive-descent calculator for Dynamic Island inline math.',
  'crates/hyprshell-core/src/state.rs': 'Unified ShellState, 60fps AnimState springs, ShellMessage, Wedge geometry, and MPRIS models.',
  'crates/hyprshell-services/Cargo.toml': 'Manifest for Tokio + zbus + sysinfo Linux backend services.',
  'crates/hyprshell-services/src/lib.rs': 'Service module registry isolating Linux daemons from UI widgets.',
  'crates/hyprshell-services/src/hyprland.rs': 'Direct Hyprland Unix IPC (.socket/.socket2) for 1–9 workspaces and cursor gesture polling.',
  'crates/hyprshell-services/src/mpris.rs': 'Multi-browser MPRIS aggregator detecting Firefox, Chromium, Brave, Chrome, Zen, and Spotify.',
  'crates/hyprshell-services/src/network.rs': 'NetworkManager backend for scanning Wi-Fi SSIDs, connecting with WPA-PSK, and forgetting profiles.',
  'crates/hyprshell-services/src/bluetooth.rs': 'Pure-Rust zbus BlueZ client for paired devices, battery percentage, and connect/disconnect.',
  'crates/hyprshell-services/src/power.rs': 'Pure-Rust zbus power-profiles-daemon client for Saver, Balanced, and Performance modes.',
  'crates/hyprshell-services/src/audio.rs': 'PipeWire / WirePlumber volume & mute service cleanly isolated behind async helpers.',
  'crates/hyprshell-services/src/brightness.rs': 'Pure-Rust /sys/class/backlight reader with unprivileged brightnessctl fallback.',
  'crates/hyprshell-services/src/monitor.rs': 'sysinfo telemetry sampler for CPU, RAM, active network throughput, disk, and temperature.',
  'crates/hyprshell-services/src/launcher.rs': 'Relative XDG .desktop entry scanner and built-in HyprShell command registry.',
  'crates/hyprshell-services/src/session.rs': 'systemd-logind power actions, hyprlock, mako/swaync DND toggle, and wl-copy.',
  'crates/hyprshell-ui-ring/Cargo.toml': 'Manifest for the 640x640 Radial Control Ring crate.',
  'crates/hyprshell-ui-ring/src/lib.rs': 'GPU Canvas 6-wedge ring with vector icons, animated outer/power arcs, and morphing Center Hub.',
  'crates/hyprshell-ui-island/Cargo.toml': 'Manifest for the Bottom-Center Dynamic Island crate.',
  'crates/hyprshell-ui-island/src/lib.rs': 'Animated waveform/clock pill, 4-tab Hub (Calendar, Media, Monitor, uniform Power), and Search.',
  'crates/hyprshell-ui-workspaces/Cargo.toml': 'Manifest for the Right-Edge 5-dot Workspace Switcher crate.',
  'crates/hyprshell-ui-workspaces/src/lib.rs': 'Compact animated 5-dot pill for workspaces 1–9 supporting click and hover + Super + scroll.',
  'crates/hyprshell-daemon/Cargo.toml': 'Manifest for the unified multi-surface iced_layershell daemon binary.',
  'crates/hyprshell-daemon/src/main.rs': 'Transparent multi-surface daemon with 60fps animation loop, dynamic Island resizing, IPC & gestures.',
  'crates/hyprshell-ctl/Cargo.toml': 'Manifest for the sub-millisecond CLI binary triggered by Hyprland keybinds.',
  'crates/hyprshell-ctl/src/main.rs': 'Thin CLI sending JSON commands over $XDG_RUNTIME_DIR/hyprshell.sock.',
  'config/hypr/hyprland.conf': 'Complete standalone Arch Hyprland config (monitors, Wayland env, Polkit, D-Bus, input, window rules).',
  'config/hypr/monitors.conf': 'Portable monitor config imported relatively (auto-preserved from old config on backup).',
  'config/hypr/keybindings.conf': 'Simplified user file for default apps, shortcuts, mouse move/resize, and hardware Fn keys.',
  'config/hypr/hyprshell.conf': 'Matte zero-blur Hyprland rules, valid fade animation, and idempotent daemon autostart.',
  'config/hypr/hyprshell.lua': 'Optional error-free HyprLua module for users keeping a Lua-based Hyprland setup.',
  'config/hyprshell/config.toml': 'Portable user TOML config for default apps, mouse gesture deadzone, and DND backend.',
  'systemd/hyprshell.service': 'Portable systemd user unit using %h specifier (zero hardcoded usernames).',
  'scripts/install-arch.sh': 'Interactive Arch installer with Backup & Replace, Delete & Replace, and Keep/Merge migration modes.',
};

function detectLanguage(path: string): ProjectFile['language'] {
  if (path.endsWith('.rs')) return 'rust';
  if (path.endsWith('.toml')) return 'toml';
  if (path.endsWith('.conf')) return 'conf';
  if (path.endsWith('.lua')) return 'lua';
  if (path.endsWith('.sh')) return 'bash';
  if (path.endsWith('.service')) return 'systemd';
  return 'markdown';
}

function detectGroup(path: string): ProjectFile['group'] {
  if (path.startsWith('crates/')) return 'Rust Crates';
  if (path.startsWith('config/')) return 'Hyprland & Shell Configs';
  if (path.startsWith('systemd/') || path.startsWith('scripts/')) return 'Systemd & Scripts';
  return 'Workspace Root';
}

export function renderCustomizedKeybindings(prefs: KeybindPreferences): string {
  return `# ============================================================================
# HyprShell — User Keybindings & Default Apps
# Edit ONLY this file to change your default apps or keyboard shortcuts.
# All commands resolve via $PATH (no hardcoded usernames or home paths).
# ============================================================================

# --- Default Applications ---------------------------------------------------
$mainMod     = SUPER
$terminal    = ${prefs.terminal}
$browser     = ${prefs.browser}
$fileManager = ${prefs.fileManager}
$editor      = ${prefs.editor}

# --- Core Window & App Shortcuts --------------------------------------------
bind = $mainMod, ${prefs.terminalKey}, exec, $terminal
bind = $mainMod, ${prefs.browserKey},      exec, $browser
bind = $mainMod, E,      exec, $fileManager
bind = $mainMod, ${prefs.closeKey},      killactive,

# --- App Launcher (Solo Super Tap) ------------------------------------------
bindr = $mainMod, SUPER_L, exec, hyprshell-ctl toggle-search

# --- Radial Control Ring (Super + Alt + Arrow Keys OR Mouse Movement) -------
bind = $mainMod ALT, Up,    exec, hyprshell-ctl ring-arrow up
bind = $mainMod ALT, Down,  exec, hyprshell-ctl ring-arrow down
bind = $mainMod ALT, Left,  exec, hyprshell-ctl ring-arrow left
bind = $mainMod ALT, Right, exec, hyprshell-ctl ring-arrow right

# Arm pointer-movement trigger when Super + Alt are held together
bind  = $mainMod, ALT_L,   exec, hyprshell-ctl ring-arm
bindr = $mainMod, ALT_L,   exec, hyprshell-ctl ring-disarm
bind  = ALT,      SUPER_L, exec, hyprshell-ctl ring-arm
bindr = ALT,      SUPER_L, exec, hyprshell-ctl ring-disarm

# --- Workspaces 1..9 (Global from Anywhere + Super Scroll) ------------------
bind = $mainMod, 1, workspace, 1
bind = $mainMod, 2, workspace, 2
bind = $mainMod, 3, workspace, 3
bind = $mainMod, 4, workspace, 4
bind = $mainMod, 5, workspace, 5
bind = $mainMod, 6, workspace, 6
bind = $mainMod, 7, workspace, 7
bind = $mainMod, 8, workspace, 8
bind = $mainMod, 9, workspace, 9

# Move focused window to Workspace 1..9
bind = $mainMod SHIFT, 1, movetoworkspace, 1
bind = $mainMod SHIFT, 2, movetoworkspace, 2
bind = $mainMod SHIFT, 3, movetoworkspace, 3
bind = $mainMod SHIFT, 4, movetoworkspace, 4
bind = $mainMod SHIFT, 5, movetoworkspace, 5
bind = $mainMod SHIFT, 6, movetoworkspace, 6
bind = $mainMod SHIFT, 7, movetoworkspace, 7
bind = $mainMod SHIFT, 8, movetoworkspace, 8
bind = $mainMod SHIFT, 9, movetoworkspace, 9

# Global Super + Mouse Scroll workspace switching
bind = $mainMod, mouse_down, workspace, e+1
bind = $mainMod, mouse_up,   workspace, e-1

# --- Window Focus, Swap, Layout & Mouse Move/Resize -------------------------
bind = $mainMod, Left,  movefocus, l
bind = $mainMod, Right, movefocus, r
bind = $mainMod, Up,    movefocus, u
bind = $mainMod, Down,  movefocus, d

bind = $mainMod CTRL, Left,  swapwindow, l
bind = $mainMod CTRL, Right, swapwindow, r
bind = $mainMod CTRL, Up,    swapwindow, u
bind = $mainMod CTRL, Down,  swapwindow, d

bind = $mainMod, F, fullscreen, 1
bind = $mainMod, V, togglefloating,
bind = $mainMod, L, exec, hyprlock

bindm = $mainMod, mouse:272, movewindow
bindm = $mainMod, mouse:273, resizewindow

# --- Hardware Volume & Brightness Keys (PipeWire / brightnessctl) -----------
bindel = , XF86AudioRaiseVolume, exec, wpctl set-volume -l 1.0 @DEFAULT_AUDIO_SINK@ 5%+
bindel = , XF86AudioLowerVolume, exec, wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%-
bindl  = , XF86AudioMute,        exec, wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle
bindl  = , XF86AudioMicMute,     exec, wpctl set-mute @DEFAULT_AUDIO_SOURCE@ toggle
bindel = , XF86MonBrightnessUp,  exec, brightnessctl set 5%+
bindel = , XF86MonBrightnessDown,exec, brightnessctl set 5%-

# --- Media Controls (Multi-Browser MPRIS) -----------------------------------
bindl = , XF86AudioPlay,   exec, hyprshell-ctl media play-pause
bindl = , XF86AudioNext,   exec, hyprshell-ctl media next
bindl = , XF86AudioPrev,   exec, hyprshell-ctl media prev
bind  = $mainMod SHIFT, M, exec, hyprshell-ctl media cycle-player

# --- Screenshots (grim + slurp -> wl-copy) ----------------------------------
bind = ,      Print, exec, sh -c 'grim -g "$(slurp)" - | wl-copy'
bind = SHIFT, Print, exec, sh -c 'grim - | wl-copy'
`;
}

export function renderCustomizedConfigToml(prefs: KeybindPreferences): string {
  return `# HyprShell Daemon Configuration
# Loaded automatically from $XDG_CONFIG_HOME/hyprshell/config.toml (relative to user XDG dir).

[apps]
terminal = "${prefs.terminal}"
browser = "${prefs.browser}"
file_manager = "${prefs.fileManager}"
editor = "${prefs.editor}"

[gesture]
# Minimum mouse travel (px) while holding Super + Alt before summoning the Radial Ring
mouse_deadzone_px = ${prefs.mouseDeadzonePx.toFixed(1)}
# Cursor polling cadence while Super + Alt is held (0% CPU when not held)
poll_interval_ms = 16

[workspaces]
# Super + 1..9 switches up to 9 workspaces; right-edge indicator always shows 5 compact dots
count = 9

[notifications]
# Supported: "mako", "swaync", or "internal"
dnd_backend = "mako"
`;
}

export function getProjectFiles(prefs?: KeybindPreferences): ProjectFile[] {
  const entries = Object.entries(rawProjectFiles)
    .map(([fullPath, rawContent]) => {
      const rel = fullPath.replace(/^\/hyprshell-rs\//, '');
      let content = rawContent;
      if (prefs) {
        if (rel === 'config/hypr/keybindings.conf') {
          content = renderCustomizedKeybindings(prefs);
        } else if (rel === 'config/hyprshell/config.toml') {
          content = renderCustomizedConfigToml(prefs);
        }
      }
      const crateMatch = rel.match(/^crates\/([^/]+)\//);
      return {
        path: rel,
        name: rel.split('/').pop() ?? rel,
        group: detectGroup(rel),
        crateName: crateMatch?.[1],
        language: detectLanguage(rel),
        content,
        summary: FILE_SUMMARIES[rel] ?? 'HyprShell workspace module.',
      };
    })
    .sort((a, b) => {
      const order: Record<ProjectFile['group'], number> = {
        'Workspace Root': 0,
        'Hyprland & Shell Configs': 1,
        'Rust Crates': 2,
        'Systemd & Scripts': 3,
      };
      return order[a.group] - order[b.group] || a.path.localeCompare(b.path);
    });

  return entries;
}

export async function downloadProjectZip(prefs?: KeybindPreferences): Promise<number> {
  const files = getProjectFiles(prefs);
  const zip = new JSZip();
  const root = zip.folder('hyprshell-rs');
  if (!root) {
    throw new Error('Failed to initialize ZIP root folder.');
  }

  for (const file of files) {
    const isScript = file.path.endsWith('.sh');
    root.file(file.path, file.content, isScript ? { unixPermissions: '755' } : undefined);
  }

  const blob = await zip.generateAsync({ type: 'blob', platform: 'UNIX' });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement('a');
  anchor.href = url;
  anchor.download = 'hyprshell-rs.zip';
  document.body.appendChild(anchor);
  anchor.click();
  document.body.removeChild(anchor);
  URL.revokeObjectURL(url);
  return files.length;
}

export interface InspectorTarget {
  id: string;
  title: string;
  crateName: string;
  filePath: string;
  waylandLayer: string;
  backendProtocol: string;
  rationale: string;
  keyTrigger: string;
}

export const INSPECTOR_TARGETS: Record<string, InspectorTarget> = {
  ring: {
    id: 'ring',
    title: 'Radial Control Ring & Morphing Center Hub',
    crateName: 'hyprshell-ui-ring',
    filePath: 'crates/hyprshell-ui-ring/src/lib.rs',
    waylandLayer: 'Layer::Overlay · Exclusive keyboard · 640×640 centered',
    backendProtocol: 'iced::widget::canvas + Polar Hit-Testing + zbus (NM, BlueZ, PPD)',
    rationale:
      'Draws the 6 annular wedges, dynamic outer Volume/Brightness arcs, and concentric 3-segment Power Profile sub-arc directly on the GPU canvas with crisp HiDPI edges and zero CSS layout jitter.',
    keyTrigger: 'Super + Alt + Arrows or Super + Alt + Mouse Movement',
  },
  island: {
    id: 'island',
    title: 'Unified Bottom-Center Dynamic Island',
    crateName: 'hyprshell-ui-island',
    filePath: 'crates/hyprshell-ui-island/src/lib.rs',
    waylandLayer: 'Layer::Top · Anchor::Bottom · OnDemand keyboard focus',
    backendProtocol: 'Multi-browser MPRIS (zbus) + sysinfo + XDG .desktop + Math parser',
    rationale:
      'Morphs one persistent Wayland surface between Idle clock/waveform, 4-tab Hub, and Spotlight Launcher—eliminating duplicate popups and keeping memory footprint low.',
    keyTrigger: 'Solo Super Tap (Search) · Click Pill (Hub)',
  },
  media: {
    id: 'media',
    title: 'Multi-Browser MPRIS Media Aggregator',
    crateName: 'hyprshell-services',
    filePath: 'crates/hyprshell-services/src/mpris.rs',
    waylandLayer: 'Background Tokio async task inside hyprshell-daemon',
    backendProtocol: 'zbus Session Bus · org.mpris.MediaPlayer2.* dynamic enumeration',
    rationale:
      'Web browsers create PID-suffixed MPRIS bus names (firefox.instance*, chromium.instance*). Scanning all bus names dynamically and ranking Playing sessions first detects every browser tab automatically.',
    keyTrigger: 'XF86AudioPlay / Next / Prev · Super + Shift + M (Cycle Player)',
  },
  workspaces: {
    id: 'workspaces',
    title: 'Zero-Footprint 1–9 Workspace Switcher',
    crateName: 'hyprshell-ui-workspaces',
    filePath: 'crates/hyprshell-ui-workspaces/src/lib.rs',
    waylandLayer: 'Layer::Top · Anchor::Right · 0 exclusive zone',
    backendProtocol: 'Direct Hyprland Unix IPC (.socket.sock & .socket2.sock)',
    rationale:
      'Using direct async Tokio Unix sockets instead of version-locked wrapper crates keeps your workspace indicator immune to Arch Linux rolling Hyprland updates.',
    keyTrigger: 'Super + 1…9 globally · Hover + Super + Mouse Scroll',
  },
  keybindings: {
    id: 'keybindings',
    title: 'Simplified Standalone Keybindings & Default Apps',
    crateName: 'config/hypr',
    filePath: 'config/hypr/keybindings.conf',
    waylandLayer: 'Hyprland native config (sourced via relative ./keybindings.conf)',
    backendProtocol: 'hyprshell-ctl -> $XDG_RUNTIME_DIR/hyprshell.sock',
    rationale:
      'Isolates default apps ($terminal, $browser) and all user shortcuts into one tiny file with zero hardcoded home paths, so migrating to another machine works cleanly.',
    keyTrigger: 'Super + Return (Term) · Super + W (Browser) · Super + Q (Close)',
  },
  daemon: {
    id: 'daemon',
    title: 'Unified Daemon & Pointer Gesture Watcher',
    crateName: 'hyprshell-daemon',
    filePath: 'crates/hyprshell-daemon/src/main.rs',
    waylandLayer: 'iced_layershell multi-window daemon runtime',
    backendProtocol: 'Unix IPC listener + Hyprland j/cursorpos polling (0% idle CPU)',
    rationale:
      'One daemon process coordinates all three Wayland surfaces and arms a 60Hz cursor displacement check only while Super + Alt is held, requiring zero root/evdev permissions.',
    keyTrigger: 'systemd --user hyprshell.service (%h/.local/bin/hyprshell-daemon)',
  },
};

export interface CrateDecision {
  element: string;
  rustCrate: string;
  systemInterface: string;
  whyChosen: string;
  filePath: string;
}

export const CRATE_DECISIONS: CrateDecision[] = [
  {
    element: 'Wayland Layer Surfaces',
    rustCrate: 'iced 0.14 + iced_layershell 0.19',
    systemInterface: 'zwlr_layer_shell_v1',
    whyChosen:
      'Pure-Rust GPU rendering with multi-surface daemon support and a built-in vector Canvas ideal for the 640×640 Radial Control Ring.',
    filePath: 'crates/hyprshell-daemon/src/main.rs',
  },
  {
    element: 'Hyprland IPC & Cursor Gestures',
    rustCrate: 'tokio::net::UnixStream (direct)',
    systemInterface: '$XDG_RUNTIME_DIR/hypr/$SIG/.socket{,2}.sock',
    whyChosen:
      'Zero version lag against Arch rolling Hyprland releases; powers live 1–9 workspace sync and zero-root Super + Alt mouse movement detection.',
    filePath: 'crates/hyprshell-services/src/hyprland.rs',
  },
  {
    element: 'Multi-Browser Media Control',
    rustCrate: 'zbus 5',
    systemInterface: 'org.mpris.MediaPlayer2.* (Session D-Bus)',
    whyChosen:
      'Dynamically discovers PID-suffixed browser instances (Firefox, Chromium, Brave, Zen, Chrome) alongside Spotify/MPV and prioritizes Playing tabs.',
    filePath: 'crates/hyprshell-services/src/mpris.rs',
  },
  {
    element: 'Wi-Fi (NetworkManager)',
    rustCrate: 'hyprshell-services::network',
    systemInterface: 'NetworkManager (nmcli / D-Bus)',
    whyChosen:
      'Lists 2.4GHz/5GHz SSIDs, connects saved or WPA-PSK networks without Polkit root prompts, and supports disconnect/forget inside the Center Hub.',
    filePath: 'crates/hyprshell-services/src/network.rs',
  },
  {
    element: 'Bluetooth (BlueZ)',
    rustCrate: 'zbus 5',
    systemInterface: 'org.bluez.Device1 & org.bluez.Battery1',
    whyChosen:
      'Pure-Rust D-Bus proxy over ObjectManager reading connected state, HID/A2DP profiles, and headset/keyboard battery percentages.',
    filePath: 'crates/hyprshell-services/src/bluetooth.rs',
  },
  {
    element: 'Power Profiles',
    rustCrate: 'zbus 5',
    systemInterface: 'org.freedesktop.UPower.PowerProfiles',
    whyChosen:
      'Switches power-saver, balanced, and performance profiles cleanly in sync with Arch power-profiles-daemon.',
    filePath: 'crates/hyprshell-services/src/power.rs',
  },
  {
    element: 'Volume (PipeWire)',
    rustCrate: 'hyprshell-services::audio',
    systemInterface: 'WirePlumber (wpctl @DEFAULT_AUDIO_SINK@)',
    whyChosen:
      'Compiles cleanly on Arch without C/libclang bindgen friction while staying isolated so native pipewire-rs can drop in later.',
    filePath: 'crates/hyprshell-services/src/audio.rs',
  },
  {
    element: 'Display Brightness',
    rustCrate: 'std::fs + brightnessctl fallback',
    systemInterface: '/sys/class/backlight/*',
    whyChosen:
      'Reads exact hardware backlight levels directly from Linux sysfs and gracefully falls back to brightnessctl if udev rules are unconfigured.',
    filePath: 'crates/hyprshell-services/src/brightness.rs',
  },
  {
    element: 'System Monitor',
    rustCrate: 'sysinfo 0.33',
    systemInterface: '/proc, /sys/class/thermal, statvfs',
    whyChosen:
      'Pure-Rust hardware telemetry for CPU load, RAM usage, active interface throughput, root disk space, and thermal sensors.',
    filePath: 'crates/hyprshell-services/src/monitor.rs',
  },
  {
    element: 'App Launcher & Calculator',
    rustCrate: 'hyprshell-core::math + XDG scanner',
    systemInterface: '/usr/share/applications + $XDG_DATA_HOME',
    whyChosen:
      'Parses standard .desktop files without hardcoded paths and evaluates math expressions with a safe recursive-descent parser.',
    filePath: 'crates/hyprshell-core/src/math.rs',
  },
];
