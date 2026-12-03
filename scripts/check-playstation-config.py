#!/usr/bin/env python3
import configparser
import importlib.util
from pathlib import Path
import tempfile
import unittest
import tomlkit
import yaml

MODULE_SPECIFICATION = importlib.util.spec_from_file_location(
    "playstation", Path(__file__).with_name("configure-playstation.py")
)
setup = importlib.util.module_from_spec(MODULE_SPECIFICATION)
MODULE_SPECIFICATION.loader.exec_module(setup)


class PlayStationConfigurationTests(unittest.TestCase):
    def test_setup_preserves_library_roots_and_blocks_ps2_without_bios(self):
        with tempfile.TemporaryDirectory() as temporary:
            home = Path(temporary)
            configuration = home / ".config"
            emulator_path = configuration / "gaming-console/emulators.toml"
            emulator_path.parent.mkdir(parents=True)
            original = (
                'roots = ["/custom/games"]\n[engines.psp]\nprogram = "custom-psp"\n'
            )
            emulator_path.write_text(original)
            setup.configure(home, configuration, None, controllers=[])
            result = tomlkit.parse(emulator_path.read_text())
            self.assertEqual(list(result["roots"]), ["/custom/games"])
            self.assertEqual(result["engines"]["psp"]["program"], "custom-psp")
            self.assertEqual(
                result["engines"]["ps2"]["environment"]["DRI_PRIME"],
                "pci-0000_03_00_0!",
            )
            self.assertEqual(result["environment"]["DRI_PRIME"], "pci-0000_03_00_0!")
            required_bios = Path(result["engines"]["ps2"]["requires"][0])
            self.assertFalse(required_bios.exists())
            self.assertEqual(required_bios, home / "Games/BIOS/PS2/BIOS.bin")
            self.assertEqual(
                emulator_path.with_name(
                    "emulators.toml.before-console-setup"
                ).read_text(),
                original,
            )
            setup.configure(home, configuration, None, controllers=[])
            self.assertEqual(
                emulator_path.with_name(
                    "emulators.toml.before-console-setup"
                ).read_text(),
                original,
            )
            settings = configparser.ConfigParser()
            settings.read(configuration / "PCSX2/inis/PCSX2.ini")
            self.assertEqual(settings["Pad1"]["Cross"], "SDL-0/FaceSouth")
            self.assertEqual(settings["UI"]["SettingsVersion"], "1")
            self.assertEqual(settings["Filenames"]["BIOS"], "BIOS.bin")
            self.assertEqual(settings["EmuCore/GS"]["Renderer"], "14")
            self.assertEqual(settings["Pad2"]["Cross"], "SDL-1/FaceSouth")

    def test_explicit_bios_path_is_used_without_copying_or_faking_it(self):
        with tempfile.TemporaryDirectory() as temporary:
            home = Path(temporary)
            configuration = home / ".config"
            emulator_path = configuration / "gaming-console/emulators.toml"
            emulator_path.parent.mkdir(parents=True)
            emulator_path.write_text("roots = []\n")
            bios = home / "owned-bios.bin"
            bios.write_bytes(b"configuration fixture, not a BIOS")
            setup.configure(home, configuration, bios, controllers=[])
            result = tomlkit.parse(emulator_path.read_text())
            self.assertEqual(list(result["engines"]["ps2"]["requires"]), [str(bios)])
            self.assertEqual(bios.read_bytes(), b"configuration fixture, not a BIOS")


if __name__ == "__main__":
    unittest.main()
