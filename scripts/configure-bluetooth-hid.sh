#!/bin/sh
# Opt-in workaround for BlueZ UHID EAGAIN removing a connected DualSense.
# Uses BlueZ's existing kernel HIDP path. Does not restart Bluetooth itself.
set -eu
root=${DESTDIR:-}
if [ -z "$root" ]; then modprobe hidp; fi
file="$root/etc/bluetooth/input.conf"
install -d -m755 "$root/etc/bluetooth"
if [ -e "$file" ]; then
  if [ ! -e "$file.gaming-console-backup" ]; then cp -p "$file" "$file.gaming-console-backup"; fi
else
  printf '[General]\n' > "$file"
fi
# ConfigParser preserves unrelated settings; input.conf has standard INI syntax.
python3 - "$file" <<'PY'
import configparser,sys
from pathlib import Path
p=Path(sys.argv[1]); c=configparser.ConfigParser(); c.optionxform=str
c.read(p)
if not c.has_section('General'): c.add_section('General')
c['General']['UserspaceHID']='false'
with p.open('w') as f: c.write(f)
PY
printf '%s\n' 'Configured kernel HIDP. Reconnect controllers after restarting Bluetooth at an appropriate time.'
