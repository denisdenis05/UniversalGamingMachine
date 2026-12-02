#!/bin/sh
# Run as the gaming user. Existing utilities provide separate home/process/IPC/net.
set -eu
profile=${1:-2}
repair_shm=${2:-}
case "$repair_shm" in ""|--repair-shm) ;; *) echo 'Optional second argument: --repair-shm' >&2; exit 2;; esac
case "$profile" in 1|2) ;; *) echo 'Choose profile 1 or 2' >&2; exit 2;; esac
if [ "$(id -u)" = 0 ]; then echo 'Run this as the gaming user, never root' >&2; exit 1; fi
command -v podman >/dev/null
command -v distrobox >/dev/null
cd "$HOME"
export DBX_CONTAINER_MANAGER=podman
profile_root=${XDG_DATA_HOME:-$HOME/.local/share}/gaming-console/steam-$profile
container=gaming-console-steam-$profile
mkdir -p "$profile_root"
image=docker.io/library/archlinux:base
if podman container exists "$container"; then
  shm_bytes=$(podman inspect --format '{{.HostConfig.ShmSize}}' "$container")
  if [ "$shm_bytes" -lt 1073741824 ]; then
    if [ "$repair_shm" != --repair-shm ]; then
      echo "Steam $profile has insufficient shared memory for its browser. Run this script again with $profile --repair-shm (stops only that profile)." >&2
      exit 1
    fi
    # Keep both the old container and committed image as a recovery path. Steam
    # account data remains in the same host-backed profile home throughout.
    stamp=$(date +%Y%m%d%H%M%S)
    backup=$container-before-shm-$stamp
    image=localhost/$container-shm-repair:$stamp
    podman stop "$container"
    podman commit "$container" "$image"
    podman rename "$container" "$backup"
    printf 'Retained previous container as %s and filesystem as %s\n' "$backup" "$image"
  fi
fi
if ! podman container exists "$container"; then
  distrobox create --yes --no-entry --name "$container" \
    --image "$image" --home "$profile_root/home" \
    --unshare-process --unshare-ipc --unshare-netns \
    --additional-flags "--shm-size=1g"
fi
# Initialize first, then configure packages inside the rootless container. Keeping
# shell snippets out of Distrobox create hooks avoids its nested quoting rules.
distrobox enter --name "$container" --no-tty --no-workdir -- true
podman exec --user root "$container" sh -eu -c '
  if ! grep -qxF "[multilib]" /etc/pacman.conf; then
    printf "\n[multilib]\nInclude = /etc/pacman.d/mirrorlist\n" >> /etc/pacman.conf
  fi
  pacman -Syu --needed --noconfirm steam mesa vulkan-intel vulkan-radeon lib32-mesa lib32-vulkan-intel lib32-vulkan-radeon
'
distrobox enter --name "$container" --no-tty --no-workdir -- sh -c 'command -v steam >/dev/null'
touch "$profile_root/.console-profile-ready"
printf 'Steam %s ready. Open its tab and sign into that account in Steam.\n' "$profile"
