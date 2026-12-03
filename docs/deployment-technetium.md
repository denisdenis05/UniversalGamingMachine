# Installation on technetium

Installed on 2 December 2026 through a persistent root SSH connection to 192.168.1.195:2222. The temporary server and existing console session were kept running throughout. Normal root SSH on port 22 was authenticated successfully. No reboot, service restart, or display-manager start was performed. SSH configuration was applied using connection-preserving reloads; its main PID and original start timestamp remained unchanged.

## Accounts and access

- `root`: SSH allowed on port 22 using the existing root password. `AllowUsers root` restricts SSH to this account. Empty-password SSH is disabled.
- `denis`: UID 1000, home `/home/denis`, empty password for local gaming-session login as requested. No SSH keys installed. `denis` is not allowed SSH access.
- Earlier server-only `PermitRootLogin` settings were found in SSH client configuration files. Those were removed from the client files, backed up, and configured correctly in `/etc/ssh/sshd_config.d/00-root-login.conf`.
- Configuration backups: `/root/gaming-console-setup-backup-20261202/` on the new PC.

## Installed

Native shell `/usr/local/bin/gaming-console`; complete project snapshot `/opt/gaming-console`; dedicated Sway/session scripts and user units in their documented installation locations. The binary checksum matches the deployed artifact. Runtime configuration is `/home/denis/.config/gaming-console/config.toml` and retains the documented Steam 1/2 defaults. Both launchers point to the same Steam installation until distinct external environments are configured.

Sway, swaybg, XWayland, SDDM and its Xorg greeter dependencies, GTK/WebKit runtime, local fonts, foot, portals, Steam, 64/32-bit Intel and AMD Mesa/Vulkan drivers, developer/build utilities and controller diagnostics are installed. Arch multilib is enabled. Existing PipeWire/WirePlumber and BlueZ components are available. PipeWire sockets and WirePlumber are enabled for future user sessions. Bluetooth is active and unblocked.

Intel Arc B580 (`xe`) and integrated AMD Radeon 610M (`amdgpu`) enumerate successfully through Vulkan as the unprivileged user. No GPU environment override was needed or configured.

`evsieve` 1.4.0 was built from upstream tag v1.4.0 (commit `162839865e85c65cfc6d4591218e1320378bf079`) and installed under `/usr/local/bin`. Its accompanying source is `/opt/evsieve`. The scoped controller/uinput udev rule and uinput module loading are installed. The denis global-home marker enables the existing utility when the gaming session starts. It was not started during installation. Its previously documented limitations remain: no force-feedback forwarding, and Steam hidraw/Guide/overlay coexistence needs physical validation and Steam settings.

SDDM is enabled for future boot, with Gaming Console and denis remembered as the login choices. Automatic login is not enabled. SDDM remains stopped. No graphical gaming session or Steam login was started.

## Verification

- Normal port-22 root password authentication: passed.
- Effective root-only SSH configuration, disabled empty-password SSH: verified.
- SSH client configuration parses after removing misplaced server options: passed.
- `gaming-console --check-config` as denis: passed.
- Executable runtime dependencies: no missing libraries.
- Dedicated Sway configuration validation as denis with an isolated headless validation environment: passed.
- Both project systemd user unit files: static verification passed.
- Controller udev rule: verification passed; uinput has the expected uaccess/seat tags.
- Vulkan device enumeration as denis: both Intel Arc B580 and AMD integrated GPU found.
- Controller USB/Bluetooth, Steam overlay suppression, fullscreen switching, real TV rendering and SDDM graphical login: not performed. No DualSense was connected during setup.

Target-machine logs: `/root/gaming-console-install.log`, `/root/gaming-console-sway-validation.log`, `/root/gaming-console-vulkan-summary.log`.

## When ready

Connect from the original PC with `ssh root@192.168.1.195`. On the new PC, `systemctl start sddm` starts the graphical login without rebooting; this was deliberately not executed during setup. Choose Gaming Console and log in as denis with an empty password. Alternatively, log into a TTY as denis and run `gaming-console-session`.

After logging into Steam, configure the Guide/chord/overlay settings in `docs/controllers.md` before relying on global PS. Pair a DualSense through existing BlueZ tooling if using Bluetooth. Root is for administration and SSH; run the gaming shell and Steam as denis.

## Follow-up at 192.168.1.25 — 2 December 2026

The earlier sections record the initial installation. At follow-up, SDDM and the Gaming Console session were already running. A new production binary and source were installed without restarting the shell, Sway, SDDM or SSH. Backups are in `/root/gaming-console-fixes-20261202-2105/`.

