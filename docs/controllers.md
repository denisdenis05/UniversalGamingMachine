# Controllers and global PS

Production uses gilrs on Linux evdev, with libudev hotplug and SDL-compatible mappings. Linux's existing Sony driver supplies USB/Bluetooth DualSense support. Orbit does not pair devices or implement a driver. Pair Bluetooth in your normal desktop or with the existing BlueZ tooling before using the dedicated session.

| Physical DualSense | gilrs mapping              | Shell action                                  |
| ------------------ | -------------------------- | --------------------------------------------- |
| Cross              | South                      | Confirm, rising edge only                     |
| Circle             | East                       | Cancel / current tab                          |
| L1 / R1            | LeftTrigger / RightTrigger | Previous / next tab, rising edge only         |
| D-pad              | DPadLeft/Right/Up/Down     | Spatial navigation with repeat                |
| Left stick         | LeftStickX / LeftStickY    | Spatial navigation with hysteresis            |
| PS                 | Mode / Linux BTN_MODE      | Home; global utility required while unfocused |

Native input is gated on actual window focus. Background events are drained. After returning or reconnecting, release the buttons and center the stick before another action is accepted. This prevents a held Cross from launching twice. With several connected controllers, a single active pad is selected per frame; the global recipe below targets one selected physical DualSense. Broader multi-controller global interception is not implemented.

## Native DualSense features and current target mode

The target now uses direct native DualSense input. The global evsieve hook and experimental InputPlumber service are disabled, the blanket Sony hidraw restriction is removed, and the `enable-global-home` marker is backed up outside the user configuration. Steam has normal access to the Sony raw HID device for gyro/touch/rumble and other supported native features. The shell still uses gilrs for ordinary navigation while focused. **Global PS return is deferred at the user's request**; use Super+Home to return to the shell without stopping games.

InputPlumber 0.85 was evaluated as a full-feature replacement, with a Guide-to-F13 profile and a virtual ds5 target. It created a virtual device but failed to attach the physical Sony hidraw source on this target. It was disabled and the experimental configuration removed rather than leaving controls routed to an incomplete device. No claim is made that this integration works here. The package can remain installed but inactive. A later implementation must validate physical-source matching, gyro data, output reports and PS filtering before enabling it.

## Legacy evsieve global home setup (loses Sony features)

The existing evsieve utility performs an exclusive **evdev** grab and forwards ordinary buttons/axes to a virtual gamepad, withholding only the hook's PS event. No custom global background listener is included. This configuration has a tradeoff: evsieve does not forward force feedback, so rumble/adaptive effects through this virtual route are not promised. Steam also reads the physical controller through hidraw, which bypasses an evdev grab. The opt-in installer therefore installs `71-gaming-console-home-isolation.rules`, after Valve's rules and before the seat ACL rule. It removes uaccess and sets root-only access on **DualSense/Edge hidraw nodes only**. Steam must then use the forwarded evdev pad, where PS is withheld. Keyboard, mouse and other controller hidraw nodes are untouched. This applies outside the gaming session too while the rule is installed; uninstall it to restore direct Sony HID access. No Steam configuration/authentication files are edited. Gyro, adaptive triggers and other Sony-specific raw HID features are unavailable through the forwarded route.

