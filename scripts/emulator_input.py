#!/usr/bin/env python3
import argparse
from collections import Counter
import configparser
import ctypes
import ctypes.util
from dataclasses import asdict, dataclass
import fcntl
import hashlib
import io
import json
import os
from pathlib import Path
import shutil
import shlex
import sys
import tempfile
import tomllib

import yaml

SDL_INITIALIZE_GAMEPADS = 0x00002000
SDL_LIBRARY = "SDL3"
SONY_VENDOR = 0x054C
DUALSENSE_PRODUCTS = {0x0CE6, 0x0DF2}
PLAYSTATION2_PORTS = 2
PLAYSTATION2_SLOTS = 8
PLAYSTATION3_PLAYERS = 7
DOLPHIN_PLAYERS = 4
ARES_PLAYERS = 5
RETROARCH_PLAYERS = 16
MANAGED_BACKENDS = {
    "pcsx2-qt",
    "rpcs3",
    "retroarch",
    "dolphin-emu",
    "ares",
    "mame",
    "hatari",
    "fs-uae",
    "mednafen",
}
BUILTIN_BACKENDS = {"ppsspp", "PPSSPPSDL", "stella"}
GAME_MODE_RUNNER = "gamemoderun"
PCSX2_DISCONNECTED_CONTROLLER = "None"
INPUT_PREPARATION_BACKUP = ".before-console-input"
PCSX2_BUTTONS = {
    "Up": "DPadUp",
    "Down": "DPadDown",
    "Left": "DPadLeft",
    "Right": "DPadRight",
    "Cross": "FaceSouth",
    "Circle": "FaceEast",
    "Square": "FaceWest",
    "Triangle": "FaceNorth",
    "Select": "Back",
    "Start": "Start",
    "L1": "LeftShoulder",
    "R1": "RightShoulder",
    "L2": "+LeftTrigger",
    "R2": "+RightTrigger",
    "L3": "LeftStick",
    "R3": "RightStick",
    "LUp": "-LeftY",
    "LDown": "+LeftY",
    "LLeft": "-LeftX",
    "LRight": "+LeftX",
    "RUp": "-RightY",
    "RDown": "+RightY",
    "RLeft": "-RightX",
    "RRight": "+RightX",
    "LargeMotor": "LargeMotor",
    "SmallMotor": "SmallMotor",
}
RETROARCH_BUTTONS = {
    "b": "0",
    "a": "1",
    "y": "2",
    "x": "3",
    "select": "4",
    "start": "6",
    "l3": "7",
    "r3": "8",
    "l": "9",
    "r": "10",
    "up": "11",
    "down": "12",
    "left": "13",
    "right": "14",
}
RETROARCH_AXES = {
    "l_x_plus": "+0",
    "l_x_minus": "-0",
    "l_y_plus": "+1",
    "l_y_minus": "-1",
    "r_x_plus": "+2",
    "r_x_minus": "-2",
    "r_y_plus": "+3",
    "r_y_minus": "-3",
    "l2": "+4",
    "r2": "+5",
}
DOLPHIN_GAMECUBE = {
    "Buttons/A": "`Button S`",
    "Buttons/B": "`Button E`",
    "Buttons/X": "`Button W`",
    "Buttons/Y": "`Button N`",
    "Buttons/Z": "`Shoulder R`",
    "Buttons/Start": "Start",
    "Main Stick/Up": "`Left Y+`",
    "Main Stick/Down": "`Left Y-`",
    "Main Stick/Left": "`Left X-`",
    "Main Stick/Right": "`Left X+`",
    "C-Stick/Up": "`Right Y+`",
    "C-Stick/Down": "`Right Y-`",
    "C-Stick/Left": "`Right X-`",
    "C-Stick/Right": "`Right X+`",
    "Triggers/L": "`Shoulder L` | `Trigger L` > 0.9",
    "Triggers/R": "`Trigger R` > 0.9",
    "Triggers/L-Analog": "`Trigger L`",
    "Triggers/R-Analog": "`Trigger R`",
    "D-Pad/Up": "`Pad N`",
    "D-Pad/Down": "`Pad S`",
    "D-Pad/Left": "`Pad W`",
    "D-Pad/Right": "`Pad E`",
    "Rumble/Motor": "`Motor`",
    "Main Stick/Dead Zone": "15",
    "C-Stick/Dead Zone": "15",
}
DOLPHIN_WII = {
    "Source": "1",
    "Extension": "Nunchuk",
    "Buttons/A": "`Button S`",
    "Buttons/B": "`Trigger R`",
    "Buttons/1": "`Button W`",
    "Buttons/2": "`Button N`",
    "Buttons/-": "Back",
    "Buttons/+": "Start",
    "Buttons/Home": "Guide",
    "D-Pad/Up": "`Pad N`",
    "D-Pad/Down": "`Pad S`",
    "D-Pad/Left": "`Pad W`",
    "D-Pad/Right": "`Pad E`",
    "Nunchuk/Buttons/C": "`Shoulder L`",
    "Nunchuk/Buttons/Z": "`Trigger L`",
    "Nunchuk/Stick/Up": "`Left Y+`",
    "Nunchuk/Stick/Down": "`Left Y-`",
    "Nunchuk/Stick/Left": "`Left X-`",
    "Nunchuk/Stick/Right": "`Left X+`",
    "IR/Up": "`Right Y+`",
    "IR/Down": "`Right Y-`",
    "IR/Left": "`Right X-`",
    "IR/Right": "`Right X+`",
    "Shake/X": "`Shoulder R`",
    "Shake/Y": "`Shoulder R`",
    "Shake/Z": "`Shoulder R`",
}
ARES_BUTTONS = {
    "Pad.Up": "dpup",
    "Pad.Down": "dpdown",
    "Pad.Left": "dpleft",
    "Pad.Right": "dpright",
    "A..South": "a",
    "B..East": "b",
    "X..West": "x",
    "Y..North": "y",
    "Select": "back",
    "Start": "start",
    "L-Bumper": "leftshoulder",
    "R-Bumper": "rightshoulder",
    "L-Trigger": "lefttrigger",
    "R-Trigger": "righttrigger",
    "L-Stick..Click": "leftstick",
    "R-Stick..Click": "rightstick",
    "L-Up": "-lefty",
    "L-Down": "+lefty",
    "L-Left": "-leftx",
    "L-Right": "+leftx",
    "R-Up": "-righty",
    "R-Down": "+righty",
    "R-Left": "-rightx",
    "R-Right": "+rightx",
}


