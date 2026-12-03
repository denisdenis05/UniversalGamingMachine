# Receiving games and sleeping

In Library, press Circle to leave game focus, then Options. An empty Library also opens this menu directly. Receive games opens the LocalSend controls; choose Start receiving and send from LocalSend on another device on the same network to **Gaming Console**. Files save to `~/Games/Incoming`, which must be inside an approved emulator scan root. Normal media scanning detects supported files after they arrive. Archives are not extracted automatically.

Back leaves receiving running. Reopen this menu and choose Stop receiving when finished. While enabled, LocalSend automatically accepts incoming files from nearby devices. The app does not execute received programs. LocalSend owns its TLS, discovery, transfer handling and path sanitization; no new transfer protocol or listener was written. UDP/TCP 53317 must be reachable on the trusted LAN. Firewall and router client isolation may prevent discovery.

If receiving starts before Ethernet has an address, LocalSend may keep an empty interface list and miss discovery after the link returns. Stop receiving and start it again once connected. A listening TCP port alone does not establish discovery health: inspect the receiver journal for its network state and check UDP 53317 too. Automatic recovery from this condition is not implemented.

The receiver stores preferences and its TLS identity under `$XDG_DATA_HOME/gaming-console/localsend/org.localsend.localsend_app/` (normally `~/.local/share/`). It also isolates the LocalSend configuration directory under `gaming-console/localsend` and does not change the ordinary LocalSend profile. Its systemd user unit starts only on demand and stops with shell service stops/restarts. Preferences preserve the generated TLS identity and select the Games destination and upstream Quick Save mode. The normal LocalSend app remains installed and can also be opened from a terminal with `localsend`.

Stop machine is available in both Steam Options menus, Library background Options, and directly in Settings. It requests **suspend to RAM** from systemd-logind with no privilege escalation or password prompt. Open applications remain running across sleep. If logind denies suspend or an inhibitor blocks it, the shell displays the error. This does not power off or hibernate the PC.

Restart system appears immediately after Stop machine in both Steam menus and Library background Options, and beside it in Settings. It requests a real system reboot through systemd-logind (`CanReboot`, then `Reboot(false)`), so save work first. It requires the focused native console and existing active-user authorization; denial and inhibitors produce an error instead of prompting for credentials or escalating privileges. The tracked technetium policy includes narrowly scoped reboot actions for the active local denis account; the target deployment verified active-user `CanReboot=yes`.

Bluetooth wake requires support from the Bluetooth controller, its USB/PCI parent, firmware/UEFI, kernel and paired controller. Enable wake only for the actual adapter and relevant parents, preserving the native Sony HID route. It cannot be promised from installing a menu entry or toggling sysfs. Verify physical DualSense wake after setup; keep the PC power button as recovery. This project does not intercept the PS button during gameplay.

# Installing the official applications

`config/console-apps.json` pins official PCSX2, RPCS3 and LocalSend Linux artifacts and the SHA-256 digests published by their GitHub release metadata. The installer defaults to printing that manifest. On the intended Arch PC:

```sh
python3 scripts/install-console-apps.py
sudo python3 scripts/install-console-apps.py --apply
```

The explicit apply downloads and verifies all three artifacts before installing versioned files under `/opt/gaming-console-apps` and stable commands under `/usr/local/bin`. AppImages are extracted using their own runtime, avoiding a FUSE mount requirement. Existing versions remain available. Native library dependencies are still required; install the normal Arch GTK/Qt/Vulkan runtime. Re-run the installer when restoring a fresh installation; the ordinary shell installer does not silently download these applications.

PCSX2 needs a BIOS dump supplied by the user. RPCS3 needs Sony's official firmware installed using RPCS3. Neither an installed executable nor a successful renderer check proves compatibility with a particular game. Do not fetch PS2 BIOS files from unofficial download sites.

Research: [LocalSend source and license](https://github.com/localsend/localsend), [LocalSend persistence](https://github.com/localsend/localsend/blob/v1.19.0/app/lib/provider/persistence_provider.dart), [PCSX2 Linux setup](https://pcsx2.net/docs/setup/running/), [RPCS3](https://github.com/RPCS3/rpcs3), [Sony PS3 firmware](https://www.playstation.com/en-us/support/hardware/ps3/system-software/), [logind suspend API](https://www.freedesktop.org/software/systemd/man/latest/org.freedesktop.login1.html), [Linux wakeup handling](https://docs.kernel.org/power/suspend-and-interrupts.html). LocalSend is Apache-2.0; PCSX2 GPL-3.0; RPCS3 GPL-2.0. Bundled upstream notices remain in the installed application directories.

## PlayStation configuration on technetium

The checked-in profile targets Denis's Intel Arc B580. Install `python-yaml python-tomlkit` for the setup helper and `libayatana-appindicator libayatana-indicator ayatana-ido` for the official LocalSend Linux bundle. These package names are included in the machine profile.

As denis, run `python3 scripts/configure-playstation.py --apply`. The helper retains a first-run backup before setting the pinned PCSX2 Vulkan/Arc profile, fullscreen and SDL controller bindings, RPCS3 Vulkan/Arc, shared multiplayer controller setup, and native Library launch requirements. It preserves unrelated emulator roots/profiles. `--bios /absolute/path/to/your/dump.bin` selects an existing BIOS file; otherwise the default is `~/Games/BIOS/PS2/BIOS.bin`. Missing BIOS is reported by the Library rather than pretending PS2 is playable.

PS3 firmware 4.93 was downloaded from the link on Sony's official HTTPS support page. Sony's download endpoint itself uses HTTP; the downloaded file matched the MD5 embedded in that HTTPS page's URL (`a2b60b6ac1d2e49e230144345616927c`). RPCS3's installer reported successful installation. Its headless process then crashed during teardown; a subsequent normal RPCS3 launch loaded firmware 4.93 and the configured DualSense profile. This is recorded as an upstream installer-exit issue, not a successful game test. The installed firmware is not checked into this repository.

[technetium setup files](../config/technetium/README.md) record the local suspend policy, Bluetooth wake configuration and user-manager memory-lock allowance. They are machine-specific and are not installed silently on arbitrary PCs.

The user subsequently supplied their archived PS2 dump. Selected the SCPH-70004 PAL v2.00 image and matching companion files, saving the primary image as `~/Games/BIOS/PS2/BIOS.bin`. PCSX2 recognized it as Europe v02.00, dated 14 June 2004. Both PS2 and PS3 now pass executable/required-file readiness. An isolated BIOS smoke attempt reached BIOS loading but could not initialize its render device on the verification display; it does not establish gameplay or television GPU rendering. The real profile retains Vulkan/Arc; the BIOS binary is not in this repository.
