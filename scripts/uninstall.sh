#!/bin/sh
set -eu
root=${DESTDIR:-}
# Run from a normal session after leaving Gaming Console. Personal config is retained.
for file in /usr/local/bin/gaming-console /usr/local/bin/gaming-console-session \
 /usr/local/libexec/gaming-console-home /usr/local/libexec/gaming-console-start /usr/local/libexec/gaming-console-receive \
 /usr/local/libexec/gaming-console-emulator-input /usr/local/share/gaming-console/controllers.example.toml \
 /usr/local/libexec/gaming-console-controller /usr/local/libexec/gaming-console-steam-profile /usr/local/libexec/gaming-console-close-steam /usr/local/share/gaming-console/sway.conf \
 /usr/local/share/gaming-console/config.example.toml /usr/local/share/gaming-console/library.example.toml /usr/local/share/gaming-console/emulators.example.toml \
 /usr/local/share/gaming-console/70-gaming-console-controller.rules \
 /usr/local/lib/systemd/user/gaming-console-shell.service \
 /usr/local/lib/systemd/user/gaming-console-home.service /usr/local/lib/systemd/user/gaming-console-receiver.service \
 /usr/share/wayland-sessions/gaming-console.desktop \
 /usr/local/share/gaming-console/71-gaming-console-home-isolation.rules \
 /etc/udev/rules.d/71-gaming-console-home-isolation.rules \
 /etc/udev/rules.d/70-gaming-console-controller.rules \
 /etc/sddm.conf.d/90-gaming-console-autologin.conf; do
 rm -f -- "$root$file"
done
printf '%s\n' 'Gaming Console removed. Personal configuration retained.' 'If optional udev access was installed, reload udev rules and reconnect the controller.'