1. Install [evsieve](https://github.com/KarsMulder/evsieve) using its upstream Arch instructions/AUR packaging. Review the package as normal. Ensure `evsieve`, `swaymsg` and `udevadm` are in the user service PATH. Load the standard uinput module (`sudo modprobe uinput`) if `/dev/uinput` is absent. If needed, use Arch's standard modules-load configuration to load it at boot.
2. Install the optional narrowly scoped event access/symlink rule, active-seat uinput access and DualSense raw HID isolation:

   ```sh
   sudo ./scripts/install-controller-access.sh
   ```

   Reconnect the controller and re-login. The rule matches only Sony DualSense/Edge **gamepad event nodes**, not touchpads, motion sensors, keyboards or all input devices. It creates `/dev/input/gaming-console-dualsense` for USB or Bluetooth input vendor/product attributes. Actual Bluetooth udev attributes must be checked on the target machine. `TAG+="uaccess"` grants the active seat user access; remote/non-seat sessions may not receive it. uinput access lets that user create virtual input devices; this is an explicit opt-in permission, never world-writable access or membership in the broad `input` group. If an existing remapping solution already provides appropriate access, use that rather than duplicate rules.

3. If the symlink is unavailable, identify the main event node with `udevadm info --query=property --name=/dev/input/eventN` and a tool such as `evtest`. Confirm `ID_INPUT_JOYSTICK=1`, Sony identity and `BTN_MODE`. Prefer a stable `/dev/input/by-id/...-event-joystick` path. Create `$XDG_CONFIG_HOME/gaming-console/controller.env` (default `~/.config/gaming-console/controller.env`):

   ```ini
   GAMING_CONSOLE_CONTROLLER=/dev/input/by-id/your-actual-controller-event-joystick
   ```

   This is a systemd EnvironmentFile, with a literal path, not a shell script. Do not select a keyboard, touchpad or sensor node. Both the script's gamepad check and the supplied udev rule narrow the scope. A different USB/Bluetooth path needs updating unless the shared udev symlink works. The current symlink chooses one controller when several are connected.

4. In **each** Steam environment, disable **Guide Button Focuses Steam** and **Enable Guide Button Chords for controllers**, where present. Disable the in-game overlay for the applicable environment if Guide still opens it. UI wording changes between Steam releases; inspect the actual settings. Keep ordinary Steam Input mappings as desired. Another globally configured remapper must not also own this controller.
5. Opt in before entering Gaming Console:

   ```sh
   mkdir -p "${XDG_CONFIG_HOME:-$HOME/.config}/gaming-console"
   touch "${XDG_CONFIG_HOME:-$HOME/.config}/gaming-console/enable-global-home"
   systemctl --user daemon-reload
   ```

   On the next gaming-session startup, Sway starts `gaming-console-home.service`. When configuring from inside that session, run `systemctl --user start gaming-console-home.service`. It retries every three seconds until the selected device is present. Startup ignores missing-unit `reset-failed` errors so an unloaded optional unit cannot prevent the shortcut service from starting. The utility uses `persist=exit`; systemd's `Restart=always` recreates the virtual device after a disconnect. This avoids stale virtual pads and the observed `persist=reopen` failure when uaccess permissions arrive after the node. `--block ff` removes unsupported force-feedback capabilities: otherwise gilrs/other clients can block uploading an effect that evsieve cannot service.

The hook calls `/usr/local/libexec/gaming-console-home`, which focuses Orbit using both the actual GTK Wayland app ID `gaming-console` and the configured identifier `org.gamingconsole.shell`. No process is killed. Other gameplay input goes to the virtual gamepad. Use Super+Home as the independent keyboard recovery path. Never test exclusivity based on seeing Orbit alone: verify that Steam's overlay and Guide chords did not also trigger.

Disable the hook using `systemctl --user stop gaming-console-home.service`, remove `enable-global-home`, and reconnect the controller if applications retain an old device handle. The optional udev rules can be removed separately from `/etc/udev/rules.d/70-gaming-console-controller.rules` and `/etc/udev/rules.d/71-gaming-console-home-isolation.rules`; reload rules and re-login/reconnect. No runtime application requires root.

## Physical acceptance checklist — not performed here

- USB and Bluetooth: detect, disconnect, reconnect, suspend/resume and change transport.
- Confirm BTN_MODE, both shoulders and stick directions using actual mapped devices.
- Hold Cross: launch once; release then press: allow a subsequent action.
- Switch away: gameplay controls must not move shell tabs or trigger launchers.
- From Steam Big Picture and a fullscreen game, press PS once: Orbit appears, game continues, no Steam overlay/Guide chord appears.
- Hold Cross while pressing PS: no accidental relaunch until release.
- Verify ordinary buttons/axes in a real game through evsieve; explicitly assess loss of rumble and any hidraw duplicate-device behavior.
- Verify the utility starts with no controller connected and recovers when connected.
- Verify device access as a normal active-seat user, with no root process or broad input permissions.

These are integration acceptance gates, not tests that can be replaced by a simulated browser gamepad. If the forwarding/hidraw tradeoff is unacceptable, keep the hook disabled and evaluate the more complete InputPlumber integration described in the research; this implementation does not claim that it already exists.

## Connected over Bluetooth but no Linux input device

On the target's BlueZ 5.88, the log reported `hidp_send_message() BT socket write error: Resource temporarily unavailable (11)`. The DualSense remained connected at the Bluetooth level while its UHID input device disappeared. This matches [BlueZ issue 1740](https://github.com/bluez/bluez/issues/1740). The target now uses BlueZ's existing kernel HIDP transport (`UserspaceHID=false`), rather than the failing userspace transport. No custom Bluetooth implementation is involved.

For this specific symptom, `sudo ./scripts/configure-bluetooth-hid.sh` loads the standard `hidp` module and updates `/etc/bluetooth/input.conf`, preserving a backup. It does not restart Bluetooth. Applying it requires restarting Bluetooth and reconnecting the controller; this temporarily disconnects Bluetooth devices. This setting affects Classic Bluetooth HID devices on that PC, so it is an explicit troubleshooting step, not part of default installation. Restore `/etc/bluetooth/input.conf.gaming-console-backup` and restart Bluetooth to undo it.

To inspect the same native mapping used by the shell without grabbing devices, build/run `cargo run --manifest-path src-tauri/Cargo.toml --example controller-diagnostic`. It prints pad identity, initial state and events for 12 seconds. Optional kernel-level forwarding regression: install python-evdev, grant the existing active-seat uinput ACL, then run `EVSIEVE=/path/to/evsieve python3 scripts/check-forwarding.py`. It creates only temporary generic test devices, checks that gameplay buttons pass through and PS alone is withheld, verifies FF is absent, and checks disconnect termination. It does not emulate Bluetooth radio behavior.

## PS flicker / Steam panel conflict

On the target, Steam's `controller_ui.txt` recorded Guide events even though the forwarding test confirmed PS was withheld from the virtual gamepad. Steam's raw HID access, granted by its standard controller udev rules, bypassed the evdev grab. The opt-in raw HID isolation rule above closes that second input route. Reconnect after installation: permission changes cannot revoke already-open device handles. A single PS press is sufficient; double pressing cannot solve two applications reacting to the same physical input.

The home helper successfully focused the existing shell, and a compositor screenshot confirmed its complete screen rendered after Steam had been foregrounded. No shell or Steam restart was needed to establish that the shell itself was still alive. The grey panel observed during the focus conflict must not be treated as proof of a shell crash.
