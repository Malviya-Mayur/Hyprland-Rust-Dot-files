# HyprShell — Pure-Rust Wayland Desktop Shell for Hyprland

A matte, zero-blur, keyboard-and-gesture-first Hyprland rice written completely in Rust using `iced` and `iced_layershell`, with antialiased vector rendering, 60fps spring-interpolated animations, and transparent Wayland layer surfaces.

## Surfaces Included

1. **Radial Control Ring (`hyprshell-ui-ring`)** — 640×640 GPU-rendered vector ring with custom vector icons across 6 wedges (Wi-Fi, Bluetooth, Volume, Brightness, Power Profile, Do Not Disturb), animated outer value arcs, 3-segment concentric power profile sub-arc, and a smoothly morphing Center Hub (`110px` idle → `164px` slider → `184px` scrollable lists, device detail, and Wi-Fi passphrase input).
2. **Unified Dynamic Island (`hyprshell-ui-island`)** — Dynamically resized bottom-center surface (`156×68` idle so clicks pass through to desktop apps) morphing between Idle (clock while idle, replaced by a 5-bar waveform during playback), Hub (`472px` Calendar, Multi-Browser Media, System Monitor, uniform 5-tile Power Menu), and Spotlight Search (`560px` Apps, `>` Commands, `=` Inline Calculator).
3. **Zero-Footprint Workspace Switcher (`hyprshell-ui-workspaces`)** — Compact right-edge vertical 5-dot pill with smooth height transitions supporting click, `Super + 1–9` (sliding cleanly for 6–9), and hover + `Super + Scroll` switching.

Click the bottom clock or waveform to open the hub. Tap **Super** by itself to open or close search. Closing it returns keyboard focus to your previous window. The launcher shows a single result list with smooth wheel and arrow-key scrolling, and both expanded island views slide from the bottom. Use **↑ / ↓** to select a result, **Enter** to open it (or copy a calculation), and **Esc** to close. On the ring, point at a wedge or cycle with the arrow keys to preview its control. Click or press **Enter** to activate it. Scroll up/down over the ring to adjust the highlighted or active Volume/Brightness control in 5% steps. Clicking outside closes the ring immediately. When it opens, the pointer moves to its center and the wedges expand outward from there. The numbers along the rim are direct shortcuts (**1–6**). In Power Profile, click a profile to apply it and close the ring. With the keyboard, cycle profiles using the arrow keys and press **Enter** to apply and close, or **Esc** to return.

## Default Shortcuts (Customizable in `config/hypr/keybindings.conf`)

| Shortcut | Action |
| :--- | :--- |
| `Super + Alt + Arrow Keys` | Launch Radial Control Ring and cycle wedges |
| `Super + Alt + Mouse Move` | Launch Radial Control Ring and focus wedge by gesture direction |
| `Super` (solo tap) | Open / close Dynamic Island App Launcher |
| `Super + 1…9` / `Super + Scroll` | Switch workspaces 1–9 globally |
| `Super + Return` | Open default terminal (`$terminal`) |
| `Super + W` | Open default web browser (`$browser`) |
| `Super + Q` | Close active window |
| `Super + Left/Right Click Drag` | Move / resize floating or tiled windows |

## Test Without Installing (Zero Changes to Your PC)

Want to check whether HyprShell compiles and runs smoothly on your laptop before installing anything? Run these 2 commands from wherever you downloaded `hyprshell-rs.zip`:

```bash
unzip hyprshell-rs.zip && cd hyprshell-rs
chmod +x scripts/try-live.sh && ./scripts/try-live.sh
```

What `try-live.sh` does (without `sudo`, without writing to `~/.config/hypr`, `~/.local/bin`, or `systemd`):
- Checks your Rust toolchain, Wayland/xkbcommon dev headers, and laptop hardware tools (`wpctl`, `brightnessctl`, `nmcli`, `bluetoothctl`, `powerprofilesctl`).
- Compiles `hyprshell-daemon` and `hyprshell-ctl` strictly inside `./target/`.
- Launches a temporary live overlay inside your current Hyprland session and restores your exact Hyprland config automatically when you press `Ctrl+C`.
- The preview starts with only the idle clock and workspace indicator. During the preview, Super+Alt+any arrow opens the ring. Hold Super+Alt in either order and move the pointer to summon it from anywhere. These shortcuts are active while the preview runner is running. Lua-based Hyprland previews also require Python 3.
- Optional flags: `./scripts/try-live.sh --fast` (faster debug build) or `./scripts/try-live.sh --build-only` (check hardware & compile only, no launch).

## Quick Install on Arch Linux

All paths in this repository are strictly relative (`$XDG_CONFIG_HOME`, `$XDG_RUNTIME_DIR`, `$HOME`, and `./` relative `source` imports), so you can clone or unzip it anywhere under any username.

```bash
chmod +x scripts/install-arch.sh
./scripts/install-arch.sh
```

The installer detects any existing `~/.config/hypr` setup and lets you choose cleanly:

1. **Backup & Replace (Recommended)** — Moves your old `~/.config/hypr` to `~/.config/hypr.backup.<timestamp>`, preserves your `monitor = ...` rules into `monitors.conf` (plus `hyprpaper.conf`/`hypridle.conf`/`hyprlock.conf` if present), and installs a complete standalone `hyprland.conf` (Wayland env vars, D-Bus activation, Polkit agent, touchpad/input, window rules, hardware Fn volume/brightness keys, and HyprShell).
2. **Delete & Replace** — Removes the old `~/.config/hypr` cleanly so zero old Waybar/Lua/keybind rules overlap, then installs the complete standalone HyprShell config.
3. **Keep / Merge** — Installs only `~/.config/hypr/hyprshell/` (`hyprshell.conf`, `keybindings.conf`, and `hyprshell.lua` for HyprLua users).

Non-interactive flags are also supported:

```bash
./scripts/install-arch.sh --mode=backup-replace --yes
./scripts/install-arch.sh --mode=delete-replace --yes
./scripts/install-arch.sh --mode=merge --yes
```
