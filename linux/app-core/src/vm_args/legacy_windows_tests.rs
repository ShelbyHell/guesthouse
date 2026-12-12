use super::*;
use crate::disk_image::backing::BackingFile;
use crate::machine::{Drive, ExtraDisk, Kind, Machine};
use crate::network::Mode;
use crate::slots;
use crate::testing::{Scratch, scratch_context};
use crate::vm_args::{QemuJail, drive_rules, nic, throwaway_disk};
use guesthouse_jail::Grant;
use serde_json::Value;
use std::path::PathBuf;

fn machine(profile: LegacyWindows) -> Machine {
    Machine {
        kind: Kind::Plain,
        legacy_windows: Some(profile),
        cores: 2,
        ram_gib: 2,
        ..Machine::new("old-windows", "Old Windows", "/m/disk.qcow2", "")
    }
}

fn plan(machine: &Machine, iso: &str) -> (Scratch, VmPlan) {
    let scratch = Scratch::new();
    let context = scratch_context(&scratch);
    let boot = Boot::Plain { iso: iso.to_owned() };
    (scratch, VmPlan::new(&context, machine, boot, slots::first(), 0))
}

fn value<'a>(arguments: &'a [String], flag: &str) -> &'a str {
    let at = arguments.iter().position(|word| word == flag).unwrap();
    &arguments[at + 1]
}

#[test]
fn both_installers_get_bios_ide_uhci_and_a_compatible_cpu() {
    for profile in [LegacyWindows::Xp, LegacyWindows::Seven] {
        let (_scratch, plan) = plan(&machine(profile), "/discs/old,windows.iso");
        let args = plan.qemu_arguments();
        drive_rules::check(&args);
        nic::assert_user_networks_keep_off_host_loopback(&args);
        assert_eq!(value(&args, "-machine"), "pc,accel=kvm,usb=on,hpet=off");
        assert_eq!(value(&args, "-cpu"), "qemu64");
        assert_eq!(value(&args, "-smp"), "2,sockets=1,cores=2");
        for device in [
            "usb-tablet,bus=usb-bus.0",
            "ide-hd,bus=ide.0,unit=0,drive=hd0,bootindex=1",
            "ide-cd,bus=ide.1,unit=0,drive=cd0,bootindex=0",
        ] {
            assert!(args.iter().any(|arg| arg == device), "{device}: {args:?}");
        }
        assert!(value(&args, "-drive").contains("format=raw"));
        assert!(value(&args, "-drive").contains("file=/discs/old,,windows.iso"));
        assert!(value(&args, "-nic").contains("model=rtl8139"));
        assert_eq!(value(&args, "-display"), "dbus,p2p=yes");
        for absent in ["pflash", "tpm", "nvme", "virtio", "xhci", "hv-", "gpupv", "ahci"] {
            assert!(!args.iter().any(|arg| arg.contains(absent)), "{absent}: {args:?}");
        }
        let sound = if profile == LegacyWindows::Xp { "AC97," } else { "hda-output," };
        assert!(args.iter().any(|arg| arg.starts_with(sound)));
    }
}

#[test]
fn ejecting_the_disc_leaves_the_same_hardware_and_an_empty_tray() {
    let (_scratch, with) = plan(&machine(LegacyWindows::Xp), "/discs/xp.iso");
    let without = VmPlan { boot: Boot::Plain { iso: String::new() }, ..with.clone() };
    let mut before = with.qemu_arguments();
    let after = without.qemu_arguments();
    let at = before.iter().position(|word| word == "-drive").unwrap() + 1;
    assert_eq!(after[at], "if=none,id=cd0,media=cdrom,readonly=on");
    before[at] = after[at].clone();
    assert_eq!(before, after);
    drive_rules::check(&after);
}

#[test]
fn every_network_mode_keeps_isolation_with_pci_network_cards() {
    for mode in [Mode::Nat, Mode::None, Mode::Bridged] {
        for passt in [false, true] {
            let machine = Machine { network_mode: mode, ..machine(LegacyWindows::Seven) };
            let (_scratch, mut plan) = plan(&machine, "");
            plan.network.passt = mode == Mode::Nat && passt;
            let args = plan.qemu_arguments();
            nic::assert_user_networks_keep_off_host_loopback(&args);
            let second =
                args.iter().any(|arg| arg.starts_with("rtl8139,netdev=link,") && arg.contains("bus=pci.0,"));
            assert_eq!(second, mode == Mode::Bridged || (mode == Mode::Nat && passt));
            assert!(!args.iter().any(|arg| arg.contains("bus=pcie.0")));
        }
    }
}

