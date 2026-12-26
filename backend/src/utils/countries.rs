//! ISO 3166-1 alpha-2 countries, and the currency each one uses.

/// Every officially assigned ISO 3166-1 alpha-2 code, sorted, with the
/// current ISO 4217 currency the country uses (`None` for Antarctica).
/// Territories that use another country's currency name it.
const COUNTRIES: &[(&str, Option<&str>)] = &[
    ("AD", Some("EUR")),
    ("AE", Some("AED")),
    ("AF", Some("AFN")),
    ("AG", Some("XCD")),
    ("AI", Some("XCD")),
    ("AL", Some("ALL")),
    ("AM", Some("AMD")),
    ("AO", Some("AOA")),
    ("AQ", None),
    ("AR", Some("ARS")),
    ("AS", Some("USD")),
    ("AT", Some("EUR")),
    ("AU", Some("AUD")),
    ("AW", Some("AWG")),
    ("AX", Some("EUR")),
    ("AZ", Some("AZN")),
    ("BA", Some("BAM")),
    ("BB", Some("BBD")),
    ("BD", Some("BDT")),
    ("BE", Some("EUR")),
    ("BF", Some("XOF")),
    ("BG", Some("EUR")),
    ("BH", Some("BHD")),
    ("BI", Some("BIF")),
    ("BJ", Some("XOF")),
    ("BL", Some("EUR")),
    ("BM", Some("BMD")),
    ("BN", Some("BND")),
    ("BO", Some("BOB")),
    ("BQ", Some("USD")),
    ("BR", Some("BRL")),
    ("BS", Some("BSD")),
    ("BT", Some("BTN")),
    ("BV", Some("NOK")),
    ("BW", Some("BWP")),
    ("BY", Some("BYN")),
    ("BZ", Some("BZD")),
    ("CA", Some("CAD")),
    ("CC", Some("AUD")),
    ("CD", Some("CDF")),
    ("CF", Some("XAF")),
    ("CG", Some("XAF")),
    ("CH", Some("CHF")),
    ("CI", Some("XOF")),
    ("CK", Some("NZD")),
    ("CL", Some("CLP")),
    ("CM", Some("XAF")),
    ("CN", Some("CNY")),
    ("CO", Some("COP")),
    ("CR", Some("CRC")),
    ("CU", Some("CUP")),
    ("CV", Some("CVE")),
    ("CW", Some("XCG")),
    ("CX", Some("AUD")),
    ("CY", Some("EUR")),
    ("CZ", Some("CZK")),
    ("DE", Some("EUR")),
    ("DJ", Some("DJF")),
    ("DK", Some("DKK")),
    ("DM", Some("XCD")),
    ("DO", Some("DOP")),
    ("DZ", Some("DZD")),
    ("EC", Some("USD")),
    ("EE", Some("EUR")),
    ("EG", Some("EGP")),
    ("EH", Some("MAD")),
    ("ER", Some("ERN")),
    ("ES", Some("EUR")),
    ("ET", Some("ETB")),
    ("FI", Some("EUR")),
    ("FJ", Some("FJD")),
    ("FK", Some("FKP")),
    ("FM", Some("USD")),
    ("FO", Some("DKK")),
    ("FR", Some("EUR")),
    ("GA", Some("XAF")),
    ("GB", Some("GBP")),
    ("GD", Some("XCD")),
    ("GE", Some("GEL")),
    ("GF", Some("EUR")),
    ("GG", Some("GBP")),
    ("GH", Some("GHS")),
    ("GI", Some("GIP")),
    ("GL", Some("DKK")),
    ("GM", Some("GMD")),
    ("GN", Some("GNF")),
    ("GP", Some("EUR")),
    ("GQ", Some("XAF")),
    ("GR", Some("EUR")),
    ("GS", Some("GBP")),
    ("GT", Some("GTQ")),
    ("GU", Some("USD")),
    ("GW", Some("XOF")),
    ("GY", Some("GYD")),
    ("HK", Some("HKD")),
    ("HM", Some("AUD")),
    ("HN", Some("HNL")),
    ("HR", Some("EUR")),
    ("HT", Some("HTG")),
    ("HU", Some("HUF")),
    ("ID", Some("IDR")),
    ("IE", Some("EUR")),
    ("IL", Some("ILS")),
    ("IM", Some("GBP")),
    ("IN", Some("INR")),
    ("IO", Some("USD")),
    ("IQ", Some("IQD")),
    ("IR", Some("IRR")),
    ("IS", Some("ISK")),
    ("IT", Some("EUR")),
    ("JE", Some("GBP")),
    ("JM", Some("JMD")),
    ("JO", Some("JOD")),
    ("JP", Some("JPY")),
    ("KE", Some("KES")),
    ("KG", Some("KGS")),
    ("KH", Some("KHR")),
    ("KI", Some("AUD")),
    ("KM", Some("KMF")),
    ("KN", Some("XCD")),
    ("KP", Some("KPW")),
    ("KR", Some("KRW")),
    ("KW", Some("KWD")),
    ("KY", Some("KYD")),
    ("KZ", Some("KZT")),
    ("LA", Some("LAK")),
    ("LB", Some("LBP")),
    ("LC", Some("XCD")),
    ("LI", Some("CHF")),
    ("LK", Some("LKR")),
    ("LR", Some("LRD")),
    ("LS", Some("LSL")),
    ("LT", Some("EUR")),
    ("LU", Some("EUR")),
    ("LV", Some("EUR")),
    ("LY", Some("LYD")),
    ("MA", Some("MAD")),
    ("MC", Some("EUR")),
    ("MD", Some("MDL")),
    ("ME", Some("EUR")),
    ("MF", Some("EUR")),
    ("MG", Some("MGA")),
    ("MH", Some("USD")),
    ("MK", Some("MKD")),
    ("ML", Some("XOF")),
    ("MM", Some("MMK")),
    ("MN", Some("MNT")),
    ("MO", Some("MOP")),
    ("MP", Some("USD")),
    ("MQ", Some("EUR")),
    ("MR", Some("MRU")),
    ("MS", Some("XCD")),
    ("MT", Some("EUR")),
    ("MU", Some("MUR")),
    ("MV", Some("MVR")),
    ("MW", Some("MWK")),
    ("MX", Some("MXN")),
    ("MY", Some("MYR")),
    ("MZ", Some("MZN")),
    ("NA", Some("NAD")),
    ("NC", Some("XPF")),
    ("NE", Some("XOF")),
    ("NF", Some("AUD")),
    ("NG", Some("NGN")),
    ("NI", Some("NIO")),
    ("NL", Some("EUR")),
    ("NO", Some("NOK")),
    ("NP", Some("NPR")),
    ("NR", Some("AUD")),
    ("NU", Some("NZD")),
    ("NZ", Some("NZD")),
    ("OM", Some("OMR")),
    ("PA", Some("PAB")),
    ("PE", Some("PEN")),
    ("PF", Some("XPF")),
    ("PG", Some("PGK")),
    ("PH", Some("PHP")),
    ("PK", Some("PKR")),
    ("PL", Some("PLN")),
    ("PM", Some("EUR")),
    ("PN", Some("NZD")),
    ("PR", Some("USD")),
    ("PS", Some("ILS")),
    ("PT", Some("EUR")),
    ("PW", Some("USD")),
    ("PY", Some("PYG")),
    ("QA", Some("QAR")),
    ("RE", Some("EUR")),
    ("RO", Some("RON")),
    ("RS", Some("RSD")),
    ("RU", Some("RUB")),
    ("RW", Some("RWF")),
    ("SA", Some("SAR")),
    ("SB", Some("SBD")),
    ("SC", Some("SCR")),
    ("SD", Some("SDG")),
    ("SE", Some("SEK")),
    ("SG", Some("SGD")),
    ("SH", Some("SHP")),
    ("SI", Some("EUR")),
    ("SJ", Some("NOK")),
    ("SK", Some("EUR")),
    ("SL", Some("SLE")),
    ("SM", Some("EUR")),
    ("SN", Some("XOF")),
    ("SO", Some("SOS")),
    ("SR", Some("SRD")),
    ("SS", Some("SSP")),
    ("ST", Some("STN")),
    ("SV", Some("USD")),
    ("SX", Some("XCG")),
    ("SY", Some("SYP")),
    ("SZ", Some("SZL")),
    ("TC", Some("USD")),
    ("TD", Some("XAF")),
    ("TF", Some("EUR")),
    ("TG", Some("XOF")),
    ("TH", Some("THB")),
    ("TJ", Some("TJS")),
    ("TK", Some("NZD")),
    ("TL", Some("USD")),
    ("TM", Some("TMT")),
    ("TN", Some("TND")),
    ("TO", Some("TOP")),
    ("TR", Some("TRY")),
    ("TT", Some("TTD")),
    ("TV", Some("AUD")),
    ("TW", Some("TWD")),
    ("TZ", Some("TZS")),
    ("UA", Some("UAH")),
    ("UG", Some("UGX")),
    ("UM", Some("USD")),
    ("US", Some("USD")),
    ("UY", Some("UYU")),
    ("UZ", Some("UZS")),
    ("VA", Some("EUR")),
    ("VC", Some("XCD")),
    ("VE", Some("VES")),
    ("VG", Some("USD")),
    ("VI", Some("USD")),
    ("VN", Some("VND")),
    ("VU", Some("VUV")),
    ("WF", Some("XPF")),
    ("WS", Some("WST")),
    ("YE", Some("YER")),
    ("YT", Some("EUR")),
    ("ZA", Some("ZAR")),
    ("ZM", Some("ZMW")),
    ("ZW", Some("ZWG")),
];

