#!/bin/sh
# Prepare runtime paths with correct ownership, including intermediate directories.
set -eu
repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
login_user=${1:-denis}
user_uid=$(id -u "$login_user")
if [ "$user_uid" -lt 1000 ] || [ "$user_uid" -ge 65534 ]; then echo 'Choose a regular user' >&2; exit 1; fi
user_home=$(getent passwd "$login_user" | cut -d: -f6)
user_group=$(id -gn "$login_user")
for directory in .config .config/gaming-console .local .local/share .local/state .cache; do
  install -d -o "$login_user" -g "$user_group" -m 700 "$user_home/$directory"
done
if [ ! -e "$user_home/.config/gaming-console/config.toml" ]; then
  install -o "$login_user" -g "$user_group" -m 600 "$repo/config/config.toml" "$user_home/.config/gaming-console/config.toml"
fi
printf 'Runtime directories prepared for %s; existing config retained.\n' "$login_user"
