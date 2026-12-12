//! The older Windows guests whose installation media need a BIOS PC and IDE storage. The profile
//! belongs to the installed guest, so it is kept even after its installation disc is removed.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LegacyWindows {
    #[serde(rename = "xp")]
    Xp,
    #[serde(rename = "7")]
    Seven,
}

impl LegacyWindows {
    pub fn name(self) -> &'static str {
        match self {
            Self::Xp => "Windows XP",
            Self::Seven => "Windows 7",
        }
    }

    /// Windows 7's original release and SP1, for either Intel architecture. The image's name can
    /// be translated, so it is not what chooses the hardware.
    pub fn from_wim(build: u32, architecture: &str) -> Option<Self> {
        (matches!(build, 7600 | 7601) && matches!(architecture, "0" | "9")).then_some(Self::Seven)
    }
}

/// XP's setup files alone are also on other NT installation discs. Require its own disc markers
/// too: Home, Professional, or Professional x64. Server 2003 has different edition markers.
pub fn xp_disc<'a>(paths: impl IntoIterator<Item = &'a str>) -> bool {
    let paths: HashSet<String> =
        paths.into_iter().map(|path| path.replace('\\', "/").to_ascii_lowercase()).collect();
    paths.contains("win51")
        && ["win51ic", "win51ip", "win51ap"].iter().any(|marker| paths.contains(*marker))
        && ["i386", "amd64"].iter().any(|folder| {
            paths.contains(&format!("{folder}/txtsetup.sif"))
                && paths.contains(&format!("{folder}/setupldr.bin"))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xp_requires_its_setup_and_edition_markers() {
        for (folder, marker) in [("I386", "WIN51IC"), ("i386", "win51ip"), ("AMD64", "WIN51AP")] {
            let setup = format!("{folder}\\TXTSETUP.SIF");
            let loader = format!("{folder}/SETUPLDR.BIN");
            assert!(xp_disc(["WIN51", marker, &setup, &loader]));
            assert!(!xp_disc([marker, &setup, &loader]));
            assert!(!xp_disc(["WIN51", marker, &setup]));
            assert!(!xp_disc(["WIN51", "WIN51IS", &setup, &loader]));
        }
    }

    #[test]
    fn only_windows_7_builds_and_intel_architectures_choose_the_profile() {
        for build in [7600, 7601] {
            for architecture in ["0", "9"] {
                assert_eq!(LegacyWindows::from_wim(build, architecture), Some(LegacyWindows::Seven));
            }
        }
        for (build, arch) in [(6002, "9"), (19045, "9"), (26100, "9"), (7601, "12"), (7601, "")] {
            assert_eq!(LegacyWindows::from_wim(build, arch), None);
        }
    }

    #[test]
    fn profiles_have_stable_saved_names() {
        for (profile, saved) in [(LegacyWindows::Xp, "\"xp\""), (LegacyWindows::Seven, "\"7\"")] {
            assert_eq!(serde_json::to_string(&profile).unwrap(), saved);
            assert_eq!(serde_json::from_str::<LegacyWindows>(saved).unwrap(), profile);
        }
    }
}
