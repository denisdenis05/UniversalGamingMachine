# Gaming Console roadmap

Current executable behavior and test evidence are in [PROGRESS.md](PROGRESS.md). Checked items describe implemented integration; unchecked items retain validation or additional feature work. Emulator/media research completed on 3 December 2026 is in [docs/emulation-research.md](docs/emulation-research.md); the choices are provisional until platform-specific testing passes.

## Existing work to verify

- [ ] Verify Steam exit returns to the shell on the real Sway session, including replacement windows, active games and background exits.
- [ ] Verify Options → Force close steam targets only the selected real profile.
- [ ] Validate real controller Wi-Fi/Bluetooth settings without replacing the target's working Ethernet setup.
- [ ] Investigate global PS while preserving native DualSense gyro/haptics and avoiding Steam Guide conflicts; currently deferred.

## Emulator and automatic Library phase

- [x] Research Linux emulator candidates, maintenance, integration constraints, identification tools and direct-disc possibilities.
- [ ] Evaluate pinned emulator versions on Arch/Sway/Intel Arc before selecting defaults. Record license, package/upstream origin, CLI, firmware, controller and title compatibility for each.
- [ ] Expand the representative detection corpus: rpcli adapter is implemented but only its source/schema and mocked output were verified; real isoinfo PS2 fixture passes. Compare Aaru and format-specific readers only where needed.
- [x] Add user-configured import folders, initial scans and existing filesystem-watch integration. Detect completed downloads/copies and reconcile missed events; do not download games.
- [x] Recognize console and media contents rather than guess from extension. Add high-confidence games automatically; provide controller-accessible identification/override for ambiguous content.
- [ ] Extend existing CUE/GDI/M3U and PS3-folder grouping to split images, cross-platform playlist validation and content-level deduplication; preserve region/revision distinctions.
- [ ] Show platform and actual execution engine, availability and actionable readiness errors. Preserve Steam Denis/Ale labels through existing runtime configuration rather than hardcoding names.
- [x] Launch the identified game directly in its configured emulator on Cross. Keep trusted native arguments, focus gating and Sway integration; no ordinary emulator UI navigation should be necessary after setup.
- [ ] Add backend availability/version checks, user-provided firmware readiness, controller presets, saves, per-game override and return-to-shell/error handling.
- [ ] Add identification regression fixtures and each platform's launch/readiness tests. Record actual hardware checks independently of mocked command success.

### Rollout order

| Wave           | Platforms to integrate and validate                                                                                                                                                                                                 |
| -------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| First          | PS1, PS2, PSP, GameCube, Wii; NES/Famicom/FDS, SNES/Super Famicom, GB/GBC/GBA, N64, Sega Master System/Game Gear/SG-1000, Mega Drive/Genesis, Sega CD and 32X                                                                       |
| Second         | PS3, original Xbox, DS/DSi, 3DS, Wii U, Saturn, Dreamcast, Naomi/Naomi 2 and Atomiswave                                                                                                                                             |
| Further retro  | PC Engine/TurboGrafx-16, SuperGrafx, PC Engine CD, Neo Geo AES/MVS, supported FBNeo/MAME arcade boards, 3DO, Atari 2600/Lynx, Virtual Boy, Neo Geo Pocket/Color and WonderSwan/Color                                                |
| Extended       | Nintendo 64DD, Satellaview, SuFami Turbo, ColecoVision, Intellivision, Pocket Challenge V2, My Vision, MSX/MSX2, ZX Spectrum, C64/VIC-20/Plus/4/PET/C128, Amiga/CD32, Atari ST/STE/TT/Falcon and DOS; further verified MAME systems |
| Experimental   | PS4/shadPS4, Xbox 360/Xenia, Vita/Vita3K, Switch/Eden; title-specific acceptance and replaceable backends                                                                                                                           |
| Watchlist only | PS5, Xbox One/Series and Switch 2: no production backend established in this research; no support promise                                                                                                                           |

Use the research matrix for preferred engines, alternatives and limitations. A platform enters Supported only after its own acceptance checks; installing one multi-system emulator does not complete all platforms.

## Optical discs — high priority

- [ ] Fast disc autorun: use UDisks2 media-change signals for immediate insertion handling rather than waiting for reconciliation; quickly identify known media with a validated disc signature cache, then auto-open the matching configured emulator when opt-in autorun is enabled. Launch once per insertion, invalidate the signature on media changes, keep unknown/ambiguous discs in a controller-accessible choice, and never execute autorun files from the disc. Recheck foreground activity so insertion does not interrupt an active game without the configured policy. Measure identification and launch latency with real CD/DVD/Blu-ray drives.

- [ ] Prototype PS1 CD and PS2 CD/DVD direct play early, alongside file import. This must not be postponed behind every experimental emulator.
- [ ] Prototype current RPCS3 Linux direct Blu-ray reading with a compatible drive, correct per-disc decryption material and firmware. Verify exact upstream drive requirements first.
- [ ] Evaluate RetroArch's existing physical-disc transport for selected Sega CD, Saturn, PS1 and 3DO cores, with actual core/build compatibility checks.
- [ ] Validate implemented UDisks2 optical enumeration/reconciliation and eject on hardware; raw-disc access and any mount workflow still need dedicated-session verification.
- [ ] Insert disc → identify → show available Library title → Cross → appropriate emulator. Preserve local saves; removing media must update availability without terminating unrelated applications.
- [ ] Provide controller-accessible Play from disc, Import to storage, Eject and disc-swap/cancel flows as supported. Distinguish direct reading from full-image import.
- [ ] Evaluate existing dumping tools, image verification and optional local import. Preserve CD audio/track information and expose progress, cancellation, space and read errors.
- [ ] Investigate specialized GameCube/Wii drive dumping from Dolphin's current documentation. Do not equate special-drive dumping with proven direct streaming or assume all PC drives work.
- [ ] Keep other proprietary/encrypted media explicitly unavailable for direct play until a documented, tested backend/drive route exists.
- [ ] Run physical-media tests: mixed-mode/audio tracks, long seeks, damaged disc, eject while reading, wrong/same-disc reinsertion, multi-disc swap, suspend and USB-drive removal. Document supported drive models.

No SSH, installation, firmware flashing, automatic downloads or deployment is authorized by this roadmap.

## Implemented emulator integration checkpoint

The native catalogue, emulator configuration, content detection, folder discovery, grouped media, controller platform overrides, native launching and UDisks2 optical/eject path are implemented. Read [setup and actual limits](docs/emulators.md). There are 51 configurable platform profiles/families; experimental and machine-specific presets require explicit configuration. They are not certified game compatibility. Physical-disc prototypes, per-backend validation, disc import/caching, broader format fixtures, metadata and additional setup workflows remain unchecked above.
