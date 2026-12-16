#!/usr/bin/env bash
# HyprShell — Zero-Install Live Laptop Test Script
# Tests compilation, laptop hardware backends, and live Hyprland rendering
# directly from this folder WITHOUT installing binaries, systemd units,
# or modifying any file in ~/.config/hypr or ~/.local/bin.
#
# Usage:
#   ./scripts/try-live.sh              # Release build + live test (Ctrl+C restores Hyprland)
#   ./scripts/try-live.sh --fast       # Faster debug build + live test
#   ./scripts/try-live.sh --build-only # Check laptop deps + compile only (no launch)

set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd -- "$SCRIPT_DIR/.." && pwd)"

PROFILE="release"
BUILD_ONLY=0

for arg in "$@"; do
  case "$arg" in
    --fast|--debug)
      PROFILE="debug"
      ;;
    --build-only|--check-only)
      BUILD_ONLY=1
      ;;
    -h|--help)
      cat <<'EOF'
HyprShell Zero-Install Test Runner

Usage:
  ./scripts/try-live.sh              Build (release) and run a temporary live session
  ./scripts/try-live.sh --fast       Faster debug build and run a temporary live session
  ./scripts/try-live.sh --build-only Check laptop tools and verify Cargo build only

Nothing is installed to ~/.local/bin, /usr/local/bin, ~/.config/hypr, or systemd.
Press Ctrl+C during live testing to stop HyprShell and restore your Hyprland binds.
EOF
      exit 0
      ;;
    *)
      echo "Unknown option: $arg (use --help for usage)"
      exit 1
      ;;
  esac
done

ok()   { printf '  \033[32m[OK]\033[0m   %s\n' "$1"; }
warn() { printf '  \033[33m[WARN]\033[0m %s\n' "$1"; }
fail() { printf '  \033[31m[FAIL]\033[0m %s\n' "$1"; }

echo "==> HyprShell Zero-Install Laptop Check (no files will be installed)"
echo "    Workspace: $REPO_ROOT"
echo ""

echo "==> 1. Build toolchain & Wayland libraries"
MISSING_BUILD=0

if command -v cargo >/dev/null 2>&1 && command -v rustc >/dev/null 2>&1; then
  ok "Rust toolchain: $(rustc --version)"
else
  fail "Rust toolchain missing (cargo/rustc not found)"
  MISSING_BUILD=1
fi

if command -v pkg-config >/dev/null 2>&1 || command -v pkgconf >/dev/null 2>&1; then
  PKGCFG="$(command -v pkg-config || command -v pkgconf)"
  for lib in wayland-client xkbcommon; do
    if "$PKGCFG" --exists "$lib" 2>/dev/null; then
      ok "System library: $lib ($("$PKGCFG" --modversion "$lib"))"
    else
      fail "Missing system dev library: $lib"
      MISSING_BUILD=1
    fi
  done
else
  fail "pkgconf / pkg-config not found"
  MISSING_BUILD=1
fi

if [[ "$MISSING_BUILD" -ne 0 ]]; then
  echo ""
  echo "Install missing build prerequisites on Arch Linux with:"
  echo "  sudo pacman -S --needed base-devel rust pkgconf wayland libxkbcommon mesa vulkan-icd-loader"
  exit 1
fi

echo ""
echo "==> 2. Laptop hardware & desktop backends (optional features degrade cleanly)"
check_cmd() {
  local cmd="$1"
  local label="$2"
  if command -v "$cmd" >/dev/null 2>&1; then
    ok "$label ($cmd)"
  else
    warn "$label missing ($cmd) — feature will be inactive"
  fi
}

check_cmd hyprctl "Hyprland IPC"
check_cmd wpctl "PipeWire audio control"
check_cmd brightnessctl "Laptop backlight brightness"
check_cmd nmcli "NetworkManager Wi-Fi"
check_cmd bluetoothctl "BlueZ Bluetooth"
check_cmd powerprofilesctl "Power profiles"
check_cmd grim "Screenshot capture (grim)"
check_cmd wl-copy "Wayland clipboard"

