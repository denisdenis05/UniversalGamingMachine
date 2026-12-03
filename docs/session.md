# Session operations and optional auto-login

Manual login is the default. `scripts/install.sh` registers Gaming Console and supplies a separate Sway configuration; it does not install or replace your display manager, change its default session, or enable automatic login unless explicitly passed `--autologin USER`. Test manual startup, recovery keys and controller behavior first.

## Optional SDDM auto-login example

If SDDM is already your chosen display manager, an administrator can create `/etc/sddm.conf.d/90-gaming-console-autologin.conf` with:

```ini
[Autologin]
User=your-existing-linux-user
Session=gaming-console.desktop
Relogin=false
```

Replace the username. `Session` refers to the installed file under `/usr/share/wayland-sessions`; `Relogin=false` lets exiting the gaming session return to the greeter instead of immediately logging in again. These options are documented by [SDDM's upstream configuration manual](https://github.com/sddm/sddm/blob/develop/data/man/sddm.conf.rst.in) and [configuration definitions](https://github.com/sddm/sddm/blob/develop/src/common/Configuration.h). Check the installed `man sddm.conf` for your version and review existing drop-ins for conflicting values. Restarting a display manager terminates graphical sessions, so apply this during a planned logout/reboot.

Run `sudo ./scripts/configure-autologin.sh denis` to write the drop-in without restarting SDDM. Remove that drop-in to undo automatic login. The uninstaller removes this project-owned drop-in. For another display manager, use its own documented automatic-login mechanism and select Gaming Console; do not install SDDM merely to use this shell.

## Recovery sequence

1. Press Super+Home to focus Orbit. A launched application continues running.
2. If Orbit failed, Super+Shift+R restarts its user service. After repeated failures, use Super+Enter to run `systemctl --user reset-failed gaming-console-shell.service`, inspect the journal, then restart it.
3. Super+Shift+E exits Sway. At the greeter choose your normal desktop. With SDDM's example `Relogin=false`, this remains possible even with boot auto-login enabled.
4. If graphics are unusable, Ctrl+Alt+F3 opens a TTY. Inspect `journalctl --user -u gaming-console-shell.service -b` and `journalctl --user -u gaming-console-home.service -b`. Use the correct Sway socket with `swaymsg -s /run/user/UID/sway-ipc.UID.PID.sock exit` to end that session. Do not copy the placeholder path literally.
5. A broken runtime configuration can be checked without a graphical session using `gaming-console --check-config`. Restore the example configuration or fix the reported parse error, then restart the shell.

Sway's configuration can be inspected with `sway --validate --config /usr/local/share/gaming-console/sway.conf` on the target machine. Startup errors from the session launcher are available through the display manager's normal session log; SDDM's upstream default is `~/.local/share/sddm/wayland-session.log`. The project has no custom supervisor or logging daemon.

## First-frame readiness

The native window starts hidden. React acknowledges its first committed screen through `frontend_ready`, then Rust shows/focuses the window and sends systemd `READY=1` using sd-notify. The service uses `Type=notify` with a 25-second startup timeout; existing systemd restart limits handle a startup that never becomes ready. A React rendering failure displays recovery text. A JavaScript load failure times out rather than leaving a permanently visible empty window.

On Wayland, WebKit uses `WEBKIT_DMABUF_RENDERER_FORCE_SHM=1` unless explicitly overridden. This avoids cross-GPU DMA-BUF transport on the first frame while retaining WebKit rendering. It changes only the shell process and does not disable Steam GPU acceleration. The observed target blue screen still needs a cold-login check; no compositor or session was restarted to test it.

Startup waits for an active Sway output before selecting the console workspace or starting the shell. A TV that is disconnected or powered off must become available before the UI opens; the session remains waiting instead of mapping a window without a workspace. Python 3 parses Sway’s JSON output. If Sway IPC closes during the wait, startup exits without launching the shell.
