# Gaming Console progress

## Current scope and permissions

Local implementation only. No SSH, server deployment, service changes or reboot occurred during this chapter. The target's last reported working native DualSense route is preserved; global PS interception remains deferred to protect gyro and other Sony features.

## Completed local application chapter

- Steam exit recovery: Sway window-event subscription returns to the exact shell window after the final window on the active Steam workspace closes. A delayed tree check preserves games and replacement windows and avoids stealing focus after background exits.
- Steam Options: Options/F10 on either Steam tab opens exactly Force close steam and Back, initially focused on Back. Modal input cannot switch tabs. Closing invokes only the selected profile's trusted configured command, with a bounded native wait and scoped host/container helpers.
- Library: real curated XDG `library.toml` entries, availability, six entries per page, refresh and native launch by identifier. Empty configuration stays empty. No game discovery, mock catalog or metadata service.
- Settings: controller-accessible Wi-Fi scan/connect/disconnect and radio controls through NetworkManager; Bluetooth discovery/pair/trust/connect/disconnect through BlueZ. Password keyboard and modal focus containment; Wi-Fi secrets enter nmcli over stdin. Missing services have visible errors. No automatic installation or network backend replacement.
- Git initialized locally; Gaming Console registered in T3 Code at the existing workspace, with development, native build, test and UI test actions. No remote or new thread was created.
- Dedicated session installation includes the scoped close helper and empty Library configuration example; staged removal retains personal configuration.

## Feature-to-test evidence

| Behavior                                                     | Evidence                                                                                 |
| ------------------------------------------------------------ | ---------------------------------------------------------------------------------------- |
| Input edges, repeat, dead zones, Options mapping             | `npm test`, 10 tests including settings action contracts                                 |
| Steam exit and exact shell selection                         | Native lifecycle/Sway unit tests, included in 25 passing Rust tests                      |
| Library validation, availability, literal launcher arguments | Native Library tests plus browser pagination/focus/launch scenario                       |
| Settings parsing and typed native actions                    | Rust tests, frontend API tests and mocked browser Wi-Fi/Bluetooth flow                   |
| Options focus containment and profile selection              | Browser controller/keyboard scenario; native command tests including timeout             |
| Scoped host and container close helper                       | `python3 scripts/check-steam-close.py`, mocked utilities, no application killed          |
| Native assets/config/launch/password boundary                | Copied production WebKit/Tauri test with harmless executables and mocked radio utilities |
| Session install/remove and personal config preservation      | `sh scripts/check-session.sh`, isolated DESTDIR staging                                  |

Commands run in this chapter: `npm test` (10 passed), `cargo test --manifest-path src-tauri/Cargo.toml` (25 passed), `npm run test:ui` (7 passed), `npm run build:native` (native executable built), `TAURI_DRIVER=/tmp/gaming-console-webdriver/bin/tauri-driver python3 scripts/check-native.py` (passed), `sh scripts/check-production.sh` (passed), `sh scripts/check-session.sh` (passed), `python3 scripts/check-steam-close.py` (passed). Detailed limitations are in `docs/testing.md`.

Baseline application commit: `1475390` (`main`). The quality workflow is committed separately on `chore/gaming-console-quality`.

## Quality workflow chapter

Created `.agents/skills/gaming-console-quality/SKILL.md` from the actual StreamingService quality skill, adapted to React/Tauri/Sway. Root `AGENTS.md` routes implementation and review to it; a local Codex skill link enables discovery. Validation: skill-creator `quick_validate.py` passed. The workflow requires descriptive names and constants, focused code, behavior tests, progress notes and one or two local commits per completed chapter, without granting remote/push/deployment permission.

Existing source predates the new quality skill and includes abbreviated names, inline literals and comments. A repository-wide compliance audit/refactor has not been performed or claimed. Apply the standards to subsequent authored/substantively changed code and track relevant debt without expanding unrelated tasks.

## Unverified and deferred

- Live Sway/Steam exit and foreground recovery, actual force closing each real profile and concurrent game windows need a target-session test. Unit tests and mocked native launch do not establish this.
- Physical USB/Bluetooth DualSense, gyro/haptics, reconnect and real controller-only operation need hardware verification. PS interception is explicitly deferred.
- Real Wi-Fi association and Bluetooth pairing were not attempted. The target previously used networkd and lacked NetworkManager; Wi-Fi UI requires a deliberately configured NetworkManager Wi-Fi backend. Do not silently replace the working Ethernet setup. Bluetooth PIN/confirmation needs an existing external pairing agent.
- No display-manager login, cold boot, GPU/game rendering or television-distance testing occurred in this chapter.
- Curated Library configuration is edited externally. Discovery/emulator/optical integration was added in the later chapter below; artwork, broad media preparation and hardware validation remain open.

