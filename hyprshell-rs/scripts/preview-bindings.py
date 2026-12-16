#!/usr/bin/env python3
"""Manage temporary preview bindings and shell-surface animation rules."""

import shlex
import subprocess
import sys


def lua_string(value):
    equals = ""
    while f"]{equals}]" in value:
        equals += "="
    return f"[{equals}[\n{value}]{equals}]"


def evaluate(code):
    result = subprocess.run(
        ["hyprctl", "eval", code], capture_output=True, text=True, check=True
    )
    if result.stdout.strip() != "ok":
        raise RuntimeError(result.stdout.strip())


def main():
    action, ctl = sys.argv[1:]
    cleanup = """
if _hyprshell_preview_binds then
    for _, binding in ipairs(_hyprshell_preview_binds) do binding:remove() end
    _hyprshell_preview_binds = nil
end
if _hyprshell_preview_ring_rule then
    _hyprshell_preview_ring_rule:set_enabled(false)
end
if _hyprshell_preview_island_rule then
    _hyprshell_preview_island_rule:set_enabled(false)
end
"""
    if action == "remove":
        evaluate(cleanup)
        return

    # Quote the executable for the shell used by Hyprland's exec dispatcher.
    bindings = [
        ("Super_L", "toggle-search", "release=true"),
        ("Super_R", "toggle-search", "release=true"),
        ("SUPER+SHIFT+Space", "toggle-hub", ""),
        ("SUPER+ALT+Space", "toggle-ring", ""),
    ]
    for arrow in ("Up", "Down", "Left", "Right"):
        bindings.append((f"SUPER+ALT+{arrow}", f"ring-arrow {arrow.lower()}", ""))
    # Either modifier can be pressed first. Release binds ignore the remaining
    # modifier mask, so releasing Super before Alt also disarms the gesture.
    for super_key in ("Super_L", "Super_R"):
        for alt_key in ("Alt_L", "Alt_R"):
            bindings.append((f"SUPER+{alt_key}", "ring-arm", ""))
            bindings.append((f"ALT+{super_key}", "ring-arm", ""))
    for key in ("Super_L", "Super_R", "Alt_L", "Alt_R"):
        bindings.append((key, "ring-disarm", "release=true,ignore_mods=true,non_consuming=true"))

    # Deduplicate modifier-only entries shared by left and right combinations.
    lines = [cleanup, "_hyprshell_preview_binds = {}", """
if _hyprshell_preview_ring_rule then
    _hyprshell_preview_ring_rule:set_enabled(true)
else
    _hyprshell_preview_ring_rule = hl.layer_rule({
        match = { namespace = "^hyprshell-ring$" }, no_anim = true, blur = false
    })
end
if _hyprshell_preview_island_rule then
    _hyprshell_preview_island_rule:set_enabled(true)
else
    _hyprshell_preview_island_rule = hl.layer_rule({
        match = { namespace = "^hyprshell-island$" }, animation = "slide bottom", blur = false
    })
end
"""]
    for keys, command, options in dict.fromkeys(bindings):
        command = shlex.quote(ctl) + " " + command
        lines.append(
            "table.insert(_hyprshell_preview_binds, hl.bind("
            + lua_string(keys)
            + ", hl.dsp.exec_cmd("
            + lua_string(command)
            + "), {" + options + "}))"
        )
    evaluate("\n".join(lines))


if __name__ == "__main__":
    main()