@dataclass(frozen=True)
class Controller:
    name: str
    guid: str
    vendor: int
    product: int
    player_index: int
    joystick_index: int
    same_name_index: int
    same_guid_index: int
    mapping: str

    @property
    def dualsense(self):
        return self.vendor == SONY_VENDOR and self.product in DUALSENSE_PRODUCTS


def enumerate_controllers(library_path=None, raw_joysticks=False):
    library = ctypes.CDLL(
        str(library_path)
        if library_path
        else ctypes.util.find_library(SDL_LIBRARY) or "libSDL3.so.0"
    )
    functions = {
        "SDL_SetHint": ([ctypes.c_char_p, ctypes.c_char_p], ctypes.c_bool),
        "SDL_Init": ([ctypes.c_uint32], ctypes.c_bool),
        "SDL_GetError": ([], ctypes.c_char_p),
        "SDL_GetJoysticks": (
            [ctypes.POINTER(ctypes.c_int)],
            ctypes.POINTER(ctypes.c_uint32),
        ),
        "SDL_IsGamepad": ([ctypes.c_uint32], ctypes.c_bool),
        "SDL_OpenGamepad": ([ctypes.c_uint32], ctypes.c_void_p),
        "SDL_GetGamepadName": ([ctypes.c_void_p], ctypes.c_char_p),
        "SDL_GetGamepadVendor": ([ctypes.c_void_p], ctypes.c_uint16),
        "SDL_GetGamepadProduct": ([ctypes.c_void_p], ctypes.c_uint16),
        "SDL_GetGamepadPlayerIndex": ([ctypes.c_void_p], ctypes.c_int),
        "SDL_GetGamepadMapping": ([ctypes.c_void_p], ctypes.c_void_p),
        "SDL_AddGamepadMappingsFromFile": ([ctypes.c_char_p], ctypes.c_int),
        "SDL_CloseGamepad": ([ctypes.c_void_p], None),
        "SDL_free": ([ctypes.c_void_p], None),
        "SDL_Quit": ([], None),
    }
    for name, (arguments, result) in functions.items():
        function = getattr(library, name)
        function.argtypes, function.restype = arguments, result
    if raw_joysticks:
        library.SDL_SetHint(b"SDL_JOYSTICK_HIDAPI", b"0")
    if not library.SDL_Init(SDL_INITIALIZE_GAMEPADS):
        raise RuntimeError(library.SDL_GetError().decode(errors="replace"))
    controllers = []
    names, identifiers = Counter(), Counter()
    player_indices = set()
    joystick_ids = None
    try:
        database = configuration_home() / "gaming-console/gamecontrollerdb.txt"
        if (
            database.is_file()
            and library.SDL_AddGamepadMappingsFromFile(os.fsencode(database)) < 0
        ):
            raise RuntimeError("SDL rejected gamecontrollerdb.txt")
        count = ctypes.c_int()
        joystick_ids = library.SDL_GetJoysticks(ctypes.byref(count))
        for offset in range(count.value):
            identifier = joystick_ids[offset]
            if not library.SDL_IsGamepad(identifier):
                raise RuntimeError(
                    "An attached joystick has no SDL gamepad mapping; add it to gaming-console/gamecontrollerdb.txt"
                )
            gamepad = library.SDL_OpenGamepad(identifier)
            if not gamepad:
                raise RuntimeError(library.SDL_GetError().decode(errors="replace"))
            try:
                name = library.SDL_GetGamepadName(gamepad).decode(errors="replace")
                mapping_pointer = library.SDL_GetGamepadMapping(gamepad)
                if not mapping_pointer:
                    raise RuntimeError(f"SDL has no standard mapping for {name}")
                try:
                    mapping = ctypes.string_at(mapping_pointer).decode()
                finally:
                    library.SDL_free(mapping_pointer)
                guid = mapping.split(",", 1)[0]
                player_index = library.SDL_GetGamepadPlayerIndex(gamepad)
                if player_index < 0 or player_index in player_indices:
                    player_index = next(
                        index
                        for index in range(len(player_indices) + 1)
                        if index not in player_indices
                    )
                player_indices.add(player_index)
                controllers.append(
                    Controller(
                        name,
                        guid,
                        library.SDL_GetGamepadVendor(gamepad),
                        library.SDL_GetGamepadProduct(gamepad),
                        player_index,
                        offset,
                        names[name],
                        identifiers[guid],
                        mapping,
                    )
                )
                names[name] += 1
                identifiers[guid] += 1
            finally:
                library.SDL_CloseGamepad(gamepad)
    finally:
        if joystick_ids:
            library.SDL_free(joystick_ids)
        library.SDL_Quit()
    return controllers


