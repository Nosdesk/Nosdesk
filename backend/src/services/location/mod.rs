//! Geocoding inside the instance: free text, or an address's fields, to
//! places on a map, read from WoopWoop packs on local disk. Addresses never
//! leave the instance and nothing here reaches the network.
//!
//! Packs are opened once at startup from the folder `LOCATION_PACKS_DIR`
//! names. Opening a pack maps the file and reads its small tables (towns,
//! postcodes); addresses stay on disk until a search touches them. No folder,
//! or no packs in it, means geocoding is off, which is not an error.
//!
//! Each pack names its country, and the packs for one country are searched
//! together as a set: addresses first, then other address sources, then towns
//! and roads. A search runs in ONE country's set. Layering is for sources
//! within a country, never across countries: searched against every pack,
//! "100 St Georges Tce, Perth" can land in Perth, New York. The country comes
//! from [`CountryHints`] (see `country.rs`).
//!
//! The service knows nothing about where a result is kept. A caller searches,
//! gets candidates with their precision, and decides what to store.

pub mod address;
pub mod backfill;
mod country;
pub mod packs;
pub mod pin;

#[cfg(test)]
mod load;

pub use address::{address_hash, normalise, NormalAddress};
pub use country::{country_code, CountryFrom, CountryHints};
pub use packs::{PackInfo, PacksFolder, SkipReason, SkippedPack};

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use serde::Serialize;
use tokio::sync::Semaphore;
use tracing::{info, warn};
use woopwoop::{Gazetteer, Pack};

/// The setting naming the folder packs are read from.
pub const PACKS_DIR_ENV: &str = "LOCATION_PACKS_DIR";

/// The most candidates one search returns.
pub const MAX_CANDIDATES: usize = 5;

/// How exact a candidate is. Anything coarser than `House` is approximate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Precision {
    House,
    Street,
    Locality,
}

impl Precision {
    /// As stored in a record's `geocode_precision`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::House => "house",
            Self::Street => "street",
            Self::Locality => "locality",
        }
    }

    /// From a record's `geocode_precision`.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "house" => Some(Self::House),
            "street" => Some(Self::Street),
            "locality" => Some(Self::Locality),
            _ => None,
        }
    }
}

