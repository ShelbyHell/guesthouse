use super::*;
use crate::disk_image::disk_size_gib;
use crate::iso::stand_in::{make_iso, wim};
use crate::machine::{LegacyWindows, load};

#[test]
fn new_detects_older_windows_and_eject_keeps_its_hardware() {
    let scratch = Scratch::new();
    let mut context = scratch_context(&scratch);
    context.paths.firmware.vars = scratch.path("no-ovmf");
    context.paths.firmware.vars_secure = scratch.path("no-secure-ovmf");
    let xp = make_iso(
        &scratch,
        "xp",
        &[
            ("WIN51", b"disc"),
            ("WIN51IP", b"edition"),
            ("I386/TXTSETUP.SIF", b"setup"),
            ("I386/SETUPLDR.BIN", b"loader"),
        ],
    );
    let data = wim(&["Windows 7 Professional"], 7601, 9);
    let seven = make_iso(&scratch, "seven", &[("sources/install.wim", &data)]);
    for (name, disc, profile, sizes) in
        [("XP", xp, LegacyWindows::Xp, (1, 1, 16.0)), ("Seven", seven, LegacyWindows::Seven, (2, 2, 40.0))]
    {
        let id = name.to_lowercase();
        let (out, result) = said(&context, &format!("new {name} --iso {disc}"));
        assert_eq!(result, Ok(()), "{out}");
        assert!(out.contains(profile.name()) && out.contains("BIOS") && out.contains("by hand"));
        let machine = load(&context, &id).unwrap();
        assert_eq!(machine.legacy_windows, Some(profile));
        assert_eq!(machine.cores, sizes.0.min(crate::host::physical_cores(&context.cpus)));
        assert_eq!(machine.ram_gib, sizes.1);
        assert_eq!(disk_size_gib(&machine.disk).unwrap(), sizes.2);
        assert!(machine.vars.is_empty() && !machine.tpm && !machine.installing);
        assert_eq!(said(&context, &format!("set {id} iso none")).1, Ok(()));
        let machine = load(&context, &id).unwrap();
        assert!(machine.iso.is_empty());
        assert_eq!(machine.legacy_windows, Some(profile));
        let (_, result) = said(&context, &format!("new Invalid --iso {disc} --kind windows"));
        assert!(super::making_tests::failure_of(result).contains("plain VM"));
    }
}
