#!/usr/bin/env python3
import argparse
import json
import os
from pathlib import Path
import pwd
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import tomllib

REPOSITORY = Path(__file__).resolve().parent.parent
PROFILE_DEFAULT = REPOSITORY / "config/machine.toml"
BINARY_DEFAULT = REPOSITORY / "src-tauri/target/release/gaming-console"
PROFILE_KEYS = {"user", "home", "steam_names", "gpu_selector", "enable_multilib", "prepare_steam2", "enable_bluetooth", "enable_display_manager", "autologin", "packages"}
BOOLEAN_KEYS = {"enable_multilib", "prepare_steam2", "enable_bluetooth", "enable_display_manager", "autologin"}
SUBORDINATE_ID_COUNT = 65536
SUBORDINATE_ID_START = 100000
MAXIMUM_SUBORDINATE_ID = 4294967294
CONFIGURATION_DIRECTORY = ".config/gaming-console"
MULTILIB_SECTION = "\n[multilib]\nInclude = /etc/pacman.d/mirrorlist\n"


def load_profile(path):
    with path.open("rb") as source:
        profile = tomllib.load(source)
    if set(profile) != PROFILE_KEYS:
        raise ValueError(f"Machine profile must contain exactly: {', '.join(sorted(PROFILE_KEYS))}")
    if not isinstance(profile["user"], str) or not re.fullmatch(r"[a-z_][a-z0-9_-]{0,30}", profile["user"]) or profile["user"] == "root":
        raise ValueError("Choose a regular Linux username")
    home = Path(profile["home"])
    if not isinstance(profile["home"], str) or not home.is_absolute() or home == Path("/") or ".." in home.parts or not str(home).startswith("/home/") or any(ord(character) < 32 for character in str(home)):
        raise ValueError("Choose an absolute home beneath /home")
    names = profile["steam_names"]
    if not isinstance(names, list) or len(names) != 2 or any(not isinstance(name, str) or not 1 <= len(name.strip()) <= 24 or any(ord(character) < 32 for character in name) for name in names):
        raise ValueError("Supply two readable Steam names of 1–24 characters")
    if not isinstance(profile["gpu_selector"], str) or (profile["gpu_selector"] and not re.fullmatch(r"pci-[0-9a-fA-F]{4}_[0-9a-fA-F]{2}_[0-9a-fA-F]{2}_[0-7]!", profile["gpu_selector"])):
        raise ValueError("GPU selector must be empty or a Mesa pci-DDDD_BB_SS_F! selector")
    if any(type(profile[key]) is not bool for key in BOOLEAN_KEYS):
        raise ValueError("Machine setup switches must be booleans")
    packages = profile["packages"]
    if not isinstance(packages, list) or not packages or any(not isinstance(package, str) or not re.fullmatch(r"[a-z0-9][a-z0-9@+_.-]*", package) for package in packages):
        raise ValueError("Packages must be nonempty Arch package names")
    if profile["autologin"] and not profile["enable_display_manager"]:
        raise ValueError("Autologin requires explicit enable_display_manager")
    return profile


def render_configuration(profile):
    quoted = json.dumps
    home = Path(profile["home"])
    steam = []
    programs = ["steam", "/usr/local/libexec/gaming-console-steam-profile"]
    arguments = [["-bigpicture"], ["2"]]
    for position, name in enumerate(profile["steam_names"]):
        steam.extend(["[[steam]]", f"name = {quoted(name)}", f"program = {quoted(programs[position])}", f"args = {quoted(arguments[position])}"])
        if profile["gpu_selector"]:
            steam.extend(["[steam.env]", f"DRI_PRIME = {quoted(profile['gpu_selector'])}"])
        steam.extend(["[steam.force_close]", 'program = "/usr/local/libexec/gaming-console-close-steam"', f"args = [{quoted(str(position + 1))}]", ""])
    emulators = (REPOSITORY / "config/emulators.toml").read_text().replace("/home/denis", json.dumps(str(home))[1:-1])
    if profile["gpu_selector"]:
        emulators = emulators.replace("[environment]", f"[environment]\nDRI_PRIME = {quoted(profile['gpu_selector'])}")
    return {"config.toml": "\n".join(steam), "emulators.toml": emulators, "library.toml": (REPOSITORY / "config/library.toml").read_text()}


def subordinate_range(existing):
    ranges = []
    for line in existing.splitlines():
        fields = line.split(":")
        if len(fields) == 3:
            try:
                start, count = int(fields[1]), int(fields[2])
            except ValueError:
                raise ValueError("Malformed subordinate ID allocation")
            if start < 0 or count <= 0:
                raise ValueError("Invalid subordinate ID range")
            ranges.append((start, start + count))
    candidate = SUBORDINATE_ID_START
    for start, end in sorted(ranges):
        if candidate + SUBORDINATE_ID_COUNT <= start:
            break
        if candidate < end:
            candidate = end
    if candidate + SUBORDINATE_ID_COUNT > MAXIMUM_SUBORDINATE_ID:
        raise ValueError("No available subordinate ID range")
    return candidate


def ensure_subordinate_ids(username):
    for name in ("subuid", "subgid"):
        path = Path("/etc") / name
        contents = path.read_text() if path.exists() else ""
        own_ranges = [line.split(":") for line in contents.splitlines() if line.startswith(username + ":")]
        if any(len(fields) == 3 and int(fields[2]) >= SUBORDINATE_ID_COUNT for fields in own_ranges):
            continue
        start = subordinate_range(contents)
        with path.open("a") as output:
            if contents and not contents.endswith("\n"):
                output.write("\n")
            output.write(f"{username}:{start}:{SUBORDINATE_ID_COUNT}\n")