/// Whether `code` (upper case, as stored) is an assigned country code.
pub fn is_country(code: &str) -> bool {
    COUNTRIES.binary_search_by(|(c, _)| (*c).cmp(code)).is_ok()
}

/// The currency country `code` uses, if it has one.
pub fn currency_of(code: &str) -> Option<&'static str> {
    COUNTRIES
        .binary_search_by(|(c, _)| (*c).cmp(code))
        .ok()
        .and_then(|i| COUNTRIES[i].1)
}

/// Every country code with its currency, in code order.
pub fn all() -> impl Iterator<Item = (&'static str, Option<&'static str>)> {
    COUNTRIES.iter().copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_every_assigned_code_in_order() {
        assert_eq!(COUNTRIES.len(), 249);
        assert!(COUNTRIES.windows(2).all(|w| w[0].0 < w[1].0));
        assert!(COUNTRIES
            .iter()
            .all(|(c, _)| c.len() == 2 && c.chars().all(|ch| ch.is_ascii_uppercase())));
    }

    #[test]
    fn every_currency_is_one_a_workspace_can_pick() {
        for (country, currency) in COUNTRIES {
            if let Some(code) = currency {
                let found = crate::utils::money::currency(code);
                assert!(
                    found.is_some_and(|c| !c.withdrawn),
                    "{country}: {code} is not a current currency"
                );
            }
        }
    }

    #[test]
    fn countries_name_their_currency() {
        assert_eq!(currency_of("AU"), Some("AUD"));
        assert_eq!(currency_of("NL"), Some("EUR"));
        assert_eq!(currency_of("BG"), Some("EUR"));
        assert_eq!(currency_of("AQ"), None);
        assert_eq!(currency_of("ZZ"), None);
        assert!(is_country("GB"));
        assert!(!is_country("UK"));
        assert!(!is_country("ZZ"));
        assert!(!is_country("au"));
    }
}