if [[ -n "${HYPRLAND_INSTANCE_SIGNATURE:-}" && -n "${WAYLAND_DISPLAY:-}" ]]; then
  ok "Active Hyprland session detected ($WAYLAND_DISPLAY)"
else
  warn "No active Hyprland Wayland session detected in this shell"
fi

echo ""
echo "==> 3. Compiling HyprShell locally (profile: $PROFILE)"
cd "$REPO_ROOT"
if [[ "$PROFILE" == "release" ]]; then
  cargo build --locked --release --bin hyprshell-daemon --bin hyprshell-ctl
  BIN_DIR="$REPO_ROOT/target/release"
else
  cargo build --locked --bin hyprshell-daemon --bin hyprshell-ctl
  BIN_DIR="$REPO_ROOT/target/debug"
fi

DAEMON_BIN="$BIN_DIR/hyprshell-daemon"
CTL_BIN="$BIN_DIR/hyprshell-ctl"
ok "Compiled locally: $DAEMON_BIN"
ok "Compiled locally: $CTL_BIN"

if [[ "$BUILD_ONLY" -eq 1 ]]; then
  echo ""
  echo "Build check passed! Nothing was installed or modified on your system."
  echo "Run ./scripts/try-live.sh inside Hyprland to preview it live."
  exit 0
fi

if [[ -z "${HYPRLAND_INSTANCE_SIGNATURE:-}" || -z "${WAYLAND_DISPLAY:-}" ]]; then
  echo ""
  echo "Build succeeded! Start this script inside a Hyprland session to preview the UI live:"
  echo "  ./scripts/try-live.sh"
  exit 0
fi

if pgrep -f '(^|/)hyprshell-daemon([[:space:]]|$)' >/dev/null 2>&1; then
  echo ""
  fail "Another hyprshell-daemon process is already running."
  echo "Stop it first (pkill hyprshell-daemon) or re-run with --build-only."
  exit 1
fi

RUNTIME_DIR="${XDG_RUNTIME_DIR:-/tmp}"
SOCK_PATH="$RUNTIME_DIR/hyprshell.sock"
LOG_FILE="$(mktemp "${TMPDIR:-/tmp}/hyprshell-try.XXXXXX.log")"
DAEMON_PID=""
HYPR_BINDS_ADDED=0
LUA_BINDS=0

cleanup() {
  local exit_code=$?
  trap - INT TERM EXIT
  echo ""
  echo "==> Cleaning up temporary HyprShell session..."
  if [[ -n "$DAEMON_PID" ]] && kill -0 "$DAEMON_PID" 2>/dev/null; then
    kill "$DAEMON_PID" 2>/dev/null || true
    wait "$DAEMON_PID" 2>/dev/null || true
  fi
  if [[ "$HYPR_BINDS_ADDED" -eq 1 ]] && command -v hyprctl >/dev/null 2>&1; then
    if [[ "$LUA_BINDS" -eq 1 ]]; then
      python3 "$SCRIPT_DIR/preview-bindings.py" remove "$CTL_BIN"
      ok "Removed temporary preview shortcuts"
    else
      hyprctl reload >/dev/null 2>&1 || true
      ok "Restored original Hyprland config (zero files modified)"
    fi
  fi
  rm -f "$SOCK_PATH" "$LOG_FILE"
  echo "Done. To remove everything completely later, just delete this folder."
  exit "$exit_code"
}
trap cleanup INT TERM EXIT

if [[ "$(hyprctl eval 'assert(type(hl.bind) == "function")' 2>/dev/null || true)" == "ok" ]]; then
  if ! command -v python3 >/dev/null 2>&1; then
    fail "Python 3 is required for temporary Lua shortcuts"
    exit 1
  fi
  LUA_BINDS=1
  HYPR_BINDS_ADDED=1
  python3 "$SCRIPT_DIR/preview-bindings.py" install "$CTL_BIN"
