#!/usr/bin/env bash
set -euo pipefail

# Resolve project root strictly relative to this script (works from any folder / username)
SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd -- "${SCRIPT_DIR}/.." && pwd)"

XDG_CONFIG="${XDG_CONFIG_HOME:-$HOME/.config}"
HYPR_DIR="${XDG_CONFIG}/hypr"
BIN_DIR="${XDG_BIN_HOME:-$HOME/.local/bin}"

MODE=""
AUTO_YES=0

usage() {
  cat <<'EOF'
Usage: ./scripts/install-arch.sh [OPTIONS]

Options:
  --mode=backup-replace   Backup ~/.config/hypr and install complete standalone HyprShell config (Recommended)
  --mode=delete-replace   Delete ~/.config/hypr and install complete standalone HyprShell config
  --mode=merge            Keep existing ~/.config/hypr and install only ~/.config/hypr/hyprshell/ modules
  --yes                   Skip interactive confirmation prompts
  -h, --help              Show this help message
EOF
}

for arg in "$@"; do
  case "$arg" in
    --mode=backup-replace|--mode=delete-replace|--mode=merge)
      MODE="${arg#--mode=}"
      ;;
    --yes|-y)
      AUTO_YES=1
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "Unknown option: $arg" >&2
      usage
      exit 1
      ;;
  esac
done

echo "==> Installing Arch Linux runtime & build dependencies..."
sudo pacman -S --needed --noconfirm \
  rustup pkgconf wayland wayland-protocols libxkbcommon \
  networkmanager pipewire wireplumber bluez bluez-utils \
  power-profiles-daemon brightnessctl grim slurp wl-clipboard \
  hyprlock hypridle hyprpolkitagent mako ttf-jetbrains-mono-nerd

echo "==> Ensuring stable Rust toolchain..."
rustup default stable

echo "==> Building hyprshell-daemon and hyprshell-ctl in release mode..."
cargo build --release --manifest-path "${REPO_ROOT}/Cargo.toml"

echo "==> Installing binaries into ${BIN_DIR} (and symlinking to /usr/local/bin for display managers)..."
mkdir -p "${BIN_DIR}"
install -Dm755 "${REPO_ROOT}/target/release/hyprshell-daemon" "${BIN_DIR}/hyprshell-daemon"
install -Dm755 "${REPO_ROOT}/target/release/hyprshell-ctl"    "${BIN_DIR}/hyprshell-ctl"
sudo ln -sf "${BIN_DIR}/hyprshell-daemon" /usr/local/bin/hyprshell-daemon
sudo ln -sf "${BIN_DIR}/hyprshell-ctl"    /usr/local/bin/hyprshell-ctl

# --- Existing Hyprland Config Migration Prompt ------------------------------
if [[ -z "${MODE}" ]]; then
  if [[ -d "${HYPR_DIR}" && -n "$(ls -A "${HYPR_DIR}" 2>/dev/null || true)" ]]; then
    echo ""
    echo "Existing Hyprland config detected at ${HYPR_DIR}."
    echo "Old configs (such as Waybar, AGS, or Lua keybinds) can overlap with HyprShell."
    echo "How would you like to install the Hyprland configuration?"
    echo "  [1] Backup old config to ${HYPR_DIR}.backup.<timestamp> and replace with complete standalone HyprShell config (Recommended)"
    echo "  [2] Delete old config permanently and replace with complete standalone HyprShell config"
    echo "  [3] Keep old config and install only ${HYPR_DIR}/hyprshell/ modules (manual merge / HyprLua)"
    read -r -p "Choose [1/2/3] (default: 1): " choice
    case "${choice:-1}" in
      1) MODE="backup-replace" ;;
      2) MODE="delete-replace" ;;
      3) MODE="merge" ;;
      *)
        echo "Invalid selection. Aborting without touching ${HYPR_DIR}." >&2
        exit 1
        ;;
    esac
  else
    MODE="backup-replace"
  fi
fi

preserve_monitors_from_backup() {
  local backup_dir="$1"
  local target_monitors="${HYPR_DIR}/monitors.conf"
  local extracted=""

  for candidate in "${backup_dir}/monitors.conf" "${backup_dir}/hyprland.conf"; do
    if [[ -f "${candidate}" ]]; then
      local lines
      lines="$(grep -E '^[[:space:]]*monitor[[:space:]]*=' "${candidate}" || true)"
      if [[ -n "${lines}" ]]; then
        extracted="${lines}"
        break
      fi
    fi
  done

  if [[ -n "${extracted}" ]]; then
    cat > "${target_monitors}" <<EOF
# ============================================================================
# HyprShell — Monitor Configuration (Auto-Preserved From Your Previous Config)
# ============================================================================

${extracted}
EOF
    echo "    Preserved existing monitor rules into ${target_monitors}."
  else
    cp -f "${REPO_ROOT}/config/hypr/monitors.conf" "${target_monitors}"
  fi

  # Carry over wallpaper/idle configs if the user already had them configured
  for extra in hyprpaper.conf hypridle.conf hyprlock.conf; do
    if [[ -f "${backup_dir}/${extra}" ]]; then
      cp -n "${backup_dir}/${extra}" "${HYPR_DIR}/${extra}"
      echo "    Preserved ${extra} from backup."
    fi
  done
}

