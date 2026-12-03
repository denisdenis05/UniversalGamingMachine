# Emulator controllers and multiplayer

The shell and the emulators read controllers independently. Seeing a pad in Orbit does not assign it to an emulator port. The old PlayStation setup mapped only PCSX2 Pad1 to SDL-0 and RPCS3 Player 1 to a single DualSense. A second controller could therefore navigate the shell while having no game port.

The installed native shell runs `/usr/local/libexec/gaming-console-emulator-input` before emulator launches. This small Python adapter uses the existing SDL3 gamepad database and each emulator's configuration or command-line options. It neither grabs controllers nor creates virtual devices. Custom emulator programs pass through unchanged. Without the installed helper, development launches retain their direct execution path.

Before launching a game, connect the controllers you intend to use. Each gets a distinct player slot, regardless of controller type. Connection order can change between boots; player identity is not pinned to Xbox or PlayStation. Additional controllers are prepared on the next launch. Existing emulators own disconnect/reconnect behavior during gameplay. Connect a newly added player and relaunch the game if its port was not present when it started.

| Backend        | Preparation                                                                                                       | Limits and exceptions                                                                                                                                                       |
| -------------- | ----------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| PCSX2          | Separate DualShock2 bindings using SDL logical button names; both normal ports remain ready even with one pad     | Two normal ports; automatic port-1 multitap above two pads and both multitaps above five, up to eight slots. Games must support that multitap arrangement.                  |
| RPCS3          | Up to seven separate player records; native DualSense handler for Sony DualSense/Edge, SDL handler for other pads | Keeps native Sony features. Each identical SDL pad gets its own upstream device-name suffix. Games determine usable player count.                                           |
| RetroArch      | SDL2 joypad driver, generated SDL-standard autoconfiguration profiles and sixteen separate port indices           | Covers all configured libretro engines. Core/game controller types and multitap options can still limit players.                                                            |
| Dolphin        | Up to four GameCube pads and four emulated Wii remotes, each bound to a separate SDL device                       | Wii default is Wiimote + Nunchuk, right-stick pointer and right-shoulder shake. Motion-specific, sideways and Classic Controller games can require different game profiles. |
| ares           | Native `--setting` options populate five virtual gamepads from each device's actual SDL raw mapping               | ares translates these into console controls. Identical pads use distinct GUID/slot identifiers. Command-line overrides preserve stored settings.                            |
| MAME           | Enables joysticks and the existing SDL game-controller provider                                                   | MAME owns game-specific mappings, coin/start controls and player limits.                                                                                                    |
| Hatari         | Distinct SDL devices on the two ordinary joystick ports and up to four additional enhanced ports                  | Extra ports require a compatible emulated machine/game.                                                                                                                     |
| FS-UAE         | Selects devices on ports 1, 0, 2 and 3, including upstream duplicate-name suffixes                                | Extra ports need game support; mouse-oriented titles may need a custom profile.                                                                                             |
| Mednafen       | Native Linux joystick identifiers and SDL-derived controls through an override file for Lynx and Virtual Boy      | Those configured handheld engines expose one local player; other Mednafen modules retain their existing setup.                                                              |
| PPSSPP, Stella | Retain their existing built-in controller handling                                                                | PSP has one local player; multiplayer requires its own networking support. Stella's game/controller mode determines local ports.                                            |

These are integration policies, not certification of every emulator, controller, game or optional catalogue entry. Uninstalled and experimental engines still require their own setup. Custom per-game emulator input profiles can override global settings. No driver, Steam Input configuration, hidraw permission or PS interception is changed.

## Runtime preferences and backups

Optional `$XDG_CONFIG_HOME/gaming-console/controllers.toml`, normally `~/.config/gaming-console/controllers.toml`:

```toml
preferred_devices = []
disabled_backends = []
ps2_multitap = "auto"
```

Defaults work without this file. `preferred_devices` can list exact SDL names if fixed ordering is wanted. `disabled_backends = ["dolphin-emu"]` leaves that backend's existing controller setup alone. PS2 multitap choices are `auto`, `none`, `port1`, `port2`, `both`; select an explicit arrangement if a game needs it. Two standard ports are used in automatic mode with two connected controllers.

