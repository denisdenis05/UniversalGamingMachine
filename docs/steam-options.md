# Steam Options

On either Steam tab, press the DualSense **Options** button (keyboard **F10**) to
open a menu with exactly **Force close steam** and **Back**. Back is selected
initially. Circle or Options dismisses the menu; L1/R1 cannot change tabs while
it is open. Force close reports a controller-dismissible error if the configured
operation is unavailable. Repeated confirm presses do not run it twice.

The frontend sends only a predefined `force_close_steam` request and launcher
index. The native backend checks that the shell is focused, shares the launch
busy guard, then resolves the operation from trusted runtime configuration. It
never accepts executable names or commands from the frontend. A close helper is
limited to 15 seconds; timeout terminates/reaps that helper and reports an error.
User-supplied scripts should not fork uncontrolled long-lived descendants.

Each `[[steam]]` entry can include:

```toml
[steam.force_close]
program = "/absolute/path/to/close-this-environment"
args = ["literal", "arguments"]
```

This field is optional. Existing configurations and custom launchers without it
receive a clear unsupported-operation message. They are never closed by guessing
PIDs from window metadata: XWayland `_NET_WM_PID` can refer to a different PID
namespace. Config changes take effect after restarting the shell.

New defaults use `/usr/local/libexec/gaming-console-close-steam`:

- Argument `1`: procps-ng `pkill` matches **exactly** the `steam` process name,
  current real UID and the helper's host PID namespace. It excludes Steam Ale's
  private Distrobox PID namespace and does not globally kill Steam processes.
- Argument `2`: rootless Podman terminates only `gaming-console-steam-2`. This
  force-closes processes, including games, within that environment. An absent or
  stopped container is already closed and succeeds without action.

These defaults apply only to the provided host/container layout. If replacing a
launcher, replace or remove its close operation too. No close operation runs as
root; no privilege escalation or SSH is involved. Successful close returns focus
to the shell through existing Sway IPC.

The helper depends on the system's existing **procps-ng** and **Podman** utilities.
See [procps-ng command reference](https://man7.org/linux/man-pages/man1/pkill.1.html)
for UID, exact-name and namespace filters.

Validation: `python3 scripts/check-steam-close.py` mocks all signaling/container
utilities and verifies routing, namespace filters, absent/stopped behavior and
error handling. Native unit tests use harmless `test` and an owned `sleep` child
for literal arguments, missing configuration, failure and timeout. Real Steam
clients were never terminated during local testing.
