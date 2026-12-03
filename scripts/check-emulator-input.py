#!/usr/bin/env python3
import configparser
from dataclasses import replace
from pathlib import Path
import tempfile
import unittest

import yaml

import emulator_input

DUALSENSE = emulator_input.Controller(
    "DualSense Wireless Controller",
    "sony-guid",
    1356,
    3302,
    0,
    0,
    0,
    0,
    "sony-guid,*,a:b0,b:b1,x:b2,y:b3,back:b4,start:b6,dpup:h0.1,dpdown:h0.4,dpleft:h0.8,dpright:h0.2,leftshoulder:b9,rightshoulder:b10,leftx:a0,lefty:a1,rightx:a2,righty:a3,lefttrigger:a4,righttrigger:a5,",
)
XBOX = emulator_input.Controller(
    "Generic X-Box pad",
    "xbox-guid",
    3695,
    772,
    1,
    1,
    0,
    0,
    "xbox-guid,Xbox,a:b0,b:b1,x:b2,y:b3,back:b6,start:b7,dpup:h0.1,dpdown:h0.4,dpleft:h0.8,dpright:h0.2,leftshoulder:b4,rightshoulder:b5,leftx:a0,lefty:a1,rightx:a3,righty:a4,lefttrigger:a2,righttrigger:a5,",
)


def read_ini(path):
    settings = configparser.ConfigParser(interpolation=None)
    settings.optionxform = str
    settings.read(path)
    return settings


