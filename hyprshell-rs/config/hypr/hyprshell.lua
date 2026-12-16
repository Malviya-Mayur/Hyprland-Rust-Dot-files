-- ============================================================================
-- HyprShell — Optional HyprLua Module (for users keeping a Lua Hyprland setup)
-- Load relatively from your ~/.config/hypr/hyprland.lua:
--   require("hyprshell.hyprshell")
-- Zero hardcoded usernames or /home/<user> paths.
-- ============================================================================

local hl = require("hyprlua")

-- Default applications (edit freely)
local mainMod     = "SUPER"
local terminal    = "ghostty"
local browser     = "firefox"
local fileManager = "thunar"

-- --- Matte Dark Window Aesthetics (Zero Blur) -------------------------------
hl.config({
  general = {
    gaps_in = 5,
    gaps_out = 10,
    border_size = 1,
    ["col.active_border"] = "rgb(8FA895)",
    ["col.inactive_border"] = "rgb(34363D)",
    layout = "dwindle",
  },
  decoration = {
    rounding = 12,
    blur = { enabled = false },
    shadow = {
      enabled = true,
      range = 24,
      render_power = 3,
      color = "rgba(00000070)",
    },
  },
  animations = {
    enabled = true,
  },
})

-- Animations (NOTE: "fade" takes NO style argument in Hyprland/HyprLua!)
hl.bezier("matteOut", 0.16, 1, 0.3, 1)
hl.animation("windows", true, 3, "matteOut", "popin 94%")
hl.animation("workspaces", true, 3, "matteOut", "slidevert")
hl.animation("fade", true, 2, "matteOut")
hl.animation("layers", true, 2, "matteOut", "fade")

-- Layer rules (Zero blur, smooth fade)
hl.layerrule("noblur", "hyprshell")
hl.layerrule("animation fade", "hyprshell")
hl.layerrule("noanim", "^hyprshell-ring$")
hl.layerrule("noblur", "^hyprshell-ring$")
hl.layerrule("animation slide bottom", "^hyprshell-island$")
hl.layerrule("noblur", "^hyprshell-island$")

-- Core shortcuts
hl.bind(mainMod, "Return", "exec", terminal)
hl.bind(mainMod, "W", "exec", browser)
hl.bind(mainMod, "E", "exec", fileManager)
hl.bind(mainMod, "Q", "killactive", "")

-- Solo Super tap -> App Launcher
hl.bindr(mainMod, "SUPER_L", "exec", "hyprshell-ctl toggle-search")
hl.bindr(mainMod, "SUPER_R", "exec", "hyprshell-ctl toggle-search")

-- Radial Control Ring (Super + Alt + Arrows OR Mouse Movement)
hl.bind(mainMod .. " ALT", "Up", "exec", "hyprshell-ctl ring-arrow up")
hl.bind(mainMod .. " ALT", "Down", "exec", "hyprshell-ctl ring-arrow down")
hl.bind(mainMod .. " ALT", "Left", "exec", "hyprshell-ctl ring-arrow left")
hl.bind(mainMod .. " ALT", "Right", "exec", "hyprshell-ctl ring-arrow right")

hl.bind(mainMod, "ALT_L", "exec", "hyprshell-ctl ring-arm")
hl.bindr(mainMod, "ALT_L", "exec", "hyprshell-ctl ring-disarm")
hl.bind("ALT", "SUPER_L", "exec", "hyprshell-ctl ring-arm")
hl.bindr("ALT", "SUPER_L", "exec", "hyprshell-ctl ring-disarm")

-- Workspaces 1..9 & Super + Scroll
for i = 1, 9 do
  local ws = tostring(i)
  hl.bind(mainMod, ws, "workspace", ws)
  hl.bind(mainMod .. " SHIFT", ws, "movetoworkspace", ws)
end
hl.bind(mainMod, "mouse_down", "workspace", "e+1")
hl.bind(mainMod, "mouse_up", "workspace", "e-1")

-- Window focus, layout & mouse move/resize
hl.bind(mainMod, "Left", "movefocus", "l")
hl.bind(mainMod, "Right", "movefocus", "r")
hl.bind(mainMod, "Up", "movefocus", "u")
hl.bind(mainMod, "Down", "movefocus", "d")
hl.bind(mainMod, "F", "fullscreen", "1")
hl.bind(mainMod, "V", "togglefloating", "")
hl.bind(mainMod, "L", "exec", "hyprlock")
hl.bindm(mainMod, "mouse:272", "movewindow")
hl.bindm(mainMod, "mouse:273", "resizewindow")

-- Hardware volume, brightness & multi-browser MPRIS media
hl.bindel("", "XF86AudioRaiseVolume", "exec", "wpctl set-volume -l 1.0 @DEFAULT_AUDIO_SINK@ 5%+")
hl.bindel("", "XF86AudioLowerVolume", "exec", "wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%-")
hl.bindl("", "XF86AudioMute", "exec", "wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle")
hl.bindl("", "XF86AudioMicMute", "exec", "wpctl set-mute @DEFAULT_AUDIO_SOURCE@ toggle")
hl.bindel("", "XF86MonBrightnessUp", "exec", "brightnessctl set 5%+")
hl.bindel("", "XF86MonBrightnessDown", "exec", "brightnessctl set 5%-")

hl.bindl("", "XF86AudioPlay", "exec", "hyprshell-ctl media play-pause")
hl.bindl("", "XF86AudioNext", "exec", "hyprshell-ctl media next")
hl.bindl("", "XF86AudioPrev", "exec", "hyprshell-ctl media prev")
hl.bind(mainMod .. " SHIFT", "M", "exec", "hyprshell-ctl media cycle-player")

-- Screenshots
hl.bind("", "Print", "exec", [[sh -c 'grim -g "$(slurp)" - | wl-copy']])
hl.bind("SHIFT", "Print", "exec", [[sh -c 'grim - | wl-copy']])

-- Autostart portable daemon once
hl.exec_once("sh -c 'pgrep -x hyprshell-daemon >/dev/null || hyprshell-daemon'")