impl From<woopwoop::Precision> for Precision {
    fn from(p: woopwoop::Precision) -> Self {
        match p {
            woopwoop::Precision::House => Self::House,
            woopwoop::Precision::Street => Self::Street,
            woopwoop::Precision::Locality => Self::Locality,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Position {
    pub lat: f64,
    pub lon: f64,
}

/// One place a search found.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Candidate {
    pub label: String,
    pub precision: Precision,
    pub position: Position,
    /// False when this is in a neighbouring place to the one asked for.
    /// People mix up neighbouring suburbs, so it's offered, but say so.
    pub place_confirmed: bool,
    /// Coarser than a house, or not in the place asked for: show it as
    /// approximate. A wrong pin that looks exact is the failure to avoid.
    pub approximate: bool,
    /// The dataset behind a house, or the pack's data for a street or town.
    pub source: String,
    pub locality: String,
    pub postcode: String,
    pub region: String,
    /// ISO 3166 alpha-2.
    pub country: String,
}

impl Candidate {
    fn from_pack(c: woopwoop::Candidate, country: &str) -> Self {
        let precision = Precision::from(c.precision);
        Self {
            approximate: precision != Precision::House || !c.place_confirmed,
            label: c.label,
            precision,
            position: Position {
                lat: c.lat,
                lon: c.lon,
            },
            place_confirmed: c.place_confirmed,
            source: c.source,
            locality: c.locality,
            postcode: c.postcode,
            region: c.region,
            country: country.to_string(),
        }
    }
}

/// Why a search has no candidates. Declining beats a confident wrong pin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    /// A PO box or similar: a delivery point, not a place on a map.
    PostalAddress,
    /// It read as an address, but no such place is in the country's packs.
    NotFound,
    /// It couldn't be read as an address.
    Unreadable,
    /// The country picked has no packs on this instance. Never searched in
    /// another country instead.
    CountryNotCovered,
    /// Nothing said which country to search.
    CountryNeeded,
    /// The caller named a country that can't be read.
    UnknownCountry,
    /// Geocoding is off: no packs are loaded, or the workspace's map is off.
    Off,
}

impl From<woopwoop::Declined> for Reason {
    fn from(d: woopwoop::Declined) -> Self {
        match d {
            woopwoop::Declined::PostalAddress => Self::PostalAddress,
            woopwoop::Declined::NotFound => Self::NotFound,
            woopwoop::Declined::Unreadable => Self::Unreadable,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// Best first. More than one means the input was ambiguous: let a
    /// person choose.
    Found(Vec<Candidate>),
    Declined(Reason),
}

/// A search's result, with the country it ran in.
#[derive(Debug, Clone, PartialEq)]
pub struct Geocode {
    /// The country searched, as ISO alpha-2. For `CountryNotCovered`, the
    /// country asked for. `None` when no country was settled.
    pub country: Option<String>,
    pub country_from: Option<CountryFrom>,
    pub outcome: Outcome,
}

impl Geocode {
    /// Not searched: geocoding is off, for the server or the workspace.
    pub fn off() -> Self {
        Self::declined(None, None, Reason::Off)
    }

    fn declined(country: Option<String>, from: Option<CountryFrom>, reason: Reason) -> Self {
        Self {
            country,
            country_from: from,
            outcome: Outcome::Declined(reason),
        }
    }
}

/// An address already split into fields, as `user_addresses` holds one. The
/// street carries its number and any unit ("3/12 High St").
#[derive(Debug, Clone, Default)]
pub struct AddressFields {
    pub street: String,
    pub locality: String,
    pub region: String,
    pub postcode: String,
    /// Free text, as stored.
    pub country: Option<String>,
}

impl AddressFields {
    /// The address's hash (`v1:...`), the same for every record of it
    /// however it was written. `None` when it has no text. See `address.rs`.
    pub fn address_hash(&self) -> Option<String> {
        address::address_hash(self)
    }

    /// The fields as one line, the way a person would write them. Searching
    /// the line reads units, PO boxes and addresses that name no town, which
    /// a field-by-field lookup in a single pack misses.
    fn line(&self) -> String {
        let tail = [self.region.trim(), self.postcode.trim()]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        [self.street.trim(), self.locality.trim(), tail.as_str()]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// One country's packs, in search order.
struct CountrySet {
    /// ISO alpha-2.
    code: &'static str,
    files: Vec<String>,
    packs: Vec<Pack>,
}

/// The packs on this instance, grouped by country.
pub struct Geocoder {
    /// By country code.
    sets: Vec<CountrySet>,
    /// Every pack searched, by country and then search order, with what it
    /// credits.
    packs: Vec<PackInfo>,
    /// Pack files in the folder that aren't searched, and why.
    skipped: Vec<SkippedPack>,
    folder: PacksFolder,
}

/// The country a search with nothing else to go on runs in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DefaultCountry {
    /// ISO 3166 alpha-2.
    pub code: String,
    /// [`CountryFrom::Locale`] (the workspace's default locale, as an admin
    /// set it) or [`CountryFrom::OnlyCountry`].
    pub from: CountryFrom,
    /// Whether this server has packs for it. A locale's country may have
    /// none; its searches then decline rather than look elsewhere.
    pub covered: bool,
}

/// Where a pack sits in its country's search order, by file name: the
/// country's own pack (`au.pack`) first, packs of towns and roads
/// (`*-map.pack`) last, other packs between, then by name. `search_all`
/// prefers earlier packs on a tie and stops at the first confirmed house.
fn search_rank(code: &str, file: &str) -> (u8, String) {
    let stem = file
        .strip_suffix(".pack")
        .unwrap_or(file)
        .to_ascii_lowercase();
    let rank = if stem == code.to_ascii_lowercase() {
        0
    } else if stem.ends_with("-map") {
        2
    } else {
        1
    };
    (rank, stem)
}

impl Geocoder {
    /// No packs: every search declines with [`Reason::Off`].
    pub fn off() -> Self {
        Self::empty(PacksFolder::Unset)
    }

    fn empty(folder: PacksFolder) -> Self {
        Self {
            sets: Vec::new(),
            packs: Vec::new(),
            skipped: Vec::new(),
            folder,
        }
    }

    /// Open the packs in the folder `LOCATION_PACKS_DIR` names. Unset or
    /// blank means off.
    pub fn from_env() -> Self {
        match std::env::var(PACKS_DIR_ENV) {
            Ok(dir) if !dir.trim().is_empty() => Self::open_dir(Path::new(dir.trim())),
            _ => {
                info!("Location geocoding off: LOCATION_PACKS_DIR is not set");
                Self::off()
            }
        }
    }

    /// Open every `*.pack` file in `dir`. A pack that fails to open is
    /// skipped with a warning; a missing folder means off. Never fails.
    pub fn open_dir(dir: &Path) -> Self {
        let entries = match std::fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(e) => {
                warn!(
                    error = %e,
                    "Location geocoding off: the LOCATION_PACKS_DIR folder can't be read"
                );
                return Self::empty(PacksFolder::Unreadable);
            }
        };
        let mut files: Vec<String> = entries
            .filter_map(Result::ok)
            .filter(|e| e.path().is_file())
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|name| name.ends_with(".pack"))
            .collect();
        files.sort();

        let mut sets: Vec<CountrySet> = Vec::new();
        let mut infos: Vec<PackInfo> = Vec::new();
        let mut skipped: Vec<SkippedPack> = Vec::new();
        for file in files {
            // Packs built from sources no one has cleared are named so; they
            // must never answer a search.
            if file.to_ascii_uppercase().contains("UNREVIEWED") {
                warn!("Location pack {file} skipped: its sources are not cleared for use");
                skipped.push(SkippedPack {
                    file,
                    reason: SkipReason::Unreviewed,
                });
                continue;
            }
            let pack = match Pack::open(dir.join(&file)) {
                Ok(pack) => pack,
                Err(e) => {
                    warn!(error = %e, "Location pack {file} skipped: it can't be opened");
                    skipped.push(SkippedPack {
                        file,
                        reason: SkipReason::Unreadable,
                    });
                    continue;
                }
            };
            infos.push(PackInfo::read(dir, &file, &pack));
            let code = pack.country().code();
            match sets.iter_mut().find(|s| s.code == code) {
                Some(set) => {
                    set.files.push(file);
                    set.packs.push(pack);
                }
                None => sets.push(CountrySet {
                    code,
                    files: vec![file],
                    packs: vec![pack],
                }),
            }
        }
        for set in &mut sets {
            let mut order: Vec<(Pack, String)> = std::mem::take(&mut set.packs)
                .into_iter()
                .zip(std::mem::take(&mut set.files))
                .collect();
            order.sort_by_cached_key(|(_, file)| search_rank(set.code, file));
            (set.packs, set.files) = order.into_iter().unzip();
        }
        sets.sort_by_key(|s| s.code);
        // Listed as they're searched: by country, then each country's order.
        infos.sort_by_cached_key(|p| (p.country, search_rank(p.country, &p.file)));

        if sets.is_empty() {
            info!("Location geocoding off: no packs in the LOCATION_PACKS_DIR folder");
        } else {
            let summary = sets
                .iter()
                .map(|s| format!("{} ({})", s.code, s.files.join(", ")))
                .collect::<Vec<_>>()
                .join("; ");
            info!(count = sets.len(), "Location geocoding on: {summary}");
        }
        Self {
            sets,
            packs: infos,
            skipped,
            folder: PacksFolder::Read,
        }
    }

    /// Whether any packs are loaded.
    pub fn is_on(&self) -> bool {
        !self.sets.is_empty()
    }

    /// The countries this instance can search, as ISO alpha-2.
    pub fn countries(&self) -> Vec<&'static str> {
        self.sets.iter().map(|s| s.code).collect()
    }

