#!/bin/sh
set -eu
repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
root=${DESTDIR:-}
autologin_user=
if [ "${1:-}" = --autologin ]; then
  autologin_user=${2:?Usage: install.sh --autologin USER [BINARY]}
  shift 2
fi
binary=${1:-$repo/src-tauri/target/release/gaming-console}
if [ ! -f "$binary" ]; then echo "Build first: npm run build:native (missing $binary)" >&2; exit 1; fi
# Replace atomically so an already-running shell can keep its mapped executable.
install -d -m 755 "$root/usr/local/bin"
binary_stage=$(mktemp "$root/usr/local/bin/.gaming-console.XXXXXX")
trap 'rm -f -- "$binary_stage"' EXIT HUP INT TERM
install -m755 "$binary" "$binary_stage"
mv -f -- "$binary_stage" "$root/usr/local/bin/gaming-console"
install -Dm755 "$repo/session/gaming-console-session" "$root/usr/local/bin/gaming-console-session"
for name in gaming-console-home gaming-console-start gaming-console-receive gaming-console-controller gaming-console-steam-profile gaming-console-close-steam; do
  install -Dm755 "$repo/session/$name" "$root/usr/local/libexec/$name"
done
install -Dm755 "$repo/scripts/emulator_input.py" "$root/usr/local/libexec/gaming-console-emulator-input"
install -Dm644 "$repo/config/controllers.toml" "$root/usr/local/share/gaming-console/controllers.example.toml"
install -Dm644 "$repo/session/sway.conf" "$root/usr/local/share/gaming-console/sway.conf"
install -Dm644 "$repo/config/config.toml" "$root/usr/local/share/gaming-console/config.example.toml"
install -Dm644 "$repo/config/library.toml" "$root/usr/local/share/gaming-console/library.example.toml"
install -Dm644 "$repo/config/emulators.toml" "$root/usr/local/share/gaming-console/emulators.example.toml"
install -Dm644 "$repo/session/gaming-console.desktop" "$root/usr/share/wayland-sessions/gaming-console.desktop"
for name in gaming-console-shell gaming-console-home gaming-console-receiver; do
  install -Dm644 "$repo/session/$name.service" "$root/usr/local/lib/systemd/user/$name.service"
done
install -Dm644 "$repo/session/70-gaming-console-controller.rules" "$root/usr/local/share/gaming-console/70-gaming-console-controller.rules"
install -Dm644 "$repo/session/71-gaming-console-home-isolation.rules" "$root/usr/local/share/gaming-console/71-gaming-console-home-isolation.rules"
if [ -n "$autologin_user" ]; then "$repo/scripts/configure-autologin.sh" "$autologin_user"; fi
printf '%s\n' 'Installed Gaming Console. Log out and choose Gaming Console at login.' 'Existing personal Sway/input configuration retained. Autologin is changed only with --autologin.'