class EmulatorInputTests(unittest.TestCase):
    def test_running_appimage_is_identified_by_its_executable(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            process = directory / "123"
            process.mkdir()
            (process / "comm").write_text("AppRun\n")
            (process / "exe").symlink_to("/opt/pcsx2/usr/bin/pcsx2-qt")
            with self.assertRaisesRegex(RuntimeError, "Close pcsx2-qt"):
                emulator_input.require_stopped_backend("pcsx2-qt", directory)
            emulator_input.require_stopped_backend("rpcs3", directory)

    def test_performance_runner_preserves_literal_arguments(self):
        programs = {
            "pcsx2-qt": "/usr/local/bin/pcsx2-qt",
            "gamemoderun": "/usr/bin/gamemoderun",
        }
        command = emulator_input.launch_command(
            "pcsx2-qt", ["--", "/games/a ; b.iso"], programs.get
        )
        self.assertEqual(
            command,
            (
                "/usr/bin/gamemoderun",
                ["gamemoderun", "/usr/local/bin/pcsx2-qt", "--", "/games/a ; b.iso"],
            ),
        )

    def test_missing_optional_performance_runner_uses_direct_launch(self):
        self.assertEqual(
            emulator_input.launch_command(
                "rpcs3", ["game"], {"rpcs3": "/usr/bin/rpcs3"}.get
            ),
            ("/usr/bin/rpcs3", ["rpcs3", "game"]),
        )

    def test_missing_emulator_is_reported_before_performance_launch(self):
        with self.assertRaisesRegex(RuntimeError, "Emulator executable unavailable"):
            emulator_input.launch_command(
                "missing", [], {"gamemoderun": "/usr/bin/gamemoderun"}.get
            )

    def test_performance_runner_is_not_wrapped_twice(self):
        self.assertEqual(
            emulator_input.launch_command(
                "gamemoderun", ["rpcs3"], {"gamemoderun": "/usr/bin/gamemoderun"}.get
            ),
            ("/usr/bin/gamemoderun", ["gamemoderun", "rpcs3"]),
        )

    def test_two_different_gamepads_get_separate_ps2_ports_and_keep_other_settings(
        self,
    ):
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            path = directory / "PCSX2/inis/PCSX2.ini"
            path.parent.mkdir(parents=True)
            original = "[Filenames]\nBIOS=owned.bin\n[EmuCore/GS]\nRenderer=14\n[Pad1]\nCross=SDL-0/FaceSouth\n"
            path.write_text(original)
            emulator_input.prepare("pcsx2-qt", directory, [DUALSENSE, XBOX], {})
            settings = read_ini(path)
            self.assertEqual(settings["Pad1"]["Cross"], "SDL-0/FaceSouth")
            self.assertEqual(settings["Pad2"]["Cross"], "SDL-1/FaceSouth")
            self.assertEqual(settings["Pad2"]["Type"], "DualShock2")
            self.assertEqual(settings["Pad8"]["Type"], "None")
            self.assertEqual(settings["Filenames"]["BIOS"], "owned.bin")
            self.assertEqual(settings["EmuCore/GS"]["Renderer"], "14")
            self.assertEqual(
                settings["InputSources"]["SDLControllerEnhancedMode"], "true"
            )
            self.assertEqual(
                path.with_name(
                    path.name + emulator_input.INPUT_PREPARATION_BACKUP
                ).read_text(),
                original,
            )
            emulator_input.prepare("pcsx2-qt", directory, [DUALSENSE, XBOX], {})
            self.assertEqual(
                path.with_name(
                    path.name + emulator_input.INPUT_PREPARATION_BACKUP
                ).read_text(),
                original,
            )
            self.assertEqual(path.stat().st_mode & 0o777, 0o600)

    def test_single_ps2_controller_leaves_second_port_ready_for_hotplug(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            emulator_input.prepare(
                "pcsx2-qt", directory, [replace(XBOX, player_index=0)], {}
            )
            settings = read_ini(directory / "PCSX2/inis/PCSX2.ini")
            self.assertEqual(settings["Pad2"]["Type"], "DualShock2")
            self.assertEqual(settings["Pad8"]["Type"], "None")
            self.assertEqual(settings["Pad2"]["Cross"], "SDL-1/FaceSouth")

    def test_four_and_eight_ps2_controllers_enable_distinct_multitap_slots(self):
        for count, slots in [(4, [1, 3, 4, 5]), (8, [1, 3, 4, 5, 2, 6, 7, 8])]:
            with self.subTest(count=count), tempfile.TemporaryDirectory() as temporary:
                directory = Path(temporary)
                controllers = [
                    replace(XBOX, player_index=index) for index in range(count)
                ]
                emulator_input.prepare("pcsx2-qt", directory, controllers, {})
                settings = read_ini(directory / "PCSX2/inis/PCSX2.ini")
                self.assertEqual(settings["Pad"]["MultitapPort1"], "true")
                self.assertEqual(
                    settings["Pad"]["MultitapPort2"], str(count == 8).lower()
                )
                for index, slot in enumerate(slots):
                    self.assertEqual(
                        settings[f"Pad{slot}"]["Cross"], f"SDL-{index}/FaceSouth"
                    )

    def test_optional_player_preference_reorders_players_without_aliasing_physical_inputs(
        self,
    ):
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            emulator_input.prepare(
                "pcsx2-qt",
                directory,
                [DUALSENSE, XBOX],
                {"preferred_devices": [XBOX.name]},
            )
            settings = read_ini(directory / "PCSX2/inis/PCSX2.ini")
            self.assertEqual(settings["Pad1"]["Cross"], "SDL-1/FaceSouth")
            self.assertEqual(settings["Pad2"]["Cross"], "SDL-0/FaceSouth")

    def test_rpcs3_mixed_and_identical_gamepads_have_unique_devices_and_preserve_matching_bindings(
        self,
    ):
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            controllers = [DUALSENSE, XBOX, replace(XBOX, same_name_index=1)]
            emulator_input.prepare("rpcs3", directory, controllers, {})
            path = directory / "rpcs3/input_configs/global/Default.yml"
            settings = yaml.safe_load(path.read_text())
            self.assertEqual(settings["Player 1 Input"]["Handler"], "DualSense")
            self.assertEqual(settings["Player 2 Input"]["Device"], XBOX.name + " 1")
            self.assertEqual(settings["Player 3 Input"]["Device"], XBOX.name + " 2")
            self.assertEqual(settings["Player 4 Input"]["Handler"], "Null")
            settings["Player 2 Input"]["Config"] = {"Cross": "South"}
            path.write_text(yaml.safe_dump(settings))
            emulator_input.prepare("rpcs3", directory, controllers[:2], {})
            settings = yaml.safe_load(path.read_text())
            self.assertEqual(settings["Player 2 Input"]["Config"], {"Cross": "South"})
            self.assertEqual(settings["Player 3 Input"]["Handler"], "Null")

    def test_retroarch_uses_sdl_standard_buttons_instead_of_raw_xbox_button_indices(
        self,
    ):
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            emulator_input.prepare("retroarch", directory, [DUALSENSE, XBOX], {})
            contents = (directory / "retroarch/retroarch.cfg").read_text()
            self.assertIn('input_max_users = "16"', contents)
            self.assertIn('input_player2_joypad_index = "1"', contents)
            profiles = list((directory / "retroarch/autoconfig/sdl2").glob("*.cfg"))
            self.assertEqual(len(profiles), 2)
            xbox = next(
                profile.read_text()
                for profile in profiles
                if XBOX.name in profile.read_text()
            )
            self.assertIn('input_l_btn = "9"', xbox)
            self.assertNotIn('input_l_btn = "4"', xbox)

    def test_dolphin_four_players_use_four_separate_devices_and_ports(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            controllers = [replace(XBOX, same_name_index=index) for index in range(4)]
            emulator_input.prepare("dolphin-emu", directory, controllers, {})
            gamecube = read_ini(directory / "dolphin-emu/GCPadNew.ini")
            wii = read_ini(directory / "dolphin-emu/WiimoteNew.ini")
            for index in range(4):
                self.assertEqual(
                    gamecube[f"GCPad{index + 1}"]["Device"], f"SDL/{index}/{XBOX.name}"
                )
                self.assertEqual(wii[f"Wiimote{index + 1}"]["Source"], "1")
            emulator_input.prepare("dolphin-emu", directory, controllers[:2], {})
            wii = read_ini(directory / "dolphin-emu/WiimoteNew.ini")
            self.assertEqual(wii["Wiimote3"]["Source"], "0")

    def test_ares_translates_sdl_database_bindings_without_assuming_sony_and_xbox_raw_layouts_match(
        self,
    ):
        arguments = emulator_input.ares_arguments(
            [DUALSENSE, XBOX, replace(XBOX, same_guid_index=1)]
        )
        self.assertIn("VirtualPad1/L-Bumper=sony-guid/0/3/9", arguments)
        self.assertIn("VirtualPad2/L-Bumper=xbox-guid/0/3/4", arguments)
        self.assertIn("VirtualPad3/L-Bumper=xbox-guid/1/3/4", arguments)
        self.assertIn("VirtualPad2/L-Up=xbox-guid/0/0/1/Lo", arguments)
        self.assertIn("VirtualPad2/Pad.Up=xbox-guid/0/1/1/Lo", arguments)

    def test_disabled_backend_and_absent_controllers_preserve_existing_configuration(
        self,
    ):
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            emulator_input.prepare("rpcs3", directory, [], {})
            emulator_input.prepare(
                "pcsx2-qt", directory, [XBOX], {"disabled_backends": ["pcsx2-qt"]}
            )
            self.assertEqual(list(directory.iterdir()), [])
            self.assertEqual(
                emulator_input.prepare("custom-emulator", directory, [XBOX], {}), []
            )

    def test_amiga_four_players_use_distinct_ports_and_duplicate_device_suffixes(self):
        with tempfile.TemporaryDirectory() as temporary:
            controllers = [replace(XBOX, same_name_index=index) for index in range(4)]
            arguments = emulator_input.prepare(
                "fs-uae", Path(temporary), controllers, {}
            )
            for index, port in enumerate([1, 0, 2, 3]):
                suffix = f" #{index + 1}" if index else ""
                self.assertIn(f"--joystick-port-{port}={XBOX.name}{suffix}", arguments)

    def test_native_mednafen_ids_and_single_player_bindings_match_linux_metadata(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            for index in range(2):
                device = directory / "sysfs" / f"js{index}" / "device"
                (device / "id").mkdir(parents=True)
                (device / "capabilities").mkdir()
                for name, value in [
                    ("bustype", "0003"),
                    ("vendor", "0e6f"),
                    ("product", "0304"),
                    ("version", "0100"),
                ]:
                    (device / "id" / name).write_text(value)
                (device / "capabilities/key").write_text("7cdb000000000000 0 0 0 0")
                (device / "capabilities/abs").write_text("3003f")
            devices = emulator_input.linux_joysticks(directory / "sysfs")
            self.assertEqual(
                devices[0]["identifier"], "00030e6f030401000008000b00000000"
            )
            self.assertEqual(
                devices[1]["identifier"], "00030e6f030401000008000b00000001"
            )
            controller = replace(XBOX, guid="0300" + "0" * 28)
            arguments = emulator_input.mednafen_arguments(
                directory, [controller], devices
            )
            contents = Path(arguments[1]).read_text()
            self.assertIn(
                "lynx.input.builtin.gamepad.a joystick 0x00030e6f030401000008000b00000000 button_0",
                contents,
            )
            self.assertIn(
                "vb.input.builtin.gamepad.up-r joystick 0x00030e6f030401000008000b00000000 abs_4-",
                contents,
            )
            self.assertIn(
                "lynx.input.builtin.gamepad.up joystick 0x00030e6f030401000008000b00000000 abs_7-",
                contents,
            )

    def test_invalid_multitap_is_rejected_before_writing_emulator_files(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            path = directory / "gaming-console/controllers.toml"
            path.parent.mkdir()
            path.write_text('ps2_multitap = "invalid"\n')
            with self.assertRaises(ValueError):
                emulator_input.read_preferences(directory)


if __name__ == "__main__":
    unittest.main()