def bundled_sdl_library(program):
    executable = shutil.which(program)
    if executable:
        path = Path(executable)
        if path.stat().st_size < 4096:
            try:
                for line in path.read_text().splitlines():
                    arguments = shlex.split(line)
                    if len(arguments) > 1 and arguments[0] == "exec":
                        library = Path(arguments[1]).parent / "usr/lib/libSDL3.so.0"
                        if library.is_file():
                            return library
            except (UnicodeDecodeError, ValueError):
                pass
    return None


def configuration_home():
    return Path(os.environ.get("XDG_CONFIG_HOME", Path.home() / ".config"))


def read_preferences(directory):
    path = directory / "gaming-console/controllers.toml"
    preferences = tomllib.loads(path.read_text()) if path.exists() else {}
    if set(preferences) - {"preferred_devices", "disabled_backends", "ps2_multitap"}:
        raise ValueError("Unknown controller preference")
    for key in ["preferred_devices", "disabled_backends"]:
        values = preferences.get(key, [])
        if not isinstance(values, list) or not all(
            isinstance(value, str) for value in values
        ):
            raise ValueError(f"{key} must be a list of strings")
    if preferences.get("ps2_multitap", "auto") not in {
        "auto",
        "none",
        "port1",
        "port2",
        "both",
    }:
        raise ValueError("ps2_multitap must be auto, none, port1, port2 or both")
    return preferences


