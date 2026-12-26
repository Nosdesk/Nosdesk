//! What each address pack credits, and the packs this server loaded.
//!
//! Every pack carries a notice: the wording its sources require, with their
//! licences and any use restriction (G-NAF's and the US National Address
//! Database's on mailing lists). It travels with the pack as
//! `<file>.NOTICE.txt` in the same folder, and the credits page shows the
//! notice of every pack this server searches.
//!
//! The packs Nosdesk builds are listed here too ([`KNOWN_PACKS`]), with their
//! licences and a copy of each notice (`notices/`), so a pack copied in
//! without its file still shows its notice. The file beside the pack wins: it
//! describes the build it travels with. A pack with neither still loads, and
//! is listed with no notice for the operator to add one; it is never dropped
//! or hidden.
//!
//! Nothing here restricts what a pack's data can be used for: the notices
//! are shown, never enforced.

use std::io::Read;
use std::path::Path;

use serde::Serialize;
use woopwoop::{Gazetteer, Pack};

/// What a notice file's name adds to its pack's.
pub const NOTICE_SUFFIX: &str = ".NOTICE.txt";

/// The longest notice read. Real ones are under 1 KB.
const NOTICE_MAX_BYTES: u64 = 64 * 1024;

/// A licence, as the credits page names and links it. Names are legal
/// wording and stay in English, as the map's credit does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Licence {
    pub name: &'static str,
    pub url: Option<&'static str>,
}

const GNAF_EULA: Licence = Licence {
    name: "Open G-NAF End User Licence Agreement",
    url: Some("https://data.gov.au/data/dataset/19432f89-dc3a-4ef3-b943-5326ef1dbecc/resource/09f74802-08b1-4214-a6ea-3591b2753d30/download/20160226-eula-open-g-naf.pdf"),
};
const CC_BY_4: Licence = Licence {
    name: "CC BY 4.0",
    url: Some("https://creativecommons.org/licenses/by/4.0/"),
};
const STATCAN_OPEN: Licence = Licence {
    name: "Statistics Canada Open Licence",
    url: Some("https://www.statcan.gc.ca/en/reference/licence"),
};
const OGL_YUKON: Licence = Licence {
    name: "Open Government Licence – Yukon",
    url: None,
};
const NAD: Licence = Licence {
    name: "Public domain (US National Address Database) and each source's terms",
    url: Some("https://www.transportation.gov/gis/national-address-database/national-address-database-nad-disclaimer"),
};
const ODBL: Licence = Licence {
    name: "Open Database License (ODbL) 1.0",
    url: Some("https://opendatacommons.org/licenses/odbl/1-0/"),
};
const OGL_UK: Licence = Licence {
    name: "Open Government Licence v3.0",
    url: Some("https://www.nationalarchives.gov.uk/doc/open-government-licence/version/3/"),
};

/// Where Overture lists every source behind its addresses, towns and roads.
const OVERTURE_SOURCES: &str = "https://docs.overturemaps.org/attribution/";

/// A pack Nosdesk builds, with what it credits.
#[derive(Debug, Clone, Copy)]
pub struct KnownPack {
    /// The file name packs ship under.
    pub file: &'static str,
    pub licences: &'static [Licence],
    /// Where every source is listed, for a pack whose notice names only the
    /// main ones.
    pub sources_url: Option<&'static str>,
    /// The notice it ships with, word for word.
    pub notice: &'static str,
}

