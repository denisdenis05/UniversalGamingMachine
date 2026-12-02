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
    for mock in mocks.iterdir(): mock.chmod(0o755)
    notify = socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM)
    notify.bind(str(root / "notify.sock"))
    notify.settimeout(15)
    environment = os.environ.copy()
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
            print("PASS: copied production WebKit/Tauri app; external names; real native launcher execution; real nonzero-exit dialog and dismissal; scoped force-close command; curated Library native launch; Wi-Fi password over stdin to mock nmcli; no dev server or radio mutations")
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