def ordered_controllers(controllers, preferences):
    names = preferences.get("preferred_devices", [])
    return sorted(
        controllers,
        key=lambda controller: (
            names.index(controller.name) if controller.name in names else len(names)
        ),
    )


def write_configuration(path, contents):
    if path.exists() and path.read_text() == contents:
        return
    path.parent.mkdir(parents=True, exist_ok=True)
    backup = path.with_name(path.name + INPUT_PREPARATION_BACKUP)
    if path.exists() and not backup.exists():
        shutil.copy2(path, backup)
    descriptor, temporary_name = tempfile.mkstemp(
        prefix=".console-input-", dir=path.parent
    )
    try:
        with os.fdopen(descriptor, "w") as output:
            output.write(contents)
            output.flush()
            os.fsync(output.fileno())
        os.replace(temporary_name, path)
    finally:
        Path(temporary_name).unlink(missing_ok=True)


def update_ini(path, sections):
    settings = configparser.ConfigParser(interpolation=None, strict=False)
    settings.optionxform = str
    if path.exists():
        settings.read(path)
    for name, values in sections.items():
        if not settings.has_section(name):
            settings.add_section(name)
        settings[name].update(values)
    output = io.StringIO()
    settings.write(output)
    write_configuration(path, output.getvalue())


def configure_pcsx2(directory, controllers, preferences):
    multitap = preferences.get("ps2_multitap", "auto")
    if multitap == "auto":
        multitap = (
            "both"
            if len(controllers) > ARES_PLAYERS
            else "port1" if len(controllers) > PLAYSTATION2_PORTS else "none"
        )
    slots = {
        "none": [1, 2],
        "port1": [1, 3, 4, 5, 2],
        "port2": [1, 2, 6, 7, 8],
        "both": [1, 3, 4, 5, 2, 6, 7, 8],
    }[multitap]
    indices = (
        [controller.player_index for controller in controllers]
        if controllers
        else list(range(PLAYSTATION2_PORTS))
    )
    sections = {
        "InputSources": {"SDL": "true", "SDLControllerEnhancedMode": "true"},
        "Pad": {
            "MultitapPort1": str(multitap in {"port1", "both"}).lower(),
            "MultitapPort2": str(multitap in {"port2", "both"}).lower(),
        },
    }
    for slot in range(1, PLAYSTATION2_SLOTS + 1):
        sections[f"Pad{slot}"] = {"Type": PCSX2_DISCONNECTED_CONTROLLER}
    for index in range(len(slots)):
        if len(indices) >= len(slots):
            break
        if index not in indices:
            indices.append(index)
    for slot, index in zip(slots, indices):
        sections[f"Pad{slot}"] = {
            "Type": "DualShock2",
            **{
                name: f"SDL-{index}/{binding}"
                for name, binding in PCSX2_BUTTONS.items()
            },
        }
    update_ini(directory / "PCSX2/inis/PCSX2.ini", sections)


