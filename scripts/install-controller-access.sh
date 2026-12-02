#!/bin/sh
set -eu
repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
root=${DESTDIR:-}
install -Dm644 "$repo/session/70-gaming-console-controller.rules" "$root/etc/udev/rules.d/70-gaming-console-controller.rules"
install -Dm644 "$repo/session/71-gaming-console-home-isolation.rules" "$root/etc/udev/rules.d/71-gaming-console-home-isolation.rules"
if [ -z "$root" ]; then udevadm control --reload-rules; fi
printf '%s\n' 'Scoped controller/uinput uaccess rules installed. Reconnect the controller and re-login.' 'This permits the active seat user to create virtual input devices. See docs/controllers.md.'
printf '%s\n' 'DualSense raw HID access is restricted to prevent Steam bypassing global home. Reconnect the controller to close old handles. Sony-specific HID features are unavailable through the forwarded pad.'
