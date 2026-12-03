# Emulator Library setup

The Library combines existing curated launchers with automatically discovered media. It can classify content, select a configured external emulator, launch it with literal arguments, and discover/eject physical optical discs through UDisks2. It does not contain emulator binaries, firmware or games. The built-in catalogue contains 51 platform profiles/families; a profile is a launch integration, not proof of game compatibility.

## Configure media folders

Without an emulators.toml file, the app looks in `~/Games`. Create that folder and copy completed media into it, or copy `config/emulators.toml` to `~/.config/gaming-console/emulators.toml` and change `roots` to your own absolute directories. The installed template is `/usr/local/share/gaming-console/emulators.example.toml`. Existing curated `library.toml` entries continue to work separately.

```toml
roots = ["/home/denis/Games", "/mnt/games"]
detector = "rpcli"
iso_inspector = "isoinfo"
detector_timeout_seconds = 8
optical_discs = true
```

Paths do not expand `~` or environment variables. The shell watches existing roots through notify/inotify, waits for file stability, and reconciles every ten seconds, including missing/recreated folders and optical media. A stable size/time is a heuristic, not proof a paused download is complete. Prefer copying to a temporary extension and renaming after completion. Depth is limited to twelve directories and scans to 2000 candidate media items; narrow roots rather than pointing at the entire home or filesystem. Detection happens in a background thread, with bounded probes and per-scan work. Configuration changes apply without recompiling. Refresh requests fresh probes.

Install **rom-properties' `rpcli`** for the broadest recognition. It is an external GPL project; the app reads its JSON result and does not bundle its source. Use a reviewed Arch/AUR package or its upstream build instructions and verify `rpcli -j /absolute/path/to/media`. The upstream CLI and JSON serializer were inspected; its binary could not be built/tested on this host after failed source downloads. Some formats are outside its coverage. [Upstream](https://github.com/GerbilSoft/rom-properties)

The `isoinfo` fallback uses filesystem listings and boot configuration, with actual target-file checks, for PS1, PS2, PSP and PS3 ISO layouts. It is supplied by the cdrtools/cdrkit family; this host has `/usr/bin/isoinfo`. Install the appropriate Arch package after checking current package ownership/availability. A generated synthetic PS2 ISO with a misleading Xbox filename is tested against real genisoimage/isoinfo. This establishes recognition logic, not PS2 gameplay. Raw mixed-mode CDs and compressed formats may need rpcli; an extension alone never assigns a platform.

## Select an emulator

Known platforms have default external program/argument presets. Inspect the complete IDs, names, experimental flags and arguments with:

```sh
gaming-console --list-emulators
gaming-console --scan-library
```

Both diagnostics run without a graphical session. The scan reports paths, classification evidence, availability and setup errors; keep its output local if your collection paths are private. It does not launch a game or alter optical media. `--scan-library` inspects configured optical devices unless `optical_discs = false`.

Override any preset in trusted runtime configuration:

```toml
[environment]
DRI_PRIME = "pci-0000_03_00_0!"

[engines.ps2]
enabled = true
program = "pcsx2-qt"
arguments = ["-fullscreen", "-batch", "--", "{content}"]
disc_arguments = ["-fullscreen", "-batch", "-disc", "{device}"]
requires = ["/home/denis/.local/share/PCSX2/bios/your-bios.bin"]
```

Use the actual Intel Arc PCI address on your machine, or omit the environment setting. Per-engine `[engines.ps2.environment]` values override shared ones. Forwarding `DRI_PRIME` is tested using a harmless launcher; this does not prove which GPU a real game uses. `requires` can list BIOS files, cores, keys or other prerequisites you want checked; it does not install or inspect them. With no requirements listed, firmware is left to the emulator's own configured setup and errors.

`{content}` and `{device}` must occupy complete arguments. The backend substitutes only those tokens; spaces, quotes, dollar signs and shell-like text inside paths remain literal. To use an AppImage, wrapper, Wine/Proton prefix, installed-title ID, custom config or special machine preset, set the program and complete argument array here. No command text is accepted from a game or the frontend. A custom engine configuration replaces the entire platform preset, so include its program, arguments and any disc arguments you need.

