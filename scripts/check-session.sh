#!/bin/sh
# Reversible staged installation/removal check; never writes to the live system.
set -eu
repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT HUP INT TERM
mkdir -p "$stage/home/test/.config/sway"
printf '%s\n' 'existing-desktop-config' > "$stage/home/test/.config/sway/config"
DESTDIR="$stage" "$repo/scripts/install.sh"
desktop-file-validate "$stage/usr/share/wayland-sessions/gaming-console.desktop"
test -x "$stage/usr/local/bin/gaming-console"
test -x "$stage/usr/local/bin/gaming-console-session"
test -x "$stage/usr/local/libexec/gaming-console-close-steam"
test -x "$stage/usr/local/libexec/gaming-console-receive"
test -x "$stage/usr/local/libexec/gaming-console-emulator-input"
test -f "$stage/usr/local/share/gaming-console/controllers.example.toml"
test -f "$stage/usr/local/lib/systemd/user/gaming-console-receiver.service"
test -f "$stage/usr/local/share/gaming-console/library.example.toml"
test -f "$stage/usr/local/share/gaming-console/emulators.example.toml"
test -f "$stage/usr/local/lib/systemd/user/gaming-console-shell.service"
# Installation deliberately leaves permissions untouched until separately requested.
test ! -e "$stage/etc/udev/rules.d/70-gaming-console-controller.rules"
test ! -e "$stage/etc/udev/rules.d/71-gaming-console-home-isolation.rules"
DESTDIR="$stage" "$repo/scripts/configure-autologin.sh" denis
grep -qx 'User=denis' "$stage/etc/sddm.conf.d/90-gaming-console-autologin.conf"
grep -qx 'Session=gaming-console.desktop' "$stage/etc/sddm.conf.d/90-gaming-console-autologin.conf"
if DESTDIR="$stage" "$repo/scripts/configure-autologin.sh" root; then exit 1; fi
DESTDIR="$stage" "$repo/scripts/install-controller-access.sh"
test -f "$stage/etc/udev/rules.d/70-gaming-console-controller.rules"
test -f "$stage/etc/udev/rules.d/71-gaming-console-home-isolation.rules"
DESTDIR="$stage" "$repo/scripts/uninstall.sh"
test ! -e "$stage/etc/sddm.conf.d/90-gaming-console-autologin.conf"
test ! -e "$stage/usr/local/libexec/gaming-console-steam-profile"
test ! -e "$stage/usr/local/libexec/gaming-console-receive"
test ! -e "$stage/usr/local/libexec/gaming-console-emulator-input"
test ! -e "$stage/usr/local/share/gaming-console/controllers.example.toml"
test ! -e "$stage/usr/local/lib/systemd/user/gaming-console-receiver.service"
test ! -e "$stage/usr/local/libexec/gaming-console-close-steam"
test ! -e "$stage/usr/local/share/gaming-console/library.example.toml"
test ! -e "$stage/usr/local/share/gaming-console/emulators.example.toml"
test ! -e "$stage/usr/local/bin/gaming-console"
test ! -e "$stage/usr/share/wayland-sessions/gaming-console.desktop"
test ! -e "$stage/etc/udev/rules.d/70-gaming-console-controller.rules"
test ! -e "$stage/etc/udev/rules.d/71-gaming-console-home-isolation.rules"
test "$(cat "$stage/home/test/.config/sway/config")" = existing-desktop-config
# An unloaded optional unit makes reset-failed fail; both starts must still run.
mkdir -p "$stage/mocks" "$stage/home/test/.config/gaming-console"
touch "$stage/home/test/.config/gaming-console/enable-global-home"
cat > "$stage/mocks/systemctl" <<'MOCK'
#!/bin/sh
printf '%s\n' "$*" >> "$ACTION_LOG"
case "$*" in *reset-failed*) exit 1;; esac
MOCK
printf '#!/bin/sh\nexit 0\n' > "$stage/mocks/dbus-update-activation-environment"
cat > "$stage/mocks/swaymsg" <<'MOCK'
#!/bin/sh
if [ "$1" = workspace ]; then
  printf '%s\n' 'workspace ready' >> "$ACTION_LOG"
  exit 0
fi
if [ ! -f "$OUTPUT_POLL_MARKER" ]; then
  touch "$OUTPUT_POLL_MARKER"
  printf '%s\n' '[]'
else
  if [ "${OUTPUT_DISCONNECTED:-0}" = 1 ]; then exit 1; fi
  printf '%s\n' '[{"active":true,"name":"TV"}]'
fi
MOCK
chmod +x "$stage/mocks/"*
HOME="$stage/home/test" XDG_CONFIG_HOME="$stage/home/test/.config" \
OUTPUT_POLL_MARKER="$stage/output-polled" ACTION_LOG="$stage/actions" PATH="$stage/mocks:$PATH" \
WAYLAND_DISPLAY=wayland-test SWAYSOCK=/tmp/mock-sway \
  "$repo/session/gaming-console-start"
test -f "$stage/output-polled"
test "$(head -n 1 "$stage/actions")" = 'workspace ready'
grep -qx -- '--user start --no-block gaming-console-shell.service' "$stage/actions"
grep -qx -- '--user start --no-block gaming-console-home.service' "$stage/actions"
if HOME="$stage/home/test" XDG_CONFIG_HOME="$stage/home/test/.config" \
OUTPUT_DISCONNECTED=1 OUTPUT_POLL_MARKER="$stage/disconnected-output-polled" \
ACTION_LOG="$stage/disconnected-actions" PATH="$stage/mocks:$PATH" \
  "$repo/session/gaming-console-start"; then exit 1; fi
test ! -f "$stage/disconnected-actions"
for file in "$repo"/scripts/*.sh "$repo"/session/gaming-console-session "$repo"/session/gaming-console-start "$repo"/session/gaming-console-home "$repo"/session/gaming-console-controller; do sh -n "$file"; done
printf '%s\n' 'PASS: staged installation/removal, desktop entry, shell syntax and preservation checks'
