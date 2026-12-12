use super::stand_in::{make_iso, wim};
use super::*;
use crate::defaults::{sizes_for_disc, suggested_disc_name};
use crate::testing::Scratch;

fn legacy(iso: &str, profile: LegacyWindows, sizes: (u32, u64, u32)) {
    for read in [read_iso, read_iso_for_plain_windows] {
        let found = read(iso).unwrap();
        assert_eq!(found.kind, Kind::Plain);
        assert!(found.windows_disc && found.edition.is_empty());
        assert_eq!(found.legacy_windows, Some(profile));
        assert_eq!(found.title, profile.name());
        assert_eq!(suggested_disc_name(&found, iso), profile.name());
        let defaults = sizes_for_disc(&found);
        assert_eq!((defaults.cores, defaults.ram, defaults.disk), sizes);
    }
}

#[test]
fn xp_home_professional_and_x64_are_known_by_their_contents() {
    let scratch = Scratch::new();
    for (name, marker, folder) in
        [("home", "WIN51IC", "I386"), ("pro", "win51ip", "i386"), ("x64", "WIN51AP", "AMD64")]
    {
        let setup = format!("{folder}/TXTSETUP.SIF");
        let loader = format!("{folder}/SETUPLDR.BIN");
        let iso = make_iso(
            &scratch,
            name,
            &[("WIN51", b"disc"), (marker, b"edition"), (&setup, b"setup"), (&loader, b"loader")],
        );
        legacy(&iso, LegacyWindows::Xp, (1, 1, 16));
    }
}

#[test]
fn a_name_or_an_nt_loader_alone_does_not_make_an_xp_disc() {
    let scratch = Scratch::new();
    let iso = make_iso(
        &scratch,
        "Windows-XP",
        &[
            ("WIN51", b"disc"),
            ("WIN51IS", b"edition"),
            ("I386/TXTSETUP.SIF", b"setup"),
            ("I386/SETUPLDR.BIN", b"loader"),
        ],
    );
    for read in [read_iso, read_iso_for_plain_windows] {
        let found = read(&iso).unwrap();
        assert_eq!(found.kind, Kind::Plain);
        assert!(!found.windows_disc);
        assert_eq!(found.legacy_windows, None);
    }
}

#[test]
fn windows_7_and_sp1_use_the_same_hardware_in_either_architecture() {
    let scratch = Scratch::new();
    for build in [7600, 7601] {
        for arch in [0, 9] {
            let data = wim(&["Windows 7 Домашняя расширенная", "Windows 7 Professional"], build, arch);
            let entry = if arch == 0 { "SOURCES/INSTALL.WIM" } else { "sources/install.esd" };
            let iso = make_iso(&scratch, &format!("seven-{build}-{arch}"), &[(entry, &data)]);
            legacy(&iso, LegacyWindows::Seven, (2, 2, 40));
        }
    }
}

#[test]
fn the_plain_reader_can_use_the_smaller_windows_7_boot_image() {
    let scratch = Scratch::new();
    let boot = wim(&["Microsoft Windows PE (x64)", "Microsoft Windows Setup (x64)"], 7601, 9);
    let iso =
        make_iso(&scratch, "boot", &[("sources/boot.wim", &boot), ("sources/install.wim", b"not read")]);
    assert_eq!(read_iso_for_plain_windows(&iso).unwrap().legacy_windows, Some(LegacyWindows::Seven));
}

#[test]
fn the_plain_reader_checks_the_install_image_if_the_boot_image_does_not_identify_windows_7() {
    let scratch = Scratch::new();
    let install = wim(&["Windows 7 Professional"], 7601, 9);
    for (name, boot) in [("unreadable", b"not a WIM".to_vec()), ("newer", wim(&["Windows PE"], 19045, 9))] {
        let iso = make_iso(&scratch, name, &[("sources/boot.wim", &boot), ("sources/install.wim", &install)]);
        legacy(&iso, LegacyWindows::Seven, (2, 2, 40));
    }
}

#[test]
fn modern_windows_and_unsupported_architectures_keep_their_hardware() {
    let scratch = Scratch::new();
    for (build, arch) in [(6002, 9), (19045, 9), (26300, 9), (7601, 12)] {
        let data = wim(&["Windows 11 Pro"], build, arch);
        let iso = make_iso(&scratch, &format!("other-{build}"), &[("sources/install.wim", &data)]);
        for read in [read_iso, read_iso_for_plain_windows] {
            assert_eq!(read(&iso).unwrap().legacy_windows, None);
        }
    }
}