Next: when the user authorizes target work, deploy the reviewed build without disturbing the current input route, validate Steam exit recovery and both scoped close commands, then test controller settings against real radio services. Read the current user instruction before any remote access.

## Emulator and media research chapter — 3 December 2026

Completed documentation-only research and added root `ROADMAP.md` plus `docs/emulation-research.md`. The shortlist spans Sony PS1–PS4/PSP/Vita, original Xbox/360, Nintendo generations, Sega, arcade, retro consoles and computers, with phased priorities and explicit experimental/watchlist status. Researched content-based identification via existing rom-properties/rpcli and complementary readers; PS2 automatic import must use boot-layout evidence rather than the ISO extension.

Optical playback is high priority: prototype PS1/PS2 direct play early and verify the current RPCS3 Linux optical/decryption route. Existing RetroArch transport and UDisks2 are integration candidates. Specialized GameCube/Wii dumping support is documented separately from unproven direct streaming. No emulator or media support was implemented, installed or claimed tested.

Primary upstream documentation, source and repository metadata were reviewed, including the archived Mesen2 status and DuckStation current license. Recommendations are provisional integration choices, not benchmark results. Validation for this chapter: Markdown formatting and local link checks; no application tests rerun for documentation-only changes. No SSH or target changes.

Next local emulator work: evaluate the detector with representative permitted test media and confirm CLI/license/Arch packaging for the first rollout wave before adding engine support. The existing target-session validation backlog remains open.

## Emulator implementation — native discovery chapter

Implemented native emulator catalogue, runtime emulators.toml parsing, structured rpcli detection and an isoinfo ISO-layout fallback. The generated synthetic PS2 ISO test uses the real installed genisoimage/isoinfo tools and a misleading filename; it passes. Added notify folder watching with periodic reconciliation, stable-file checks, grouped CUE/GDI/M3U handling, PS3 folder recognition, cached probes, persisted platform overrides and literal native emulator launching. UDisks2 enumerates inserted optical media and provides eject; configured direct-disc arguments launch the emulator against the device. Sway emulator workspace joins existing last-window recovery.

Validation: `cargo test --manifest-path src-tauri/Cargo.toml --offline` passed 43 tests, including 18 dedicated emulation tests. Source output/schema was inspected against upstream rom-properties. Its executable is not installed here and upstream source downloads failed; broad rpcli format recognition remains unverified. Frontend type/build check passed while the controller UI integration is being completed. No emulator/game/physical-disc or target-session test is claimed. No SSH.

Next chapter: complete controller media UI regression coverage, ship runtime configuration examples, extend copied-native execution checks, build the release executable and document actual support boundaries. Experimental/machine-specific catalogue profiles require explicit configuration; the catalogue is not a certification of all games or formats.

## Emulator implementation — controller UI and packaging chapter

Completed Library integration for discovered media: platform/engine status, six-platform chooser pages, controller modal containment, persisted overrides, automatic-detection reset, optical eject and live snapshot updates without focus theft. Added emulators.toml installation/removal support and setup documentation. The catalogue has 51 configurable profiles/families; PS4, Xbox 360, Vita, Switch and machine-specific profiles require explicit configuration. PS1 can use a separate direct-disc backend from its file backend. The existing direct PS2 preset and optional RPCS3 device configuration reuse emulator functionality.

Validation: Rust 47/47 (22 emulation), Vitest 10/10, Playwright 10/10; real isoinfo generated-image test; copied native WebKit/Tauri test covering real discovery, literal emulator arguments/GPU environment, watched import/removal and persistent overrides. Staged installation/removal and Markdown links/formatting pass. Final CUE parsing uses permissive cdrom-xa; the GPL-only evaluated dependency was removed. Source/UI evidence and remaining limits are in docs/testing.md and docs/emulators.md.

No SSH, server deployment or real emulator/radio/disc actions occurred. Physical disc streaming, broad rpcli recognition, emulator/game compatibility, controller hardware and target Sway behavior remain unverified. Optical import/caching, full media corpus, cross-platform playlist validation, split images and content-level deduplication remain roadmap work. Next: configure/install reviewed backends and detector, then run hardware acceptance with the user's authorization.

## Current expanded implementation chapter

