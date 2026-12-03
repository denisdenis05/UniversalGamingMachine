# Emulator and session validation — 3 December 2026

Target: technetium, Ryzen 5 7600, Intel Arc B580, Arch Linux, dedicated Sway session. This records observed results, not compatibility certification for the catalogue's 51 platforms. The only installed game image available for these tests was the user's SMK64.iso PS2 homebrew.

## Crash investigation and resulting configuration

PCSX2 2.8.2 lost the Vulkan device and aborted with SIGABRT after repeated recovery. Hardware OpenGL also produced xe render-engine timeouts, including after booting Linux LTS 6.18.66. The version/driver interaction is therefore the leading hypothesis; neither renderer switching nor LTS alone fixed it. This does not isolate a particular upstream commit or establish a hardware defect.

Official PCSX2 2.6.3 was downloaded from the project's release, and its SHA-256 matched GitHub's published release-asset digest `8ce7de8613c17b00b01028a512dd1b81998b6626ebbe93a067e0eb20aeedd5bf`. It passed a three-minute Vulkan test with isolated user settings, then a 185-second run through the installed launcher/helper with the normal profile on LTS. No new GPU resets occurred during either run. The user confirmed the game worked very well on the TV. The normal-profile run detected both DualSense and Xbox as distinct players; that does not prove both players' in-game buttons/rumble were exercised.

The manifest is temporarily pinned to 2.6.3, the checked-in profile uses Vulkan, and the Arc selector remains explicit. The older 2.8.2 installation is retained for rollback/diagnosis. BIOS, saves, native Sony HID access, Steam Input and global PS policy were not replaced. Subsequent emulator upgrades should repeat the same game/GPU regression test before changing this pin.

LTS was installed alongside the original kernel and selected for one boot. The final verification returns to the original 7.3.6 kernel and keeps its default entry. The optional LTS preset remains tracked for recovery. Both original-kernel boot and default selection were verified before the final test. No driver-library downgrade, GPU power-limit increase, forced maximum clock or disabled thermal protection was used.

The original-kernel run remained alive for its full 300-second limit and produced no xe timeout/reset or SIGABRT. The TV output disappeared about 146 seconds into it, and Qt created a placeholder screen; the remaining time is therefore process stability without a connected display, not uninterrupted visible rendering. On final inspection Sway still reports no outputs, the shell is alive, and the home helper cannot focus a window until an output returns. GameMode restored powersave after the test. The three-minute and 185-second LTS runs plus the user gameplay report remain the stronger visible-rendering evidence. Bounded units ending with systemd's `timeout` result were deliberate RuntimeMaxSec stops, not emulator crash reports.

## Software verification

| Check | Result and boundary |
| --- | --- |
| Rust tests, offline | 64 passed; native configuration, launching, power methods, media identification/jobs, recovery and scoped close boundaries |
| Vitest | 10 passed; centralized input and frontend behavior |
| Full Playwright suite | 19 passed; controller simulation, modals, Settings, Library/media jobs, power actions and TV layouts |
| TypeScript/Vite production frontend | Passed |
| Copied production native WebKit/Tauri smoke | Passed; actual native command boundary with harmless programs and synthetic media, mocked radios/power/receiver service operations |
| Input/performance adapter | 17 passed, including AppImage duplicate guard, literal argv, optional GameMode and separate player preparation |
| PlayStation setup | 2 passed after restoring Vulkan and explicit Arc overrides |
| Official-app installer | 4 passed; checksum/staging/layout behavior |
| Machine bootstrap | 6 passed; isolated fixtures, not a fresh hardware install |
| Staged session install/remove | Passed; no personal desktop changes |
| Scoped Steam close utility | Mocked regression checks passed; live scope check also performed below |

An initial local native-smoke command pointed at a nonexistent tauri-driver path; rerunning with the existing `/tmp/gaming-console-webdriver/bin/tauri-driver` passed. A mistaken unsupported diagnostic flag attempted a headless GUI startup and produced a GTK initialization panic; this was a test invocation error, not an emulator crash. A manual lowercase `ppsspp` startup attempt failed because Arch's actual/catalogued executable is `PPSSPPSDL`; the corrected startup test ran successfully.