def configure_rpcs3(directory, controllers, preferences):
    path = directory / "rpcs3/input_configs/global/Default.yml"
    settings = yaml.safe_load(path.read_text()) if path.exists() else {}
    settings = settings or {}
    if not isinstance(settings, dict):
        raise ValueError("RPCS3 input settings must be a mapping")
    dualsense_index = 0
    for player in range(PLAYSTATION3_PLAYERS):
        key = f"Player {player + 1} Input"
        if player >= len(controllers):
            settings[key] = {"Handler": "Null", "Device": "", "Config": {}}
            continue
        controller = controllers[player]
        handler = "SDL"
        device = f"{controller.name} {controller.same_name_index + 1}"
        if controller.dualsense:
            dualsense_index += 1
            handler = "DualSense"
            device = f"DualSense Pad #{dualsense_index}"
        previous = settings.get(key, {})
        settings[key] = (
            previous
            if previous.get("Handler") == handler and previous.get("Device") == device
            else {}
        )
        settings[key].update({"Handler": handler, "Device": device})
        settings[key].setdefault("Config", {})
    write_configuration(path, yaml.safe_dump(settings, sort_keys=False))


def update_flat_settings(path, values, quoted):
    remaining = dict(values)
    lines = []
    for line in path.read_text().splitlines() if path.exists() else []:
        key = line.split("=", 1)[0].strip()
        if key in values:
            if key not in remaining:
                continue
            value = remaining.pop(key)
            lines.append(f"{key} = {json.dumps(value) if quoted else value}")
        else:
            lines.append(line)
    lines.extend(
        f"{key} = {json.dumps(value) if quoted else value}"
        for key, value in remaining.items()
    )
    write_configuration(path, "\n".join(lines) + "\n")


def configure_retroarch(directory, controllers, preferences):
    autoconfiguration = directory / "retroarch/autoconfig"
    values = {
        "input_joypad_driver": "sdl2",
        "input_autodetect_enable": "true",
        "input_max_users": str(RETROARCH_PLAYERS),
        "joypad_autoconfig_dir": str(autoconfiguration),
    }
    for player in range(RETROARCH_PLAYERS):
        values[f"input_player{player + 1}_joypad_index"] = str(
            controllers[player].joystick_index if player < len(controllers) else player
        )
    update_flat_settings(directory / "retroarch/retroarch.cfg", values, quoted=True)
    for controller in controllers:
        identifier = hashlib.sha256(
            f"{controller.name}:{controller.vendor}:{controller.product}".encode()
        ).hexdigest()
        profile = {
            "input_driver": "sdl2",
            "input_device": controller.name,
            "input_vendor_id": str(controller.vendor),
            "input_product_id": str(controller.product),
            **{f"input_{name}_btn": value for name, value in RETROARCH_BUTTONS.items()},
            **{f"input_{name}_axis": value for name, value in RETROARCH_AXES.items()},
        }
        update_flat_settings(
            autoconfiguration / "sdl2" / f"gaming-console-{identifier}.cfg",
            profile,
            quoted=True,
        )


def configure_dolphin(directory, controllers, preferences):
    dolphin = directory / "dolphin-emu"
    serial_interface = {}
    for player in range(DOLPHIN_PLAYERS):
        serial_interface[f"SIDevice{player}"] = (
            "6" if player < len(controllers) else "0"
        )
    update_ini(dolphin / "Dolphin.ini", {"Core": serial_interface})
    for player, controller in enumerate(controllers[:DOLPHIN_PLAYERS]):
        device = f"SDL/{controller.same_name_index}/{controller.name}"
        update_ini(
            dolphin / "GCPadNew.ini",
            {f"GCPad{player + 1}": {"Device": device, **DOLPHIN_GAMECUBE}},
        )
        update_ini(
            dolphin / "WiimoteNew.ini",
            {f"Wiimote{player + 1}": {"Device": device, **DOLPHIN_WII}},
        )
    for player in range(len(controllers), DOLPHIN_PLAYERS):
        update_ini(
            dolphin / "WiimoteNew.ini", {f"Wiimote{player + 1}": {"Source": "0"}}
        )


