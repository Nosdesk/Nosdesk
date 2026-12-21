//! The sites CSV export: one row per site, staff only.
//!
//! Its columns are the site fields the sites importer (P13) reads, with
//! the site's client by name and a home's resident by email. Every cell goes through `csv_formula_safe`.
//! The export carries notes and residential addresses, so the route hands
//! it to staff alone, and the repository gives anyone else no rows.

use crate::repository::places::sites::ExportSite;

/// The export's columns, in order.
pub const HEADERS: &[&str] = &[
    "name",
    "code",
    "client",
    "kind",
    "status",
    "street",
    "city",
    "region",
    "postal_code",
    "country",
    "latitude",
    "longitude",
    "time_zone",
    "residential",
    "resident",
    "notes",
    "external_ref",
    "archived",
];

/// One site as its export row, in [`HEADERS`] order.
pub fn row(row: &ExportSite) -> Vec<String> {
    let site = &row.site;
    let text = |v: &Option<String>| v.clone().unwrap_or_default();
    let number = |v: Option<f64>| v.map(|n| n.to_string()).unwrap_or_default();
    let flag = |b: bool| if b { "yes" } else { "no" }.to_string();
    vec![
        site.name.clone(),
        text(&site.code),
        text(&row.client),
        text(&site.kind),
        site.status.clone(),
        text(&site.street),
        text(&site.city),
        text(&site.region),
        text(&site.postal_code),
        text(&site.country),
        number(site.latitude),
        number(site.longitude),
        text(&site.time_zone),
        flag(site.residential),
        text(&row.resident),
        text(&site.notes),
        text(&site.external_ref),
        flag(site.archived_at.is_some()),
    ]
}

/// The CSV for `sites`.
pub fn csv(sites: &[ExportSite]) -> Result<Vec<u8>, csv::Error> {
    let headers: Vec<String> = HEADERS.iter().map(|h| h.to_string()).collect();
    let rows: Vec<Vec<String>> = sites.iter().map(row).collect();
    crate::services::imports::assets::write_cells_csv(&headers, &rows)
}
