//! One normal form for an address, and the hash of it.
//!
//! Sites, people's addresses and the copies tickets keep all hash through
//! here, so two records of the same address written differently ("12 High
//! St" and "12 high street") compare equal. The hash decides "jobs at this
//! address", "the site has moved" and "geocode again, the text changed".
//!
//! The hash is `v1:` and the hex SHA-256 of the normal form. The prefix names
//! the rules below: a later change to them gets a new prefix, and a job
//! rehashes stored rows, so a hash is only ever compared with one made by
//! the same rules ([`is_current`]).
//!
//! The rules (`v1`), applied to each field:
//! - accents folded (é to e) and lower case;
//! - full stops and apostrophes dropped ("W.A." is "wa", "St Mary's" is
//!   "st marys");
//! - anything else but letters, digits, `/`, `-` and `&` becomes a space;
//!   spaces collapse, and none are kept beside `/` or `-` ("3 / 12" is
//!   "3/12");
//! - in the street, a unit and a level take one form however they were
//!   written: "Unit 3, 12", "U3 12", "Apt 3, 12", "12 ... Apt 3" and "3/12"
//!   are all "3/12", and "Level 3", "Lvl 3", "L3" and "Floor 3" are all
//!   "level 3", written first ("level 3 3/12 ..."). The designators are the
//!   ones WoopWoop's parser reads: unit, u, apartment, apt, flat, suite,
//!   ste, shop, villa, townhouse and room for a unit; level, lvl, l, floor
//!   and fl for a level. A unit and a level stay different things;
//! - in the street, a common street type written short is written in full
//!   ("st" is "street", "tce" is "terrace"), wherever it stands;
//! - the region is its code where the country's packs have one: Australian
//!   states and territories, US states, Canadian provinces and territories
//!   (English and French names) and New Zealand regions (ISO 3166-2 codes),
//!   so "Western Australia" is "wa" and "Québec" is "qc";
//! - the postcode loses its spaces ("SW1A 2AA" is "sw1a2aa");
//! - the country is its ISO code when it reads as one ("Australia" is
//!   "au"), else its folded text.
//!
//! Nothing else is guessed. A unit's number is kept as written ("3" and
//! "03" differ), and a ground floor written "G" isn't read as a level.

use sha2::{Digest, Sha256};
use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

use super::{country_code, AddressFields};

/// The rules this module applies, as the hash's prefix.
pub const HASH_VERSION: &str = "v1";

/// Street types written short, and in full. Matched on whole words.
const STREET_TYPES: &[(&str, &str)] = &[
    ("aly", "alley"),
    ("ave", "avenue"),
    ("av", "avenue"),
    ("blvd", "boulevard"),
    ("bvd", "boulevard"),
    ("cct", "circuit"),
    ("cir", "circle"),
    ("cl", "close"),
    ("cres", "crescent"),
    ("crs", "crescent"),
    ("ct", "court"),
    ("crt", "court"),
    ("dr", "drive"),
    ("drv", "drive"),
    ("esp", "esplanade"),
    ("gdns", "gardens"),
    ("gr", "grove"),
    ("gve", "grove"),
    ("hts", "heights"),
    ("hwy", "highway"),
    ("ln", "lane"),
    ("pde", "parade"),
    ("pkwy", "parkway"),
    ("pky", "parkway"),
    ("pl", "place"),
    ("rd", "road"),
    ("sq", "square"),
    ("st", "street"),
    ("tce", "terrace"),
    ("terr", "terrace"),
    ("trl", "trail"),
    ("wy", "way"),
];

/// Words that name a unit, as WoopWoop's parser reads them.
const UNIT_WORDS: &[&str] = &[
    "unit",
    "u",
    "apartment",
    "apt",
    "flat",
    "suite",
    "ste",
    "shop",
    "villa",
    "townhouse",
    "room",
];

/// Words that name a level, as WoopWoop's parser reads them.
const LEVEL_WORDS: &[&str] = &["level", "lvl", "l", "floor", "fl"];

