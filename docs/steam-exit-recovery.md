# Returning after Steam exits

The shell remains on `1:console` while a launcher opens on `2:steam-1` or
`3:steam-2`. Closing the foreground Steam client can leave its workspace empty;
Sway then shows the session background. A background shell does not receive a
process-exit notification that automatically gives it focus.

`src-tauri/src/lifecycle.rs` uses the existing **swayipc** dependency to subscribe
to Sway window events. After a close it allows 250 ms for replacement windows,
then reads the current tree and focused workspace. It focuses the existing shell
only when the closed window belonged to that same, currently focused launcher
workspace and **no window remains there**. Floating dialogs, games, and other
applications count as remaining windows. Closing a background client does not
switch away from another workspace. Queued closes preserve their original
workspace even if the latest tree already omits several closing windows.

Shell identification accepts `gaming-console` and `org.gamingconsole.shell`
Wayland app IDs and the equivalent XWayland classes. An ambiguous shell match is
left alone. Focus uses Sway's exact container ID; no application is relaunched or
terminated. IPC disconnects are retried. Outside Sway this integration is disabled.

The launcher subprocess is deliberately not the lifecycle authority: Steam and
external account launchers can hand off to another process and exit immediately.

This policy covers the session's built-in Steam workspaces. Custom placement onto
other workspace names requires a corresponding policy update. There is a small
normal IPC query/command interval; a simultaneous user workspace switch can race
with focus. No compositor/window manager is implemented here.

Sources: [Sway IPC protocol](https://man.archlinux.org/man/sway-ipc.7.en) and
[swayipc Connection API](https://docs.rs/swayipc/latest/swayipc/struct.Connection.html).

Unit coverage checks last-window exit, remaining/replacement windows, background
exits, unrelated closes, missing/ambiguous shell identification, and Wayland/X11
identity. Real Steam exit and Sway graphical behavior require a session integration
test; this change was developed locally without SSH or remote modifications.
