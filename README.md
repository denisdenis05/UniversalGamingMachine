# Orbit · Gaming Console

An independent, controller-first Linux gaming shell built with React, TypeScript and Tauri. Exactly four destinations: **Steam 1**, **Steam 2**, **Library**, **Settings**. Steam stays an external application. Library combines curated launchers with automatically detected emulator media and optical discs. Settings connects Wi-Fi/Bluetooth through existing Linux services. Emulators remain external applications; no fake games are included.

The native binary and dedicated Sway session are implemented. The latest local changes include emulator discovery, Steam-exit recovery and connection settings; their target hardware/session integration still needs validation. The optional evsieve global home route has rumble and hidraw limitations; read [controller setup](docs/controllers.md) before enabling it. See [test results](docs/testing.md) for what was actually verified.

For a fresh installed Arch system, use the reviewed [machine profile and bootstrap](docs/fresh-install.md). Plan/staging modes do not change the host; explicit apply installs the project-controlled setup. Credentials, firmware and external backends remain separate.

## Build on Arch Linux

Install build prerequisites from Arch repositories:

```sh
sudo pacman -S --needed base-devel rust nodejs npm webkit2gtk-4.1 gtk3 libappindicator librsvg patchelf
npm ci
npm run build:native
```

Production executable: **`src-tauri/target/release/gaming-console`**. Tauri embeds `dist/`; the executable needs neither a development server, Node.js, source files nor an adjacent frontend directory. It uses normal dynamically linked Linux libraries, including GTK3, WebKitGTK 4.1, libudev and D-Bus. Build on a system compatible with your target Arch installation. Lockfiles are committed deliverables; use `npm ci` and retain `src-tauri/Cargo.lock`.

Run from anywhere:

```sh
/path/to/gaming-console                 # fullscreen
/path/to/gaming-console --windowed      # development in an existing desktop
/path/to/gaming-console --check-config  # validate runtime config without a display
```

`npm run build:native` uses Tauri's production builder with bundling disabled. The resulting ELF is the required native executable. Optional AppImage packaging can be enabled using Tauri's normal bundle configuration; it is not required or validated here.

## Runtime configuration

```sh
mkdir -p "${XDG_CONFIG_HOME:-$HOME/.config}/gaming-console"
cp config/config.toml "${XDG_CONFIG_HOME:-$HOME/.config}/gaming-console/config.toml"
```

Edit the two `[[steam]]` entries, for example:

```toml
[[steam]]
name = "Denis"
program = "/home/denis/bin/steam-denis"
args = []

[[steam]]
name = "Alex"
program = "/home/denis/bin/steam-alex"
args = []
```

The tabs and launch prompts become **Steam Denis**, **Steam Alex**, **Library**, **Settings**. Names must contain 1–24 readable characters. Restart the shell to apply changes; recompilation is unnecessary. Missing configuration uses names `1` and `2`, host Steam for the first tab, and the optional isolated profile launcher for the second. Invalid configuration displays a controller-dismissible error and disables launching until corrected and restarted.

Programs and arguments are literal values passed to `std::process::Command`; there is no automatic shell expansion, quoting, `~` expansion or environment substitution. Use absolute paths for scripts and make them executable. To run a shell script, prefer `program = "/absolute/path/script"`; the script can contain whatever environment/account handling you need. The frontend can request only index 0 or 1, never arbitrary commands. The trusted configuration remains local to the user.

The default Steam 2 launcher uses existing Distrobox/Podman tools with a separate home and process, IPC and network namespaces. Prepare it once **as denis**, before opening the second tab:

```sh
sudo pacman -S --needed podman distrobox
./scripts/setup-steam-profile.sh 2
```

Each new profile receives a 1 GiB private `/dev/shm` for Steam's Chromium UI. Older profiles created with Podman's 64 MB default can crash with `CommandBufferHelper::AllocateRingBuffer()` errors. Repair only that profile with `./scripts/setup-steam-profile.sh 2 --repair-shm`. This stops Steam 2, retains its existing home/login/downloads, and keeps the original container plus a committed filesystem image as a recovery path. Steam 1 and the desktop session continue running. The initial Steam client update can download several hundred megabytes before its sign-in screen appears.

Rootless Podman needs valid `/etc/subuid` and `/etc/subgid` mappings for that user. The setup downloads an Arch image and Steam plus Intel/AMD 64/32-bit Mesa drivers. Steam 1 retains the host installation and login. Sign into the other account in Steam 2 itself. Steam authentication/account switching remains Steam's responsibility. Distrobox integrates with the desktop and mounts host files; this is account/process separation, not a security sandbox. Both launcher commands remain replaceable. Identical launcher commands are rejected for Steam 2 instead of silently opening Steam 1.

