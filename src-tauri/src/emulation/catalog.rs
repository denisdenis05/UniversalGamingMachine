use serde::Serialize;

#[derive(Clone, Serialize)]
pub struct Platform {
    pub id: &'static str,
    pub label: &'static str,
    pub experimental: bool,
    pub program: &'static str,
    pub arguments: &'static [&'static str],
    pub aliases: &'static [&'static str],
}

macro_rules! platform {
    ($identifier:literal, $label:literal, $experimental:literal, $program:literal, [$($argument:literal),*], [$($alias:literal),*]) => {
        Platform { id: $identifier, label: $label, experimental: $experimental, program: $program, arguments: &[$($argument),*], aliases: &[$($alias),*] }
    };
}

pub const CONTENT_PLACEHOLDER: &str = "{content}";
pub const DEVICE_PLACEHOLDER: &str = "{device}";
pub const PLATFORMS: &[Platform] = &[
    platform!(
        "ps1",
        "PlayStation",
        false,
        "retroarch",
        [
            "--fullscreen",
            "-L",
            "/usr/lib/libretro/mednafen_psx_hw_libretro.so",
            "{content}"
        ],
        ["sony playstation", "playstation", "sony psone"]
    ),
    platform!(
        "ps2",
        "PlayStation 2",
        false,
        "pcsx2-qt",
        ["-fullscreen", "-batch", "--", "{content}"],
        ["sony playstation 2", "playstation 2"]
    ),
    platform!(
        "ps3",
        "PlayStation 3",
        false,
        "rpcs3",
        ["--no-gui", "{content}"],
        ["sony playstation 3", "playstation 3"]
    ),
    platform!(
        "ps4",
        "PlayStation 4",
        true,
        "shadps4",
        ["{content}"],
        ["sony playstation 4", "playstation 4"]
    ),
    platform!(
        "psp",
        "PlayStation Portable",
        false,
        "PPSSPPSDL",
        ["--fullscreen", "{content}"],
        [
            "sony playstation portable",
            "playstation portable",
            "sony psp"
        ]
    ),
    platform!(
        "vita",
        "PlayStation Vita",
        true,
        "Vita3K",
        ["{content}"],
        ["sony playstation vita", "playstation vita"]
    ),
    platform!(
        "xbox",
        "Xbox",
        false,
        "xemu",
        ["-full-screen", "-dvd_path", "{content}"],
        ["microsoft xbox", "xbox"]
    ),
    platform!(
        "xbox360",
        "Xbox 360",
        true,
        "xenia_canary",
        ["{content}"],
        ["microsoft xbox 360", "xbox 360"]
    ),
    platform!(
        "nes",
        "NES / Famicom",
        false,
        "ares",
        ["--fullscreen", "{content}"],
        [
            "nintendo entertainment system",
            "nintendo famicom",
            "famicom"
        ]
    ),
    platform!(
        "fds",
        "Famicom Disk System",
        false,
        "ares",
        ["--fullscreen", "{content}"],
        ["nintendo famicom disk system", "famicom disk system"]
    ),
    platform!(
        "snes",
        "Super Nintendo",
        false,
        "ares",
        ["--fullscreen", "{content}"],
        [
            "super nintendo entertainment system",
            "nintendo super famicom",
            "super famicom"
        ]
    ),
    platform!(
        "gb",
        "Game Boy",
        false,
        "mgba-qt",
        ["-f", "{content}"],
        ["nintendo game boy", "game boy"]
    ),
    platform!(
        "gbc",
        "Game Boy Color",
        false,
        "mgba-qt",
        ["-f", "{content}"],
        ["nintendo game boy color", "game boy color"]
    ),
    platform!(
        "gba",
        "Game Boy Advance",
        false,
        "mgba-qt",
        ["-f", "{content}"],
        ["nintendo game boy advance", "game boy advance"]
    ),
    platform!(
        "n64",
        "Nintendo 64",
        false,
        "mupen64plus",
        ["--fullscreen", "{content}"],
        ["nintendo 64"]
    ),
    platform!(
        "n64dd",
        "Nintendo 64DD",
        false,
        "ares",
        ["--fullscreen", "{content}"],
        ["nintendo 64dd", "nintendo 64 disk drive"]
    ),
    platform!(
        "nds",
        "Nintendo DS",
        false,
        "melonDS",
        ["{content}"],
        ["nintendo ds"]
    ),
    platform!(
        "dsi",
        "Nintendo DSi",
        false,
        "melonDS",
        ["{content}"],
        ["nintendo dsi"]
    ),
    platform!(
        "3ds",
        "Nintendo 3DS",
        false,
        "azahar",
        ["--fullscreen", "{content}"],
        ["nintendo 3ds", "nintendo new 3ds"]
    ),
    platform!(
        "gamecube",
        "GameCube",
        false,
        "dolphin-emu",
        ["--batch", "--exec", "{content}"],
        ["nintendo gamecube", "gamecube"]
    ),
    platform!(
        "wii",
        "Wii",
        false,
        "dolphin-emu",
        ["--batch", "--exec", "{content}"],
        ["nintendo wii", "wii"]
    ),
    platform!(
        "wiiu",
        "Wii U",
        false,
        "Cemu",
        ["-f", "-g", "{content}"],
        ["nintendo wii u", "wii u"]
    ),
    platform!(
        "switch",
        "Nintendo Switch",
        true,
        "eden",
        ["-f", "-g", "{content}"],
        ["nintendo switch"]
    ),
    platform!(
        "mastersystem",
        "Master System",
        false,
        "retroarch",
        [
            "--fullscreen",
            "-L",
            "/usr/lib/libretro/genesis_plus_gx_libretro.so",
            "{content}"
        ],
        ["sega master system", "sega mark iii"]
    ),
    platform!(
        "gamegear",
        "Game Gear",
        false,
        "retroarch",
        [
            "--fullscreen",
            "-L",
            "/usr/lib/libretro/genesis_plus_gx_libretro.so",
            "{content}"
        ],
        ["sega game gear"]
    ),
    platform!(
        "sg1000",
        "SG-1000",
        false,
        "ares",
        ["--fullscreen", "{content}"],
        ["sega sg-1000"]
    ),
    platform!(
        "megadrive",
        "Mega Drive / Genesis",
        false,
        "retroarch",
        [
            "--fullscreen",
            "-L",
            "/usr/lib/libretro/genesis_plus_gx_libretro.so",
            "{content}"
        ],
        ["sega mega drive", "sega genesis"]
    ),
    platform!(
        "segacd",
        "Sega CD",
        false,
        "retroarch",
        [
            "--fullscreen",
            "-L",
            "/usr/lib/libretro/genesis_plus_gx_libretro.so",
            "{content}"
        ],
        ["sega mega cd", "sega mega-cd", "sega cd"]
    ),
    platform!(
        "32x",
        "Sega 32X",
        false,
        "retroarch",
        [
            "--fullscreen",
            "-L",
            "/usr/lib/libretro/picodrive_libretro.so",
            "{content}"
        ],
        ["sega 32x", "sega mega drive 32x"]
    ),
    platform!(
        "saturn",
        "Sega Saturn",
        false,
        "retroarch",
        [
            "--fullscreen",
            "-L",
            "/usr/lib/libretro/mednafen_saturn_libretro.so",
            "{content}"
        ],
        ["sega saturn"]
    ),
    platform!(
        "dreamcast",
        "Dreamcast",
        false,
        "flycast",
        ["{content}"],
        ["sega dreamcast"]
    ),
    platform!(
        "naomi",
        "Naomi / Naomi 2 / Atomiswave",
        false,
        "flycast",
        ["{content}"],
        ["sega naomi", "sega naomi 2", "sammy atomiswave"]
    ),
    platform!(
        "pcengine",
        "PC Engine / TurboGrafx",
        false,
        "ares",
        ["--fullscreen", "{content}"],
        ["nec pc engine", "nec turbografx-16", "pc engine"]
    ),
    platform!(
        "supergrafx",
        "SuperGrafx",
        false,
        "ares",
        ["--fullscreen", "{content}"],
        ["nec supergrafx", "pc engine supergrafx"]
    ),
    platform!(
        "pcenginecd",
        "PC Engine CD",
        false,
        "retroarch",
        [
            "--fullscreen",
            "-L",
            "/usr/lib/libretro/mednafen_pce_fast_libretro.so",
            "{content}"
        ],
        ["nec pc engine cd", "nec turbografx-cd"]
    ),
    platform!(
        "neogeo",
        "Neo Geo / Arcade",
        false,
        "retroarch",
        [
            "--fullscreen",
            "-L",
            "/usr/lib/libretro/fbneo_libretro.so",
            "{content}"
        ],
        ["snk neo geo", "snk neo geo aes", "snk neo geo mvs"]
    ),
    platform!("arcade", "Arcade (MAME)", false, "mame", ["{content}"], []),
    platform!(
        "3do",
        "3DO",
        false,
        "retroarch",
        [
            "--fullscreen",
            "-L",
            "/usr/lib/libretro/opera_libretro.so",
            "{content}"
        ],
        ["3do interactive multiplayer", "panasonic 3do", "3do"]
    ),
    platform!(
        "atari2600",
        "Atari 2600",
        false,
        "stella",
        ["-fullscreen", "1", "{content}"],
        ["atari 2600"]
    ),
    platform!(
        "lynx",
        "Atari Lynx",
        false,
        "mednafen",
        ["-video.fs", "1", "{content}"],
        ["atari lynx"]
    ),
    platform!(
        "virtualboy",
        "Virtual Boy",
        false,
        "mednafen",
        ["-video.fs", "1", "{content}"],
        ["nintendo virtual boy"]
    ),
    platform!(
        "ngp",
        "Neo Geo Pocket / Color",
        false,
        "ares",
        ["--fullscreen", "{content}"],
        ["snk neo geo pocket", "snk neo geo pocket color"]
    ),
    platform!(
        "wonderswan",
        "WonderSwan / Color",
        false,
        "ares",
        ["--fullscreen", "{content}"],
        ["bandai wonderswan", "bandai wonderswan color"]
    ),
    platform!(
        "coleco",
        "ColecoVision",
        false,
        "ares",
        ["--fullscreen", "{content}"],
        ["colecovision", "coleco colecovision"]
    ),
    platform!(
        "intellivision",
        "Intellivision",
        false,
        "retroarch",
        [
            "--fullscreen",
            "-L",
            "/usr/lib/libretro/freeintv_libretro.so",
            "{content}"
        ],
        ["mattel intellivision"]
    ),
    platform!(
        "msx",
        "MSX / MSX2",
        false,
        "retroarch",
        [
            "--fullscreen",
            "-L",
            "/usr/lib/libretro/bluemsx_libretro.so",
            "{content}"
        ],
        ["msx", "msx2"]
    ),
    platform!(
        "spectrum",
        "ZX Spectrum",
        false,
        "retroarch",
        [
            "--fullscreen",
            "-L",
            "/usr/lib/libretro/fuse_libretro.so",
            "{content}"
        ],
        ["sinclair zx spectrum"]
    ),
    platform!(
        "commodore",
        "Commodore 8-bit",
        false,
        "retroarch",
        [
            "--fullscreen",
            "-L",
            "/usr/lib/libretro/vice_x64_libretro.so",
            "{content}"
        ],
        ["commodore 64"]
    ),
    platform!(
        "amiga",
        "Amiga / CD32",
        false,
        "fs-uae",
        ["{content}"],
        ["commodore amiga", "commodore amiga cd32"]
    ),
    platform!(
        "atarist",
        "Atari ST family",
        false,
        "hatari",
        ["--fullscreen", "{content}"],
        ["atari st", "atari ste", "atari falcon"]
    ),
    platform!(
        "dos",
        "DOS",
        false,
        "dosbox",
        ["-fullscreen", "{content}"],
        []
    ),
];

pub fn platform(identifier: &str) -> Option<&'static Platform> {
    PLATFORMS.iter().find(|platform| platform.id == identifier)
}

pub fn identify(system: &str) -> Option<&'static Platform> {
    let normalized = system.trim().to_lowercase();
    PLATFORMS
        .iter()
        .find(|platform| platform.aliases.contains(&normalized.as_str()))
}