User requested completing the remaining emulator/media work locally and testing where possible. Completed the first chapter: all-disc playlist validation (also before launch), split-WBFS grouping/gap rejection, per-game runtime engines and opt-in bounded backend version/readiness diagnostics. `cargo test --manifest-path src-tauri/Cargo.toml --offline`: 51 passed. Real emulator compatibility and split-WBFS gameplay remain unverified. Next: cancellable verification/import jobs and controller UI. No target access is authorized.

New user requirement recorded: fast insertion-triggered disc identification and optional automatic emulator launch, with known-disc caching, once-per-insertion activation, safe unknown-media fallback and no execution of media autorun programs. This remains a tracked feature until implemented and tested; current optical reconciliation is not claimed to satisfy it.

## Stored-media verification and optical import chapter

Implemented single-operation background jobs with controller progress, cancellation, duplicate-start rejection and failure states. Stored-file verification streams SHA-256 set digests, persists fingerprint-bound records and reports identical verified copies without merging revisions or deleting entries. Optical imports use existing ddrescue/ddrescuelog for supported PS2 logical media and cdrdao/toc2cue for supported track-based CDs. Hidden staging, storage checks, bounded readers, output validation and final drive-generation checks precede atomic publication. PS2 mixed-mode CD imports remain explicitly unavailable because PCSX2 does not accept CUE/TOC.

Validation: 60 Rust tests including actual ddrescue file/map completion and actual signature-verified Arch toc2cue 1.2.6 conversion of a synthetic data/audio image; audio endian conversion is checked. Vitest 10 passed; Playwright 13 passed including controller job cancel, background progress restoration and Settings emulator readiness pagination. Final production build and copied native verification pass, including persisted media checksums. Staged session/production/scoped-close checks also pass. No real optical drive or emulator/game compatibility is claimed. rpcli v2.9 source download again timed out; its broad-format runtime verification remains unavailable.

User asked about fresh-install reproducibility: current session files/configuration examples are tracked, but complete machine provisioning was not. Next chapter adds a declarative machine profile and staged/plan-tested Arch bootstrap; it must not capture secrets, target-specific pairings, firmware or games, and does not authorize applying it to any machine.

## Fresh-install profile and bootstrap chapter

Added config/machine.toml with regular user/home, Steam Denis/Ale, optional GPU selector, reviewed package names and explicit container/service/autologin switches. scripts/bootstrap-arch.py defaults to a read-only JSON plan, stages the session and generated user files without system mutations, or explicitly applies to installed Arch. It preserves existing runtime files, rejects root/invalid profiles and escaping user-directory symlinks, allocates rootless IDs without overlap, and never starts/restarts services or reboots. Autologin and display-manager enablement default off. No target state/secrets were fetched and global input interception remains disabled.

Validation: python3 scripts/check-bootstrap.py — 6 passed, including actual staged native --check-config, parameterized homes/names/GPU, preservation/security and subordinate ID allocation. Python compilation passed. Actual package/user/container/service application and first boot are unverified. docs/fresh-install.md distinguishes project reproducibility from external firmware, credentials, pairings, third-party backends and OS installation.

Remaining user-visible work: insertion-triggered fast disc identification/autorun (newly requested as a backlog item), real backend/controller/save and physical optical testing, broad compressed-media corpus, optional archive/import formats and full-feature global PS. No SSH, deployment, service activation, reboot or private-machine backup occurred.

## Target update — startup safety chapter

User authorized SSH updates and a reboot afterward. Connected to technetium at 192.168.1.25:22 using its previously known host key; port 2222 was closed. Found Sway had crashed on boot with no connected DRM displays: the session log reported no outputs for workspace selection, then select_workspace failed when the shell mapped. Startup now waits for an active output through Sway IPC before selecting the workspace and starting the shell; IPC disconnect exits without a launch. The dedicated config no longer selects a workspace before outputs exist. Python is an explicit session dependency.

Validation: sh scripts/check-session.sh passed, including initially missing outputs followed by an active TV and IPC failure while waiting; python3 scripts/check-bootstrap.py passed 6 tests. Target Sway configuration validation as denis passed with a headless validation backend. Actual TV wake and post-reboot session results follow in the deployment chapter.

## Authorized target deployment chapter — 3 December 2026