install_standalone_config() {
  mkdir -p "${HYPR_DIR}/hyprshell"
  cp -f "${REPO_ROOT}/config/hypr/hyprland.conf"    "${HYPR_DIR}/hyprland.conf"
  cp -f "${REPO_ROOT}/config/hypr/hyprshell.conf"   "${HYPR_DIR}/hyprshell/hyprshell.conf"
  cp -f "${REPO_ROOT}/config/hypr/keybindings.conf" "${HYPR_DIR}/hyprshell/keybindings.conf"
  cp -f "${REPO_ROOT}/config/hypr/hyprshell.lua"    "${HYPR_DIR}/hyprshell/hyprshell.lua"
}

echo "==> Applying Hyprland config mode: ${MODE}..."
case "${MODE}" in
  backup-replace)
    BACKUP_DIR=""
    if [[ -d "${HYPR_DIR}" && -n "$(ls -A "${HYPR_DIR}" 2>/dev/null || true)" ]]; then
      BACKUP_DIR="${HYPR_DIR}.backup.$(date +%Y%m%d-%H%M%S)"
      mv "${HYPR_DIR}" "${BACKUP_DIR}"
      echo "    Backed up previous config to: ${BACKUP_DIR}"
    fi
    install_standalone_config
    if [[ -n "${BACKUP_DIR}" ]]; then
      preserve_monitors_from_backup "${BACKUP_DIR}"
    else
      cp -f "${REPO_ROOT}/config/hypr/monitors.conf" "${HYPR_DIR}/monitors.conf"
    fi
    ;;
  delete-replace)
    if [[ -d "${HYPR_DIR}" ]]; then
      if [[ "${AUTO_YES}" -ne 1 ]]; then
        read -r -p "Permanently delete ${HYPR_DIR} and replace with HyprShell config? [y/N]: " confirm
        if [[ ! "${confirm}" =~ ^[Yy]$ ]]; then
          echo "Cancelled."
          exit 0
        fi
      fi
      rm -rf "${HYPR_DIR}"
      echo "    Deleted previous ${HYPR_DIR}."
    fi
    install_standalone_config
    cp -f "${REPO_ROOT}/config/hypr/monitors.conf" "${HYPR_DIR}/monitors.conf"
    ;;
  merge)
    mkdir -p "${HYPR_DIR}/hyprshell"
    cp -f "${REPO_ROOT}/config/hypr/hyprshell.conf"   "${HYPR_DIR}/hyprshell/hyprshell.conf"
    cp -n "${REPO_ROOT}/config/hypr/keybindings.conf" "${HYPR_DIR}/hyprshell/keybindings.conf"
    cp -f "${REPO_ROOT}/config/hypr/hyprshell.lua"    "${HYPR_DIR}/hyprshell/hyprshell.lua"
    ;;
esac

echo "==> Installing HyprShell daemon config & systemd user service..."
mkdir -p "${XDG_CONFIG}/hyprshell" "${XDG_CONFIG}/systemd/user"
cp -n "${REPO_ROOT}/config/hyprshell/config.toml" "${XDG_CONFIG}/hyprshell/config.toml"
cp -f "${REPO_ROOT}/systemd/hyprshell.service"    "${XDG_CONFIG}/systemd/user/hyprshell.service"

echo "==> Enabling system daemons & restarting hyprshell-daemon..."
sudo systemctl enable --now NetworkManager bluetooth power-profiles-daemon
systemctl --user daemon-reload
systemctl --user enable hyprshell.service

# Stop any stale instance before restarting the fresh build
pkill -x hyprshell-daemon 2>/dev/null || true
if [[ -n "${WAYLAND_DISPLAY:-}" ]]; then
  systemctl --user import-environment WAYLAND_DISPLAY XDG_CURRENT_DESKTOP HYPRLAND_INSTANCE_SIGNATURE || true
  systemctl --user restart hyprshell.service || true
  if command -v hyprctl >/dev/null 2>&1; then
    hyprctl reload || true
  fi
fi

echo ""
echo "HyprShell installed cleanly!"
if [[ "${MODE}" == "merge" ]]; then
  echo "  • Standard Hyprland: add 'source = ./hyprshell/hyprshell.conf' to ${HYPR_DIR}/hyprland.conf"
  echo "  • HyprLua setup:     add 'require(\"hyprshell.hyprshell\")' to ${HYPR_DIR}/hyprland.lua"
  echo "  • Remove overlapping old bars/keybinds (e.g., waybar, ags, duplicate Super binds)."
else
  echo "  • Complete standalone Hyprland config installed at ${HYPR_DIR}/hyprland.conf"
  echo "  • Monitors config: ${HYPR_DIR}/monitors.conf"
fi
echo "  • Customize default apps & shortcuts in: ${HYPR_DIR}/hyprshell/keybindings.conf"