def ares_binding(controller, token, sign=None):
    if token.startswith("b") and token[1:].isdigit():
        suffix = f"3/{token[1:]}"
    elif token.startswith("a") and token[1:].isdigit():
        suffix = f"0/{token[1:]}/{'Lo' if sign == '-' else 'Hi'}"
    elif token.startswith("h") and "." in token:
        hat, direction = map(int, token[1:].split("."))
        horizontal = direction in {2, 8}
        coordinate = hat * 2 + (0 if horizontal else 1)
        suffix = f"1/{coordinate}/{'Lo' if direction in {1, 8} else 'Hi'}"
    else:
        raise ValueError(f"Unsupported SDL binding for ares: {token}")
    return f"{controller.guid}/{controller.same_guid_index}/{suffix}"


def ares_arguments(controllers):
    arguments = ["--setting", "Input/Driver=SDL"]
    for player, controller in enumerate(controllers[:ARES_PLAYERS]):
        bindings = dict(
            part.split(":", 1)
            for part in controller.mapping.split(",")[2:]
            if ":" in part
        )
        for name, logical in ARES_BUTTONS.items():
            sign = logical[0] if logical.startswith(("-", "+")) else None
            key = logical[1:] if sign else logical
            token = bindings.get(key)
            if token:
                arguments.extend(
                    [
                        "--setting",
                        f"VirtualPad{player + 1}/{name}={ares_binding(controller, token, sign)}",
                    ]
                )
        arguments.extend(
            [
                "--setting",
                f"VirtualPad{player + 1}/Rumble={controller.guid}/{controller.same_guid_index}/3/0/Rumble",
            ]
        )
    return arguments


def configure_hatari(directory, controllers, preferences):
    sections = {}
    for player, port in enumerate([1, 0, 2, 3, 4, 5]):
        sections[f"Joystick{port}"] = {
            "nJoystickMode": "1" if player < len(controllers) else "0",
            "nJoyId": str(
                controllers[player].joystick_index
                if player < len(controllers)
                else player
            ),
        }
    update_ini(directory / "hatari/hatari.cfg", sections)


MEDNAFEN_BINDINGS = {
    "lynx": {
        "up": "dpup",
        "down": "dpdown",
        "left": "dpleft",
        "right": "dpright",
        "a": "a",
        "b": "b",
        "option_1": "leftshoulder",
        "option_2": "rightshoulder",
        "pause": "start",
    },
    "vb": {
        "up-l": "dpup",
        "down-l": "dpdown",
        "left-l": "dpleft",
        "right-l": "dpright",
        "up-r": "-righty",
        "down-r": "+righty",
        "left-r": "-rightx",
        "right-r": "+rightx",
        "a": "a",
        "b": "b",
        "lt": "leftshoulder",
        "rt": "rightshoulder",
        "start": "start",
        "select": "back",
    },
}
LINUX_BUTTON_FIRST = 0x100
LINUX_KEY_COUNT = 0x300
LINUX_HAT_FIRST_AXIS = 0x10


def kernel_bitmap(contents):
    bits_per_word = ctypes.sizeof(ctypes.c_ulong) * 8
    return sum(
        int(word, 16) << (index * bits_per_word)
        for index, word in enumerate(reversed(contents.split()))
    )