#[test]
fn host_drives_and_virtual_disks_share_the_two_free_ide_places() {
    let machine = Machine {
        drives: vec![Drive::new("usb-Disk")],
        extra_disks: vec![ExtraDisk { path: "/m/extra.qcow2".into() }],
        ..machine(LegacyWindows::Xp)
    };
    let (_scratch, plan) = plan(&machine, "");
    let args = plan.qemu_arguments();
    drive_rules::check(&args);
    assert!(args.contains(&"ide-hd,bus=ide.0,unit=1,drive=drive1".to_owned()));
    assert!(args.contains(&"ide-hd,bus=ide.1,unit=1,drive=extra1".to_owned()));
}

#[test]
fn a_host_system_drive_stays_ide_and_is_handed_over_without_opening_an_image() {
    let machine = Machine {
        system_drive: Some(Drive::new("usb-System")),
        drives: vec![Drive::new("usb-Extra")],
        ..machine(LegacyWindows::Seven)
    };
    let (_scratch, plan) = plan(&machine, "");
    let args = plan.qemu_arguments();
    drive_rules::check(&args);
    assert!(value(&args, "-blockdev").starts_with("driver=host_device,node-name=hd0,filename=/dev/fdset/"));
    assert!(args.iter().any(|arg| arg.contains("opaque=guesthouse-system-drive:old-windows:usb-System")));
    assert!(args.contains(&"ide-hd,bus=ide.0,unit=0,drive=hd0,bootindex=1".to_owned()));
    assert!(args.contains(&"ide-hd,bus=ide.0,unit=1,drive=drive1".to_owned()));
    assert!(!args.iter().any(|arg| arg.contains("disk.qcow2")));
}

#[test]
fn disk_backing_and_flush_rules_apply_to_bios_guests_too() {
    let (_scratch, plan) = plan(&machine(LegacyWindows::Seven), "");
    let layered = VmPlan {
        backing_files: vec![BackingFile { path: "/base.qcow2".into(), format: "qcow2".into() }],
        ..plan
    };
    let node: Value = serde_json::from_str(value(&layered.qemu_arguments(), "-blockdev")).unwrap();
    assert_eq!(node["backing"]["file"]["filename"], "/base.qcow2");
    assert!(node["backing"]["backing"].is_null());
    assert_eq!(node["cache"]["no-flush"], false);
    let temporary = VmPlan { throwaway: Some(layered.disk.clone()), disk: throwaway_disk(), ..layered };
    let args = temporary.qemu_arguments();
    drive_rules::check(&args);
    let node: Value = serde_json::from_str(value(&args, "-blockdev")).unwrap();
    assert_eq!(node["file"]["filename"], throwaway_disk());
    assert_eq!(node["backing"]["file"]["filename"], "/m/disk.qcow2");
    assert_eq!(node["cache"]["no-flush"], true);
    assert!(args.iter().any(|arg| arg.contains("opaque=guesthouse-throwaway:")));
}

#[test]
fn a_bios_guests_jail_grants_its_disc_and_bios_files_without_uefi_paths() {
    let (_scratch, plan) = plan(&machine(LegacyWindows::Xp), "/discs/xp.iso");
    let plan = VmPlan { qemu_files: Some(PathBuf::from("/p/pc-bios")), ..plan };
    let jail = QemuJail {
        launcher: "/p/guesthouse-jail".into(),
        namespaces: false,
        qemu_sandbox: true,
        sound_socket: None,
        backing_files: Vec::new(),
    };
    let grants = plan.qemu_jail_plan(&jail);
    assert!(grants.paths.contains(&(Grant::Read, PathBuf::from("/discs/xp.iso"))));
    assert!(grants.paths.contains(&(Grant::Read, PathBuf::from("/p/pc-bios"))));
    assert!(!grants.paths.iter().any(|(_, path)| path.as_os_str().is_empty()
        || path == &plan.firmware.code
        || path == &plan.firmware.code_secure));
}