/// Region names, folded, and their codes: Australian states and territories,
/// US states, district and territories, Canadian provinces and territories in
/// English and French, and New Zealand regions by ISO 3166-2. No name here
/// is also another region's name, so the table needs no country.
const REGIONS: &[(&str, &str)] = &[
    // Australia
    ("australian capital territory", "act"),
    ("new south wales", "nsw"),
    ("northern territory", "nt"),
    ("queensland", "qld"),
    ("south australia", "sa"),
    ("tasmania", "tas"),
    ("victoria", "vic"),
    ("western australia", "wa"),
    // United States
    ("alabama", "al"),
    ("alaska", "ak"),
    ("arizona", "az"),
    ("arkansas", "ar"),
    ("california", "ca"),
    ("colorado", "co"),
    ("connecticut", "ct"),
    ("delaware", "de"),
    ("district of columbia", "dc"),
    ("washington dc", "dc"),
    ("florida", "fl"),
    ("georgia", "ga"),
    ("hawaii", "hi"),
    ("idaho", "id"),
    ("illinois", "il"),
    ("indiana", "in"),
    ("iowa", "ia"),
    ("kansas", "ks"),
    ("kentucky", "ky"),
    ("louisiana", "la"),
    ("maine", "me"),
    ("maryland", "md"),
    ("massachusetts", "ma"),
    ("michigan", "mi"),
    ("minnesota", "mn"),
    ("mississippi", "ms"),
    ("missouri", "mo"),
    ("montana", "mt"),
    ("nebraska", "ne"),
    ("nevada", "nv"),
    ("new hampshire", "nh"),
    ("new jersey", "nj"),
    ("new mexico", "nm"),
    ("new york", "ny"),
    ("north carolina", "nc"),
    ("north dakota", "nd"),
    ("ohio", "oh"),
    ("oklahoma", "ok"),
    ("oregon", "or"),
    ("pennsylvania", "pa"),
    ("rhode island", "ri"),
    ("south carolina", "sc"),
    ("south dakota", "sd"),
    ("tennessee", "tn"),
    ("texas", "tx"),
    ("utah", "ut"),
    ("vermont", "vt"),
    ("virginia", "va"),
    ("washington", "wa"),
    ("west virginia", "wv"),
    ("wisconsin", "wi"),
    ("wyoming", "wy"),
    ("puerto rico", "pr"),
    ("guam", "gu"),
    ("us virgin islands", "vi"),
    ("american samoa", "as"),
    ("northern mariana islands", "mp"),
    // Canada
    ("alberta", "ab"),
    ("british columbia", "bc"),
    ("colombie-britannique", "bc"),
    ("manitoba", "mb"),
    ("new brunswick", "nb"),
    ("nouveau-brunswick", "nb"),
    ("newfoundland and labrador", "nl"),
    ("newfoundland", "nl"),
    ("terre-neuve-et-labrador", "nl"),
    ("nova scotia", "ns"),
    ("nouvelle-ecosse", "ns"),
    ("northwest territories", "nt"),
    ("territoires du nord-ouest", "nt"),
    ("nunavut", "nu"),
    ("ontario", "on"),
    ("prince edward island", "pe"),
    ("ile-du-prince-edouard", "pe"),
    ("quebec", "qc"),
    ("pq", "qc"),
    ("saskatchewan", "sk"),
    ("yukon", "yt"),
    // New Zealand
    ("northland", "ntl"),
    ("auckland", "auk"),
    ("waikato", "wko"),
    ("bay of plenty", "bop"),
    ("gisborne", "gis"),
    ("hawkes bay", "hkb"),
    ("taranaki", "tki"),
    ("manawatu-whanganui", "mwt"),
    ("manawatu whanganui", "mwt"),
    ("manawatu-wanganui", "mwt"),
    ("wellington", "wgn"),
    ("tasman", "tas"),
    ("nelson", "nsn"),
    ("marlborough", "mbh"),
    ("west coast", "wtc"),
    ("canterbury", "can"),
    ("otago", "ota"),
    ("southland", "stl"),
    ("chatham islands", "cit"),
];