def linux_joysticks(sysfs_directory=Path("/sys/class/input")):
    devices = []
    identifiers = Counter()
    for path in sorted(
        sysfs_directory.glob("js*"), key=lambda path: int(path.name[2:])
    ):
        device = path / "device"
        information = [
            int((device / "id" / field).read_text().strip(), 16)
            for field in ["bustype", "vendor", "product", "version"]
        ]
        key_bits = kernel_bitmap((device / "capabilities/key").read_text())
        buttons = (
            key_bits >> LINUX_BUTTON_FIRST
            & ((1 << (LINUX_KEY_COUNT - LINUX_BUTTON_FIRST)) - 1)
        ).bit_count()
        axis_bits = kernel_bitmap((device / "capabilities/abs").read_text())
        axes = axis_bits.bit_count()
        base_identifier = (
            "".join(f"{value:04x}" for value in [*information, axes, buttons])
            + "00000000"
        )
        identifier = f"{int(base_identifier, 16) + identifiers[base_identifier]:032x}"
        identifiers[base_identifier] += 1
        if buttons:
            devices.append(
                {
                    "bus": information[0],
                    "vendor": information[1],
                    "product": information[2],
                    "identifier": identifier,
                    "hat_axis_offset": (
                        axis_bits & ((1 << LINUX_HAT_FIRST_AXIS) - 1)
                    ).bit_count(),
                }
            )
    return devices


def mednafen_binding(identifier, token, sign=None, hat_axis_offset=0):
    if token.startswith("b") and token[1:].isdigit():
        binding = f"button_{token[1:]}"
    elif token.startswith("a") and token[1:].isdigit():
        binding = f"abs_{token[1:]}{'-' if sign == '-' else '+'}"
    elif token.startswith("h") and "." in token:
        hat, direction = map(int, token[1:].split("."))
        coordinate = hat_axis_offset + hat * 2 + (1 if direction in {1, 4} else 0)
        binding = f"abs_{coordinate}{'-' if direction in {1, 8} else '+'}"
    else:
        raise ValueError(f"Unsupported SDL binding for Mednafen: {token}")
    return f"joystick 0x{identifier} {binding}"


def mednafen_arguments(directory, controllers, devices):
    controller = controllers[0]
    bus = int.from_bytes(bytes.fromhex(controller.guid[:4]), "little")
    matches = [
        device
        for device in devices
        if (device["bus"], device["vendor"], device["product"])
        == (bus, controller.vendor, controller.product)
    ]
    if controller.same_guid_index >= len(matches):
        raise ValueError(
            "Cannot match the selected controller to Mednafen's native Linux joystick"
        )
    selected_device = matches[controller.same_guid_index]
    identifier = selected_device["identifier"]
    bindings = dict(
        part.split(":", 1) for part in controller.mapping.split(",")[2:] if ":" in part
    )
    settings = []
    for module, buttons in MEDNAFEN_BINDINGS.items():
        for name, logical in buttons.items():
            sign = logical[0] if logical.startswith(("-", "+")) else None
            key = logical[1:] if sign else logical
            if key in bindings:
                settings.append(
                    f"{module}.input.builtin.gamepad.{name} {mednafen_binding(identifier, bindings[key], sign, selected_device["hat_axis_offset"])}"
                )
    path = directory / "gaming-console/emulator-input/mednafen.cfg"
    write_configuration(path, "\n".join(settings) + "\n")
    return ["-ovconfig", str(path)]


CONFIGURATORS = {
    "pcsx2-qt": configure_pcsx2,
    "rpcs3": configure_rpcs3,
    "retroarch": configure_retroarch,
    "dolphin-emu": configure_dolphin,
    "hatari": configure_hatari,
}