For an Intel Arc at PCI `0000:03:00.0`, add this table directly after **each** launcher's `args` (before the next `[[steam]]`):

```toml
[steam.env]
DRI_PRIME = "pci-0000_03_00_0!"
```

Use your actual PCI address from `lspci -D`. Mesa's `!` suffix exposes only the selected GPU to Vulkan; OpenGL also selects that GPU. The isolated launcher forwards this setting into the container. Check with `DRI_PRIME='pci-0000_03_00_0!' vulkaninfo --summary`. A previously running Steam client retains its old environment until it exits.

Optional exact window matchers are shown in [config/config.toml](config/config.toml). Inspect metadata with `swaymsg -t get_tree`. A matcher can combine `app_id`, XWayland `class`, exact `title` and `workspace`. Only a single matching window is restored. Multiple matches produce an error; identical matchers for both launchers are rejected. No matcher means no claim that an existing window belongs to a particular account.

## Library and connection settings

The Library reads your real launchers from `~/.config/gaming-console/library.toml`, with configured Steam source labels, availability checks, pagination and native launching. Start with [the empty template](config/library.toml); [Library setup](docs/library.md) explains the fields. The curated template contains no sample games; configured media folders are scanned separately.

Settings offers Wi-Fi discovery/connection, Bluetooth discovery/pairing/connection, emulator readiness and About. A controller keyboard enters Wi-Fi passwords. It uses existing **NetworkManager (`nmcli`)** and **BlueZ (`bluetoothctl`)**, with your normal active-session permissions. Missing services are reported; the app does not replace systemd-networkd or change service startup. See [connection prerequisites and limitations](docs/settings.md), including enterprise Wi-Fi and Bluetooth PIN/confirmation requirements.

On either Steam page, press **Options** (keyboard **F10**) for **Force close steam**, **Stop machine**, **Restart system** and **Back**. A trusted per-launcher `[steam.force_close]` command must be configured; existing custom configuration is preserved and is not assigned an inferred process-kill action. The provided defaults close host Steam or the named isolated profile, respectively. See [Steam Options](docs/steam-options.md). Back is selected initially; Circle cancels. Closing the final window on the active Steam workspace returns to the shell through Sway window-event subscriptions; other running windows and games remain foregrounded. See [Steam-exit recovery](docs/steam-exit-recovery.md).

## Dedicated Gaming Console session

Install existing system components:

```sh
sudo pacman -S --needed python python-yaml sdl3 sway xorg-xwayland dbus pipewire pipewire-pulse wireplumber bluez bluez-utils foot xdg-desktop-portal xdg-desktop-portal-wlr xdg-desktop-portal-gtk
sudo ./scripts/install.sh
sudo ./scripts/configure-user.sh denis
systemctl --user daemon-reload
```

Use the normal Arch setup for PipeWire/WirePlumber and BlueZ; pairing, audio configuration and display-manager installation remain operating-system responsibilities. Log out and choose **Gaming Console** in a compatible display manager. From a TTY, `gaming-console-session` starts the same session. Avoid starting it inside another active graphical session for the same user: user services and environment are shared.

The installer places the native executable under `/usr/local/bin`, a separate Sway config under `/usr/local/share/gaming-console`, user units under `/usr/local/lib/systemd/user`, and the session registration under `/usr/share/wayland-sessions`. It preserves your ordinary Sway configuration. Display-manager configuration is changed only with the explicit `--autologin USER` option. Run the installer again after rebuilding to update the installed binary. The scripts support `DESTDIR=/staging/path` for inspection/package staging; paths inside the installed files remain `/usr/local`.

The session launcher uses the current D-Bus session bus, or `dbus-run-session` when none exists. Sway imports its graphical environment before explicitly starting the user shell service. These units are not enabled for ordinary desktops and do not rely on stock Sway activating `graphical-session.target`. The launcher stops the gaming services when Sway exits. Existing PipeWire, portals, WirePlumber and BlueZ provide their normal services.

Workspace `1:console` belongs to Orbit. New launcher actions select `2:steam-1` or `3:steam-2` via Sway IPC before starting the process. New application windows are fullscreen. Unique existing windows are focused through their Sway container IDs. Your launcher may activate an existing Steam window elsewhere; Sway's focus-on-activation setting allows that. Identical classes cannot identify accounts. Add site-specific `assign` rules to the dedicated config only when window identity is reliable. The user never needs to select workspaces manually.

