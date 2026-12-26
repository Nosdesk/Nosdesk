//! Memory under search load, against real packs.
//!
//! Ignored by default: it needs packs, which aren't in the repository. Point
//! `LOCATION_PACKS_DIR` at a folder of them and run this test by name with
//! ignored tests included and output shown. Optional settings:
//! `LOCATION_LOAD_SECONDS` (default 60) and `LOCATION_LOAD_THREADS` (default
//! 8). It skips, passing, when no packs are configured.
//!
//! It reports two figures. Resident memory counts every page of a pack a
//! search has touched; those pages are file-backed and the kernel drops them
//! under pressure, so resident memory grows as more of the packs is read and
//! means little on its own. Anonymous memory (heap, stacks) is what can't be
//! dropped, and it must stay flat once the searches are warm. On Linux these
//! come from `/proc/self/status` (`RssAnon`, `RssFile`); on macOS from
//! `proc_pid_rusage` (physical footprint, which counts dirty memory).

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::{CountryHints, Geocoder, Outcome};

/// Memory in MB: (resident, anonymous).
fn memory_mb() -> (u64, u64) {
    #[cfg(target_os = "linux")]
    {
        let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
        let field = |name: &str| -> u64 {
            status
                .lines()
                .find_map(|l| l.strip_prefix(name))
                .and_then(|v| v.split_whitespace().next())
                .and_then(|kb| kb.parse::<u64>().ok())
                .unwrap_or(0)
                / 1024
        };
        (field("VmRSS:"), field("RssAnon:"))
    }
    #[cfg(target_os = "macos")]
    {
        // SAFETY: proc_pid_rusage fills a caller-owned, zeroed struct of the
        // flavour asked for, and reads nothing else.
        unsafe {
            let mut info: libc::rusage_info_v2 = std::mem::zeroed();
            let ok = libc::proc_pid_rusage(
                std::process::id() as libc::c_int,
                libc::RUSAGE_INFO_V2,
                std::ptr::addr_of_mut!(info).cast::<libc::rusage_info_t>(),
            );
            if ok != 0 {
                return (0, 0);
            }
            (info.ri_resident_size >> 20, info.ri_phys_footprint >> 20)
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        (0, 0)
    }
}

/// Queries per country: plain addresses, units, misspelled streets for the
/// fuzzy path, towns alone, ambiguous streets, PO boxes and junk.
fn queries() -> Vec<(&'static str, &'static str)> {
    vec![
        ("AU", "100 St Georges Tce, Perth WA 6000"),
        ("AU", "Level 3, 100 St Georges Terrace, Perth"),
        ("AU", "3/12 High St, Windsor"),
        ("AU", "12 Hgih Stret, Windsor VIC 3181"),
        ("AU", "1 Macquarie St, Sydney NSW 2000"),
        ("AU", "12 Smith St"),
        ("AU", "Perth"),
        ("AU", "Woop Woop"),
        ("AU", "PO Box 123, Perth WA 6000"),
        ("AU", "asdkjh qwe zzz"),
        ("NZ", "1 Queen Street, Auckland"),
        ("NZ", "15 Lambton Quay, Wellington"),
        ("NZ", "Christchurch"),
        ("CA", "301 Front St W, Toronto, ON M5V 2T6"),
        ("CA", "1000 Rue De La Gauchetiere O, Montreal QC"),
        ("CA", "Vancouver"),
        ("US", "1600 Pennsylvania Ave NW, Washington, DC 20500"),
        ("US", "350 5th Ave, New York, NY 10118"),
        ("US", "350 Fifth Avenue, Manhattan"),
        ("US", "1 Infinite Loop, Cupertino CA"),
        ("US", "123 Mian Stret, Springfield"),
        ("US", "Perth"),
        ("US", "PO Box 55, Austin TX 78701"),
        ("GB", "10 Downing Street, London SW1A 2AA"),
        ("GB", "221B Baker Street, London"),
        ("GB", "Manchester"),
        ("AU", "1 George St, Sydney NSW 2000"),
        ("AU", "1 Collins St, Melbourne VIC 3000"),
        ("AU", "1 Queen St, Brisbane City QLD 4000"),
        ("NZ", "1 Colombo Street, Christchurch"),
        ("CA", "1 Yonge St, Toronto ON"),
        ("US", "1 Main St, Springfield IL"),
        ("US", "1 Broadway, New York NY"),
        ("US", "1 Market St, San Francisco CA"),
        ("US", "1 Peachtree St NE, Atlanta GA"),
        ("GB", "1 High Street, Oxford"),
    ]
}

#[test]
#[ignore = "needs packs: set LOCATION_PACKS_DIR"]
fn memory_stays_flat_under_search_load() {
    let Some(dir) = std::env::var_os(super::PACKS_DIR_ENV) else {
        eprintln!("skipped: LOCATION_PACKS_DIR is not set");
        return;
    };
    let seconds: u64 = std::env::var("LOCATION_LOAD_SECONDS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(60);
    let threads: usize = std::env::var("LOCATION_LOAD_THREADS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(8);

    let before = memory_mb();
    let opened = Instant::now();
    let geocoder = Arc::new(Geocoder::open_dir(std::path::Path::new(&dir)));
    let after_open = memory_mb();
    println!(
        "packs: {}",
        geocoder
            .countries()
            .iter()
            .map(|c| format!("{c} {:?}", geocoder.files(c).unwrap_or_default()))
            .collect::<Vec<_>>()
            .join("; ")
    );
    println!("start: resident {} MB, anonymous {} MB", before.0, before.1);
    println!(
        "opened in {:?}: resident {} MB, anonymous {} MB",
        opened.elapsed(),
        after_open.0,
        after_open.1
    );
    if !geocoder.is_on() {
        eprintln!("skipped: no packs in LOCATION_PACKS_DIR");
        return;
    }

    let queries: Arc<Vec<(&str, &str)>> = Arc::new(
        queries()
            .into_iter()
            .filter(|(c, _)| geocoder.files(c).is_some())
            .collect(),
    );
    // Feed found labels back in, so searches reach well beyond the fixed
    // list and touch more of each pack.
    let labels: Arc<std::sync::Mutex<Vec<(String, String)>>> = Arc::default();
    let stop = Arc::new(AtomicBool::new(false));
    let searches = Arc::new(AtomicU64::new(0));
    let slowest_us = Arc::new(AtomicU64::new(0));

    let workers: Vec<_> = (0..threads)
        .map(|t| {
            let (geocoder, queries, labels, stop, searches, slowest_us) = (
                geocoder.clone(),
                queries.clone(),
                labels.clone(),
                stop.clone(),
                searches.clone(),
                slowest_us.clone(),
            );
            std::thread::spawn(move || {
                let mut i = t;
                while !stop.load(Ordering::Relaxed) {
                    let (country, text) = if i % 3 == 0 {
                        let seen = labels.lock().map(|l| l.get(i % l.len().max(1)).cloned());
                        match seen.ok().flatten() {
                            Some(pair) => pair,
                            None => {
                                let (c, q) = queries[i % queries.len()];
                                (c.to_string(), q.to_string())
                            }
                        }
                    } else {
                        let (c, q) = queries[i % queries.len()];
                        (c.to_string(), q.to_string())
                    };
                    // Vary the house number so searches spread across
                    // each street's records rather than one.
                    let text = match text.find(|c: char| !c.is_ascii_digit()) {
                        Some(end) if end > 0 && i % 2 == 0 => {
                            format!("{}{}", i % 400 + 1, &text[end..])
                        }
                        _ => text,
                    };
                    let hints = CountryHints {
                        explicit: Some(country.clone()),
                        ..CountryHints::default()
                    };
                    let began = Instant::now();
                    let got = geocoder.search(&text, &hints);
                    let took = began.elapsed().as_micros() as u64;
                    slowest_us.fetch_max(took, Ordering::Relaxed);
                    searches.fetch_add(1, Ordering::Relaxed);
                    if let Outcome::Found(found) = got.outcome {
                        if let Ok(mut l) = labels.lock() {
                            if l.len() < 50_000 {
                                l.extend(found.into_iter().map(|c| (country.clone(), c.label)));
                            }
                        }
                    }
                    i += threads;
                }
            })
        })
        .collect();

    let began = Instant::now();
    let mut samples = Vec::new();
    while began.elapsed() < Duration::from_secs(seconds) {
        std::thread::sleep(Duration::from_secs((seconds / 6).max(1)));
        let m = memory_mb();
        println!(
            "{:>4}s: {} searches, resident {} MB, anonymous {} MB",
            began.elapsed().as_secs(),
            searches.load(Ordering::Relaxed),
            m.0,
            m.1
        );
        samples.push(m.1);
    }
    stop.store(true, Ordering::Relaxed);
    for w in workers {
        w.join().expect("search thread");
    }
    let total = searches.load(Ordering::Relaxed);
    println!(
        "{total} searches on {threads} threads in {:?}, {:.0} a second, slowest {} ms",
        began.elapsed(),
        total as f64 / began.elapsed().as_secs_f64(),
        slowest_us.load(Ordering::Relaxed) / 1000
    );

    // Flat once warm: the labels kept for re-searching (at most 50,000
    // short strings) are the only thing that grows on purpose. Compare the
    // second sample with the last.
    if let (Some(warm), Some(last)) = (samples.get(1), samples.last()) {
        assert!(
            *last <= warm + 64,
            "anonymous memory grew from {warm} MB to {last} MB under load"
        );
    }
}
