# Verification results and known limitations

Verified on Arch Linux x86-64 on 2 December 2026. Node 26.12.1, Rust/Cargo 1.99.1, GTK 3.24.52 and WebKitGTK 2.54.2. The host has an existing graphical desktop, but no Sway executable/session or DualSense. Its `js0` identifies an ASRock LED controller, not usable gamepad hardware.

## Passed

| Check                                             | Result and scope                                                                                                                                                                                                                                                                                                                                                                  |
| ------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `npm run build:native`                            | Tauri production release successfully builds a stripped x86-64 ELF, approximately 12 MB, with embedded frontend assets                                                                                                                                                                                                                                                            |
| `npm run build`                                   | Strict TypeScript compilation and Vite asset build pass                                                                                                                                                                                                                                                                                                                           |
| `cargo test --manifest-path src-tauri/Cargo.toml` | 4 tests pass: example configuration, invalid configuration, identical matcher rejection, exact Sway metadata/workspace matching including floating windows                                                                                                                                                                                                                        |
| `npm test`                                        | 6 tests pass: Cross hold/release, shoulder edge behavior, four-tab wrapping, analog hysteresis, bounded directional repeat, conflicting directions                                                                                                                                                                                                                                |
| `npm run test:ui`                                 | 4 Playwright tests pass: tabs and wrapping, launch errors/dismissal, simulated browser controller edges and focus suppression, configured native-bridge names/launcher index, and 1080p/4K layouts                                                                                                                                                                                |
| Production CLI outside repository                 | Copied ELF runs from `/tmp`, loads Denis/Alex from a temporary XDG config, rejects malformed config, restores defaults when file is missing                                                                                                                                                                                                                                       |
| Actual native WebKit/Tauri test                   | A copied production ELF starts outside the repo with no development server. Real frontend displays externally configured Denis/Alex names. Activating launcher 1 executes a temporary harmless script and writes the expected marker. Launcher 2 executes `/bin/false`; the native nonzero exit produces a dialog that can be dismissed. No Steam process is started by this test |
| Native startup smoke                              | Production window starts on the host's existing desktop; native log confirms frontend page load completes. Test closes it afterward                                                                                                                                                                                                                                               |
| Staged installer/remover                          | `DESTDIR` install, desktop entry validation, separate opt-in access installation and removal all pass. An existing staged Sway config is retained; no live system installation is performed                                                                                                                                                                                       |
| Shell syntax                                      | `sh -n` passes for session and installation scripts                                                                                                                                                                                                                                                                                                                               |
| Runtime shared libraries                          | `ldd` reports no missing library on this Arch host                                                                                                                                                                                                                                                                                                                                |
| npm dependency audit                              | No reported vulnerabilities in the resolved dependency tree at verification time, including development dependencies                                                                                                                                                                                                                                                              |
| Source formatting                                 | Prettier check passes; Rust source formatted with the installed `/usr/bin/rustfmt`                                                                                                                                                                                                                                                                                                |

The actual native test uses Tauri's maintained `tauri-driver` 2.2.0 and system WebKitWebDriver, driven with Python's standard HTTP client. It uses no test-only native plugin or mock launcher command. Reproduce with `TAURI_DRIVER=/path/to/tauri-driver python3 scripts/check-native.py`. It starts/stops its driver and application, uses temporary configuration and leaves your ordinary config untouched. It removes `SWAYSOCK` from the test process environment so it cannot change the active compositor's workspaces.

Screenshots are saved under `artifacts/steam-1080p.png`, `steam-2160p.png`, `settings-1080p.png` and `settings-2160p.png`. They are Chromium UI captures after transitions settle, not proof of GPU output on a television. Reviewed both Steam and Settings layouts for consistency and clipping. The production copy is `artifacts/gaming-console`; `artifacts/SHA256SUMS` records its digest. The canonical build output remains `src-tauri/target/release/gaming-console`.

## Not performed

