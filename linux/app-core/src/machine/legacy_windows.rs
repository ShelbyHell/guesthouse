//! Settings that would replace the hardware an older Windows was installed with.

use super::{Kind, MAX_DRIVES, Machine};

/// PIIX IDE has four places: the disk, the CD and two additional drives.
const LEGACY_EXTRA_DRIVES: usize = 2;

impl Machine {
    pub fn max_drives(&self) -> usize {
        if self.legacy_windows.is_some() { LEGACY_EXTRA_DRIVES } else { MAX_DRIVES }
    }

    pub(super) fn legacy_windows_problems(&self) -> Vec<String> {
        if self.legacy_windows.is_none() {
            return Vec::new();
        }
        let mut found = Vec::new();
        if self.kind != Kind::Plain || self.installing {
            found.push("Windows XP and Windows 7 are installed by hand in a plain VM.".to_owned());
        }
        if !self.vars.is_empty() || self.tpm || self.nvme || self.virtio_disk {
            found.push("Windows XP and Windows 7 use BIOS and IDE, without UEFI, TPM or NVMe.".to_owned());
        }
        if self.linux_gpu || self.macos() || self.android() {
            found.push(
                "The Windows compatibility profile cannot be combined with another guest's GPU.".to_owned(),
            );
        }
        found
    }
}
