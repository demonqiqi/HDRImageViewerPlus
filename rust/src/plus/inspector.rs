//! Map the upstream inspector's two flags and four stable expander IDs to viewer.ini.
//! The per-photo long filename toggle and comparison EXIF panel are deliberately transient.
use std::collections::BTreeMap;

const FILE: u8 = 1 << 0;
const EXIF: u8 = 1 << 1;
const DIAGNOSTICS: u8 = 1 << 5;
const GROUPS: [(&str, u8); 4] = [
    ("FileExpander", FILE),
    ("HdrInfoExpander", 1 << 2),
    ("CompanionVideoExpander", 1 << 3),
    ("DisplayModeExpander", 1 << 4),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Sections(pub(super) u8);

impl Default for Sections {
    fn default() -> Self {
        Self(FILE | EXIF)
    }
}

impl Sections {
    pub(crate) fn exif(self) -> bool {
        self.0 & EXIF != 0
    }

    pub(crate) fn diagnostics(self) -> bool {
        self.0 & DIAGNOSTICS != 0
    }

    pub(crate) fn details(self) -> BTreeMap<&'static str, bool> {
        GROUPS
            .into_iter()
            .map(|(id, bit)| (id, self.0 & bit != 0))
            .collect()
    }

    pub(crate) fn capture(
        &mut self,
        details: &BTreeMap<&'static str, bool>,
        exif: bool,
        diagnostics: bool,
    ) -> bool {
        let previous = *self;
        let mut set = |bit: u8, open: bool| {
            if open {
                self.0 |= bit;
            } else {
                self.0 &= !bit;
            }
        };
        set(EXIF, exif);
        set(DIAGNOSTICS, diagnostics);
        for (id, bit) in GROUPS {
            if let Some(&open) = details.get(id) {
                set(bit, open);
            }
        }
        *self != previous
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_file_and_exif_start_open() {
        let sections = Sections::default();
        assert!(sections.exif());
        assert!(!sections.diagnostics());
        for (id, open) in sections.details() {
            assert_eq!(open, id == "FileExpander");
        }
    }

    #[test]
    fn every_combination_survives_rebuilding_the_inspector() {
        for bits in 0..64 {
            let original = Sections(bits);
            let mut details = original.details();
            details.insert("FileName", true);
            let mut saved = Sections::default();
            saved.capture(&details, original.exif(), original.diagnostics());
            assert_eq!(saved, original);
            details.remove("FileName");
            assert!(!saved.capture(&details, original.exif(), original.diagnostics()));
        }
    }
}