def prepare(backend, directory, controllers, preferences):
    if backend in preferences.get("disabled_backends", []):
        return []
    controllers = ordered_controllers(controllers, preferences)
    if not controllers and backend != "pcsx2-qt":
        return []
    if backend in CONFIGURATORS:
        CONFIGURATORS[backend](directory, controllers, preferences)
    if backend == "ares":
        return ares_arguments(controllers)
    if backend == "mame":
        return ["-joystick", "-joystickprovider", "sdlgame"]
    if backend == "fs-uae":
        arguments = []
        for controller, port in zip(controllers, [1, 0, 2, 3]):
            duplicate_suffix = (
                f" #{controller.same_name_index + 1}"
                if controller.same_name_index
                else ""
            )
            arguments.append(
                f"--joystick-port-{port}={controller.name}{duplicate_suffix}"
            )
        return arguments
    if backend == "mednafen":
        return mednafen_arguments(directory, controllers, linux_joysticks())
    return []


def require_stopped_backend(backend, process_directory=Path("/proc")):
    aliases = {
        "pcsx2-qt": {"pcsx2-qt", "pcsx2"},
        "ppsspp": {"PPSSPPSDL", "PPSSPPQt", "ppsspp"},
    }
    process_names = aliases.get(backend, {backend})
    for process in process_directory.iterdir():
        if not process.name.isdigit():
            continue
        try:
            if process.stat().st_uid == os.getuid() and (
                (process / "comm").read_text().strip() in process_names
                or (process / "exe").resolve().name in process_names
            ):
                raise RuntimeError(
                    f"Close {backend} before preparing another controller layout"
                )
        except (FileNotFoundError, PermissionError, ProcessLookupError):
            continue


def launch_command(program, arguments, find_executable=shutil.which):
    executable = find_executable(program)
    if not executable:
        raise RuntimeError(f"Emulator executable unavailable: {program}")
    performance_runner = find_executable(GAME_MODE_RUNNER)
    if performance_runner and Path(program).name != GAME_MODE_RUNNER:
        return performance_runner, [GAME_MODE_RUNNER, executable, *arguments]
    return executable, [program, *arguments]


def main():
    parser = argparse.ArgumentParser(
        description="Prepare emulator player ports using SDL's existing controller mappings"
    )
    parser.add_argument("--report", action="store_true")
    parser.add_argument("--apply", choices=sorted(MANAGED_BACKENDS))
    parser.add_argument("program", nargs="?")
    parser.add_argument("arguments", nargs=argparse.REMAINDER)
    options = parser.parse_args()
    if os.geteuid() == 0:
        parser.error("Run emulator input setup as the gaming user")
    if options.report:
        print(
            json.dumps(
                {
                    "controllers": [
                        asdict(controller)
                        for controller in enumerate_controllers(
                            bundled_sdl_library(options.program or "")
                        )
                    ],
                    "managed_backends": sorted(MANAGED_BACKENDS),
                    "builtin_backends": sorted(BUILTIN_BACKENDS),
                }
            )
        )
        return
    program = options.apply or options.program
    if not program:
        parser.error(
            "Specify --report, --apply BACKEND or an emulator program and arguments"
        )
    backend = Path(program).name
    extra_arguments = []
    if backend in MANAGED_BACKENDS:
        directory = configuration_home()
        preferences = read_preferences(directory)
        if backend not in preferences.get("disabled_backends", []):
            lock_path = directory / "gaming-console/controller-preparation.lock"
            lock_path.parent.mkdir(parents=True, exist_ok=True)
            with lock_path.open("w") as lock:
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
                database = directory / "gaming-console/gamecontrollerdb.txt"
                if database.is_file():
                    os.environ["SDL_GAMECONTROLLERCONFIG_FILE"] = str(database)
                require_stopped_backend(backend)
                extra_arguments = prepare(
                    backend,
                    directory,
                    enumerate_controllers(
                        bundled_sdl_library(program),
                        raw_joysticks=backend == "mednafen",
                    ),
                    preferences,
                )
    if not options.apply:
        executable, arguments = launch_command(
            program, [*extra_arguments, *options.arguments]
        )
        os.execv(executable, arguments)


if __name__ == "__main__":
    try:
        main()
    except Exception as error:
        print(f"Controller setup failed: {error}", file=sys.stderr)
        raise SystemExit(1)
