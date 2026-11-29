//! An asset's purchase cost: what was paid for it, kept beside its purchase
//! date as minor units with an ISO 4217 code, the way an asset record keeps
//! its cost. On a stock-tracked asset (`quantity` set) it is the cost of one
//! unit; nothing multiplies or divides it.
//!
//! Over the API it reads and writes as a record's cost does: a write takes
//! `{ "amount": "1250.50", "currency": "AUD" }` (the code optional, the
//! workspace currency filling it), and a read gives
//! `{ "amount", "currency", "amount_minor" }`. Staff only: the asset
//! projection leaves it out for anyone else.

use serde_json::{json, Value};

use crate::models::Asset;
use crate::services::custom_fields::money::{check_money, normalise_values};
use crate::services::custom_fields::schema::AttributeError;
use crate::utils::money;

/// The field name in request and response bodies.
pub const FIELD: &str = "purchase_cost";

/// A purchase cost in minor units of `currency`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurchaseCost {
    pub minor: i64,
    pub currency: String,
}

impl PurchaseCost {
    /// The cost as the API answers it.
    pub fn to_json(&self) -> Value {
        json!({
            "amount": money::format_minor(self.minor, &self.currency).ok(),
            "currency": self.currency,
            "amount_minor": self.minor,
        })
    }

    /// The cost as an import cell writes it, code first: `AUD 1250.50`.
    pub fn to_cell(&self) -> Option<String> {
        let amount = money::format_minor(self.minor, &self.currency).ok()?;
        Some(format!("{} {amount}", self.currency))
    }
}

/// The purchase cost an asset holds, if any.
pub fn of_asset(asset: &Asset) -> Option<PurchaseCost> {
    match (
        asset.purchase_cost_minor,
        asset.purchase_cost_currency.as_deref(),
    ) {
        (Some(minor), Some(currency)) => Some(PurchaseCost {
            minor,
            currency: currency.to_string(),
        }),
        _ => None,
    }
}

/// An asset's purchase cost as the API answers it, `null` when it has none.
pub fn json_of(asset: &Asset) -> Value {
    of_asset(asset).map_or(Value::Null, |c| c.to_json())
}

/// A body's `purchase_cost` value: `{ amount, currency? }`, the amount a
/// decimal string (or a whole JSON number) with `.` as the mark, the code
/// `default_currency` (the workspace's) when left out. Any other key, such
/// as the `amount_minor` a read gives back, is ignored. The error says why,
/// naming the field.
pub fn read(value: &Value, default_currency: Option<&str>) -> Result<PurchaseCost, String> {
    let Value::Object(given) = value else {
        return Err(format!(
            "{FIELD} must be an object such as {{ \"amount\": \"1250.50\", \"currency\": \"AUD\" }}"
        ));
    };
    let mut written = serde_json::Map::new();
    for key in ["amount", "currency"] {
        if let Some(v) = given.get(key) {
            written.insert(key.to_string(), v.clone());
        }
    }
    let prop = json!({ "type": "object", "format": "money" });
    let schema = json!({ "type": "object", "properties": { FIELD: prop } });
    let values = json!({ FIELD: Value::Object(written) });
    let normalised = normalise_values(&schema, &values, default_currency).map_err(|e| match e {
        AttributeError::BadMoney { reason, .. } => format!("{FIELD} {reason}"),
        other => other.to_string(),
    })?;
    let (minor, currency) =
        check_money(&prop, &normalised[FIELD]).map_err(|reason| format!("{FIELD} {reason}"))?;
    if minor < 0 {
        return Err(format!("{FIELD} must be 0 or more"));
    }
    Ok(PurchaseCost { minor, currency })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cost_reads_canonical_with_the_workspace_currency_filling_in() {
        let cost = read(&json!({ "amount": "1250.5" }), Some("AUD")).unwrap();
        assert_eq!(
            cost,
            PurchaseCost {
                minor: 125050,
                currency: "AUD".into()
            }
        );
        assert_eq!(
            cost.to_json(),
            json!({ "amount": "1250.50", "currency": "AUD", "amount_minor": 125050 })
        );
        assert_eq!(cost.to_cell().as_deref(), Some("AUD 1250.50"));

        // Its own code wins, lower case or not, and a read's shape reads back.
        let yen = read(&json!({ "amount": 3000, "currency": "jpy" }), Some("AUD")).unwrap();
        assert_eq!((yen.minor, yen.currency.as_str()), (3000, "JPY"));
        let echoed = cost.to_json();
        assert_eq!(read(&echoed, None).unwrap(), cost);
    }

    #[test]
    fn a_cost_that_isnt_money_is_refused_with_why() {
        let refused = |v: Value, currency: Option<&str>| read(&v, currency).unwrap_err();
        assert!(refused(json!("1250.50"), Some("AUD")).contains("must be an object"));
        assert!(refused(json!({ "amount": "12.345" }), Some("AUD")).starts_with("purchase_cost"));
        assert!(refused(json!({ "amount": "-5" }), Some("AUD")).contains("0 or more"));
        assert!(refused(json!({ "amount": "5", "currency": "ZZZ" }), None).contains("ZZZ"));
        assert!(refused(json!({ "amount": "5" }), None).contains("currency"));
        assert!(refused(json!({ "amount": 1.5 }), Some("AUD")).contains("decimal string"));
        assert!(refused(json!({ "currency": "AUD" }), None).contains("amount"));
    }
}
