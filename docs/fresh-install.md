# Rebuilding the Gaming Console setup

The repository now has a declarative machine profile in [config/machine.toml](../config/machine.toml), a plan/apply bootstrap, the dedicated Sway/session files, systemd user services and runtime configuration templates. This recreates the **project-controlled setup on an already installed Arch Linux system**. It is not a disk partitioner, Arch installer, private backup of the current PC or a guarantee of working emulator firmware/games. No remote PC configuration was fetched during this work.

## Review and stage first

Install Python 3.11+ to run the bootstrap. Build the production executable using the README, or pass a compatible prebuilt executable with `--binary /absolute/path/gaming-console`. Keep the repository checkout available during setup.

```sh
python3 scripts/bootstrap-arch.py
python3 scripts/bootstrap-arch.py --stage /tmp/gaming-console-install
python3 scripts/check-bootstrap.py
```

With no mode argument, the script only prints the plan and generated runtime files. Stage mode copies the binary/session files and generated user configuration into a separate directory; it does not install packages, create users/containers, enable services, touch radios or change this PC's configuration. The generated native config is checked by the staged executable in the test suite. Existing runtime files are preserved on rerun.

Edit `config/machine.toml` or copy it to a private local profile and pass `--profile /absolute/path/machine.toml`. It records:

- The regular account and home (`denis`, `/home/denis`).
- Steam Denis / Steam Ale names and separate host/container launchers.
- Optional Intel Arc GPU selector; empty means no explicit selection. Set the actual `pci-DDDD_BB_SS_F!` address after checking your hardware.
- Reviewed Arch package names for Sway, Tauri runtime, sound, Bluetooth, desktop portals, SDDM, Steam, rootless Podman/Distrobox, Intel 64/32-bit Mesa/Vulkan, optical tools and a set of repository emulators/cores.
- Creation of `Games/Imported` and seeding of missing config.toml, emulators.toml and library.toml.
- Whether to enable Bluetooth, prepare the independent Steam 2 container, enable SDDM and opt into autologin.

Global PS remapping and Sony hidraw restrictions remain disabled. Wi-Fi/network service ownership, SSH and personal desktop dotfiles remain external to this bootstrap. Install/configure NetworkManager deliberately if using the Wi-Fi page; do not replace an existing Ethernet backend blindly.

## Apply on the intended installed system

```sh
sudo python3 scripts/bootstrap-arch.py --profile /absolute/path/machine.toml --apply
```

This explicit command changes the system: it enables Arch multilib when requested (retaining a pacman.conf backup), performs a normal full-system pacman upgrade/package installation with pacman prompts, creates the user if missing, reserves non-overlapping subordinate ID ranges, installs the shell/session, seeds missing per-user files and optionally downloads/prepares Steam 2. Run it from a normal installation/recovery session, not while updating a live gaming session. Existing user home/UID mismatches fail instead of altering that account. The profile does not store passwords; a newly created account has no usable password until you set one separately.

The bootstrap enables only requested services for subsequent boots; it never starts/restarts them or reboots. Autologin defaults off. To opt in, set **both** `enable_display_manager = true` and `autologin = true`; the existing explicit SDDM setup writes the project drop-in. A conflicting existing display-manager enablement causes systemctl to fail; no `--force` replacement is used. Recovery and removal are described in [session.md](session.md).

Steam 2 preparation is idempotent and uses the existing setup helper; existing homes/logins are preserved. Run it as the gaming user from a normal user session if the target's rootless runtime/session prerequisites prevent container initialization during bootstrap. No Steam account credentials are imported. Packages are current Arch repository versions rather than a frozen OS snapshot; unavailable/renamed packages fail visibly and require a reviewed profile update.

## What still needs explicit setup

- Root filesystem, bootloader, firmware/microcode, network connectivity and login/display hardware from the ordinary Arch installation.
- Steam account sign-ins, Wi-Fi secrets, Bluetooth controller pairing and any SSH credentials.
- BIOS, firmware, keys and owned game media, with paths/requirements configured per emulator.
- External/AUR/upstream backends absent from the package profile, including rpcli, PCSX2, RPCS3, DuckStation and experimental platforms as applicable. Never treat 51 preset entries as 51 installed, tested backends. The bootstrap does not execute unreviewed AUR build scripts as root.
- Emulator-specific controller bindings, save paths and prepared configurations. Supply existing configuration/wrappers through trusted runtime engine settings; the shell does not overwrite emulator saves/configuration.
- Optical drive permissions/compatibility, real-game GPU selection and physical controller/boot acceptance.

Configuration and application assets are reproducible from Git. The actual current PC's private state has not been backed up or certified reproducible. Staging tests exercise generated files and preservation behavior; actual package/service/container application and a fresh boot remain unverified on hardware.

## Optional Wi-Fi alongside existing Ethernet

The target update uses NetworkManager only for Wi-Fi and retains systemd-networkd for Ethernet. On an equivalent machine with systemd-resolved, install `networkmanager`, copy [config/networkmanager-wifi-only.conf](../config/networkmanager-wifi-only.conf) to `/etc/NetworkManager/conf.d/20-gaming-console-wifi-only.conf`, then enable NetworkManager deliberately. This is separate from bootstrap application because network ownership must match the installed system. Verify that Ethernet remains unmanaged by NetworkManager before relying on remote access. The configuration stores no network credentials.