PS4, Xbox 360, Vita and Switch presets are experimental and disabled by default; machine/set-specific arcade, DOS, Amiga, Atari ST and Commodore profiles also require deliberate configuration. The app does not pretend a generic PKG, ZIP, ROM set or installer is directly bootable. These profiles support integrating your prepared backend/launcher, not automatic installation, decryption or per-title configuration. Newer emulator CLIs/package names may differ: verify your installed release and override the preset. The emulator compatibility list remains authoritative.

The catalogue covers PS1/2/3/4, PSP/Vita, Xbox/360, Nintendo console and handheld generations, Sega, arcade, Neo Geo, PC Engine, Atari and other retro/computer families. It deliberately omits unsupported modern watchlist systems. See the [research matrix](emulation-research.md) for selections and constraints.

## Controller use and identification

D-pad/stick navigates; Cross plays an available item. Unknown media opens a platform chooser with six platforms per page. Options opens media details, platform reassignment or automatic-detection reset. Back is selected initially; Circle closes, and L1/R1 cannot switch tabs behind the dialog. For physical discs Options offers Eject instead of a persistent manual platform override.

Library tiles show platform, emulator and optical/experimental status. Missing programs, RetroArch cores and configured requirements are visible errors. Unknown, unsupported, corrupt or encrypted content stays unassigned rather than being guessed from its filename. Selecting a platform manually is an explicit user assertion; it cannot repair a corrupt image or unsafe manifest.

Overrides live in `$XDG_DATA_HOME/gaming-console/media-overrides.json`, normally `~/.local/share/gaming-console/media-overrides.json`. They are saved atomically with restricted file permissions and tied to the media/dependency size and modification time. Changed files need fresh detection/confirmation. Moving a file changes its Library identity; explicit content verification can report identical verified copies; title-database matching and automatic deduplication are not implemented.

CUE data/audio tracks, GDI tracks and M3U discs appear as a grouped entry, with referenced child files hidden. All references must stay within the approved import root. Absolute, parent-traversal, device, nested-playlist and missing-file references fail. CUE uses its first data track for classification; M3U validates every disc and requires a common known platform. Launch uses the original CUE/GDI/M3U so the emulator retains track/disc semantics. Your backend must support that container; CHD/RVZ/CSO support and automatic identification vary by detector/backend. Archives are not automatically extracted. A recognized PS3 disc folder is grouped and passed as a directory; prepared PS4/Vita/digital package installation remains external.

Before launch, the backend re-reads configuration, verifies the media root, references and fingerprint, and checks program/core/requirements. Duplicate starts and background-window requests are blocked. Sway opens emulators on `4:emulators`; the existing window-event recovery returns to the shell after its last window closes without relying on launcher process lifetime. No Sway IPC is required in development. Physical controller/real Sway behavior is still unverified in this chapter.

## Direct optical-disc play

Install/configure the existing UDisks2 service through your normal Arch setup. The app uses its D-Bus objects to enumerate present optical media and request eject; it does not manage the service, mount media as root, or install permission rules. Raw reads additionally require active-user access to the actual optical device. Do not solve this by running the shell as root or granting broad access to all disks.

Insert a readable disc, wait for enumeration/recognition, then press Cross. The backend re-enumerates the drive and re-probes the disc before launch, checking drive/media generation and classification. Removal updates availability on reconciliation; it does not terminate games. Eject is an explicit controller action and can fail if service permissions or the drive prevent it. The shell does not coordinate an in-game swap protocol or force an emulator to release a busy drive.