## Live integration checks

- Both test boots automatically logged in denis and reached the shell's Frontend ready notification. SSH, networkd Ethernet, NetworkManager Wi-Fi, BlueZ, PipeWire and WirePlumber were checked. Wi-Fi scan returned nearby networks; association/pairing with new credentials was not performed. HDMI audio had an active PCSX2 stream to the Samsung TV, without an audible remote verification.
- The actual upstream PCIe link is 16 GT/s x8, CPU boost is enabled, cgroup CPU/memory quotas are unlimited and Arc's maximum GPU clock remains 2850 MHz. GameMode's full test passed in the prior chapter; the performance governor was observed during emulator clients and restoration afterward was checked.
- Standalone vkcube selected the Arc under Wayland and ran for 92 seconds without a GPU reset. glmark2 completed 20-second terrain and refract scenes at off-screen 1920x1080 on the Arc without resets. These are bounded graphics checks, not a long burn-in or game compatibility proof.
- Thermal samples during that graphics load stayed below the conservative diagnostic stop thresholds. GPU package reached 58 C, VRAM 64 C and CPU 57 C in the recorded samples. Fan1 telemetry reached 990 RPM; channels 2/3 stayed zero. The exposed channel responded under load, but software readings cannot establish every physical fan's condition. CPU/case fan RPM is not exposed. No thermal throttling was reported in available xe indicators.
- RPCS3 remained running for its 25-second startup test, loaded firmware 4.93, accessed native DualSense hidraw and reported Enhanced mode. No PS3 game was available. Its feature-report fallback warning remains upstream-visible; gyro/adaptive/haptic gameplay was not exercised.
- RetroArch started and explicitly configured DualSense on port 1 and Xbox on port 2; shutdown disconnect messages came from the deliberate test stop. Dolphin remained running during its bounded startup test. PPSSPPSDL initialized during its bounded startup test. No content was available for their gameplay checks.
- Both Steam environments created separate Big Picture windows concurrently, with separate host/container home paths. Closing profile 1 left profile 2's processes running. Closing profile 2 then stopped its scoped container; no Steam processes remained. No account login, Steam game or global PS test was performed. Rootless pasta logged Steam broadcast UDP port conflicts; this did not prevent Big Picture windows, but streaming/discovery between both clients was not tested.
- LocalSend started with the real Ethernet address and UDP/TCP listeners. A mutual-TLS transfer from the development PC received a synthetic 360,448-byte ISO; destination SHA-256 matched `19582811da253f8f18f938e2f771d819dd50a152ebfe08080a8b84920ac0ee03`. Native Library classified it as PS2 and available. Removed only the checksum-matching fixture and restored the receiver to its original inactive state. This tests direct LAN transfer, not phone multicast discovery after every network transition.
- Native readiness reports 28/51 configured profiles executable/declared-file ready. That is not 28 validated platforms or complete firmware coverage. The remaining profiles include disabled/experimental backends and missing RetroArch cores.

## Remaining gaps

No physical optical drive/disc was available. No suspend/Bluetooth wake test was performed, preserving the user's earlier skip request. No four-controller session, all-buttons test, long-session cooling test, PS3 gameplay or content tests for other systems were possible. Global PS interception remains deferred to preserve Sony features.

The scanner still has only process-local detection caching and incorrectly lists BIOS.bin as unknown media under the broad Games root. Persistent caching, resolved commercial titles and covers are researched in [the metadata proposal](library-metadata-research.md), not implemented by this validation work. Fast optical autorun remains separate roadmap work.

Private target evidence is under `/root/gaming-console-lts-tests/`; initial failing logs and settings backups remain under `/root/gaming-console-renderer-20261203/`. Do not commit raw coredumps, firmware, games or user configuration/secrets.
