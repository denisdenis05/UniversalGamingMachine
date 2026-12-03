# Game names, artwork and a persistent library index

Research date: 3 December 2026. This is a proposed implementation, not a shipped metadata scraper or database. It extends the existing detector and library rather than replacing them with a second launcher.

## Identify content, then resolve presentation

A filename such as `iso1.iso` is not a game identity. Reuse rom-properties/rpcli to read supported media metadata; retain the existing bounded isoinfo PS1/PS2 fallback. Keep platform, disc serial/title ID, region, revision and any embedded title distinct from the user-visible filename. Normalize PlayStation boot identifiers: `SLUS_214.33;1` becomes `SLUS-21433`. Keep the original value as evidence. Serial matching identifies a release family; it does not verify the entire dump or uniquely distinguish every revision, patch or homebrew.

For PS2, look up the normalized serial in PCSX2's existing GameIndex.yaml rather than constructing a new game database. The tested AppImage already ships `/opt/gaming-console-apps/pcsx2/2.6.3/usr/bin/resources/GameIndex.yaml`, so the initial implementation can read that local upstream resource without downloading another database. A concrete lookup against upstream v2.8.2 returned `SLUS-21433` → `FIFA Soccer 07` (NTSC-U), while `SLES-54240` → `FIFA 07` (PAL-E). Thus a matching `iso1.iso` can display the appropriate regional name without renaming the file. The machine's current SMK64 homebrew uses `SLUS-99999`, absent from GameIndex; leave it unmatched or allow a manual title instead of assigning an unrelated commercial game. Do not equate any claimed title ID with a verified release.