- Actual Sway configuration validation/runtime, workspace placement, fullscreen switching, unique-window restoration and PS returning from a game. There is no Sway installed/running on this host. Sway tree selection is unit-tested; live IPC behavior is not.
- DualSense USB/Bluetooth, physical button mapping, hotplug/reconnect/suspend, PS behavior, real gameplay input and release-on-return. Browser input simulation cannot establish these.
- evsieve execution, target-machine udev ACLs/symlink creation, Bluetooth attributes, disconnect/reconnect persistence and multiple physical controllers.
- Steam Input/hidraw/overlay coexistence or two externally isolated Steam environments. Native launching is tested using harmless configured executables; actual Steam focus and account behavior are not tested.
- Login-manager session selection, TTY-to-Sway startup, systemd lifecycle under that session, recovery key combinations and auto-login. Session files are staged/static checked only.
- Television viewing distance, actual 1080p/4K output, HDR, fractional scaling and GPU-specific behavior. Screenshots test CSS viewport sizes, not display hardware.
- Optional AppImage packaging. The required native ELF is built and executed.

## Material limitations

Global PS is opt-in and configuration-dependent. evsieve forwards basic input but does not forward force feedback or suppress independent hidraw reads. Steam Guide/chord/overlay settings require physical verification. The implementation therefore does **not** claim all hardware acceptance criteria have passed. See [controllers.md](controllers.md) for the setup and acceptance gate.

The supplied global hook selects one physical controller. Stable USB/Bluetooth identity and target-machine permissions must be checked. On non-Sway desktops the shell can launch applications, but the Sway-specific global home utility and window restoration are unavailable.

Two identical default Steam commands do not create isolated accounts. Window restoration requires user-configured reliable exact metadata; multiple matches fail visibly. Config edits apply on shell restart. Long names are bounded to 24 readable characters; TV readability still needs a real-world review.

A successful launcher spawn or zero exit cannot prove the intended external UI opened. Immediate and later nonzero process exits are reported, but launcher scripts remain responsible for their own asynchronous failures and account/environment setup. No custom process supervisor, account isolation, Bluetooth stack or future Library discovery is implemented.

## Follow-up fixes — 2 December 2026

- Production native build: passed; updated executable and SHA256 in `artifacts/`.
- Vitest: 6/6; Rust: 6/6, including duplicate-launcher rejection and GPU environment parsing; Playwright: 4/4.
- Actual production WebKit/Tauri test: passed from a copied binary outside the source tree, no dev server. Verified four externally named tabs, first-load readiness notification, real native launcher execution receiving `DRI_PRIME`, and controller-dismissible launch failure.
- Staged install/remove: passed, including explicit autologin configuration, rejection of root autologin, preservation of personal Sway config, and starting both units even when `reset-failed` fails for an unloaded unit.
- Target `192.168.1.25`: unprivileged Vulkan with `DRI_PRIME=pci-0000_03_00_0!` exposes only Intel Arc B580. Same result inside Steam 2's rootless container. Intel/AMD 64/32-bit drivers installed inside the container.
- Target profile preparation: passed. `/usr/bin/steam` exists inside the container. Host and container IPC/network namespace IDs differ; container HOME is `/home/denis/.local/share/gaming-console/steam-2/home`.
- Target home command: passed against the live compositor; focused app ID became `gaming-console`.
- No restart of the existing shell (PID 853), Sway, SDDM (PID 649), or SSH daemon (PID 602). Installed binary was replaced atomically. SDDM autologin drop-in names denis/Gaming Console; configuration check reports Steam Denis and Steam Ale. Home service was started and is waiting/retrying for a disconnected controller.

Not verified: physical USB/Bluetooth PS press and forwarding, Steam hidraw/overlay coexistence, concurrent authenticated Steam accounts, game rendering, 32-bit rendering, and cold boot/login on the target. Steam Ale still requires its own first Steam client update/sign-in. The shared-memory WebKit transport and readiness change passed the local native startup test; resolution of the target's reported blue screen requires a fresh login. No successful target cold-login test is claimed.

## Controller follow-up after reboot

Observed on target: the real controller's UHID device disappeared with BlueZ socket `EAGAIN` while Bluetooth still claimed connection. evsieve also retained a virtual gamepad after a reconnect permission error. A read-only gilrs diagnostic was observed blocked in kernel `uinput_request_submit` on the virtual device advertising unsupported force feedback.

Applied: `--block ff`, `persist=exit` with systemd `Restart=always`, and the opt-in BlueZ kernel HIDP transport workaround. Only Bluetooth and the controller forwarding service were restarted during this repair; Sway, the shell, SDDM and SSH stayed running.