    /// The pack files a country is searched with, in order.
    pub fn files(&self, country: &str) -> Option<&[String]> {
        self.set(country).map(|s| s.files.as_slice())
    }

    /// Every pack searched, with its notice and licences: what the credits
    /// page lists.
    pub fn packs(&self) -> &[PackInfo] {
        &self.packs
    }

    /// Pack files in the folder that aren't searched.
    pub fn skipped(&self) -> &[SkippedPack] {
        &self.skipped
    }

    /// How the packs folder was found at startup.
    pub fn folder(&self) -> PacksFolder {
        self.folder
    }

    /// The only country this server has packs for, when it has exactly one.
    fn only_country(&self) -> Option<&'static str> {
        match self.sets.as_slice() {
            [only] => Some(only.code),
            _ => None,
        }
    }

    /// The country a search runs in when neither the request, the address
    /// nor the text names one: the region of the workspace's default
    /// `locale` if an admin chose it, else the only country with packs, as
    /// [`search`](Self::search) decides. `None` when a search would ask.
    pub fn default_country(&self, locale: Option<&str>) -> Option<DefaultCountry> {
        let hints = CountryHints {
            locale: locale.map(str::to_string),
            ..CountryHints::default()
        };
        let (code, from) = match country::choose("", &hints) {
            country::Choice::Country(code, from) => (code, from),
            country::Choice::Unreadable | country::Choice::Unknown => {
                (self.only_country()?.to_string(), CountryFrom::OnlyCountry)
            }
        };
        Some(DefaultCountry {
            covered: self.set(&code).is_some(),
            code,
            from,
        })
    }

    fn set(&self, code: &str) -> Option<&CountrySet> {
        self.sets.iter().find(|s| s.code == code)
    }

    /// Search free text, as a person typed it.
    pub fn search(&self, text: &str, hints: &CountryHints) -> Geocode {
        if !self.is_on() {
            return Geocode::declined(None, None, Reason::Off);
        }
        let (code, from) = match country::choose(text, hints) {
            country::Choice::Country(code, from) => (code, from),
            country::Choice::Unreadable => {
                return Geocode::declined(None, Some(CountryFrom::Request), Reason::UnknownCountry)
            }
            // Nothing to go on: the only country there is, else ask.
            country::Choice::Unknown => match self.only_country() {
                Some(only) => (only.to_string(), CountryFrom::OnlyCountry),
                None => return Geocode::declined(None, None, Reason::CountryNeeded),
            },
        };
        let Some(set) = self.set(&code) else {
            return Geocode::declined(Some(code), Some(from), Reason::CountryNotCovered);
        };
        let outcome = match woopwoop::search_all(&set.packs, text) {
            woopwoop::Outcome::Found(found) => Outcome::Found(
                found
                    .into_iter()
                    .take(MAX_CANDIDATES)
                    .map(|c| Candidate::from_pack(c, set.code))
                    .collect(),
            ),
            woopwoop::Outcome::Declined(why) => Outcome::Declined(why.into()),
        };
        Geocode {
            country: Some(code),
            country_from: Some(from),
            outcome,
        }
    }

