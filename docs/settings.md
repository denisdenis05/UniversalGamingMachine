# Connection settings

The Settings screen now provides Wi-Fi and Bluetooth connections using the existing system services. It never installs services, changes their startup policy, replaces Ethernet configuration, or requests root privileges.

## Linux prerequisites

- Wi-Fi: NetworkManager with `nmcli`, a Wi-Fi adapter, and permission for the active local user to manage connections. NetworkManager is **optional**. If the machine currently uses systemd-networkd for Ethernet, retain that configuration; choose deliberately which service should manage a Wi-Fi interface before enabling NetworkManager. Do not have two services manage the same interface.
- Bluetooth: BlueZ, `bluetoothctl` from Arch's `bluez-utils`, a working Bluetooth adapter, and a running system BlueZ service. Bluetooth audio continues to use PipeWire/WirePlumber.
- Permission decisions remain with the services and the existing system Polkit policy. The app does not grant itself permissions or run `sudo`.

An unavailable tool or service appears as an explanation in the appropriate Settings section. The rest of the app remains usable. Development in a browser displays the native-runtime requirement instead of simulated networks or devices.

## Controller use

Select Settings, then Wi-Fi, Bluetooth, or About. `Scan devices` refreshes Wi-Fi discovery and runs Bluetooth discovery for eight seconds. Enable the corresponding radio first if it is off.

Choose a Wi-Fi network. WPA personal networks show a controller-operated password keyboard: D-pad or stick moves focus, Cross selects, Circle cancels. Uppercase, symbols, Space, Delete, Show/Hide, Connect, and Back are available. Plain open networks connect directly. Selecting the connected Wi-Fi network disconnects that Wi-Fi interface. Ethernet is never disconnected by this action. Saved profiles are maintained by NetworkManager under stable `gaming-console-wifi-<BSSID>` names.

Choose a Bluetooth device to pair/trust/connect, or to connect an existing paired device. Selecting a connected device disconnects it. To discover DualSense, hold Create + PS until the light flashes. If you disconnect your only input device, a keyboard or another controller is needed to reconnect it.

The initial Bluetooth adapter supports Just Works / NoInputNoOutput pairing, including DualSense. Devices requiring PIN entry, passkey display, or numeric confirmation need an existing system Bluetooth agent; the app reports pairing failure rather than automatically approving confirmation. Enterprise Wi-Fi (802.1X), WEP, hidden SSID entry, certificates, and advanced network profiles require an existing system network tool. They are not represented as working in this initial screen.

## Architecture and security

`src-tauri/src/settings.rs` exposes only typed snapshot and connection actions. It uses `Command` with separate arguments, never shell strings. Device addresses are validated and Wi-Fi targets are matched against the system's current AP list. Mutating operations are serialized and bounded by timeouts; commands run on Tauri's blocking pool rather than its UI thread.

Wi-Fi secrets cross Tauri IPC in memory and enter `nmcli connection up` through `passwd-file /dev/stdin`. They never appear in process arguments, temporary files, logs, or returned subprocess error text. NetworkManager handles normal profile and secret persistence. The password keyboard masks the value until Show is explicitly selected and discards it when closed.

The frontend uses the same shared Focusable components and design tokens as the shell. Its password dialog establishes a spatial-navigation focus boundary and consumes tab-switch/back actions until closed.

## Dependency decisions and references

No additional framework or daemon was introduced. NetworkManager's maintained `nmcli` exposes escaped machine-readable output, Wi-Fi scanning, radio controls, saved profiles, and a password-file mechanism. BlueZ's maintained `bluetoothctl` provides discovery and pairing through the existing Bluetooth stack. Both are already packaged for Arch; neither is bundled with the executable. NetworkManager and BlueZ are GPL-2.0-or-later projects; this app invokes their external utilities.

Primary references:

- [NetworkManager nmcli reference](https://networkmanager.pages.freedesktop.org/NetworkManager/NetworkManager/nmcli.html), including terse escaping and `connection up ... passwd-file`.
- [BlueZ bluetoothctl reference](https://github.com/bluez/bluez/blob/master/doc/bluetoothctl.rst), including pairing, trust, and connections.
- [NetworkManager repository](https://gitlab.freedesktop.org/NetworkManager/NetworkManager).
- [BlueZ repository](https://github.com/bluez/bluez).

## Verification limits

Parser and typed-action tests cover escaped SSIDs/MAC addresses, malformed input, exact BlueZ status fields, and rejection of arbitrary command actions. Build checks cover both frontend and native adapters. Physical Wi-Fi association, radio state, permission policy, and Bluetooth pairing must be checked on the target machine. No SSH or target service changes are part of this implementation.
