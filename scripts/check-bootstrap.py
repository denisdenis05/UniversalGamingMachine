#!/usr/bin/env python3
import copy
import importlib.util
import json
from pathlib import Path
import subprocess
import tempfile
import tomllib
import unittest

REPOSITORY = Path(__file__).resolve().parent.parent
BOOTSTRAP_SCRIPT = REPOSITORY / "scripts/bootstrap-arch.py"
PROFILE_PATH = REPOSITORY / "config/machine.toml"
PROFILE_SPECIFICATION = importlib.util.spec_from_file_location("console_bootstrap", BOOTSTRAP_SCRIPT)
bootstrap = importlib.util.module_from_spec(PROFILE_SPECIFICATION)
PROFILE_SPECIFICATION.loader.exec_module(bootstrap)
GPU_SELECTOR = "pci-0000_03_00_0!"


class BootstrapTests(unittest.TestCase):
    def test_plan_is_read_only_and_contains_the_machine_contract(self):
        plan = json.loads(subprocess.check_output(["python3", str(BOOTSTRAP_SCRIPT)], text=True))
        self.assertEqual(plan["mode"], "plan")
        self.assertEqual(plan["profile"]["steam_names"], ["Denis", "Ale"])
        self.assertFalse(plan["profile"]["autologin"])
        self.assertNotIn("nmcli", plan["profile"]["packages"])
        for contents in plan["files"].values():
            tomllib.loads(contents)

    def test_runtime_files_use_the_requested_home_names_and_gpu(self):
        profile = bootstrap.load_profile(PROFILE_PATH)
        profile["user"] = "player"
        profile["home"] = "/home/player"
        profile["gpu_selector"] = GPU_SELECTOR
        profile["steam_names"] = ['First "Player"', "Second Player"]
        files = bootstrap.render_configuration(profile)
        configuration = tomllib.loads(files["config.toml"])
        self.assertEqual([entry["name"] for entry in configuration["steam"]], profile["steam_names"])
        self.assertEqual(configuration["steam"][1]["args"], ["2"])
        self.assertTrue(all(entry["env"]["DRI_PRIME"] == GPU_SELECTOR for entry in configuration["steam"]))
        emulators = tomllib.loads(files["emulators.toml"])
        self.assertEqual(emulators["roots"], ["/home/player/Games"])
        self.assertEqual(emulators["import_directory"], "/home/player/Games/Imported")
        self.assertEqual(emulators["environment"]["DRI_PRIME"], GPU_SELECTOR)

    def test_subordinate_ids_do_not_overlap_existing_ranges(self):
        allocated = "other:100000:65536\nsecond:231072:65536\n"
        self.assertEqual(bootstrap.subordinate_range(allocated), 165536)
        with self.assertRaises(ValueError):
            bootstrap.subordinate_range("other:bad:65536")

    def test_runtime_seeding_preserves_existing_files_and_rejects_escaping_symlinks(self):
        profile = bootstrap.load_profile(PROFILE_PATH)
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            bootstrap.write_user_configuration(profile, root)
            configuration = root / "home/denis/.config/gaming-console/config.toml"
            configuration.write_text("personal configuration")
            bootstrap.write_user_configuration(profile, root)
            self.assertEqual(configuration.read_text(), "personal configuration")
            self.assertEqual(configuration.stat().st_mode & 0o777, 0o600)
        with tempfile.TemporaryDirectory() as temporary, tempfile.TemporaryDirectory() as outside:
            root = Path(temporary)
            home = root / "home/denis"
            home.mkdir(parents=True)
            (home / ".config").symlink_to(outside, target_is_directory=True)
            with self.assertRaises(ValueError):
                bootstrap.write_user_configuration(profile, root)
            self.assertEqual(list(Path(outside).iterdir()), [])

    def test_staged_install_contains_session_binary_and_per_user_configuration(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            subprocess.run(["python3", str(BOOTSTRAP_SCRIPT), "--stage", str(root)], check=True, stdout=subprocess.DEVNULL)
            self.assertTrue((root / "usr/local/bin/gaming-console").is_file())
            self.assertTrue((root / "usr/share/wayland-sessions/gaming-console.desktop").is_file())
            configuration = root / "home/denis/.config/gaming-console/config.toml"
            subprocess.run([str(root / "usr/local/bin/gaming-console"), "--check-config"], check=True, env={"XDG_CONFIG_HOME":str(root / "home/denis/.config")}, stdout=subprocess.DEVNULL)
            self.assertTrue((root / "home/denis/Games/Imported").is_dir())
            self.assertFalse((root / "etc/sddm.conf.d/90-gaming-console-autologin.conf").exists())
            self.assertEqual(tomllib.loads(configuration.read_text())["steam"][1]["name"], "Ale")

    def test_invalid_profiles_cannot_select_root_shell_commands_or_implicit_autologin(self):
        original = bootstrap.load_profile(PROFILE_PATH)
        for key, invalid in (("user", "root"), ("packages", ["steam;reboot"]), ("home", "/etc"), ("gpu_selector", "$(bad)"), ("autologin", True)):
            profile = copy.deepcopy(original)
            profile[key] = invalid
            with tempfile.TemporaryDirectory() as temporary:
                path = Path(temporary) / "invalid.toml"
                if isinstance(invalid, list):
                    replacement = "packages = [\"steam;reboot\"]"
                    text = PROFILE_PATH.read_text()
                    start = text.index("packages =")
                    text = text[:start] + replacement + "\n"
                else:
                    old_value = json.dumps(original[key])
                    text = PROFILE_PATH.read_text().replace(f"{key} = {old_value}", f"{key} = {json.dumps(invalid)}")
                path.write_text(text)
                with self.assertRaises(ValueError):
                    bootstrap.load_profile(path)


if __name__ == "__main__":
    unittest.main()