Deployed the previously production-built executable plus latest session/helpers to technetium, retaining Denis/Ale isolation, 1 GiB Steam Ale shared memory, Arc selector, autologin, native DualSense gyro route and root-only SSH. Backed up project files and runtime settings under /root/gaming-console-update-20261203. Added trusted scoped close actions to existing config, seeded missing Library/emulator files and Denis-owned Games/Imported. Full host pacman upgrade and reviewed repository emulator/optical packages succeeded; Steam Ale container package upgrade also succeeded, preserving its home and backup container. NetworkManager is configured only for Wi-Fi using tracked optional config; networkd Ethernet and resolved remain active.

Target validation: native --check-config passed; ldd showed no missing libraries; Sway --validate as denis passed; static systemd unit verification passed; Wi-Fi scan returned 36 networks; unprivileged Vulkan exposed only Intel Arc B580 under the configured selector. pacman -Qu returned no host upgrades. Native readiness reports 26/51 profiles executable/core-ready, without claiming BIOS/firmware or gameplay readiness. --scan-library reported empty media plus missing rpcli diagnostic; isoinfo is installed for its limited fallback. No optical drive was present. PS2/PS3/Xbox and other unavailable external backends remain uninstalled; catalogue entries do not imply complete backend deployment.

The authorized reboot completed and SSH reconnected. SDDM autologin succeeded for denis, Sway stayed running with all displays disconnected, and gaming-console-start waited instead of crashing. Shell service is intentionally inactive until a display becomes active. Wi-Fi/networkd/SSH restarted successfully at boot. Real display wake/rendering, Steam closing/recovery, controller navigation/gyro, radio association/pairing and physical optical actions remain unverified. Fast disc autorun and global PS remain deferred. Final container stop/reboot verification is recorded after completion below.

Final verification: stopped only Steam Ale's container after its package update, then completed the requested final reboot. Reconnected successfully; SDDM again automatically authenticated denis, Sway and the output-wait helper stayed running, and SSH/NetworkManager/networkd/Bluetooth were active. Steam Ale remained stopped with 1 GiB shared memory, matching its pre-update stopped state. Installed binary checksum still matched the production artifact. The persistent SSH connection remains available; it was not explicitly closed.

## LocalSend and sleep controls chapter

Implemented foreground-gated typed LocalSend receiver start/stop/status and logind suspend commands. Reused the official hidden LocalSend app with isolated XDG preferences, Quick Save and Games/Incoming, supervised by an on-demand systemd user service that stops with shell service restarts/stops. No file transfer protocol was reimplemented. Library general Options appear only when no game has focus (Circle leaves game focus); game-specific options are preserved. Both Steam menus and Library general Options include Stop machine; Settings exposes the action directly without Options mapping. Sleep uses suspend, not shutdown/hibernate. Global PS interception remains deferred.

Validation: native tests 61 passed; Vitest 10 passed; Playwright 15 passed including general/game menu separation, default Back focus, modal tab containment, receiver start/stop/reopen and Stop machine entries. Staged install/remove passed. Added a checksum-pinned official-app installer and 3 isolated tests covering literal wrapper arguments, checksum failure and verified download reuse. Production build is being completed before target installation. Real LocalSend transfer, emulator/firmware setup, suspend/resume and Bluetooth wake are pending target work. User explicitly authorized SSH deployment and a reboot afterward.

## PlayStation setup and real transfer verification chapter

Installed checksum-pinned official PCSX2 2.8.2, RPCS3 0.0.44-20683 and LocalSend 1.19.0 on technetium. Fixed the installer's RPCS3 AppDir symlink layout and added regression coverage (4 installer tests now pass). Added tracked PCSX2 Vulkan/Arc, fullscreen, SDL DualSense bindings and RPCS3 native DualSense configuration; setup script preserves unrelated engine roots/settings and first backups. Two isolated setup tests passed on the target using maintained tomlkit/PyYAML. PS2 BIOS is absent: required path Games/BIOS/PS2/BIOS.bin blocks PS2 launch clearly; no BIOS was downloaded. PS3 official firmware 4.93 matched the MD5 from Sony's HTTPS page. RPCS3 reported successful installation, then its headless process crashed during teardown; a subsequent normal launch loaded firmware 4.93 and the intended controller profile. No actual games tested.

Real LAN integration caught Flutter Linux storing preferences in XDG_DATA_HOME, not XDG_CONFIG_HOME. Corrected the native adapter; copied production WebKit/Tauri test now checks start/stop through mocked systemctl, exact XDG data preferences, destination, retained TLS identity and 0600 permissions. Native tests 61 passed; Vitest 10 passed; full Playwright suite 15 passed plus the added 1080p/4K receiver layout test passed. Native production build and copied native smoke passed. LocalSend's actual service accepted a mutual-TLS transfer of a synthetic ISO from the development PC; SHA-256 matched, native scanner identified PS2/PCSX2 and correctly reported missing BIOS. The fixture was removed. Actual LocalSend stop closed its listener; verification-only Xvfb service/drop-in removed/stopped.