    /// Search an address held as fields. Its own country field picks the
    /// country, then `locale` (the workspace's default locale).
    pub fn search_address(&self, address: &AddressFields, locale: Option<&str>) -> Geocode {
        let hints = CountryHints {
            explicit: None,
            address: address.country.clone(),
            locale: locale.map(str::to_string),
        };
        self.search(&address.line(), &hints)
    }
}

/// How long [`LocationService::geocode_now`] waits for an answer. Lookups
/// take microseconds; a few American searches take about half a second.
pub const GEOCODE_NOW_BUDGET: Duration = Duration::from_millis(300);

/// The answer to [`LocationService::geocode_now`].
#[derive(Debug, Clone, PartialEq)]
pub enum GeocodeNow {
    Done(Geocode),
    /// Not answered within the budget. Store the address without a pin; the
    /// scheduled geocode job places it.
    Pending,
}

/// The geocoder for request handlers: searches run on the blocking pool, a
/// bounded number at once, so a burst queues rather than piling up threads.
pub struct LocationService {
    /// Whether the operator turned location on (`LOCATION_ENABLED`). Off,
    /// no pack is opened and the location routes answer as if absent.
    enabled: bool,
    geocoder: Arc<Geocoder>,
    slots: Arc<Semaphore>,
    /// What the background job has placed on the map in this process.
    pin_work: backfill::PinWork,
}

/// Searches allowed at once: one per core, at least two.
fn search_slots() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(2)
        .max(2)
}

/// A search that didn't run to an answer.
#[derive(Debug, thiserror::Error)]
#[error("location search failed: {0}")]
pub struct SearchFailed(String);

impl LocationService {
    /// Location on, searching `geocoder`'s packs.
    pub fn new(geocoder: Geocoder) -> Self {
        Self {
            enabled: true,
            geocoder: Arc::new(geocoder),
            slots: Arc::new(Semaphore::new(search_slots())),
            pin_work: backfill::PinWork::default(),
        }
    }

    /// Location off for this server: no packs, no routes.
    pub fn disabled() -> Self {
        Self {
            enabled: false,
            ..Self::new(Geocoder::off())
        }
    }

    /// From the server's settings: off unless `LOCATION_ENABLED` is on, and
    /// then the packs `LOCATION_PACKS_DIR` names.
    pub fn from_env() -> Self {
        if !crate::utils::location_gate::enabled() {
            info!("Location off: LOCATION_ENABLED is not set");
            return Self::disabled();
        }
        Self::new(Geocoder::from_env())
    }

    /// Whether location is on for this server.
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn geocoder(&self) -> &Geocoder {
        &self.geocoder
    }

    /// The background job's record of which workspaces it has walked.
    pub fn pin_work(&self) -> &backfill::PinWork {
        &self.pin_work
    }

    /// Run `f` on the blocking pool once a slot is free. The slot is held
    /// until `f` returns, even when the caller stops waiting.
    async fn run(
        &self,
        f: impl FnOnce(&Geocoder) -> Geocode + Send + 'static,
    ) -> Result<Geocode, SearchFailed> {
        let slot = self
            .slots
            .clone()
            .acquire_owned()
            .await
            .map_err(|e| SearchFailed(e.to_string()))?;
        let geocoder = self.geocoder.clone();
        tokio::task::spawn_blocking(move || {
            let _slot = slot;
            f(&geocoder)
        })
        .await
        .map_err(|e| SearchFailed(e.to_string()))
    }

    /// [`Geocoder::search`] off the async workers.
    pub async fn search(&self, text: String, hints: CountryHints) -> Result<Geocode, SearchFailed> {
        if !self.geocoder.is_on() {
            return Ok(Geocode::declined(None, None, Reason::Off));
        }
        self.run(move |g| g.search(&text, &hints)).await
    }

    /// Geocode an address inline, as it's saved, within
    /// [`GEOCODE_NOW_BUDGET`]. Past the budget the answer is
    /// [`GeocodeNow::Pending`]: a search already running finishes on its own
    /// and its answer is dropped, and the scheduled job geocodes the row.
    /// `locale` is the workspace's default locale, the last country hint.
    pub async fn geocode_now(
        &self,
        address: AddressFields,
        locale: Option<String>,
    ) -> Result<GeocodeNow, SearchFailed> {
        self.geocode_within(address, locale, GEOCODE_NOW_BUDGET)
            .await
    }