else
  HYPR_BINDS_ADDED=1
  hyprctl keyword bindr "SUPER, Super_L, exec, $CTL_BIN toggle-search" >/dev/null
  hyprctl keyword bindr "SUPER, Super_R, exec, $CTL_BIN toggle-search" >/dev/null
  hyprctl keyword layerrule "noanim, ^hyprshell-ring$" >/dev/null
  hyprctl keyword layerrule "noblur, ^hyprshell-ring$" >/dev/null
  hyprctl keyword layerrule "animation slide bottom, ^hyprshell-island$" >/dev/null
  hyprctl keyword layerrule "noblur, ^hyprshell-island$" >/dev/null
  hyprctl keyword bind "SUPER ALT, Space, exec, $CTL_BIN toggle-ring" >/dev/null
  hyprctl keyword bind "SUPER ALT, Up, exec, $CTL_BIN ring-arrow up" >/dev/null
  hyprctl keyword bind "SUPER ALT, Down, exec, $CTL_BIN ring-arrow down" >/dev/null
  hyprctl keyword bind "SUPER ALT, Left, exec, $CTL_BIN ring-arrow left" >/dev/null
  hyprctl keyword bind "SUPER ALT, Right, exec, $CTL_BIN ring-arrow right" >/dev/null
  hyprctl keyword bind "SUPER, Alt_L, exec, $CTL_BIN ring-arm" >/dev/null
  hyprctl keyword bindr "SUPER, Alt_L, exec, $CTL_BIN ring-disarm" >/dev/null
  hyprctl keyword bind "SUPER SHIFT, Space, exec, $CTL_BIN toggle-hub" >/dev/null
  hyprctl keyword bind "ALT, Super_L, exec, $CTL_BIN ring-arm" >/dev/null
  hyprctl keyword bind "ALT, Super_R, exec, $CTL_BIN ring-arm" >/dev/null
  hyprctl keyword bind "SUPER, Alt_R, exec, $CTL_BIN ring-arm" >/dev/null
  for key in Super_L Super_R Alt_L Alt_R; do
    hyprctl keyword bindri ", $key, exec, $CTL_BIN ring-disarm" >/dev/null
  done
fi
ok "Bound temporary runtime-only shortcuts (automatically reverted on Ctrl+C)"

echo ""
echo "==> 4. Starting temporary HyprShell daemon (zero config changes)"
RUST_LOG="${RUST_LOG:-info}" "$DAEMON_BIN" >"$LOG_FILE" 2>&1 &
DAEMON_PID=$!

READY=0
for _ in $(seq 1 60); do
  if ! kill -0 "$DAEMON_PID" 2>/dev/null; then
    fail "hyprshell-daemon exited early. Last log lines:"
    tail -n 30 "$LOG_FILE" || true
    exit 1
  fi
  if [[ -S "$SOCK_PATH" ]]; then
    READY=1
    break
  fi
  sleep 0.1
done

if [[ "$READY" -ne 1 ]]; then
  fail "Timed out waiting for IPC socket at $SOCK_PATH. Last log lines:"
  tail -n 30 "$LOG_FILE" || true
  exit 1
fi
ok "Daemon running (PID $DAEMON_PID, socket $SOCK_PATH)"

echo ""
echo "===================================================================="
echo " HyprShell is live in temporary test mode (nothing was installed)"
echo "--------------------------------------------------------------------"
echo "  Super (solo tap)          -> Open App Launcher (auto-focus input)"
echo "  Super + Alt + Space/Arrow -> Toggle & navigate Radial Control Ring"
echo "  Super + Alt + Mouse Move  -> Summon Radial Ring by gesture"
echo "  Super + Shift + Space     -> Toggle Dynamic Island Hub"
echo "  Ctrl + C (in terminal)    -> Stop test & restore Hyprland cleanly"
echo "===================================================================="
echo ""

# Stream daemon logs while waiting until Ctrl+C or daemon exit
tail -n +1 -f "$LOG_FILE" --pid="$DAEMON_PID" 2>/dev/null || wait "$DAEMON_PID"