Actual emulator settings remain under their normal user configuration directories. Before changing an existing file, the adapter saves its first `.before-console-input` backup and replaces the file atomically with mode 0600. It preserves unrelated graphics, BIOS, save and emulator settings. Managed button bindings and port selection are refreshed before launch, so opt out before making manual changes to those bindings. The adapter refuses to rewrite a running copy of the same emulator. ares, MAME and FS-UAE use launch arguments; Mednafen uses a generated override under `gaming-console/emulator-input/`.

The installer tracks the helper and example preferences, and the PlayStation setup helper invokes the same adapters. No private machine configuration, controller pairing, BIOS, firmware or games is needed in Git for these policies to be restored. An unknown joystick without an SDL gamepad definition needs a maintained SDL mapping in `gaming-console/gamecontrollerdb.txt`; it is not guessed from raw button numbers.

Diagnostics, as the normal gaming user:

```sh
/usr/local/libexec/gaming-console-emulator-input --report
/usr/local/libexec/gaming-console-emulator-input --report pcsx2-qt
/usr/local/libexec/gaming-console-emulator-input --report rpcs3
```

The PlayStation reports use the installed AppImage's bundled SDL library where available, avoiding mismatches with the system library. Reports do not change emulator settings. `--apply BACKEND` prepares stopped-emulator settings without launching a game; command-line-only adapters take effect when the shell launches that emulator.

## Upstream contracts and validation

- [PCSX2 SDL input source](https://github.com/PCSX2/pcsx2/blob/v2.8.2/pcsx2/Input/SDLInputSource.cpp) and [pad slots/multitap](https://github.com/PCSX2/pcsx2/blob/v2.8.2/pcsx2/SIO/Pad/Pad.cpp).
- [RPCS3 SDL discovery, default mappings and sensors](https://github.com/RPCS3/rpcs3/blob/26c0f450b42c28a9fe745fdfe8ff4246543a36c5/rpcs3/Input/sdl_pad_handler.cpp).
- [Libretro autoconfiguration](https://docs.libretro.com/guides/controller-autoconfiguration/) and [RetroArch SDL2 driver](https://github.com/libretro/RetroArch/blob/v1.22.2/input/drivers_joypad/sdl_joypad.c).
- [Dolphin SDL control names](https://github.com/dolphin-emu/dolphin/blob/2609/Source/Core/InputCommon/ControllerInterface/SDL/SDLGamepad.cpp).
- [ares virtual-pad settings](https://github.com/ares-emulator/ares/blob/v148/desktop-ui/settings/settings.cpp), [native SDL device identifiers](https://github.com/ares-emulator/ares/blob/v148/ruby/input/joypad/sdl.cpp) and [CLI overrides](https://github.com/ares-emulator/ares/blob/v148/desktop-ui/desktop-ui.cpp).
- [MAME joystick providers](https://docs.mamedev.org/commandline/commandline-all.html#joystickprovider) and [FS-UAE device/duplicate selection](https://fs-uae.net/docs/options/joystick_port_1/).
- [Mednafen Linux joystick identifiers](https://github.com/libretro-mirrors/mednafen-git/blob/master/src/drivers/Joystick_Linux.cpp).

`python3 scripts/check-emulator-input.py` checks separate ports for mixed/identical devices, PS2 hotplug-ready normal ports and four/eight-player multitap layouts, preserved unrelated settings/backups, native Mednafen identifiers/bindings, ares raw mapping differences, RetroArch normalized mappings, Dolphin/Amiga four-player selection and invalid/disabled preferences. Rust checks literal launcher arguments with/without preparation. Real device enumeration and installed-backend parsing supplement these tests; gameplay, rumble, gyro and four physical controllers require separate hardware acceptance.

## Performance and duplicate launches

When Arch's optional `gamemode` package is installed, the helper executes through `gamemoderun`, preserving literal arguments. GameMode owns performance requests and restoration; configure its authorization for the gaming user. The machine package list includes it. Missing GameMode preserves direct launching. Existing controller backends and custom launchers retain their arguments.

The running-emulator check examines the executable name as well as the process name, because the official PCSX2 AppImage can appear as `AppRun`. This prevents a second launch from rewriting the active emulator's settings. It is not a general process supervisor or a substitute for emulator-owned window handling.
