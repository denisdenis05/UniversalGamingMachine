#!/usr/bin/env python3
import argparse
import configparser
import os
from pathlib import Path
import shutil
import tomlkit
import yaml

import emulator_input

REPOSITORY = Path(__file__).resolve().parent.parent
PROFILES = REPOSITORY / "config/emulator-profiles"
ARC_ADAPTER = "Intel(R) Arc(tm) B580 Graphics (BMG G21)"
PCSX2_RENDERER_OPENGL = "12"
GPU_SELECTOR = "pci-0000_03_00_0!"
DEFAULT_BIOS_FILENAME = "BIOS.bin"


def preserve_and_write(path, contents):
    path.parent.mkdir(parents=True, exist_ok=True)
    backup = path.with_name(path.name + ".before-console-setup")
    if path.exists() and not backup.exists():
        shutil.copy2(path, backup)
    path.write_text(contents)


def configure(home, configuration_directory, bios, controllers=None):
    games = home / "Games"
    bios_directory = games / "BIOS/PS2"
    bios_directory.mkdir(parents=True, exist_ok=True)
    selected_bios = bios or next(
        iter(sorted(bios_directory.glob("*.bin"))),
        bios_directory / DEFAULT_BIOS_FILENAME,
    )
    if bios and not bios.is_file():
        raise ValueError(f"BIOS file does not exist: {bios}")
    template = (
        (PROFILES / "PCSX2.ini")
        .read_text()
        .replace("@BIOS_DIRECTORY@", str(selected_bios.parent))
        .replace("@BIOS_FILENAME@", selected_bios.name)
        .replace("@GAMES_DIRECTORY@", str(games))
    )
    settings = configparser.ConfigParser(interpolation=None)
    settings.optionxform = str
    settings.read_string(template)
    assert settings["EmuCore/GS"]["Renderer"] == PCSX2_RENDERER_OPENGL
    preserve_and_write(configuration_directory / "PCSX2/inis/PCSX2.ini", template)
    playstation3 = configuration_directory / "rpcs3"
    graphics_path = playstation3 / "config.yml"
    graphics = (
        yaml.safe_load(graphics_path.read_text()) if graphics_path.exists() else {}
    )
    graphics = graphics or {}
    video = graphics.setdefault("Video", {})
    video["Renderer"] = "Vulkan"
    video.setdefault("Vulkan", {})["Adapter"] = ARC_ADAPTER
    preserve_and_write(graphics_path, yaml.safe_dump(graphics, sort_keys=False))
    preferences = emulator_input.read_preferences(configuration_directory)
    for backend in ["pcsx2-qt", "rpcs3"]:
        connected = (
            controllers
            if controllers is not None
            else emulator_input.enumerate_controllers(
                emulator_input.bundled_sdl_library(backend)
            )
        )
        emulator_input.prepare(backend, configuration_directory, connected, preferences)
    emulator_path = configuration_directory / "gaming-console/emulators.toml"
    emulators = tomlkit.parse(emulator_path.read_text())
    emulators.setdefault("environment", {})["DRI_PRIME"] = GPU_SELECTOR
    engines = emulators.setdefault("engines", {})
    for platform, program, arguments, requirements in [
        (
            "ps2",
            "pcsx2-qt",
            ["-fullscreen", "-nogui", "--", "{content}"],
            [str(selected_bios)],
        ),
        (
            "ps3",
            "rpcs3",
            ["--no-gui", "--fullscreen", "{content}"],
            [str(playstation3 / "dev_flash/sys/external/liblv2.sprx")],
        ),
    ]:
        engine = engines.setdefault(platform, {})
        if platform == "ps2":
            engine.setdefault("environment", {})["DRI_PRIME"] = GPU_SELECTOR.rstrip("!")
        engine["enabled"] = True
        engine["program"] = program
        engine["arguments"] = arguments
        engine["requires"] = requirements
    engines["ps2"]["disc_arguments"] = ["-fullscreen", "-nogui", "-disc", "{device}"]
    engines["ps3"]["disc_arguments"] = ["--no-gui", "--fullscreen", "{device}"]
    preserve_and_write(emulator_path, tomlkit.dumps(emulators))
    print(
        f"PCSX2 BIOS: {selected_bios} ({'present' if selected_bios.is_file() else 'missing; supply your BIOS dump'})"
    )
    print(
        "Configured PCSX2 OpenGL/Arc and RPCS3 Vulkan/Arc, fullscreen launch and SDL multiplayer with native HID access"
    )


def main():
    parser = argparse.ArgumentParser(
        description="Configure the Denis/Arc console PlayStation profile as its normal user"
    )
    parser.add_argument("--apply", action="store_true")
    parser.add_argument("--bios", type=Path)
    options = parser.parse_args()
    if not options.apply:
        print(
            "Use --apply as the gaming user. Existing configuration is backed up before replacement."
        )
        return
    if os.geteuid() == 0:
        parser.error("Run this as the gaming user, never root")
    home = Path.home()
    configure(
        home,
        Path(os.environ.get("XDG_CONFIG_HOME", home / ".config")),
        options.bios.resolve() if options.bios else None,
    )


if __name__ == "__main__":
    main()