The default PS1 file preset uses RetroArch/Beetle, while its physical-disc preset uses a separately installed `duckstation-qt` with batch/fullscreen and the device boot path. Override `disc_program` and `disc_arguments` if your executable has another name/path. This does not bundle DuckStation. PCSX2 has a built-in `-disc {device}` preset. The example configuration also enables an RPCS3 device path, requiring a compatible Blu-ray drive, firmware and correct disc decryption setup in RPCS3. Other platforms require a verified `disc_arguments` profile. For an independently installed DuckStation, its CLI accepts a boot filename with batch/fullscreen options; a physical-drive profile must be verified with your installed build and drive. [DuckStation CLI source](https://github.com/stenzek/duckstation/blob/master/src/duckstation-qt/qthost.cpp)

The emulator reads the physical medium directly; the shell does not first copy it. UDisks2 enumeration and typed eject are tested with fixture objects, not a physical drive. **No actual CD/DVD/Blu-ray streaming, PS3 decryption or eject has been verified here.** GameCube/Wii special-drive dumping is not a general direct-streaming implementation. Controller disc import and stored-media verification are described below; transparent caching, game databases and automatic firmware setup remain roadmap work. See the [optical research](emulation-research.md#playing-directly-from-optical-discs).

## Per-game engines and readiness reports

Run `gaming-console --check-emulators` for JSON availability, explicitly configured firmware requirements and optional version results. A missing version result means it was not probed. Add `version_arguments = ["--version"]` only when your installed backend documents that command as noninteractive; each probe is limited to three seconds. This report does not certify game, firmware or controller compatibility.

Use a discovered identifier from `--scan-library` to replace an engine for one game:

```toml
[games.media-REPLACE_WITH_THE_FULL_64_HEX_DIGEST]
program = "/home/denis/bin/my-prepared-emulator"
arguments = ["{content}"]
requires = ["/home/denis/firmware/required-file.bin"]
```

The complete identifier is the TOML key; the placeholder above must be replaced. Per-game settings replace the platform engine and inherit the shared environment, with game environment values taking precedence. Existing emulator profiles own saves and controller bindings; configure them in that emulator or use an explicit per-game wrapper/config argument. Orbit does not overwrite emulator saves or controller configuration.

M3U detection now checks every member, requires an identified common platform and rejects mixed-platform sets. This validation runs again before launch. A manual platform assignment cannot bypass conflicting or unidentified playlist members. Split WBFS groups consecutive `.wbf1` through `.wbf9` files with the `.wbfs` entry and rejects intermediate gaps; launching still relies on the selected backend's split-WBFS support. Other arbitrary split formats are not silently concatenated.

## Stored-media verification and disc imports

On an identified file entry, Options → Verify media / find identical copies reads the complete file set in a background job. The result is a domain-separated SHA-256 set digest, not a Redump/No-Intro checksum or proof a game is valid. Identical verified copies are reported without deleting/hiding entries; changed or removed files invalidate their records. Different revisions stay separate. CUE/playlist descriptor bytes are included, so equivalent tracks with different descriptor text are not deduplicated. PS3 directories and optical devices must not be presented as complete verified file sets. Records are saved atomically to XDG data in `gaming-console/media-checksums.json`.

For disc importing, create an existing destination inside a configured root and set:

```toml
import_directory = "/home/denis/Games/Imported"
```

Options → Import disc to storage starts a background operation. Open View progress to inspect it or Cancel operation to stop it. Closing the dialog leaves the operation running. Only one verification/import runs at a time; the same disc cannot be launched/ejected while importing. Normal failures and cancellation remove the partial import. Abrupt process termination or power loss can leave hidden `.gaming-import-*` directories for manual inspection/removal; automatic resume and transparent streaming caches are not implemented.

The native adapter uses external GNU ddrescue/ddrescuelog for PS2 data DVDs and PS2 data CDs reporting no audio tracks; the completion map and exact image size must pass before publishing an ISO. Supported identified PS1, Sega CD, Saturn, PC Engine CD and 3DO CDs use cdrdao raw reads followed by toc2cue `-s -C` conversion, preserving data/audio track layout and correcting audio sample byte order. This does not promise copy-protection subchannel preservation. PCSX2 does not support CUE/TOC, so PS2 mixed-mode CDs are rejected by this import route. [PCSX2 disc documentation](https://pcsx2.net/docs/setup/discs/), [cdrdao](https://github.com/cdrdao/cdrdao), [GNU ddrescue manual](https://www.gnu.org/software/ddrescue/manual/ddrescue_manual.html).

Install these existing tools from reviewed Arch packages (`ddrescue`, `cdrdao`; `toc2cue` ships with cdrdao). Import checks storage space (including CD conversion overhead), imposes reader inactivity/overall time limits, validates the resulting platform, and rechecks the drive/media generation. The final directory appears atomically to the Library after successful validation. It does not decrypt PS3/proprietary media or flash drives; use those platforms' documented dumping tools externally. Real CD/DVD/Blu-ray reads and supported drive models remain hardware acceptance work.

Settings → Emulators → Check backends provides controller-accessible paginated readiness information. Platform presets remain replaceable; installing backends and supplying firmware are separate setup actions. The new fast disc-insertion autorun request is tracked in ROADMAP.md and is not enabled by these import jobs.