def write_user_configuration(profile, root, owner=None):
    home = root / profile["home"].lstrip("/")
    directory = home / CONFIGURATION_DIRECTORY
    for path in (home, home / ".config", directory, home / "Games", home / "Games/Imported"):
        if path.is_symlink() or not path.resolve().is_relative_to(home.resolve()):
            raise ValueError(f"Refusing a configuration directory escaping the user's home: {path}")
        path.mkdir(parents=True, exist_ok=True)
        if owner:
            os.chown(path, owner.pw_uid, owner.pw_gid)
    for name, contents in render_configuration(profile).items():
        path = directory / name
        try:
            with path.open("x") as output:
                os.chmod(path, 0o600)
                output.write(contents)
            if owner:
                os.chown(path, owner.pw_uid, owner.pw_gid)
        except FileExistsError:
            print(f"Preserved existing {path}")


def run(command, **options):
    print(shlex.join(map(str, command)), flush=True)
    subprocess.run(list(map(str, command)), check=True, **options)


def apply(profile, binary):
    if os.geteuid() != 0 or not Path("/etc/arch-release").exists():
        raise ValueError("Apply mode requires root on an installed Arch Linux system")
    username = profile["user"]
    try:
        account = pwd.getpwnam(username)
        if account.pw_uid < 1000 or account.pw_dir != profile["home"]:
            raise ValueError("Existing account home/UID differs from the reviewed profile")
    except KeyError:
        account = None
    if not binary.is_file():
        raise ValueError("Build the native executable before applying setup")
    pacman_configuration = Path("/etc/pacman.conf")
    contents = pacman_configuration.read_text()
    if not re.search(r"^\s*\[multilib\]\s*$", contents, re.MULTILINE):
        if not profile["enable_multilib"]:
            raise ValueError("Steam/32-bit packages need multilib; enable it or revise the package list")
        backup = pacman_configuration.with_name("pacman.conf.before-gaming-console")
        if not backup.exists():
            shutil.copy2(pacman_configuration, backup)
        with pacman_configuration.open("a") as output:
            output.write(MULTILIB_SECTION)
    run(["pacman", "-Syu", "--needed", *profile["packages"]])
    if account is None:
        run(["useradd", "--create-home", "--home-dir", profile["home"], "--shell", "/bin/bash", username])
        account = pwd.getpwnam(username)
    ensure_subordinate_ids(username)
    run([REPOSITORY / "scripts/install.sh", binary])
    write_user_configuration(profile, Path("/"), account)
    if profile["prepare_steam2"]:
        with tempfile.TemporaryDirectory(prefix="gaming-console-profile-setup-") as temporary:
            directory = Path(temporary)
            directory.chmod(0o755)
            helper = directory / "setup-steam-profile.sh"
            shutil.copyfile(REPOSITORY / "scripts/setup-steam-profile.sh", helper)
            helper.chmod(0o755)
            environment = ["HOME=" + profile["home"], "USER=" + username, "LOGNAME=" + username, "PATH=/usr/local/bin:/usr/bin", "XDG_DATA_HOME=" + profile["home"] + "/.local/share"]
            runtime_directory = Path("/run/user") / str(account.pw_uid)
            if runtime_directory.is_dir() and runtime_directory.stat().st_uid == account.pw_uid:
                environment.append("XDG_RUNTIME_DIR=" + str(runtime_directory))
            run(["runuser", "-u", username, "--", "env", "-i", *environment, helper, "2"], cwd=profile["home"])

    if profile["enable_bluetooth"]:
        run(["systemctl", "enable", "bluetooth.service"])
    if profile["enable_display_manager"]:
        run(["systemctl", "enable", "sddm.service"])
    if profile["autologin"]:
        run([REPOSITORY / "scripts/configure-autologin.sh", username])
    print("Setup complete. No services started, session restarted or reboot performed. Set a user password separately if required; Steam logins/firmware and hardware acceptance remain manual.")


def main():
    parser = argparse.ArgumentParser(description="Plan or explicitly apply a reproducible Gaming Console setup to installed Arch Linux")
    parser.add_argument("--profile", type=Path, default=PROFILE_DEFAULT)
    parser.add_argument("--binary", type=Path, default=BINARY_DEFAULT)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--apply", action="store_true")
    mode.add_argument("--stage", type=Path)
    arguments = parser.parse_args()
    profile = load_profile(arguments.profile)
    if arguments.apply:
        apply(profile, arguments.binary.resolve())
    elif arguments.stage:
        root = arguments.stage.resolve()
        if root == Path("/"):
            raise ValueError("Stage into a separate directory")
        installation = [REPOSITORY / "scripts/install.sh"]
        if profile["autologin"]:
            installation.extend(["--autologin", profile["user"]])
        installation.append(arguments.binary.resolve())
        run(installation, env={**os.environ, "DESTDIR": str(root)})
        write_user_configuration(profile, root)
        print("Staged project files only; no packages, users, containers or services changed.")
    else:
        print(json.dumps({"mode": "plan", "profile": profile, "files": render_configuration(profile), "actions": ["Install/upgrade reviewed Arch packages (pacman prompts)", "Create regular user if absent; reserve non-overlapping rootless Podman IDs", "Install dedicated session and seed missing user configuration", "Prepare Steam 2 when requested (downloads container/client)", "Enable only requested services for the next boot; never start/restart/reboot", "Keep NetworkManager, SSH, controller remapping and existing desktop configuration unchanged"]}, indent=2))


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        sys.exit(str(error))