Tracked the target's active-local-user suspend policy (user-service CanSuspend=yes), scoped Realtek adapter/USB-bus wake rule and UID-1000 user-manager memlock allowance. WakeAllowed was already true for the paired DualSense; adapter and USB bus wake were disabled and are now enabled. Native Sony transport/remapping remains unchanged. User requested skipping physical wake testing, so suspend/resume and Bluetooth wake are not claimed verified. Final deployment/reboot verification follows.

User subsequently supplied a link to their archived PS2 BIOS dump and authorized its use. Downloaded the ZIP as data, inspected entries and extracted only the selected SCPH-70004 PAL v2.00 image/companions to Denis's BIOS directory (0600, denis-owned); no copyrighted firmware bytes are committed. Primary BIOS SHA-256 d6653f4e93be2f6f9e9d690a934f26cf0f6ad4e348b69f41ef736732c3a6685b. PCSX2's own BIOS reader recognized Europe v02.00 (14/06/2004). Corrected the explicit BIOS selector to upstream's [Filenames] BIOS key and covered it in setup tests. Both PS2 and PS3 now report executable=true with no missing required files. An isolated BIOS startup reached BIOS loading and memory-card creation but failed initializing the null renderer on Xvfb; no actual game or television rendering success is claimed. Real Vulkan profile remains unchanged. User requested skipping Bluetooth wake testing.

Final deployment and authorized reboot completed. Reconnected and verified automatic denis login, persistent Sway output wait with the TV disconnected, SSH/networkd/NetworkManager/Bluetooth active, both scoped Bluetooth wake settings still enabled, user-service CanSuspend=yes and user-manager LimitMEMLOCK=2147483648. LocalSend receiver is inactive until requested, verification drop-in is absent, and no transfer listener remains. PS2/PS3 executable and firmware requirements pass; names remain Steam Denis/Ale. Final deployed binary SHA-256 99c35855bdf381f7b7f21010997d1fb32f53067934350b564d3d14fa0702fdd3. Native/controller/TV gameplay and physical suspend/Bluetooth wake remain unverified. Persistent SSH was not explicitly closed.

## Restart system action chapter

Added Restart system immediately after Stop machine in both Steam Options menus and Library background Options, and beside it in Settings. Shared PowerButton keeps per-action pending feedback and duplicate-activation protection. The focused native backend uses logind CanReboot followed by Reboot(false), shares the existing power-operation lock, and reports unavailable authorization or inhibitors without requesting credentials. Suspend keeps its existing behavior. Added reboot and reboot-multiple-sessions to the tracked active-local-denis policy; this source policy has not been installed on the target.

Validation: `npm run build` passed; `cargo test --manifest-path src-tauri/Cargo.toml --offline` passed 63 tests, including exact suspend/reboot method selection, denied/challenge/unavailable capability handling and request errors. `npm run test:ui -- tests/ui/features.spec.ts` passed 9 tests, including controller activation from all four locations, default Back focus, repeated activation while pending and visible reboot denial. `npm run build:native` passed and produced `src-tauri/target/release/gaming-console`. No real reboot or hardware power test was performed.

The user subsequently authorized SSH to troubleshoot LocalSend after reconnecting this development PC to 192.168.1.28. Both saved target addresses (.25 and .195) were unreachable. LAN discovery plus SSH host-key comparison found no responding host matching the previously saved gaming PC key. No remote login, deployment, configuration mutation or reboot occurred during this chapter. Await the gaming PC's current IP/awake status before continuing LocalSend diagnostics.

## LocalSend network discovery troubleshooting

User authorized network discovery and SSH. A full bounded scan of 192.168.1.0/24 found technetium back at 192.168.1.25 with ports 22 and 53317 open; strict verification matched its previously saved SSH host key. Connected successfully without changing SSH configuration. The receiver's initial startup reported Network state: [] and no interface available for multicast despite Ethernet later being up; the receiver had no UDP discovery socket. No firewall rules were present. This supports stale startup interface enumeration as the discovery failure; the exact link transition was not observed.