/// An address in its normal form, field by field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalAddress {
    pub street: String,
    pub locality: String,
    pub region: String,
    pub postcode: String,
    pub country: String,
}

impl NormalAddress {
    /// Whether nothing but (at most) a country is left: no address to hash.
    pub fn is_empty(&self) -> bool {
        self.street.is_empty()
            && self.locality.is_empty()
            && self.region.is_empty()
            && self.postcode.is_empty()
    }

    /// The hash of this normal form, `v1:<hex sha256>`. `None` when there's
    /// no address.
    pub fn hash(&self) -> Option<String> {
        if self.is_empty() {
            return None;
        }
        // Fields can't hold a newline once normal, so the join is unambiguous.
        let text = [
            self.street.as_str(),
            &self.locality,
            &self.region,
            &self.postcode,
            &self.country,
        ]
        .join("\n");
        let digest = Sha256::digest(text.as_bytes());
        Some(format!("{HASH_VERSION}:{}", hex::encode(digest)))
    }
}

/// Fold accents and case, drop full stops and apostrophes, and keep only
/// letters, digits, `/`, `-` and `&`, single-spaced, with no space beside
/// `/` or `-`.
fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut pending_space = false;
    for c in text.nfkd().filter(|c| !is_combining_mark(*c)) {
        for c in c.to_lowercase() {
            if matches!(c, '.' | '\'' | '\u{2019}' | '\u{02bc}') {
                continue;
            }
            if c.is_alphanumeric() || c == '&' {
                if pending_space && !out.is_empty() && !out.ends_with(['/', '-']) {
                    out.push(' ');
                }
                pending_space = false;
                out.push(c);
            } else if c == '/' || c == '-' {
                pending_space = false;
                if out.ends_with(' ') {
                    out.pop();
                }
                out.push(c);
            } else {
                pending_space = true;
            }
        }
    }
    out
}

/// Which kind of subaddress a designator word names.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Designator {
    Unit,
    Level,
}

fn designator(word: &str) -> Option<Designator> {
    if UNIT_WORDS.contains(&word) {
        Some(Designator::Unit)
    } else if LEVEL_WORDS.contains(&word) {
        Some(Designator::Level)
    } else {
        None
    }
}

/// "u3" or "l2": a unit or level written as one word, as WoopWoop reads it.
fn glued(word: &str) -> Option<(Designator, &str)> {
    let (kind, rest) = match word.as_bytes().first()? {
        b'u' => (Designator::Unit, &word[1..]),
        b'l' => (Designator::Level, &word[1..]),
        _ => return None,
    };
    (!rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit())).then_some((kind, rest))
}

fn starts_with_digit(word: &str) -> bool {
    word.as_bytes().first().is_some_and(u8::is_ascii_digit)
}

/// What can follow a designator: a number ("3", "3b", "3/12") or one letter.
fn is_subaddress_value(word: &str) -> bool {
    starts_with_digit(word) || (word.len() == 1 && word.bytes().all(|b| b.is_ascii_alphabetic()))
}

/// Record a unit or level, keeping the first one written.
fn put(kind: Designator, value: &str, level: &mut Option<String>, unit: &mut Option<String>) {
    let slot = match kind {
        Designator::Unit => unit,
        Designator::Level => level,
    };
    slot.get_or_insert_with(|| value.to_string());
}

