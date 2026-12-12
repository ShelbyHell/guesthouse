//! A BIOS PC with the IDE and USB controllers the XP and Windows 7 installers can use.

use super::arguments::{SYSTEM_NODE, words};
use super::disk_node::{DiskOptions, disk_node};
use super::qemu_jail::PID_FILE;
use super::{Boot, LegacyWindows, VmPlan};

impl VmPlan {
    pub(super) fn legacy_windows_boot(&self) -> Option<LegacyWindows> {
        matches!(self.boot, Boot::Plain { .. }).then_some(self.legacy_windows).flatten()
    }

    pub(super) fn legacy_windows_arguments(&self) -> Option<Vec<String>> {
        let windows = self.legacy_windows_boot()?;
        let Boot::Plain { iso } = &self.boot else { return None };
        let (sound, sound_id) = self.sound_backend();
        let mut arguments = self.qemu_files_arguments();
        arguments.extend(words(&[
            "-name",
            &self.name,
            "-machine",
            "pc,accel=kvm,usb=on,hpet=off",
            "-cpu",
            "qemu64",
            "-smp",
            &format!("{0},sockets=1,cores={0}", self.cores),
            "-m",
            &self.ram,
            "-rtc",
            "base=localtime,driftfix=slew",
            "-nic",
            &self.first_nic(),
            "-device",
            "usb-tablet,bus=usb-bus.0",
            "-audiodev",
            &sound,
        ]));
        match windows {
            LegacyWindows::Xp => {
                arguments.extend(words(&["-device", &format!("AC97,audiodev={sound_id}")]));
            }
            LegacyWindows::Seven => {
                arguments.extend(words(&[
                    "-device",
                    "intel-hda",
                    "-device",
                    &format!("hda-output,audiodev={sound_id}"),
                ]));
            }
        }
        let (width, height) = self.screen_size();
        arguments.extend(self.screen_arguments(width, height));
        arguments.extend(self.monitor_arguments());
        if self.passes_unix_sockets() {
            arguments.extend(words(&["-pidfile", &self.in_run_folder(PID_FILE)]));
        }
        arguments.extend(self.serial_arguments("serial.log"));
        arguments.extend(words(&["-D", &self.in_run_folder("qemu.log")]));
        arguments.extend(self.system_drive_arguments().unwrap_or_else(|| {
            let options = DiskOptions { cache: Some(self.disk_cache()), discard: false };
            words(&["-blockdev", &disk_node(SYSTEM_NODE, &self.disk, &self.disk_chain(), options)])
        }));
        arguments.extend(words(&[
            "-device",
            &format!("ide-hd,bus=ide.0,unit=0,drive=hd0,bootindex=1{}", self.disk_sectors),
            "-drive",
            &Self::cdrom("cd0", iso),
            "-device",
            "ide-cd,bus=ide.1,unit=0,drive=cd0,bootindex=0",
        ]));
        arguments.extend(self.second_nic());
        arguments.extend(self.qemu_sandbox_arguments());
        arguments.extend(self.drive_arguments());
        Some(arguments)
    }
}

#[cfg(test)]
#[path = "legacy_windows_tests.rs"]
mod tests;