Global PS routing is a separate **opt-in setup step**, documented in [controllers.md](docs/controllers.md). The evsieve implementation loses Sony-specific features. Leave it disabled when gyro/native DualSense features are required; use Super+Home for recovery. A full-feature replacement has not been validated. Without it, PS only works when Orbit already has focus; the recovery keyboard shortcut still returns home. No global input permissions or interception are installed automatically.

Uninstall from a normal desktop after exiting the gaming session:

```sh
sudo ./scripts/uninstall.sh
systemctl --user daemon-reload
```

Personal runtime configuration is retained. If the optional controller access rule was installed, reload udev rules and reconnect/re-login to revoke old ACLs. The uninstaller removes only the named project files.

## Controls and recovery

| Input                              | Action                                                  |
| ---------------------------------- | ------------------------------------------------------- |
| L1 / R1                            | Previous / next tab, wrapping                           |
| D-pad / left stick                 | Move focus                                              |
| Cross                              | Activate once per press                                 |
| Circle                             | Dismiss error / return focus to current tab             |
| PS                                 | Return home when the optional global hook is configured |
| Q / E                              | Keyboard tab switching                                  |
| Arrow keys / Enter / Escape / Home | Keyboard navigation / activate / back / home focus      |

Sway recovery shortcuts use the Super/Windows key:

- **Super+Home**: return to Orbit without stopping the game.
- **Super+Shift+R**: restart the shell using systemd; launched applications are not intentionally killed.
- **Super+Enter**: open `foot` for recovery.
- **Super+Shift+E**: exit the gaming session and return to the login manager.
- **Ctrl+Alt+F3**: switch to a TTY; log in and run `systemctl --user restart gaming-console-shell.service` or inspect `journalctl --user -u gaming-console-shell.service -b`.

For a failed Sway startup, use a TTY or select your normal desktop at login. To end an otherwise stuck Sway session from a TTY, identify the appropriate socket under `$XDG_RUNTIME_DIR/sway-ipc.*.sock`, then use `swaymsg -s /that/socket exit`. Session output is captured by the login manager; shell/controller logs use the user journal. `journalctl --user -u gaming-console-home.service -b` diagnoses the opt-in controller utility. The shell's systemd restart limit stops repeated crashes after five starts in 30 seconds; use `systemctl --user reset-failed gaming-console-shell.service` after fixing the problem.

To boot directly into the console with an existing SDDM installation:

```sh
sudo ./scripts/configure-autologin.sh denis
# Or during installation: sudo ./scripts/install.sh --autologin denis
```

This writes only the project SDDM drop-in and never restarts the running session. It applies on the next boot. Exiting Sway returns to the greeter (`Relogin=false`). See [session operations](docs/session.md) for removal and recovery.

## Development and verification

```sh
npm run dev         # browser UI; launching explains that native mode is required
npm run tauri dev   # native backend + Vite
npm test            # input policy tests
npm run test:ui     # Chromium UI tests; defaults to /usr/bin/chromium
cargo test --manifest-path src-tauri/Cargo.toml
./scripts/check-production.sh
./scripts/check-session.sh
# Optional actual native WebKit/Tauri test on a graphical desktop:
# cargo install tauri-driver --locked
python3 scripts/check-native.py
```

Set `CHROMIUM_PATH` to use a different local Chromium executable. Playwright starts and stops its own development server only for tests. The production executable never starts that server. Browser Gamepad API is a standard-mapped development fallback. Production input is native gilrs, avoiding WebKit Gamepad API availability differences. Sway integration degrades to normal desktop launching when `SWAYSOCK` is absent.

Emulator profiles, automatic media identification/import and optical-disc discovery are implemented. See [emulator setup and current limitations](docs/emulators.md), the [roadmap](ROADMAP.md), and [researched choices and media constraints](docs/emulation-research.md). Actual emulator/game and physical-disc compatibility still require hardware testing.

Additional deliverables:

- [Architecture and dependency decisions](docs/architecture.md)
- [Visual research, references and design tokens](docs/visual-research.md)
- [Technical dependency research, licenses and limitations](docs/technical-research.md)
- [Controller mappings, global PS setup and physical acceptance checklist](docs/controllers.md)
- [Emulator controller ports, multiplayer and persistent setup](docs/emulator-controllers.md)
- [Research: game names, covers and persistent library caching](docs/library-metadata-research.md)
- [Test results and known limitations](docs/testing.md)

Original source is MIT licensed; third-party dependencies keep their own licenses. Inter is bundled under the SIL Open Font License in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). No Sony/Valve screenshots or artwork ship in the application.

LocalSend receiving, the Stop machine sleep action, and PlayStation setup are documented in [Receiving games and sleeping](docs/receiving-and-sleep.md).