/// The street with its unit and level in one form: `level <l> <u>/<number>
/// <street>`, each part present only when written. Designators count only
/// before the house number, or as the last two words ("12 Main St Apt 4");
/// anything that doesn't fit that shape is left as written.
fn subaddress(words: &[&str]) -> Vec<String> {
    let (mut level, mut unit) = (None, None);

    // Designators before the house number.
    let mut i = 0;
    while i < words.len() {
        if let Some((kind, value)) = glued(words[i]) {
            put(kind, value, &mut level, &mut unit);
            i += 1;
            continue;
        }
        let (Some(kind), Some(value)) = (designator(words[i]), words.get(i + 1).copied()) else {
            break;
        };
        if !is_subaddress_value(value) {
            break;
        }
        if value.contains('/') {
            // "Unit 3/12": the slash form already carries unit and number.
            i += 1;
            break;
        }
        put(kind, value, &mut level, &mut unit);
        i += 2;
    }
    let mut rest: Vec<&str> = words[i..].to_vec();
    if i > 0 && !rest.first().is_some_and(|w| starts_with_digit(w)) {
        // Designators not followed by a number: not a subaddress after all.
        return words.iter().map(|w| (*w).to_string()).collect();
    }

    // A designator and its value as the last two words, after the street.
    if rest.len() >= 4 && starts_with_digit(rest[0]) {
        let (word, value) = (rest[rest.len() - 2], rest[rest.len() - 1]);
        if let Some(kind) = designator(word) {
            if is_subaddress_value(value) && !value.contains('/') {
                put(kind, value, &mut level, &mut unit);
                rest.truncate(rest.len() - 2);
            }
        }
    }

    let mut out = Vec::with_capacity(rest.len() + 2);
    if let Some(level) = level {
        out.push(format!("level {level}"));
    }
    let mut rest = rest.into_iter();
    match (unit, rest.next()) {
        (None, Some(first)) => out.push(first.to_string()),
        (Some(unit), Some(first)) => {
            let number = first.split_once('/').map_or(first, |(_, n)| n);
            out.push(format!("{unit}/{number}"));
        }
        (Some(unit), None) => out.push(format!("unit {unit}")),
        (None, None) => {}
    }
    out.extend(rest.map(str::to_string));
    out
}