/// Every pack Nosdesk builds. A pack added here needs its notice in
/// `notices/` and at least one licence; `the_known_packs_each_carry_a_notice`
/// fails otherwise.
pub const KNOWN_PACKS: &[KnownPack] = &[
    KnownPack {
        file: "au.pack",
        licences: &[GNAF_EULA],
        sources_url: None,
        notice: include_str!("notices/au.pack.NOTICE.txt"),
    },
    KnownPack {
        file: "nz.pack",
        licences: &[CC_BY_4],
        sources_url: Some(OVERTURE_SOURCES),
        notice: include_str!("notices/nz.pack.NOTICE.txt"),
    },
    KnownPack {
        file: "nz-map.pack",
        licences: &[ODBL],
        sources_url: Some(OVERTURE_SOURCES),
        notice: include_str!("notices/nz-map.pack.NOTICE.txt"),
    },
    KnownPack {
        file: "ca.pack",
        licences: &[STATCAN_OPEN, OGL_YUKON, CC_BY_4],
        sources_url: Some(OVERTURE_SOURCES),
        notice: include_str!("notices/ca.pack.NOTICE.txt"),
    },
    KnownPack {
        file: "ca-map.pack",
        licences: &[ODBL],
        sources_url: Some(OVERTURE_SOURCES),
        notice: include_str!("notices/ca-map.pack.NOTICE.txt"),
    },
    KnownPack {
        file: "us.pack",
        licences: &[NAD],
        sources_url: Some(OVERTURE_SOURCES),
        notice: include_str!("notices/us.pack.NOTICE.txt"),
    },
    KnownPack {
        file: "us-osm.pack",
        licences: &[ODBL],
        sources_url: Some(OVERTURE_SOURCES),
        notice: include_str!("notices/us-osm.pack.NOTICE.txt"),
    },
    KnownPack {
        file: "us-map.pack",
        licences: &[ODBL],
        sources_url: Some(OVERTURE_SOURCES),
        notice: include_str!("notices/us-map.pack.NOTICE.txt"),
    },
    KnownPack {
        file: "gb.pack",
        licences: &[ODBL],
        sources_url: Some(OVERTURE_SOURCES),
        notice: include_str!("notices/gb.pack.NOTICE.txt"),
    },
    KnownPack {
        file: "gb-postcodes.pack",
        licences: &[OGL_UK],
        sources_url: None,
        notice: include_str!("notices/gb-postcodes.pack.NOTICE.txt"),
    },
];

/// The pack Nosdesk builds under `file`, if any.
pub fn known(file: &str) -> Option<&'static KnownPack> {
    KNOWN_PACKS.iter().find(|k| k.file == file)
}

/// Where a loaded pack's notice came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NoticeFrom {
    /// The `<file>.NOTICE.txt` beside it.
    File,
    /// Nosdesk's copy, for a pack it builds that came without its file.
    BuiltIn,
}

/// A pack this server searches, as the credits page and Admin > Places
/// show it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PackInfo {
    pub file: String,
    /// ISO 3166 alpha-2.
    pub country: &'static str,
    /// The data it was built from, as the pack names it ("G-NAF August
    /// 2026"): its version.
    pub source: String,
    /// How many addresses it holds.
    pub addresses: usize,
    /// Empty for a pack Nosdesk doesn't build: its notice names them.
    pub licences: Vec<Licence>,
    pub sources_url: Option<&'static str>,
    /// `None` only when the pack came with no notice and Nosdesk doesn't
    /// build it.
    pub notice: Option<String>,
    pub notice_from: Option<NoticeFrom>,
}

impl PackInfo {
    /// `pack`, opened from `file` in `dir`.
    pub(super) fn read(dir: &Path, file: &str, pack: &Pack) -> Self {
        let known = known(file);
        let (notice, notice_from) = match read_notice(dir, file) {
            Some(text) => (Some(text), Some(NoticeFrom::File)),
            None => match known {
                Some(k) => (Some(tidy(k.notice)), Some(NoticeFrom::BuiltIn)),
                None => {
                    tracing::warn!(
                        "Location pack {file} has no notice: add {file}{NOTICE_SUFFIX} beside it"
                    );
                    (None, None)
                }
            },
        };
        Self {
            file: file.to_string(),
            country: pack.country().code(),
            source: pack.source().to_string(),
            addresses: pack.len(),
            licences: known.map(|k| k.licences.to_vec()).unwrap_or_default(),
            sources_url: known.and_then(|k| k.sources_url),
            notice,
            notice_from,
        }
    }
}

