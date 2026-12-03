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
- [x] Validate every playlist disc, group consecutive split-WBFS parts and report identical verified file sets while preserving entries/revisions. Other split formats and automatic deduplication need further integration.
- [x] Show platform and actual execution engine, availability and actionable readiness errors. Preserve Steam Denis/Ale labels through existing runtime configuration rather than hardcoding names.
- [x] Launch the identified game directly in its configured emulator on Cross. Keep trusted native arguments, focus gating and Sway integration; no ordinary emulator UI navigation should be necessary after setup.
- [x] Add backend availability/opt-in version checks, configured firmware/core requirements, per-game engine overrides and return-to-shell/error handling.
- [ ] Validate backend-specific controller presets and saves on actual emulators; retain each emulator's existing configuration.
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
- [x] Integrate ddrescue/ddrescuelog and cdrdao/toc2cue for supported logical/raw imports, with staging, progress, cancellation, storage checks and audio byte-order conversion.
- [ ] Validate these import routes on real media/drives; add supported specialized dumping tools for other platforms.
- [ ] Investigate specialized GameCube/Wii drive dumping from Dolphin's current documentation. Do not equate special-drive dumping with proven direct streaming or assume all PC drives work.
- [ ] Keep other proprietary/encrypted media explicitly unavailable for direct play until a documented, tested backend/drive route exists.
- [ ] Run physical-media tests: mixed-mode/audio tracks, long seeks, damaged disc, eject while reading, wrong/same-disc reinsertion, multi-disc swap, suspend and USB-drive removal. Document supported drive models.

No SSH, installation, firmware flashing, automatic downloads or deployment is authorized by this roadmap.

## Implemented emulator integration checkpoint

The native catalogue, emulator configuration, content detection, folder discovery, grouped media, controller platform overrides, native launching and UDisks2 optical/eject path are implemented. Read [setup and actual limits](docs/emulators.md). There are 51 configurable platform profiles/families; experimental and machine-specific presets require explicit configuration. They are not certified game compatibility. Physical-disc prototypes, per-backend validation, physical disc importing, transparent caching, broader format fixtures and metadata remain hardware/additional feature work. Controller import jobs and stored-media verification now have local integration coverage.

## Installation reproducibility

- [x] Track project session files, machine profile, package list, generated runtime config and plan/stage/apply bootstrap; preserve existing runtime configuration and keep secrets out of Git.
- [ ] Run the bootstrap on a fresh installed Arch machine and validate first boot, accounts, both Steam environments, radio services, emulator firmware/controllers and optical drive permissions. Staging is not proof of those hardware outcomes.


## Persistent names, covers and media index

Research and selected approach: [library metadata and cache findings](docs/library-metadata-research.md).

- [x] Research serial-based PS2 names/covers, broader metadata providers and an embedded local database.
- [ ] Persist current detection results and source/dependency fingerprints in SQLite; load cached rows on startup and keep Library opening free of file probes and network calls.
- [ ] Replace frequent whole-root walks with changed-path updates and a bounded background reconciliation; exclude BIOS, saves, staging and application data.
- [ ] Resolve PS2 release names using PCSX2's serial index and cache serial-matched artwork; support durable manual overrides and unknown homebrew.
- [ ] Add optional authenticated wider-platform providers after obtaining this application's own credentials; hash once in the background where needed.
- [ ] Test restart reuse, incremental invalidation, offline operation, failed-match backoff, moves, multi-disc dependencies, corruption recovery and optical identity changes.