- Runtime configuration now names **Steam Denis** and **Steam Ale**. Denis uses host Steam; Ale uses the prepared `gaming-console-steam-2` Distrobox/Podman rootless container with a distinct home and IPC/PID/network namespaces. Sign into Ale's account in that Steam client on first use.
- Both launchers explicitly set `DRI_PRIME=pci-0000_03_00_0!`. Vulkan exposes only Arc B580 on the host and in the container. This replaces the earlier implicit default selection.
- `/etc/sddm.conf.d/90-gaming-console-autologin.conf` selects denis/Gaming Console on boot with `Relogin=false`. No display manager restart was performed.
- Intermediate runtime directories `.config` and `.local` were owned by root; ownership was repaired for denis, and `.local/state` was created. Existing configuration was backed up before changing it.
- The home command/rules accept actual GTK app ID `gaming-console` as well as `org.gamingconsole.shell`. The corrected helper successfully focused the existing shell. The optional shortcut service was started; no DualSense was connected, so it retries until connection.
- New startup uses WebKit shared-memory transport on Wayland and systemd frontend readiness. The still-running shell is the old mapped executable. New names/configuration and rendering changes apply after the shell next starts; autologin applies at the next boot. No cold-login or physical PS-button success is claimed.

Root-only SSH and denis's local empty password were retained. No Steam account credentials were requested or altered. To remove autologin, remove only the project drop-in above. Recovery shortcuts remain Super+Enter (terminal), Super+Shift+R (shell restart), Super+Shift+E (exit session), and Ctrl+Alt+F3 (TTY).

## Current target state after feature-restoration request

The evsieve global-home hook and experimental InputPlumber service are disabled. Their opt-in markers are backed up in `/root/gaming-console-direct-controller-backup/`. The blanket DualSense hidraw restriction is removed. Native Sony raw HID access is restored for Steam gyro and other supported features; global PS return is deferred at the user's explicit request. Super+Home remains the recovery path. InputPlumber failed to attach the physical Sony hidraw source during evaluation, and its temporary configuration was removed rather than leaving a partial route enabled. BlueZ `UserspaceHID=false` remains the known-working native Bluetooth transport.

Steam Ale was repaired separately by migrating its rootless container to a 1 GiB private shared-memory mount, retaining its home and original container backup. Its independent Big Picture sign-in screen was visually verified; Steam Denis remained running. The old 63 MiB mount could not satisfy Chromium GPU-buffer allocation. See the latest testing section for measurements and verification limits.

## Update on 3 December 2026

Updated the native executable and session helpers from the emulator-library work, including Library discovery/import/verification, Settings, scoped Steam closing and last-window recovery. Preserved Steam Denis/Ale launchers, account homes, local autologin, Sony controller access and `DRI_PRIME=pci-0000_03_00_0!`. Added the profile-specific force-close entries to existing runtime configuration. Seeded missing Library/emulator configuration and created Denis-owned Games/Imported; emulator launches inherit Arc selection.

Performed a full Arch pacman upgrade and installed reviewed repository emulators/cores and optical tools. Updated the existing Steam Ale rootless container's system packages; its 1 GiB shared-memory allocation and old backup container remain intact. Proprietary firmware/games and unavailable external backends were not installed. Native readiness reports 26 of 51 catalogue profiles executable/core-ready; this does not establish firmware availability or game compatibility. PS2, PS3, Xbox and several other backends still require separate installation/configuration. rpcli is unavailable; isoinfo provides the documented limited ISO fallback. No optical drive was present.

Installed NetworkManager for Wi-Fi only, retaining networkd Ethernet and resolved. The exact optional configuration is tracked in [config/networkmanager-wifi-only.conf](../config/networkmanager-wifi-only.conf); it uses NetworkManager's documented [device-list exceptions](https://www.networkmanager.dev/docs/api/latest/NetworkManager.conf.html). Wi-Fi scanning found networks; association, Bluetooth pairing and physical controller operation were not tested. No SSH settings or controller remapping were changed.

The first reboot verified SDDM automatic login into Denis's dedicated Sway session. Every DRM display connector was disconnected. Sway remains running and the new startup helper waits for an active TV output instead of starting the shell without a workspace; the earlier boot had crashed in that condition. TV wake, visible frontend, real Steam exit/controller actions remain physical acceptance tests.

Backups: `/root/gaming-console-update-20261203/project-before.tar.gz` and `source-before/`. Source snapshot: `/opt/gaming-console`; logs and native readiness report: `/root/gaming-console-update-*.log` and `/root/gaming-console-update-readiness.json`. Deployed executable SHA-256: `eefe298b9adefad2ad8f21b570e7c5dceeb3fec09492651e8a5f74a00cf6d210`.
