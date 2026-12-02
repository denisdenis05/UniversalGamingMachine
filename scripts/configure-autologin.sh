#!/bin/sh
# Explicit opt-in; writes only our SDDM drop-in and never starts/restarts SDDM.
set -eu
root=${DESTDIR:-}
login_user=${1:-denis}
case "$login_user" in ''|root|*[!a-zA-Z0-9_-]*|-*) echo 'Choose a regular Linux username' >&2; exit 1;; esac
if [ -z "$root" ]; then
  user_uid=$(id -u "$login_user")
  if [ "$user_uid" -lt 1000 ] || [ "$user_uid" -ge 65534 ]; then echo 'Autologin requires a regular user' >&2; exit 1; fi
fi
install -d -m 755 "$root/etc/sddm.conf.d"
autologin_file="$root/etc/sddm.conf.d/90-gaming-console-autologin.conf"
printf '[Autologin]\nUser=%s\nSession=gaming-console.desktop\nRelogin=false\n' "$login_user" > "$autologin_file"
chmod 644 "$autologin_file"
printf 'Automatic boot login configured for %s. SDDM was not restarted.\n' "$login_user"
