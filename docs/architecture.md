# Architecture

React renders four screens inside one Tauri WebKit window. Orbit's background and glyphs are CSS/SVG; Inter fonts and all frontend assets are bundled locally. Motion provides short tab entrance transitions and reduced-motion support. The shared `Focusable` adapter uses maintained Norigin Spatial Navigation for geometric D-pad/stick focus; it adds no component-library styling. No game database or online metadata service exists.

| Responsibility                    | Location                            | Existing dependency                                          |
| --------------------------------- | ----------------------------------- | ------------------------------------------------------------ |
| Shell, tabs and feature screens   | `src/App.tsx`                       | React, Motion                                                |
| Visual tokens and shared controls | `src/styles.css`, `src/components/` | Inter; semantic DOM buttons                                  |
| Focus management                  | `src/components/Focusable.tsx`      | Norigin Spatial Navigation                                   |
| Central input policy and adapters | `src/input/`                        | gilrs events in native mode; browser API in development      |
| Runtime configuration             | `src-tauri/src/config.rs`           | Serde, TOML, dirs/XDG                                        |
| Trusted launcher actions          | `src-tauri/src/main.rs`             | Rust standard process library                                |
| Window matching and IPC commands  | `src-tauri/src/sway.rs`             | swayipc; Sway handles actual management                      |
| Native controller mapping/hotplug | `src-tauri/src/controller.rs`       | gilrs/libudev                                                |
| Global PS                         | `session/gaming-console-controller` | evsieve, swaymsg                                             |
| Session, recovery and supervision | `session/`, `scripts/`              | Sway, D-Bus, systemd user services, XDG session desktop file |

## Boundaries

The webview receives display configuration, controller status and mapped input frames. It requests typed predefined actions and configured launcher identifiers. No shell, filesystem or process plugin is exposed to it. Configuration is read at native startup; parsing is strict and rejects unknown fields, wrong launcher counts and ambiguous identical matchers. A missing file uses defaults. A malformed file blocks launching instead of silently running a different environment. Direct process arguments avoid implicit shell interpretation.

The backend guards concurrent launch requests. It first restores a unique configured window. Otherwise it selects a fixed Sway launcher workspace and spawns the configured program in the user's home directory, with inherited session environment and journal output. An immediate nonzero exit is returned as an error; a later nonzero exit emits an error event. A successful process spawn does not prove Big Picture opened. Orbit does not wait for, poll or supervise the lifetime of a game; its child-wait thread only reaps processes and reports failures. `KillMode=process` lets launched children survive shell restart. Exiting Sway ends the graphical session naturally.

Matcher strings are compared as exact Rust strings against the Sway tree, never interpolated into IPC criteria. Only numeric container IDs enter focus commands. Workspace commands use fixed project names. Wayland `app_id` is the Tauri identifier because `enableGTKAppId` is explicitly enabled. Production defaults to fullscreen with no decorations; `--windowed` supports desktop development. The official Tauri single-instance plugin prevents duplicate shells.

## Input lifecycle

The native gilrs adapter drains controller events and uses its mapped state, including hotplug. At each sample it chooses one active pad, publishes mapped controls only when the native window is focused, and requires neutral input after focus or connection changes. It never grabs a device. When evsieve’s named virtual gamepad is present, the adapter prefers that forwarded device to avoid duplicate physical/virtual input and stale pre-grab state. Native focus gating and the frontend's focus/visibility checks protect background games from ordinary shell actions. The launch command also checks native focus before acting.

The frontend `InputPolicy` is the only repeat/dead-zone policy: activation, cancel and shoulder controls fire on edges; directional controls repeat after 360ms, then every 130ms. A stick crosses 0.55 to activate and returns below 0.35 to release. Confirm never repeats. The focus layer routes directions; all buttons activate through a shared semantic control. Errors disable underlying focusable controls until dismissed. Settings, Library and Steam Options share the central input stream. Modal boundaries consume input before tab navigation and restore focus on dismissal.

The external evsieve utility handles global PS separately and calls a fixed `swaymsg` home script. It forwards ordinary controls to a virtual gamepad. It is not started unless a marker opts in. This is intentionally a small integration with existing software, with force-feedback and hidraw limitations documented rather than hidden behind custom input code.

## Dependency decisions