    /// [`geocode_now`](Self::geocode_now) with a budget of the caller's.
    pub async fn geocode_within(
        &self,
        address: AddressFields,
        locale: Option<String>,
        budget: Duration,
    ) -> Result<GeocodeNow, SearchFailed> {
        if !self.geocoder.is_on() {
            return Ok(GeocodeNow::Done(Geocode::declined(None, None, Reason::Off)));
        }
        let search = self.run(move |g| g.search_address(&address, locale.as_deref()));
        match tokio::time::timeout(budget, search).await {
            Ok(done) => done.map(GeocodeNow::Done),
            Err(_) => Ok(GeocodeNow::Pending),
        }
    }
}

#[cfg(test)]
pub(crate) mod fixtures {
    //! Tiny packs built in a temp folder, so tests need no real data.

    use std::path::Path;
    use woopwoop::{Country, PackBuilder, Record};

    fn record(number: &str, street: &str, locality: &str, region: &str, postcode: &str) -> Record {
        Record {
            street: street.into(),
            number: number.into(),
            locality: locality.into(),
            postcode: postcode.into(),
            region: region.into(),
            lat: 0.0,
            lon: 0.0,
        }
    }

    /// `au.pack`: two houses on St Georges Terrace, Perth WA, and one in
    /// Windsor VIC.
    pub fn australia(dir: &Path) {
        let mut b = PackBuilder::for_country("Test G-NAF", Country::Australia);
        for (n, lat, lon) in [("100", -31.95448, 115.85782), ("102", -31.95452, 115.85760)] {
            b.add(&Record {
                lat,
                lon,
                ..record(n, "St Georges Terrace", "Perth", "WA", "6000")
            });
        }
        b.add(&Record {
            lat: -37.85093,
            lon: 144.98515,
            ..record("12", "High Street", "Windsor", "VIC", "3181")
        });
        b.finish(dir.join("au.pack")).expect("build au.pack");
    }

    /// `us.pack`: houses in Perth NY, so a Perth search here finds New York.
    pub fn united_states(dir: &Path) {
        let mut b = PackBuilder::for_country("Test addresses", Country::UnitedStates);
        for (n, lat, lon) in [("5", 43.01761, -74.26688), ("7", 43.01770, -74.26690)] {
            b.add(&Record {
                lat,
                lon,
                ..record(n, "Main Street", "Perth", "NY", "12010")
            });
        }
        b.finish(dir.join("us.pack")).expect("build us.pack");
    }

    /// `name`: a US pack of towns and roads only, like `us-map.pack`.
    pub fn united_states_map(dir: &Path, name: &str) {
        let mut b = PackBuilder::for_country("Test towns and roads", Country::UnitedStates);
        b.add_place("Perth", "NY", 43.01752, -74.19398, 3500);
        b.add_road("Main Street", 43.01765, -74.26689);
        b.finish(dir.join(name)).expect("build map pack");
    }
}

#[cfg(test)]
mod tests {
    use super::fixtures;
    use super::*;

    fn hints_for(country: &str) -> CountryHints {
        CountryHints {
            explicit: Some(country.into()),
            ..CountryHints::default()
        }
    }

    fn found(g: &Geocode) -> &[Candidate] {
        match &g.outcome {
            Outcome::Found(c) => c,
            Outcome::Declined(why) => panic!("declined: {why:?}"),
        }
    }

    fn reason(g: &Geocode) -> Reason {
        match &g.outcome {
            Outcome::Declined(why) => *why,
            Outcome::Found(c) => panic!("found {c:?}"),
        }
    }

    fn two_countries() -> (tempfile::TempDir, Geocoder) {
        let dir = tempfile::tempdir().expect("tempdir");
        fixtures::australia(dir.path());
        fixtures::united_states(dir.path());
        let g = Geocoder::open_dir(dir.path());
        (dir, g)
    }

    #[test]
    fn a_missing_folder_means_off() {
        let dir = tempfile::tempdir().expect("tempdir");
        let g = Geocoder::open_dir(&dir.path().join("absent"));
        assert!(!g.is_on());
        assert_eq!(
            reason(&g.search("100 St Georges Tce, Perth", &hints_for("AU"))),
            Reason::Off
        );
    }

