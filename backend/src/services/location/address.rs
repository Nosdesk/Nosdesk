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
//! - in the street, a common street type written short is written in full
//!   ("st" is "street", "tce" is "terrace"), wherever it stands;
//! - the postcode loses its spaces ("SW1A 2AA" is "sw1a2aa");
//! - the country is its ISO code when it reads as one ("Australia" is
//!   "au"), else its folded text.
//!
//! Nothing else is guessed: a state written in full and as a code, or a unit
//! written "Unit 3, 12" and "3/12", are different text and hash differently.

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

fn street(text: &str) -> String {
    fold(text)
        .split(' ')
        .map(|word| {
            STREET_TYPES
                .iter()
                .find(|(short, _)| *short == word)
                .map_or(word, |(_, full)| full)
        })
        .collect::<Vec<_>>()
        .join(" ")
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
        region: fold(&address.region),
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