Restarted only gaming-console-receiver.service. Its new log reports Network state: [192.168.1.25], with both UDP discovery and TCP transfer listeners on 53317. The earlier receiver log also confirms a completed transfer from the phone: SMK64.iso saved in Games/Incoming, 13,369,344 bytes present. That transfer completed before the receiver restart; no new transfer or gameplay test is claimed. No gaming shell/Steam deployment or system reboot occurred, and the new Restart system feature remains local only. A persistent authenticated SSH control connection is available at /tmp/gaming-console-localsend-ssh.

If discovery recurs after a link change, stop/start receiving after Ethernet is connected. Automatic recovery from stale interface enumeration remains unimplemented; do not claim a permanent reconnect fix from this service restart.

## Emulator multiplayer preparation chapter

User requested mixed Xbox USB/DualSense support, multiple independent player slots across emulators, deployment of Restart system, then a reboot. Subsequent steering accepts changing player order and requests immediate publication of existing commits. Set origin to https://github.com/denisdenis05/UniversalGamingMachine.git and pushed existing HEAD 649cb49 to main using the private token card; controller work was not included in that initial push.

Confirmed both physical pads through system SDL and the actual PCSX2/RPCS3 bundled SDL libraries. DualSense enumerated as SDL-0 and Xbox as SDL-1 despite Xbox being connected first. Old PCSX2 configured only Pad1/SDL-0; RPCS3 only one DualSense. Added a fixed installed pre-launch adapter that uses existing SDL mappings and emulator configuration/CLI contracts. It prepares distinct player ports, supports identical models, normal PS2 hotplug-ready ports and automatic multitap above two players, retains RPCS3 native DualSense handling plus generic SDL peers, and handles RetroArch, Dolphin, ares, MAME, Hatari, FS-UAE and configured Mednafen handhelds. PPSSPP/Stella retain built-in handling. Unknown/custom launchers pass through literally; no remapper, grab, controller daemon or hidraw restrictions added.

Controller policies/example, installed helper and setup integration are tracked. Atomic first backups preserve unrelated emulator settings. Runtime controllers.toml defaults to automatic player order/multitap; backend opt-out is available. Additional players are prepared before launch; live reconnect remains emulator-owned. Per-game overrides, game-specific multitap/Wii layouts and unavailable experimental backends are not claimed automatically solved. See docs/emulator-controllers.md.

Validation: 12 Python controller behavior tests and 2 PlayStation setup tests passed; Rust 64 passed; staged install/remove passed; native production build passed. On target, ares accepted generated settings for both real controllers; corrected native double-dot setting names using its own dump. Mednafen accepted all 23 generated native overrides with zero unknown settings after replacing its non-round-trippable legacy hat syntax with native axis bindings. These parser tests do not establish gameplay. The copied production native smoke passed after the new production build, covering literal emulator launching and existing configuration/receiver/media boundaries. No physical four-pad, game, gyro or rumble success is claimed.

## Controller deployment and requested reboot

Installed the new native executable, fixed-path input helper, example preferences and active-local-user reboot policy on technetium. Backed up the prior binary and existing input/configuration files under /root/gaming-console-multiplayer-20261203. Applied controller-only settings to stopped PCSX2/RPCS3/RetroArch/Dolphin/Hatari and generated Mednafen overrides; BIOS.bin, Arc settings, names and launchers remain valid. PCSX2 has independent Pad1 SDL-0 and Pad2 SDL-1; RPCS3 has native DualSense Pad #1 plus SDL Generic X-Box pad 1. Rootless/Steam/native HID configuration was retained.

Restarted only the shell to load the new embedded frontend and launch integration; its journal reached Frontend ready. Active user-service CanReboot returned yes. Initiated the explicitly requested reboot via the same logind Reboot(false) interface under the gaming user's service. Boot ID changed from d39729fb-f272-477c-ae5c-9e13a01286c2 to 8f314126-f735-4b5e-84e8-563899431c6d, SSH reconnected and the new boot reached Frontend ready automatically. Deployed binary SHA-256 d4f5a0f88c300ff7e70220d3b0ca5921385fe269a90fbef85905ac7e975a9d76. Separate controller mappings and the installed helper/policy persisted. This verifies installation, parsing, boot and the unprivileged power route; physical game input, four-controller play, gyro/rumble and per-game layouts remain unverified. Connect desired players before game launch; backend-specific reconnect is documented.

Source and setup policies are saved in Git; actual generated settings and first backups remain in the gaming user's normal directories. Publishing the completed controller chapter follows the user's explicit repository publication request. Persistent SSH was not explicitly closed.