    #[test]
    fn an_empty_folder_means_off() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(dir.path().join("README.md"), "not a pack").expect("write");
        let g = Geocoder::open_dir(dir.path());
        assert!(!g.is_on());
    }

    #[test]
    fn damaged_and_uncleared_packs_are_skipped() {
        let dir = tempfile::tempdir().expect("tempdir");
        fixtures::australia(dir.path());
        std::fs::write(dir.path().join("broken.pack"), b"WOOPWOOP but not really").expect("write");
        std::fs::copy(
            dir.path().join("au.pack"),
            dir.path().join("au-oa-UNREVIEWED.pack"),
        )
        .expect("copy");
        let g = Geocoder::open_dir(dir.path());
        assert_eq!(g.countries(), vec!["AU"]);
        assert_eq!(g.files("AU"), Some(&["au.pack".to_string()][..]));
    }

    #[test]
    fn every_pack_searched_is_listed_with_its_notice() {
        let dir = tempfile::tempdir().expect("tempdir");
        fixtures::australia(dir.path());
        fixtures::united_states(dir.path());
        fixtures::united_states_map(dir.path(), "us-map.pack");
        fixtures::united_states_map(dir.path(), "us-local.pack");
        std::fs::write(
            dir.path().join("us.pack.NOTICE.txt"),
            "Test addresses, credited as their pack says.\n",
        )
        .expect("write");
        std::fs::copy(
            dir.path().join("au.pack"),
            dir.path().join("au-oa-UNREVIEWED.pack"),
        )
        .expect("copy");
        std::fs::write(dir.path().join("broken.pack"), b"not a pack").expect("write");
        let g = Geocoder::open_dir(dir.path());
        assert_eq!(g.folder(), PacksFolder::Read);

        let listed: Vec<(&str, &str)> = g
            .packs()
            .iter()
            .map(|p| (p.country, p.file.as_str()))
            .collect();
        assert_eq!(
            listed,
            [
                ("AU", "au.pack"),
                ("US", "us.pack"),
                ("US", "us-local.pack"),
                ("US", "us-map.pack"),
            ]
        );
        // Every searched country's packs are listed, and nothing else.
        for code in g.countries() {
            let files: Vec<&str> = g
                .packs()
                .iter()
                .filter(|p| p.country == code)
                .map(|p| p.file.as_str())
                .collect();
            let searched: Vec<&str> = g
                .files(code)
                .expect("set")
                .iter()
                .map(String::as_str)
                .collect();
            let mut files_sorted = files.clone();
            files_sorted.sort_unstable();
            let mut searched_sorted = searched.clone();
            searched_sorted.sort_unstable();
            assert_eq!(files_sorted, searched_sorted, "{code}");
        }

        let pack = |file: &str| {
            g.packs()
                .iter()
                .find(|p| p.file == file)
                .expect(file)
                .clone()
        };
        // The file beside the pack wins.
        let us = pack("us.pack");
        assert_eq!(
            us.notice.as_deref(),
            Some("Test addresses, credited as their pack says.")
        );
        assert_eq!(us.notice_from, Some(packs::NoticeFrom::File));
        assert_eq!(us.source, "Test addresses");
        assert_eq!(us.addresses, 2);
        // A pack Nosdesk builds, copied in without its file: Nosdesk's copy.
        let au = pack("au.pack");
        assert_eq!(au.notice_from, Some(packs::NoticeFrom::BuiltIn));
        assert!(au
            .notice
            .as_deref()
            .is_some_and(|n| n.starts_with("G-NAF © Geoscape Australia")));
        assert_eq!(au.licences[0].name, "Open G-NAF End User Licence Agreement");
        assert!(pack("us-map.pack")
            .licences
            .iter()
            .any(|l| l.name.contains("ODbL")));
        // A pack nobody built here, with no notice: searched, and listed as
        // having none.
        let local = pack("us-local.pack");
        assert_eq!((local.notice, local.notice_from), (None, None));
        assert!(local.licences.is_empty());

        assert_eq!(
            g.skipped(),
            [
                SkippedPack {
                    file: "au-oa-UNREVIEWED.pack".into(),
                    reason: SkipReason::Unreviewed,
                },
                SkippedPack {
                    file: "broken.pack".into(),
                    reason: SkipReason::Unreadable,
                },
            ]
        );
    }

    #[test]
    fn the_packs_folder_says_why_nothing_loaded() {
        assert_eq!(Geocoder::off().folder(), PacksFolder::Unset);
        let dir = tempfile::tempdir().expect("tempdir");
        let missing = Geocoder::open_dir(&dir.path().join("absent"));
        assert_eq!(missing.folder(), PacksFolder::Unreadable);
        assert!(missing.packs().is_empty());
        let empty = Geocoder::open_dir(dir.path());
        assert_eq!(empty.folder(), PacksFolder::Read);
        assert!(empty.packs().is_empty() && empty.skipped().is_empty());
    }

    #[test]
    fn the_default_country_is_the_one_a_bare_search_runs_in() {
        let dir = tempfile::tempdir().expect("tempdir");
        fixtures::australia(dir.path());
        let one = Geocoder::open_dir(dir.path());
        let only = DefaultCountry {
            code: "AU".into(),
            from: CountryFrom::OnlyCountry,
            covered: true,
        };
        // The locale every workspace starts on says nothing.
        assert_eq!(one.default_country(None), Some(only.clone()));
        assert_eq!(one.default_country(Some("en-US")), Some(only));
        // A locale an admin chose wins, covered or not.
        assert_eq!(
            one.default_country(Some("en-NZ")),
            Some(DefaultCountry {
                code: "NZ".into(),
                from: CountryFrom::Locale,
                covered: false,
            })
        );

        let (_dir, two) = two_countries();
        assert_eq!(two.default_country(None), None);
        assert_eq!(two.default_country(Some("fr")), None);
        assert_eq!(
            two.default_country(Some("en-AU")),
            Some(DefaultCountry {
                code: "AU".into(),
                from: CountryFrom::Locale,
                covered: true,
            })
        );
        assert_eq!(Geocoder::off().default_country(None), None);
    }

    #[test]
    fn packs_group_by_country_in_search_order() {
        let dir = tempfile::tempdir().expect("tempdir");
        fixtures::australia(dir.path());
        fixtures::united_states_map(dir.path(), "us-map.pack");
        fixtures::united_states_map(dir.path(), "us-osm.pack");
        fixtures::united_states(dir.path());
        let g = Geocoder::open_dir(dir.path());
        assert_eq!(g.countries(), vec!["AU", "US"]);
        assert_eq!(
            g.files("US").expect("US set"),
            ["us.pack", "us-osm.pack", "us-map.pack"]
        );
    }

    #[test]
    fn search_rank_follows_the_pack_readme() {
        let mut gb = ["gb-postcodes.pack", "gb.pack"];
        gb.sort_by_key(|f| search_rank("GB", f));
        assert_eq!(gb, ["gb.pack", "gb-postcodes.pack"]);
        let mut nz = ["nz-map.pack", "nz.pack"];
        nz.sort_by_key(|f| search_rank("NZ", f));
        assert_eq!(nz, ["nz.pack", "nz-map.pack"]);
    }

    #[test]
    fn a_search_runs_in_one_country_only() {
        let (_dir, g) = two_countries();
        let text = "100 St Georges Tce, Perth";

        let au = g.search(text, &hints_for("AU"));
        assert_eq!(au.country.as_deref(), Some("AU"));
        let c = &found(&au)[0];
        assert_eq!(c.precision, Precision::House);
        assert_eq!(c.region, "WA");
        assert_eq!(c.country, "AU");
        assert!(!c.approximate);
        assert!((c.position.lat - -31.95448).abs() < 1e-4);

        // The same words in the US find New York, which is why the country
        // is settled before searching.
        let us = g.search(text, &hints_for("US"));
        if let Outcome::Found(c) = &us.outcome {
            assert!(c.iter().all(|c| c.region == "NY" && c.country == "US"));
            assert!(c.iter().all(|c| c.approximate));
        }
    }

    #[test]
    fn with_no_hint_a_country_is_needed() {
        let (_dir, g) = two_countries();
        let g = g.search("100 St Georges Tce, Perth", &CountryHints::default());
        assert_eq!(g.country, None);
        assert_eq!(reason(&g), Reason::CountryNeeded);
    }

    #[test]
    fn with_no_hint_the_only_country_loaded_is_searched() {
        let dir = tempfile::tempdir().expect("tempdir");
        fixtures::australia(dir.path());
        let g = Geocoder::open_dir(dir.path());
        // The locale every workspace starts on says nothing, so the only
        // country there is gets searched.
        let hints = CountryHints {
            locale: Some("en-US".into()),
            ..CountryHints::default()
        };
        let got = g.search("100 St Georges Tce, Perth", &hints);
        assert_eq!(got.country.as_deref(), Some("AU"));
        assert_eq!(got.country_from, Some(CountryFrom::OnlyCountry));
        assert_eq!(found(&got)[0].region, "WA");

        // A locale an admin chose still isn't widened to another country.
        let nz = CountryHints {
            locale: Some("en-NZ".into()),
            ..CountryHints::default()
        };
        assert_eq!(
            reason(&g.search("1 Queen St, Auckland", &nz)),
            Reason::CountryNotCovered
        );
    }

    #[test]
    fn the_locale_region_picks_the_country_last() {
        let (_dir, g) = two_countries();
        let hints = CountryHints {
            locale: Some("en-AU".into()),
            ..CountryHints::default()
        };
        let au = g.search("100 St Georges Tce, Perth", &hints);
        assert_eq!(au.country_from, Some(CountryFrom::Locale));
        assert_eq!(found(&au)[0].region, "WA");

        let typed = g.search("5 Main St, Perth NY 12010, USA", &hints);
        assert_eq!(typed.country.as_deref(), Some("US"));
        assert_eq!(typed.country_from, Some(CountryFrom::Text));
    }

    #[test]
    fn a_country_with_no_packs_is_not_covered_not_widened() {
        let (_dir, g) = two_countries();
        let nz = g.search("1 Queen St, Auckland", &hints_for("New Zealand"));
        assert_eq!(nz.country.as_deref(), Some("NZ"));
        assert_eq!(reason(&nz), Reason::CountryNotCovered);

        // The workspace locale is not passed over for another country either.
        let fr = g.search(
            "100 St Georges Tce, Perth",
            &CountryHints {
                locale: Some("fr-FR".into()),
                ..CountryHints::default()
            },
        );
        assert_eq!(fr.country.as_deref(), Some("FR"));
        assert_eq!(reason(&fr), Reason::CountryNotCovered);
    }

    #[test]
    fn an_unreadable_named_country_is_refused() {
        let (_dir, g) = two_countries();
        let g = g.search("100 St Georges Tce, Perth", &hints_for("Narnia"));
        assert_eq!(reason(&g), Reason::UnknownCountry);
    }

    #[test]
    fn po_boxes_and_junk_decline_with_a_reason() {
        let (_dir, g) = two_countries();
        assert_eq!(
            reason(&g.search("PO Box 123, Perth WA 6000", &hints_for("AU"))),
            Reason::PostalAddress
        );
        assert_eq!(
            reason(&g.search("Locked Bag 9, Perth WA 6000", &hints_for("AU"))),
            Reason::PostalAddress
        );
        assert_eq!(
            reason(&g.search("asdkjh qwe", &hints_for("AU"))),
            Reason::Unreadable
        );
    }

    #[test]
    fn address_fields_search_as_one_line_in_their_own_country() {
        let (_dir, g) = two_countries();
        let address = AddressFields {
            street: "3/100 St Georges Tce".into(),
            locality: "Perth".into(),
            region: "WA".into(),
            postcode: "6000".into(),
            country: Some("Australia".into()),
        };
        assert_eq!(address.line(), "3/100 St Georges Tce, Perth, WA 6000");
        let au = g.search_address(&address, Some("en-US"));
        assert_eq!(au.country_from, Some(CountryFrom::Address));
        assert_eq!(found(&au)[0].precision, Precision::House);

        let po = AddressFields {
            street: "PO Box 12".into(),
            ..address
        };
        assert_eq!(reason(&g.search_address(&po, None)), Reason::PostalAddress);
    }

    #[test]
    fn at_most_five_candidates() {
        let (_dir, g) = two_countries();
        if let Outcome::Found(c) = g.search("Main St", &hints_for("US")).outcome {
            assert!(c.len() <= MAX_CANDIDATES);
        }
    }

    #[actix_web::test]
    async fn the_service_searches_off_the_async_workers() {
        let (_dir, g) = two_countries();
        let service = std::sync::Arc::new(LocationService::new(g));
        let got = service
            .search("100 St Georges Tce, Perth".into(), hints_for("AU"))
            .await
            .expect("search");
        assert_eq!(found(&got)[0].region, "WA");

        let off = std::sync::Arc::new(LocationService::new(Geocoder::off()));
        let got = off
            .search("100 St Georges Tce, Perth".into(), hints_for("AU"))
            .await
            .expect("search");
        assert_eq!(reason(&got), Reason::Off);
        assert!(off.is_enabled(), "no packs is on, with geocoding off");
        assert!(!LocationService::disabled().is_enabled());
    }

    fn perth() -> AddressFields {
        AddressFields {
            street: "100 St Georges Tce".into(),
            locality: "Perth".into(),
            region: "WA".into(),
            postcode: "6000".into(),
            country: Some("AU".into()),
        }
    }

    #[actix_web::test]
    async fn geocode_now_answers_within_its_budget() {
        let (_dir, g) = two_countries();
        let service = LocationService::new(g);
        match service.geocode_now(perth(), None).await.expect("geocode") {
            GeocodeNow::Done(got) => assert_eq!(found(&got)[0].region, "WA"),
            GeocodeNow::Pending => panic!("a tiny pack answers well inside 300 ms"),
        }
    }

    #[actix_web::test]
    async fn past_its_budget_geocode_now_is_pending() {
        let (_dir, g) = two_countries();
        let service = LocationService::new(g);
        // Every slot busy, so the search can't start before the budget runs out.
        let busy = service
            .slots
            .clone()
            .acquire_many_owned(search_slots() as u32)
            .await
            .expect("slots");
        let got = service
            .geocode_within(perth(), None, Duration::from_millis(20))
            .await
            .expect("geocode");
        assert_eq!(got, GeocodeNow::Pending);
        drop(busy);
        assert!(matches!(
            service.geocode_now(perth(), None).await.expect("geocode"),
            GeocodeNow::Done(_)
        ));
    }

    #[test]
    fn address_fields_hash_through_the_one_normaliser() {
        let a = perth();
        let b = AddressFields {
            street: "100 st georges terrace".into(),
            country: Some("Australia".into()),
            ..perth()
        };
        assert_eq!(a.address_hash(), b.address_hash());
        assert_eq!(a.address_hash(), address_hash(&a));
    }
}
