# Windows XP and Windows 7 guests

On a Linux host, Guesthouse recognizes Windows XP and Windows 7 installation ISOs and gives them a BIOS PC with IDE storage and USB devices their installers can use. Bring your own x86 or x64 installation disc and product key. These guests install by hand in QEMU.

In the app, choose **New Machine → Windows**, select the ISO, and check that the description says **Windows XP** or **Windows 7**. Choose **Create** to start the machine and open its screen. Follow Windows Setup, selecting the machine's virtual disk as the installation destination. Press a key when the disc asks on the first boot; after Setup restarts the machine, let that prompt time out so installation continues from the disk.

Once installation finishes, eject the disc with **Storage → ISO → Eject**. The machine keeps its compatibility profile after ejecting or replacing the disc, copying, exporting and importing it.

| Guest | CPUs | RAM | Disk capacity |
| --- | --- | --- | --- |
| Windows XP | 1 | 1 GiB | 16 GiB |
| Windows 7 | 2 | 2 GiB | 40 GiB |

These are the starting sizes, limited by the host's resources. You can change them before creating the machine. The disk file starts small and grows as Windows fills it.

The hardware profile uses SeaBIOS, the i440fx/PIIX PC, IDE disks, UHCI USB, a standard VGA display and an RTL8139 network card. The main disk and CD occupy two IDE positions; up to two additional host or virtual disks share the remaining positions. Snapshots include the main virtual disk. The profile has no UEFI, Secure Boot, TPM or NVMe requirement.

GPU-PV and Guesthouse Tools are unavailable for these guests. Their display is QEMU's basic display. Guesthouse does not configure an account, install drivers, or provide its agent features such as app windows or file transfer. Additional device drivers, if needed, are installed inside Windows.

The command line creates the same machine:

```sh
guesthouse-vm new "Windows XP" --iso /path/to/xp.iso
guesthouse-vm start windows-xp
# After Windows Setup finishes:
guesthouse-vm set windows-xp iso none
```

Use the app's machine screen to complete the graphical installer. `guesthouse-vm` does not show a screen itself. Leave `--kind` at its default or use `--kind plain`; `--kind windows` asks for the modern unattended GPU-PV installation.

This profile applies to Linux hosts. The Windows HCS host and Apple silicon host do not gain XP or Windows 7 support from it. Disc detection, persistence and QEMU device configuration have automated coverage; a complete installation with a real XP or Windows 7 disc has not been verified.
