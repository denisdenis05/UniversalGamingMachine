#!/usr/bin/env python3
"""Exercise scoped close routing with mocked utilities; never signal real apps."""
import os
from pathlib import Path
import subprocess
import tempfile

helper = Path(__file__).resolve().parents[1] / "session/gaming-console-close-steam"
with tempfile.TemporaryDirectory(prefix="console-close-check-") as temporary:
    directory = Path(temporary)
    utilities = {
        "id": '#!/bin/sh\nprintf "%s\\n" "${MOCK_UID:-1000}"\n',
        "pkill": '#!/bin/sh\nprintf "%s\\n" "$@" > "$MOCK_LOG"\nexit "${MOCK_PKILL_CODE:-0}"\n',
        "podman": '''#!/bin/sh
printf '%s\n' "$*" >> "$MOCK_LOG"
case "$1" in
  container) exit "${MOCK_EXISTS_CODE:-0}" ;;
  inspect) printf '%s\n' "${MOCK_RUNNING:-true}"; exit "${MOCK_INSPECT_CODE:-0}" ;;
  kill) exit "${MOCK_KILL_CODE:-0}" ;;
  *) exit 99 ;;
esac
''',
    }
    for name, source in utilities.items():
        executable = directory / name
        executable.write_text(source)
        executable.chmod(0o755)
    logfile = directory / "calls"
    environment = {**os.environ, "PATH": f"{directory}:/usr/bin:/bin", "MOCK_LOG": str(logfile)}

    def run(profile, expected=0, **overrides):
        logfile.unlink(missing_ok=True)
        result = subprocess.run([str(helper), str(profile)], env={**environment, **overrides}, capture_output=True, text=True)
        assert result.returncode == expected, (profile, result.returncode, result.stderr)
        return logfile.read_text() if logfile.exists() else ""

    arguments = run(1).splitlines()
    assert arguments[:5] == ["--signal", "KILL", "--uid", "1000", "--ns"]
    assert arguments[5].isdigit()
    assert arguments[6:] == ["--nslist", "pid", "--exact", "steam"]
    run(1, MOCK_PKILL_CODE="1")  # already closed
    run(1, expected=2, MOCK_PKILL_CODE="2")  # malformed utility invocation must surface
    calls = run(2).splitlines()
    assert calls == [
        "container exists gaming-console-steam-2",
        "inspect --format {{.State.Running}} gaming-console-steam-2",
        "kill --signal KILL gaming-console-steam-2",
    ]
    assert "kill " not in run(2, MOCK_RUNNING="false")
    assert run(2, MOCK_EXISTS_CODE="1").splitlines() == ["container exists gaming-console-steam-2"]
    run(2, expected=125, MOCK_EXISTS_CODE="125")
    run(2, expected=125, MOCK_INSPECT_CODE="125")
    run(2, expected=125, MOCK_KILL_CODE="125")
    assert run(3, expected=2) == ""
    assert run(1, expected=1, MOCK_UID="0") == ""
print("Scoped Steam close utility checks passed (mocked; no applications killed).")
