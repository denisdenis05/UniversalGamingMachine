#!/usr/bin/env python3
"""Exercise the actual production WebKit/Tauri command boundary with harmless launchers.
Requires tauri-driver and WebKitWebDriver. No source changes or dev server.
"""
import base64
import json
import http.client
import os
from pathlib import Path
import shutil
import signal
import socket
import subprocess
import tempfile
import time
import urllib.error
import urllib.request

repo = Path(__file__).resolve().parent.parent
driver = os.environ.get("TAURI_DRIVER", "tauri-driver")

def free_port():
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]

with tempfile.TemporaryDirectory(prefix="gaming-console-native-") as temporary:
    root = Path(temporary)
    binary = root / "gaming-console"
    shutil.copy2(repo / "src-tauri/target/release/gaming-console", binary)
    config_dir = root / "config/gaming-console"
    config_dir.mkdir(parents=True)
    marker = root / "launched"
    close_marker = root / "closed"
    library_marker = root / "library-launched"
    secret_marker = root / "test-password-pipe"
    receiver_marker = root / "receiver-active"
    receiver_preferences = root / "data/gaming-console/localsend/org.localsend.localsend_app/shared_preferences.json"
    receiver_preferences.parent.mkdir(parents=True)
    receiver_preferences.write_text(json.dumps({"flutter.ls_security_context": "fixture identity"}))
    launcher = root / "launcher"
    launcher.write_text('#!/bin/sh\nprintf "%s" "$1:$DRI_PRIME" > "$2"\n')
    launcher.chmod(0o755)
    # Second launcher deliberately fails, exercising the real native error path.
    (config_dir / "config.toml").write_text(
        f'[[steam]]\nname="Denis"\nprogram={json.dumps(str(launcher))}\n'
        f'args=["denis",{json.dumps(str(marker))}]\n[steam.env]\nDRI_PRIME="pci-0000_03_00_0!"\n'
        f'[steam.force_close]\nprogram="/usr/bin/touch"\nargs=[{json.dumps(str(close_marker))}]\n'
        '[[steam]]\nname="Alex"\nprogram="/bin/false"\nargs=[]\n'
    )
    (config_dir / "library.toml").write_text(
        f'[[entries]]\nid="native-fixture"\ntitle="Native fixture"\nsource="steam2"\nprogram={json.dumps(str(launcher))}\n'
        f'args=["library",{json.dumps(str(library_marker))}]\n'
    )
    media_directory = root / "Games"
    media_directory.mkdir()
    image_contents = root / "image-contents"
    image_contents.mkdir()
    (image_contents / "SYSTEM.CNF").write_text("BOOT2 = cdrom0:\\SLUS_123.45;1\nVER = 1.00\nVMODE = NTSC\n")
    (image_contents / "SLUS_123.45").write_text("synthetic executable fixture")
    emulator_image = media_directory / "misleading-xbox.iso"
    subprocess.run(["genisoimage", "-quiet", "-o", str(emulator_image), str(image_contents)], check=True)
    stable_timestamp = time.time() - 10
    os.utime(emulator_image, (stable_timestamp, stable_timestamp))
    emulator_marker = root / "emulator-launch"
    emulator_launcher = root / "emulator-launcher"
    emulator_launcher.write_text('#!/bin/sh\nprintf "%s" "$1:$DRI_PRIME" > "$2"\n')
    emulator_launcher.chmod(0o755)
    (config_dir / "emulators.toml").write_text(
        f'roots=[{json.dumps(str(media_directory))}]\noptical_discs=false\ndetector="/missing-test-rpcli"\n'
        '[environment]\nDRI_PRIME="native-arc-test"\n'
        f'[engines.ps2]\nprogram={json.dumps(str(emulator_launcher))}\n'
        f'arguments=["{{content}}",{json.dumps(str(emulator_marker))}]\n'
    )
    # Native command adapters execute harmless stand-ins. Never mutate the host radios.
    mocks = root / "mocks"
    mocks.mkdir()
    (mocks / "nmcli").write_text('''#!/bin/sh
case "$*" in
  *"radio wifi"*) printf 'enabled\\n';;
  *"device wifi list"*) printf '%s\\n' 'Test network:AA\\:BB\\:CC\\:DD\\:EE\\:FF:wlan0:80:WPA2:no:';;
  *"connection show"*) printf 'fixture-uuid\\n';;
  *"connection up"*) cat > "$GC_TEST_SECRET_MARKER";;
esac
''')
    (mocks / "bluetoothctl").write_text('''#!/bin/sh
case "$*" in
  show) printf 'Powered: yes\\n';;
  devices) printf 'Device 11:22:33:44:55:66 Native Bluetooth fixture\\n';;
  info*) printf 'Paired: no\\nConnected: no\\n';;
esac
''')
    (mocks / "systemctl").write_text('''#!/bin/sh
case "$*" in
  "--user show --property=ActiveState --value gaming-console-receiver.service")
    if [ -f "$GC_TEST_RECEIVER_MARKER" ]; then printf 'active\\n'; else printf 'inactive\\n'; fi;;
  "--user start gaming-console-receiver.service") touch "$GC_TEST_RECEIVER_MARKER";;
  "--user stop gaming-console-receiver.service") rm -f "$GC_TEST_RECEIVER_MARKER";;
  *) exit 42;;
esac
''')
    for mock in mocks.iterdir(): mock.chmod(0o755)
    notify = socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM)
    notify.bind(str(root / "notify.sock"))
    notify.settimeout(15)
    environment = os.environ.copy()
    environment["HOME"] = str(root)
    environment["GC_TEST_RECEIVER_MARKER"] = str(receiver_marker)
    environment["XDG_DATA_HOME"] = str(root / "data")
    environment["PATH"] = str(mocks) + os.pathsep + environment.get("PATH", "")
    environment["GC_TEST_SECRET_MARKER"] = str(secret_marker)
    environment["NOTIFY_SOCKET"] = str(root / "notify.sock")
    environment["XDG_CONFIG_HOME"] = str(root / "config")
    for key in ("APPDIR", "APPIMAGE", "SWAYSOCK"):
        environment.pop(key, None)
    port, native_port = free_port(), free_port()
    base = f"http://127.0.0.1:{port}"
    def request(method, path, body=None):
        data = json.dumps(body).encode() if body is not None else None
        req = urllib.request.Request(base + path, data=data, method=method, headers={"Content-Type":"application/json"})
        with urllib.request.urlopen(req, timeout=30) as response:
            result = json.load(response)["value"]
        if isinstance(result, dict) and "error" in result:
            raise RuntimeError(result)
        return result
    def until(check):
        deadline = time.monotonic() + 15
        while time.monotonic() < deadline:
            try:
                value = check()
                if value:
                    return value
            except (urllib.error.URLError, http.client.HTTPException, KeyError):
                pass
            time.sleep(.1)
        raise AssertionError("Timed out waiting for native application")
    log_path = repo / "artifacts/native-webdriver.log"
    log_path.parent.mkdir(parents=True, exist_ok=True)
    with log_path.open("w") as log:
        process = subprocess.Popen([driver,"--port",str(port),"--native-port",str(native_port),"--native-driver","/usr/bin/WebKitWebDriver"], cwd=root, env=environment, stdout=log, stderr=log, start_new_session=True)
        session = None
        try:
            def native_ready():
                with urllib.request.urlopen(f"http://127.0.0.1:{native_port}/status", timeout=2) as response:
                    return json.load(response)["value"]["ready"]
            until(native_ready)
            until(lambda: request("GET", "/status").get("ready"))
            value = request("POST", "/session", {"capabilities":{"alwaysMatch":{"tauri:options":{"application":str(binary),"args":["--windowed"]}}}})
            session = value["sessionId"]
            prefix = f"/session/{session}"
            def js(script):
                return request("POST",prefix+"/execute/sync",{"script":script,"args":[]})
            until(lambda: js('return document.querySelectorAll("[role=tab]").length===4 && document.querySelector("[role=tab]").textContent==="Steam Denis"'))
            assert b"READY=1" in notify.recv(1024)
            js('window.__TAURI_INTERNALS__.invoke("receiver_set_enabled",{enabled:true}).catch(error=>{window.receiverError=String(error)});return true')
            until(receiver_marker.exists)
            receiver_values = json.loads(receiver_preferences.read_text())
            assert receiver_values["flutter.ls_security_context"] == "fixture identity"
            assert receiver_values["flutter.ls_destination"] == str(root / "Games/Incoming")
            assert receiver_values["flutter.ls_alias"] == "Gaming Console"
            assert receiver_values["flutter.ls_quick_save"] == "on"
            assert receiver_preferences.stat().st_mode & 0o777 == 0o600
            js('window.__TAURI_INTERNALS__.invoke("receiver_set_enabled",{enabled:false});return true')
            until(lambda: not receiver_marker.exists())
            assert js('return Array.from(document.querySelectorAll("[role=tab]")).map(x=>x.textContent)') == ["Steam Denis","Steam Alex","Library","Settings"]
            js('document.querySelector("[data-focus-key=launch]").click(); return true')
            until(lambda: marker.exists())
            assert marker.read_text() == "denis:pci-0000_03_00_0!"
            until(lambda: js('return !document.querySelector(".launch-status")'))
            js('document.querySelector("[data-focus-key=tab-1]").click(); return true')
            until(lambda: js('return document.querySelector("[data-focus-key=launch]").textContent.includes("Steam Alex")'))
            js('document.querySelector("[data-focus-key=launch]").click(); return true')
            until(lambda: js('return document.querySelector("[role=alertdialog]")?.textContent.includes("launcher exited")'))
            js('document.querySelector("[data-focus-key=dismiss]").click();return true')
            until(lambda: js('return !document.querySelector("[role=alertdialog]")'))
            js('document.querySelector("[data-focus-key=tab-0]").click(); window.dispatchEvent(new KeyboardEvent("keydown", {key:"F10"}));return true')
            until(lambda: js('return document.querySelector("[data-focus-key=steam-options-force]")'))
            js('document.querySelector("[data-focus-key=steam-options-force]").click();return true')
            until(close_marker.exists)
            until(lambda: js('return !document.querySelector(".steam-options")'))
            js('document.querySelector("[data-focus-key=tab-2]").click(); return true')
            until(lambda: js('return document.querySelector("[data-focus-key=library-native-fixture]")'))
            js('document.querySelector("[data-focus-key=library-native-fixture]").click();return true')
            until(library_marker.exists)
            assert library_marker.read_text().startswith("library:")
            js('document.querySelector("[data-focus-key=tab-3]").click();return true')
            until(lambda: js('return Array.from(document.querySelectorAll("button")).some(x=>x.textContent.includes("Test network"))'))
            js('Array.from(document.querySelectorAll("button")).find(x=>x.textContent.includes("Test network")).click();return true')
            until(lambda: js('return document.querySelector("[data-focus-key=password-key-0]")'))
            js('document.querySelector("[data-focus-key=password-key-0]").click(); Array.from(document.querySelectorAll("button")).find(x=>x.textContent==="Connect").click();return true')
            until(secret_marker.exists)
            assert secret_marker.read_text() == "802-11-wireless-security.psk:1\n"
            js('document.querySelector("[data-focus-key=tab-2]").click();return true')
            until(lambda: js('return Array.from(document.querySelectorAll(".library-game")).some(element=>element.textContent.includes("misleading-xbox") && element.textContent.includes("PlayStation 2"))'))
            js('Array.from(document.querySelectorAll(".library-game")).find(element=>element.textContent.includes("misleading-xbox")).click();return true')
            until(emulator_marker.exists)
            assert emulator_marker.read_text() == f"{emulator_image}:native-arc-test"
            js('const entry=Array.from(document.querySelectorAll(".library-game")).find(element=>element.textContent.includes("misleading-xbox"));window.__TAURI_INTERNALS__.invoke("emulation_verify",{id:entry.dataset.focusKey.slice("library-".length)}).catch(error=>{window.nativeVerificationError=String(error)});return true')
            until(lambda: js('return document.querySelector("[data-focus-key=library-job]")'))
            assert not js('return window.nativeVerificationError || null')
            js('document.querySelector("[data-focus-key=library-job]").click();return true')
            until(lambda: js('return document.querySelector("#media-job-title")?.textContent.includes("verification")'))
            until(lambda: js('return document.querySelector(".media-job-message")?.textContent.includes("Verified.")'))
            assert (root / "data/gaming-console/media-checksums.json").exists()
            js('document.querySelector("[data-focus-key=media-job-back]").click();return true')
            imported_image = media_directory / "imported-while-running.iso"
            shutil.copy2(emulator_image, imported_image)
            until(lambda: js('return Array.from(document.querySelectorAll(".library-game")).some(element=>element.textContent.includes("imported-while-running"))'))
            imported_image.unlink()
            until(lambda: js('return !Array.from(document.querySelectorAll(".library-game")).some(element=>element.textContent.includes("imported-while-running"))'))
            unknown_image = media_directory / "unidentified.iso"
            unknown_image.write_text("unrecognized synthetic data")
            os.utime(unknown_image, (stable_timestamp, stable_timestamp))
            until(lambda: js('return Array.from(document.querySelectorAll(".library-game")).some(element=>element.textContent.includes("unidentified"))'))
            js('Array.from(document.querySelectorAll(".library-game")).find(element=>element.textContent.includes("unidentified")).click();return true')
            until(lambda: js('return document.querySelector("[data-focus-key=media-platform-ps2]")'))
            js('document.querySelector("[data-focus-key=media-platform-ps2]").click();return true')
            until(lambda: js('return !document.querySelector(".media-options")'))
            until(lambda: js('return Array.from(document.querySelectorAll(".library-game")).some(element=>element.textContent.includes("unidentified") && element.textContent.includes("PlayStation 2"))'))
            override_path = root / "data/gaming-console/media-overrides.json"
            assert override_path.exists()
            diagnostic_environment = {**environment, "XDG_CONFIG_HOME":str(config_dir.parent)}
            snapshot = json.loads(subprocess.check_output([str(binary), "--scan-library"], env=diagnostic_environment, text=True, timeout=30))
            assert any(game["path"] == str(unknown_image) and game["platform"] == "ps2" for game in snapshot["games"])
            print("PASS: copied native Tauri app; names/launch/close/settings; typed receiver start/stop and XDG data preferences; real ISO classification and persisted verification checksum; literal emulator launch and GPU environment; live import/removal; persisted platform override; no real emulator, radio or disc mutations")
        finally:
            if session:
                try:
                    request("DELETE",f"/session/{session}")
                except Exception:
                    pass
            os.killpg(process.pid, signal.SIGTERM)
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                os.killpg(process.pid, signal.SIGKILL)
                process.wait()