Sources: [rom-properties PlayStation parser](https://github.com/GerbilSoft/rom-properties/blob/master/src/libromdata/Console/PlayStationDisc.cpp), [rpcli JSON/export implementation](https://github.com/GerbilSoft/rom-properties/blob/master/src/rpcli/rpcli.cpp), [PCSX2 v2.8.2 GameIndex](https://github.com/PCSX2/pcsx2/blob/v2.8.2/bin/resources/GameIndex.yaml). rom-properties is GPL-2.0-or-later; PCSX2 uses GPL-3.0. Evaluate data licensing/attribution before redistributing an extracted index; initially read an installed upstream resource or fetch a versioned resource with its notices. A subprocess boundary does not by itself settle every redistribution obligation.

## Artwork and broader platforms

First reuse any existing covers from PCSX2's configured cover directory (the target has `~/.config/PCSX2/covers`) rather than downloading a duplicate; validate image paths and account for its filename/serial/localized-title naming rules using [PCSX2's implementation](https://github.com/PCSX2/pcsx2/blob/v2.6.3/pcsx2/GameList.cpp). Recommended first PS2 provider when no local cover exists: xlenore/ps2-covers, using its documented serial URL `https://raw.githubusercontent.com/xlenore/ps2-covers/main/covers/default/SLUS-21433.jpg`. It integrates with PCSX2's own cover downloader and avoids ambiguous title searching. A HEAD request for that FIFA Soccer 07 URL returned HTTP 200 and image/jpeg during research; no cover was added to the application. A missing image is a normal result. Record the provider, release identifier, region and fetched URL, and retain a manual/local-image override. Cover copyrights remain with their owners; do not infer a blanket artwork redistribution license from a public repository or bundle the collection.

For wider coverage, ScreenScraper supports system-scoped CRC/MD5/SHA1/size identification and regional metadata/media. It requires application credentials and may need a user account depending on access/quota. Implement against the official API only after obtaining this application's own credentials and respecting its limits; never copy another scraper's developer secret. Compute requested hashes once in a background job, preferably during import, not whenever a tile is opened. Multi-gigabyte ISO hashing is a full read and is inappropriate for fast disc insertion. Compressed/container hashes may differ from the database's canonical dump; a missed match must remain unresolved.

SteamGridDB is useful for manually confirmed title-based grids/icons, but its API requires a key and title searching is not ISO identification. Libretro's database/thumbnails are useful for platforms with canonical database names and checksums; filenames alone are insufficient. Prefer native embedded titles/icons for PS3/PSP/Nintendo media where the maintained detector exposes them. Distinguish cover art from the engine/platform icon: FIFA's cover identifies the game, while a separate PS2/PCSX2 indicator communicates its execution engine.

Sources: [PS2 cover collection and downloader URL](https://github.com/xlenore/ps2-covers#pcsx2-setup), [ScreenScraper API](https://www.screenscraper.fr/webapi2.php?alpha=0&numpage=0), [SteamGridDB API v2](https://www.steamgriddb.com/api/v2), [Libretro playlists and thumbnails](https://docs.libretro.com/guides/roms-playlists-thumbnails/). None of these requires running a ROM-management server. ScreenScraper/SteamGridDB are optional hosted services with their own terms, not dependencies with an open-source code license.

## Persistent storage recommendation

Use SQLite through rusqlite in the Rust backend. It is embedded, transactional and requires no new service. Store the database at `$XDG_DATA_HOME/gaming-console/library.sqlite3` (normally `~/.local/share/gaming-console/library.sqlite3`). Store downloaded images as bounded, decoded raster files under `$XDG_CACHE_HOME/gaming-console/artwork/`; losing that cache must not lose manual titles or game records. User-selected custom artwork should be copied to durable application data. Keep API credentials in an appropriate secret store or private configuration, never the database export or URLs in logs.

Start with a small schema:

| Record | Data and role |
| --- | --- |
| media | Stable local ID; source path as lossless bytes; platform/serial; size, nanosecond mtime and ctime; detector/config version; availability and last-seen generation |
| dependencies | Fingerprints of every CUE track, playlist member or supported extracted-game metadata file; changing any member invalidates that media's detection |
| metadata | Media ID, provider/release ID, resolved title, region, revision, match confidence, provenance, fetch status/time and retry-after |
| artwork | Media/release ID, kind, local cache key, original provider URL, ETag/Last-Modified where supported and fetch status |
| overrides | Durable user title/platform/artwork choices, separately preserved from automatic results |

Use a schema version with explicit migrations and atomic transactions. Persist failed/unknown identification too, with detector-version invalidation and bounded retries, so unknown media is not repeatedly probed. Store source locations separately from release metadata to support duplicate dumps, moved files and multi-disc sets without conflating saves or availability. A path hash is a location key, not a permanent content identity. On rename, use filesystem move evidence or a cached content digest; if uncertain, keep separate records rather than silently merging editions. Do not deduplicate on size or serial alone.

Sources: [SQLite application files](https://www.sqlite.org/appfileformat.html), [SQLite appropriate uses](https://www.sqlite.org/whentouse.html), [rusqlite](https://github.com/rusqlite/rusqlite). SQLite is public domain; rusqlite is MIT. Keep the database local. A single worker can use normal rollback journaling initially; use [WAL](https://sqlite.org/wal.html) only if concurrent readers/writers justify it, with a patched SQLite release, a busy timeout and supported backup handling. Do not copy only the main file during an active WAL transaction or put WAL on a network filesystem.

## Avoid rescanning when Library opens

The current application already serves a shared in-memory snapshot to the frontend. Its scanner caches successful detections only for the process lifetime, enumerates configured roots periodically, and retries some failures. Restart loses that cache. Add database persistence beneath the existing scanner; do not trigger probes or network fetches from React mount/render events.

On startup, publish cached rows immediately and validate sources asynchronously. Reuse the existing notify watcher to enqueue changed paths and dependency owners after files settle. Import completion and receiver writes enqueue one incremental scan. Check cheap filesystem fingerprints before opening media; unchanged media reuses cached detector results and metadata. Opening Library reads the cached snapshot/DB and local images, with no ISO hash or provider request. Revalidate the chosen source immediately before launch to preserve current safety checks.

Keep a low-frequency reconciliation scan for missed watcher events, removable mounts and overflow, with debouncing, a single worker, bounded concurrency and cancellation. Avoid recursively traversing all roots every ten seconds during gameplay; pause heavy hashing/scraping while an emulator is foreground. Exclude BIOS/firmware, saves, caches, transfer staging and the application's own database/artwork from media roots. Current target validation found BIOS.bin incorrectly listed as unknown media because the entire Games directory is a root; fix that before rollout. Optical media requires a fresh insertion identity and separate volatile availability: the same `/dev/sr0` path does not mean the same disc. Persist its resolved metadata once identified but do not assume cached metadata validates a newly inserted disc.

## Acceptance checks for implementation

- A misleading filename with a recognized PS2 serial resolves to the correct regional title and cover; ambiguous/homebrew content stays unresolved.
- Reopening Library and restarting the app reuse persistent detections with zero media-probe/hash/provider calls for unchanged files.
- Changed ISO content, changed CUE tracks, replaced discs and detector-version updates invalidate the affected records; unchanged peers remain cached.
- Interrupted transfers are not scraped early; watcher bursts/overflow and startup reconciliation converge without duplicate jobs.
- Offline mode renders cached metadata/artwork; missing images and provider failures retry with backoff; manual overrides survive refresh/migration.
- Removal, rename, duplicate editions, multi-disc sets and temporarily unavailable roots retain correct identities and availability.
- Damaged database recovery preserves an untouched backup; image validation rejects oversized/invalid downloads; database paths never expand frontend command authority.

No scraper, API account, SQLite migration or cover download was implemented during this research task. Next implementation should first add persistent detector caching and its restart/invalidation tests, then PS2 serial/name/artwork resolution, followed by optional broader providers.