Research precedes implementation in [technical-research.md](technical-research.md) and [visual-research.md](visual-research.md). Selected direct dependencies include React (MIT), TypeScript (Apache-2.0), Vite (MIT), Tauri and its official single-instance plugin (MIT/Apache-2.0), gilrs (MIT/Apache-2.0), swayipc (MIT), serde/toml/dirs/log/env_logger (MIT/Apache-2.0), Motion and Norigin (MIT), and Inter (OFL-1.1). Playwright (Apache-2.0) and Vitest (MIT) are development-only. Sway (MIT), evsieve (GPL-2.0) and systemd (primarily LGPL-2.1+) are existing external programs, not code copied into this project. Lockfiles record exact resolved dependencies.

Norigin is used despite the present small screen count because the required relationship between top navigation and the launch action is spatial. It keeps directional geometry outside project code. No navigation/grid abstractions have been created for the future Library.

## Startup, launcher environments and separate Steam profile

The native window is shown only after React commits and acknowledges readiness. `sd-notify` 0.5 (MIT OR Apache-2.0, maintained Rust systemd protocol wrapper) provides systemd readiness without a custom supervisor. WebKit's upstream shared-memory DMA-BUF transport override is used on Wayland; explicit administrator overrides remain respected. See [WebKit implementation](https://chromium.googlesource.com/external/github.com/WebKit/webkit/+/f7505306416230e85964dc95c1e20ba30ee3e254/Source/WebKit/UIProcess/gtk/AcceleratedBackingStore.cpp).

Trusted launcher TOML supports an `env` string map passed directly to `Command::envs`; no frontend command execution API was added. The default second launcher delegates to Distrobox and rootless Podman, with its own home, PID/IPC/network namespaces. Installation/initialization happens in the explicit setup script. The shell still knows nothing about Steam authentication. Existing independent launcher scripts remain supported.

## Current full-feature controller mode

The target uses direct native DualSense access with gilrs navigation in the shell and normal Sony hidraw access in Steam. Global PS interception is disabled at the user's request so it does not remove gyro/native features. The evsieve route remains an optional limited backend. An InputPlumber evaluation created a virtual target but failed to attach the physical hidraw source on this PC and was rolled back; no new input daemon is active.

## Library, settings and Steam lifecycle

`src/features/library/` renders curated and detected media with shared controller focus and modal platform selection. `src-tauri/src/library.rs` retains compatible curated launchers; `src-tauri/src/emulation/` owns the catalogue, emulators.toml, bounded detector processes, media grouping, cached scans and native emulator actions. notify supplies filesystem events; a reconciliation loop handles missed events and UDisks2 optical changes. zbus provides D-Bus calls. Platform overrides are stored atomically under XDG data. No database or online metadata service is present.

`src/features/settings/` owns controller-accessible Wi-Fi, Bluetooth and credential views. `src-tauri/src/settings.rs` adapts existing NetworkManager and BlueZ command-line tools using typed actions and bounded execution. Passwords enter nmcli over stdin. Missing services produce actionable errors rather than changing the host network setup.

`src-tauri/src/lifecycle.rs` subscribes to Sway window events and returns to the shell when the last window on the active Steam workspace closes, with a delayed tree check to preserve replacement windows and games. Steam Options uses a focus boundary and a configured profile-specific close command in `steam_close.rs`; it never accepts arbitrary commands from the webview. See [steam-exit-recovery.md](steam-exit-recovery.md), [steam-options.md](steam-options.md), [library.md](library.md) and [settings.md](settings.md) for precise behavior and limitations.

## Emulator integration dependencies

notify 8 (CC0-1.0) provides inotify-backed folder events; walkdir 2 (MIT/Unlicense) provides bounded traversal; cdrom-xa 0.1 (MIT/Apache-2.0) parses CUE syntax; shlex 1 (MIT/Apache-2.0) tokenizes quoted GDI filenames; sha2 0.10 (MIT/Apache-2.0) generates stable path identifiers; tempfile 3 (MIT/Apache-2.0) provides temporary output and atomic override persistence; wait-timeout 0.2 (MIT/Apache-2.0) bounds tool execution; zbus 5 (MIT) accesses UDisks2. Verify exact dependency licenses in the lockfile/source before distribution. Existing external rpcli and isoinfo supply media inspection rather than embedding emulator/disc parsers. CUE parsing uses cdrom-xa with dedicated multi-file/security tests; broader parser behavior still needs corpus coverage. The initially evaluated GPL-only cue_sheet dependency was removed before the final build. External protocol keys and declarative catalogue identifiers/CLI strings are integration data owned by their adapters, not frontend command input.
