# HyprShell — Pure-Rust Wayland Desktop Shell for Hyprland

A matte, zero-blur, keyboard-and-gesture-first Hyprland rice written completely in Rust using `iced` and `iced_layershell`.

## Surfaces Included

1. **Radial Control Ring (`hyprshell-ui-ring`)** — 640×640 GPU-rendered vector ring with 6 wedges (Wi-Fi, Bluetooth, Volume, Brightness, Power Profile, Do Not Disturb), dynamic outer value arcs, 3-segment concentric power profile sub-arc, and a morphing Center Hub (`110px` idle → `164px` slider → `184px` scrollable lists, device detail, and Wi-Fi passphrase input).
2. **Unified Dynamic Island (`hyprshell-ui-island`)** — Bottom-center floating surface morphing smoothly between Idle (`104×34px` clock or 5-bar audio waveform), Hub (`452px` Calendar, Multi-Browser Media, System Monitor, Power Menu), and Spotlight Search (`560px` Apps, `>` Commands, `=` Inline Calculator).
3. **Zero-Footprint Workspace Switcher (`hyprshell-ui-workspaces`)** — Compact right-edge vertical 5-dot pill supporting click, `Super + 1–9` (sliding cleanly for 6–9), and hover + `Super + Scroll` switching.

## Default Shortcuts (Customizable in `config/hypr/keybindings.conf`)

| Shortcut | Action |
| :--- | :--- |
| `Super + Alt + Arrow Keys` | Launch Radial Control Ring and cycle wedges |
| `Super + Alt + Mouse Move` | Launch Radial Control Ring and focus wedge by gesture direction |
| `Super` (solo tap) | Open / close Dynamic Island App Launcher |
| `Super + 1…9` | Switch to workspace 1–9 from anywhere |
| Hover Workspace Pill + `Super + Scroll` | Cycle workspaces with scroll wheel |
| `Super + Return` | Open default terminal (`$terminal`) |
| `Super + W` | Open default web browser (`$browser`) |
| `Super + Q` | Close active window |

## Quick Install on Arch Linux

All paths in this repository are strictly relative (`$XDG_CONFIG_HOME`, `$XDG_RUNTIME_DIR`, `$HOME`, and `./` relative `source` imports), so you can clone or unzip it anywhere under any username.

```bash
chmod +x scripts/install-arch.sh
./scripts/install-arch.sh
```

Then add one relative line to your `~/.config/hypr/hyprland.conf`:

```ini
source = ./hyprshell/hyprshell.conf
```

And edit `~/.config/hypr/hyprshell/keybindings.conf` whenever you want to change default apps or keybindings.