fn street(text: &str) -> String {
    let folded = fold(text);
    let words: Vec<&str> = folded.split(' ').filter(|w| !w.is_empty()).collect();
    subaddress(&words)
        .into_iter()
        .map(|word| {
            STREET_TYPES
                .iter()
                .find(|(short, _)| *short == word)
                .map_or(word.clone(), |(_, full)| (*full).to_string())
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn region(text: &str) -> String {
    let folded = fold(text);
    REGIONS
        .iter()
        .find(|(name, _)| *name == folded)
        .map_or(folded, |(_, code)| (*code).to_string())
}

fn postcode(text: &str) -> String {
    fold(text).replace(' ', "")
}

fn country(text: &str) -> String {
    match country_code(text) {
        Some(code) => code.to_ascii_lowercase(),
        None => fold(text),
    }
}

/// The normal form of an address.
pub fn normalise(address: &AddressFields) -> NormalAddress {
    NormalAddress {
        street: street(&address.street),
        locality: fold(&address.locality),
        region: region(&address.region),
        postcode: postcode(&address.postcode),
        country: country(address.country.as_deref().unwrap_or("")),
    }
}

/// The address's hash, `v1:<hex sha256>`, or `None` when it has no text.
pub fn address_hash(address: &AddressFields) -> Option<String> {
    normalise(address).hash()
}

/// The rules version a stored hash was made with (`v1`).
pub fn hash_version(hash: &str) -> Option<&str> {
    hash.split_once(':').map(|(version, _)| version)
}

/// Whether a stored hash was made by these rules. One that wasn't must be
/// rehashed from its text before it's compared.
pub fn is_current(hash: &str) -> bool {
    hash_version(hash) == Some(HASH_VERSION)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fields(
        street: &str,
        locality: &str,
        region: &str,
        postcode: &str,
        country: &str,
    ) -> AddressFields {
        AddressFields {
            street: street.into(),
            locality: locality.into(),
            region: region.into(),
            postcode: postcode.into(),
            country: (!country.is_empty()).then(|| country.into()),
        }
    }

    #[test]
    fn the_same_address_written_differently_hashes_the_same() {
        let a = fields("100 St Georges Tce", "Perth", "WA", "6000", "Australia");
        for b in [
            fields("100 st georges terrace", "PERTH", "wa", "6000", "AU"),
            fields("  100  St. Georges Tce. ", "Perth", "WA", " 6000 ", "au"),
            fields(
                "100 Street Georges Terrace",
                "Perth,",
                "W.A.",
                "6000",
                "AUS",
            ),
        ] {
            assert_eq!(address_hash(&a), address_hash(&b), "{b:?}");
        }
    }

    #[test]
    fn units_ranges_and_accents_fold() {
        assert_eq!(fold("3 / 12 High St"), "3/12 high st");
        assert_eq!(fold("12 - 14 Smith Rd"), "12-14 smith rd");
        assert_eq!(fold("Rue de l'Église"), "rue de leglise");
        assert_eq!(fold("St Mary\u{2019}s, W.A."), "st marys wa");
        assert_eq!(fold("Ōtautahi"), "otautahi");
        assert_eq!(fold("Smith & Sons, Level 2"), "smith & sons level 2");
        assert_eq!(
            address_hash(&fields(
                "Unit 3, 12 Rue Saint-Denis",
                "Montréal",
                "QC",
                "H2X 3K8",
                "Canada"
            )),
            address_hash(&fields(
                "unit 3 12 rue saint - denis",
                "montreal",
                "qc",
                "h2x3k8",
                "CA"
            )),
        );
    }

    /// The v1 equivalence table: every way of writing a street on a row
    /// normalises to the form beside it, so they all hash the same.
    const STREETS: &[(&[&str], &str)] = &[
        (
            &[
                "3/12 Smith St",
                "Unit 3, 12 Smith St",
                "U3 12 Smith St",
                "U 3, 12 Smith Street",
                "Apt 3, 12 Smith St",
                "Apartment 3 12 Smith St",
                "Flat 3, 12 Smith St",
                "Suite 3, 12 Smith St",
                "Shop 3, 12 Smith St",
                "12 Smith St Unit 3",
                "12 Smith St, Apt 3",
                "Unit 3/12 Smith St",
                "3 / 12 Smith St.",
            ],
            "3/12 smith street",
        ),
        (
            &[
                "Level 3, 100 St Georges Tce",
                "L3 100 St Georges Tce",
                "L 3, 100 St Georges Terrace",
                "Lvl 3, 100 St Georges Tce",
                "Floor 3, 100 St Georges Tce",
                "100 St Georges Tce, Level 3",
            ],
            "level 3 100 street georges terrace",
        ),
        (
            &[
                "Level 2, Suite 5, 100 Collins St",
                "Suite 5, Level 2, 100 Collins St",
                "L2 5/100 Collins St",
            ],
            "level 2 5/100 collins street",
        ),
        (&["Unit B, 7 High St", "B/7 High St"], "b/7 high street"),
        (
            &["350 5th Ave Suite 3000", "Suite 3000, 350 5th Ave"],
            "3000/350 5th avenue",
        ),
        // Not subaddresses: left as written.
        (&["12 Shop Lane"], "12 shop lane"),
        (&["12 Flat Rock Rd"], "12 flat rock road"),
        (&["L Street NW"], "l street nw"),
        (&["Shop 5 Westfield Centre"], "shop 5 westfield centre"),
    ];

    /// Region names and their codes.
    const REGION_FORMS: &[(&[&str], &str)] = &[
        (
            &["WA", "W.A.", "Western Australia", "western  australia"],
            "wa",
        ),
        (&["NSW", "N.S.W.", "New South Wales"], "nsw"),
        (&["VIC", "Victoria"], "vic"),
        (&["QLD", "Queensland"], "qld"),
        (&["ACT", "Australian Capital Territory"], "act"),
        (&["NY", "New York"], "ny"),
        (&["DC", "District of Columbia", "Washington DC"], "dc"),
        (&["QC", "Québec", "Quebec", "PQ"], "qc"),
        (&["BC", "British Columbia", "Colombie-Britannique"], "bc"),
        (
            &["PE", "Prince Edward Island", "Île-du-Prince-Édouard"],
            "pe",
        ),
        (&["AUK", "Auckland"], "auk"),
        (&["HKB", "Hawke's Bay", "Hawkes Bay"], "hkb"),
        (&["MWT", "Manawatū-Whanganui", "Manawatu Whanganui"], "mwt"),
        // A region outside the tables keeps its folded text.
        (&["Greater London"], "greater london"),
    ];

    #[test]
    fn the_v1_equivalence_table_holds() {
        for (written, normal) in STREETS {
            for w in *written {
                assert_eq!(street(w), *normal, "{w}");
            }
        }
        for (written, code) in REGION_FORMS {
            for w in *written {
                assert_eq!(region(w), *code, "{w}");
            }
        }
        // Whole rows: units, levels and regions together.
        let base = fields(
            "Unit 3, 12 Smith St",
            "Perth",
            "Western Australia",
            "6000",
            "Australia",
        );
        for same in [
            fields("3/12 Smith St", "PERTH", "WA", "6000", "AU"),
            fields("U3 12 Smith Street", "Perth", "W.A.", " 6000", "aus"),
        ] {
            assert_eq!(address_hash(&base), address_hash(&same), "{same:?}");
        }
    }

    #[test]
    fn a_unit_and_a_level_stay_different() {
        let hash = |street: &str| address_hash(&fields(street, "Perth", "WA", "6000", "AU"));
        assert_ne!(
            hash("Unit 3, 100 St Georges Tce"),
            hash("Level 3, 100 St Georges Tce")
        );
        assert_ne!(hash("3/100 St Georges Tce"), hash("4/100 St Georges Tce"));
        assert_ne!(hash("3/100 St Georges Tce"), hash("100 St Georges Tce"));
        assert_ne!(
            hash("Level 3, 100 St Georges Tce"),
            hash("100 St Georges Tce")
        );
    }

    #[test]
    fn street_types_are_written_in_full_wherever_they_stand() {
        assert_eq!(street("100 St Georges Tce"), "100 street georges terrace");
        assert_eq!(
            street("1600 Pennsylvania Ave NW"),
            "1600 pennsylvania avenue nw"
        );
        assert_eq!(street("Stanley Street"), "stanley street");
    }

    #[test]
    fn different_places_hash_differently() {
        let base = fields("12 High St", "Windsor", "VIC", "3181", "AU");
        for other in [
            fields("14 High St", "Windsor", "VIC", "3181", "AU"),
            fields("12 High St", "Prahran", "VIC", "3181", "AU"),
            fields("3/12 High St", "Windsor", "VIC", "3181", "AU"),
            fields("12 High St", "Windsor", "VIC", "3181", "NZ"),
            fields("12 High St", "Windsor", "VIC", "3181", ""),
        ] {
            assert_ne!(address_hash(&base), address_hash(&other), "{other:?}");
        }
    }

    #[test]
    fn the_hash_is_versioned_and_stable() {
        let hash =
            address_hash(&fields("12 High St", "Windsor", "VIC", "3181", "AU")).expect("hash");
        assert!(hash.starts_with("v1:"));
        assert_eq!(hash.len(), 3 + 64);
        assert_eq!(hash_version(&hash), Some("v1"));
        assert!(is_current(&hash));
        assert!(!is_current("v0:abc"));
        assert!(!is_current("abc"));
        // Pinned: a change to the rules must change the prefix, not this.
        assert_eq!(
            hash,
            format!(
                "v1:{}",
                hex::encode(Sha256::digest(
                    "12 high street\nwindsor\nvic\n3181\nau".as_bytes()
                ))
            )
        );
    }

    #[test]
    fn no_address_has_no_hash() {
        assert_eq!(address_hash(&fields("", "", "", "", "")), None);
        assert_eq!(address_hash(&fields(" , ", "", "", "", "Australia")), None);
    }
}