/// Line endings as `\n`, and no blank lines at either end.
fn tidy(text: &str) -> String {
    text.replace("\r\n", "\n").trim().to_string()
}

/// The notice beside `file` in `dir`: its text, or `None` when there's no
/// such file, it can't be read as text, or it's blank.
fn read_notice(dir: &Path, file: &str) -> Option<String> {
    let path = dir.join(format!("{file}{NOTICE_SUFFIX}"));
    let mut text = String::new();
    std::fs::File::open(&path)
        .ok()?
        .take(NOTICE_MAX_BYTES)
        .read_to_string(&mut text)
        .map_err(|e| tracing::warn!(error = %e, "Location pack {file}'s notice can't be read"))
        .ok()?;
    Some(tidy(&text)).filter(|t| !t.is_empty())
}

/// Why a pack in the folder isn't searched.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SkipReason {
    /// Built from sources nobody has cleared (`UNREVIEWED` in its name).
    Unreviewed,
    /// Not a pack, damaged, or built for another version of the geocoder.
    Unreadable,
}

/// A pack file in the folder that this server doesn't search.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SkippedPack {
    pub file: String,
    pub reason: SkipReason,
}

/// The packs folder, as this server found it at startup.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PacksFolder {
    /// `LOCATION_PACKS_DIR` isn't set.
    Unset,
    /// Set, and the folder can't be read.
    Unreadable,
    /// Read: its packs, if any, are listed.
    Read,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_known_packs_each_carry_a_notice() {
        let mut files = std::collections::HashSet::new();
        for k in KNOWN_PACKS {
            assert!(files.insert(k.file), "{} is listed twice", k.file);
            assert!(k.file.ends_with(".pack"), "{}", k.file);
            assert!(
                !k.file.to_ascii_uppercase().contains("UNREVIEWED"),
                "{} is never shipped",
                k.file
            );
            assert!(!k.notice.trim().is_empty(), "{} has no notice", k.file);
            assert!(!k.licences.is_empty(), "{} names no licence", k.file);
            for l in k.licences {
                assert!(!l.name.trim().is_empty(), "{}", k.file);
                if let Some(url) = l.url {
                    assert!(url.starts_with("https://"), "{}: {url}", k.file);
                }
            }
        }
    }

    #[test]
    fn odbl_packs_say_so_and_credit_openstreetmap() {
        for k in KNOWN_PACKS.iter().filter(|k| k.licences.contains(&ODBL)) {
            assert!(
                k.notice.contains("© OpenStreetMap contributors")
                    && k.notice.contains("Open Database License (ODbL)")
                    && k.notice.contains("https://www.openstreetmap.org/copyright"),
                "{}",
                k.file
            );
        }
    }

    #[test]
    fn mailing_restrictions_ship_with_their_packs() {
        let au = known("au.pack").expect("au.pack");
        assert!(au
            .notice
            .contains("must not be used to generate an address"));
        let us = known("us.pack").expect("us.pack");
        assert!(us.notice.contains("not intended for use as a mailing list"));
    }

    #[test]
    fn a_notice_beside_the_pack_is_read_tidied() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(
            dir.path().join("xx.pack.NOTICE.txt"),
            "\r\nLine one.\r\nLine two.\r\n\r\n",
        )
        .expect("write");
        assert_eq!(
            read_notice(dir.path(), "xx.pack").as_deref(),
            Some("Line one.\nLine two.")
        );
        std::fs::write(dir.path().join("blank.pack.NOTICE.txt"), " \n ").expect("write");
        assert_eq!(read_notice(dir.path(), "blank.pack"), None);
        assert_eq!(read_notice(dir.path(), "absent.pack"), None);
    }
}
