# technetium integration profile

These files document the actual Denis/UID-1000 machine. Review identity, PCI topology and service ownership before applying them to a different PC.

- `49-gaming-console-suspend.rules` installs to `/etc/polkit-1/rules.d/`. It permits only logind suspend/reboot and their multiple-session variants for the active local denis account. It does not bypass inhibitors or authorize power off. The deployed reboot additions returned `CanReboot=yes` from the active user service; earlier target validation covered suspend. Active user-service `CanSuspend` returned `yes`; the remote root-origin runuser call remained `challenge`.
- `72-gaming-console-bluetooth-wake.rules` installs to `/etc/udev/rules.d/`. It enables wake for Realtek USB `0bda:0852` and its USB1 root bus under PCI `0000:06:00.0`. The existing PCI wake setting was enabled already. The paired DualSense's BlueZ `WakeAllowed` property was already true. Physical wake testing was skipped at the user's request; UEFI/adapter wake behavior remains unverified.
- `90-gaming-console-memlock.conf` installs to `/etc/systemd/system/user@1000.service.d/`. It grants the existing gaming user's manager a 2 GiB locked-memory ceiling so RPCS3 can request its documented runtime allowance. Apply at next login/reboot; do not terminate a live gaming session merely to change it.

No SSH, network configuration, Sony HID transport or PS remapper is altered by these files. Existing user-session autologin and GPU launcher settings remain separate. Remove only these named files to undo their respective integrations; wake state for already-enumerated devices may require resetting it or rebooting.
