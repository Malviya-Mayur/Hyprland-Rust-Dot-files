#!/usr/bin/env bash
set -euo pipefail

# Resolve project root strictly relative to this script (works from any folder / username)
SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd -- "${SCRIPT_DIR}/.." && pwd)"

XDG_CONFIG="${XDG_CONFIG_HOME:-$HOME/.config}"
BIN_DIR="${XDG_BIN_HOME:-$HOME/.local/bin}"

echo "==> Installing Arch Linux runtime & build dependencies..."
sudo pacman -S --needed --noconfirm \
  rustup pkgconf wayland wayland-protocols libxkbcommon \
  networkmanager pipewire wireplumber bluez bluez-utils \
  power-profiles-daemon brightnessctl grim slurp wl-clipboard \
  hyprlock mako ttf-jetbrains-mono-nerd

echo "==> Ensuring stable Rust toolchain..."
rustup default stable

echo "==> Building hyprshell-daemon and hyprshell-ctl in release mode..."
cargo build --release --manifest-path "${REPO_ROOT}/Cargo.toml"

echo "==> Installing binaries into ${BIN_DIR}..."
mkdir -p "${BIN_DIR}"
install -Dm755 "${REPO_ROOT}/target/release/hyprshell-daemon" "${BIN_DIR}/hyprshell-daemon"
install -Dm755 "${REPO_ROOT}/target/release/hyprshell-ctl"    "${BIN_DIR}/hyprshell-ctl"

echo "==> Installing portable relative-path Hyprland & HyprShell configs..."
mkdir -p "${XDG_CONFIG}/hypr/hyprshell" "${XDG_CONFIG}/hyprshell" "${XDG_CONFIG}/systemd/user"

cp -n "${REPO_ROOT}/config/hypr/keybindings.conf" "${XDG_CONFIG}/hypr/hyprshell/keybindings.conf"
cp -f "${REPO_ROOT}/config/hypr/hyprshell.conf"   "${XDG_CONFIG}/hypr/hyprshell/hyprshell.conf"
cp -n "${REPO_ROOT}/config/hyprshell/config.toml" "${XDG_CONFIG}/hyprshell/config.toml"
cp -f "${REPO_ROOT}/systemd/hyprshell.service"    "${XDG_CONFIG}/systemd/user/hyprshell.service"

echo "==> Enabling system daemons & HyprShell user service..."
sudo systemctl enable --now NetworkManager bluetooth power-profiles-daemon
systemctl --user daemon-reload
systemctl --user enable hyprshell.service

echo ""
echo "HyprShell installed cleanly!"
echo "1. Ensure ${BIN_DIR} is in your PATH."
echo "2. Add this relative line to ${XDG_CONFIG}/hypr/hyprland.conf:"
echo "     source = ./hyprshell/hyprshell.conf"
echo "3. Edit ${XDG_CONFIG}/hypr/hyprshell/keybindings.conf to customize shortcuts or default apps."
echo "4. Reload Hyprland (hyprctl reload) or run: systemctl --user start hyprshell.service"
