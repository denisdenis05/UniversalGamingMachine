#!/bin/sh
# Validate a copied production binary with external config, outside the source tree.
set -eu
repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
check_dir=$(mktemp -d)
trap 'rm -rf -- "$check_dir"' EXIT HUP INT TERM
cp "$repo/src-tauri/target/release/gaming-console" "$check_dir/gaming-console"
mkdir -p "$check_dir/config/gaming-console"
cat > "$check_dir/config/gaming-console/config.toml" <<'CONFIG'
[[steam]]
name = "Denis"
program = "/bin/true"
args = []
[[steam]]
name = "Alex"
program = "/bin/false"
args = []
CONFIG
cd /tmp
result=$(XDG_CONFIG_HOME="$check_dir/config" "$check_dir/gaming-console" --check-config)
test "$result" = 'Configuration valid: Steam Denis, Steam Alex'
printf '%s\n' "$result"
printf '%s\n' 'invalid = true' > "$check_dir/config/gaming-console/config.toml"
if XDG_CONFIG_HOME="$check_dir/config" "$check_dir/gaming-console" --check-config > "$check_dir/invalid.log" 2>&1; then
 echo 'FAIL: malformed config unexpectedly accepted' >&2; exit 1
fi
grep -q 'Invalid config' "$check_dir/invalid.log"
rm "$check_dir/config/gaming-console/config.toml"
result=$(XDG_CONFIG_HOME="$check_dir/config" "$check_dir/gaming-console" --check-config)
test "$result" = 'Configuration valid: Steam 1, Steam 2'
printf '%s\n' 'PASS: standalone production executable, external names, invalid config and defaults'