Local real-kernel uinput regression passed: forwarded L1/R1/Cross press/release events, PS hook with no forwarded PS event, no force-feedback capability, and clean exit on source disconnect. This verifies the actual installed evsieve command behavior using a temporary generic controller. After the fixes, the physical DualSense reconnected and the read-only gilrs diagnostic received real L1 press/release events through the forwarded gamepad. The user then confirmed that controller input works in the shell. Sustained gaming, PS return from Steam and USB transport remain separate acceptance checks.

## PS / Steam focus conflict follow-up

Steam's controller UI log confirmed Guide presses despite successful virtual-pad PS filtering. Installed an additional narrowly scoped opt-in DualSense/Edge hidraw restriction, preventing Steam from reading the physical pad around evsieve. The target's udev verifier accepted the rule. The fixed home helper focused the live shell; a compositor screenshot showed the full shell rendering correctly, with Steam still running. No shell/Steam process was restarted for this change. After the physical controller reconnected, its `/dev/hidraw6` node was verified as root:root mode 0600 with no user ACL; the forwarded controller symlink was present. Physical PS behavior with Steam remains pending user confirmation.

## Steam Ale startup shared-memory repair

On the target, the separate Steam client completed its initial ~483 MB update, then its Chromium GPU process repeatedly failed `CommandBufferHelper::AllocateRingBuffer()` and crashed. Its isolated Podman `/dev/shm` was limited to about 63 MiB. The profile setup now requests a private 1 GiB shared-memory mount, with an explicit `--repair-shm` migration for existing profiles. Migration retains the previous container and a committed image, preserving the same host-backed Steam home.

Target migration and real graphical startup passed: new mount is 1 GiB with about 173 MiB used; the independent Steam Ale Big Picture sign-in screen rendered with blank account fields while host Steam continued running. Separate Steam webhelper process IDs were visible in Sway. `sh -n scripts/setup-steam-profile.sh` passed. No account authentication or game launch was performed, and neither the desktop session nor Steam Denis was restarted.

## Native-feature restoration and deferred PS

The user confirmed the restricted route returned home, but required gyro and other Sony features. InputPlumber 0.85 was evaluated using its existing ds5 source/target and a Guide-to-F13 profile. A virtual DualSense appeared, but the physical hidraw source did not attach, so that configuration was removed and its service disabled. The user explicitly deferred PS return. Both remappers are now stopped, global-home markers backed up, and the blanket hidraw restriction removed. Steam uses the native physical DualSense; the shell retains gilrs navigation while focused. BlueZ kernel HIDP transport was restored to the previously working setting. Physical gyro/adaptive/haptic/game testing is not claimed complete; no feature is now intentionally filtered by the project route.

Steam's reported PS freeze is not proven to be a background-activity policy failure. The dual input/focus conflict has been removed by disabling global interception. The default Steam PS behavior remains in Steam until a validated full-feature interception solution is available.

## Local Library, Settings and Steam recovery chapter

No SSH or target changes were performed for this chapter. Production build and copied native WebKit execution passed; the executable includes all three pages and scoped close actions. Vitest passed 10 tests; Rust passed 25; Playwright passed 7. Prettier and Rust formatting were checked. The staged session install/remove check includes the new close helper and Library example, and the mock close-helper check exercises user/PID-namespace scoping, container absence/stopped state and failures.

Browser scenarios exercise curated Library pagination/availability/launch identifiers; controller Wi-Fi password entry and modal tab containment; Bluetooth typed actions; and Steam Options focus, cancel and selected-profile force closing. Fixtures exist only in tests, not in the application catalog. The copied production test executes harmless real native launch/close programs and tests password transport over stdin using mock nmcli; it does not change radios or kill Steam.

Live Sway window-close recovery and foreground behavior, real profile closing, DualSense hardware, Wi-Fi association, Bluetooth pairing, boot/login and television output remain unverified in this local chapter. NetworkManager is required for Wi-Fi Settings and is not installed or enabled by the app. Existing rootless Steam isolation is reused. Global PS remains deferred in the full-feature native controller route. See root `PROGRESS.md` for feature-to-test mapping and next steps.
