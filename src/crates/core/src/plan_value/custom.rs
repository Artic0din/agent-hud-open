//! The owner's own monthly price for an account (`customPlanPrices`, by
//! account id), for a plan the catalog cannot price or prices otherwise.
use crate::l10n::tr;
use agent_hud_agents::plans::Plan;
use serde_json::{json, Value};

pub(crate) const SETTING: &str = "customPlanPrices";
const MAX_ACCOUNTS: usize = 100;
const MAX_ACCOUNT_ID: usize = 300;
const MIN_MONTHLY_USD: f64 = 0.01;
const MAX_MONTHLY_USD: f64 = 100_000.0;
const MAX_NAME: usize = 80;

/// An owner's price: US dollars a month, and the plan's name if they gave one.
pub(super) struct Price {
    pub monthly_usd: f64,
    pub name: Option<String>,
}

fn valid_usd(usd: f64) -> bool {
    (MIN_MONTHLY_USD..=MAX_MONTHLY_USD).contains(&usd)
}

pub(crate) fn valid(value: &Value) -> bool {
    value.as_object().is_some_and(|prices| {
        prices.len() <= MAX_ACCOUNTS
            && prices.iter().all(|(account, price)| {
                !account.is_empty()
                    && account.len() <= MAX_ACCOUNT_ID
                    && price.is_object()
                    && price["monthlyUSD"].as_f64().is_some_and(valid_usd)
                    && (price["name"].is_null()
                        || price["name"].as_str().is_some_and(|name| {
                            name.chars().count() <= MAX_NAME && !name.chars().any(char::is_control)
                        }))
            })
    })
}

/// The owner's price for this account; settings read from disk are not
/// validated, so a price outside the bounds counts as none.
pub(super) fn price(settings: &Value, account: &str) -> Option<Price> {
    let price = &settings[SETTING][account];
    let monthly_usd = price["monthlyUSD"].as_f64().filter(|usd| valid_usd(*usd))?;
    let name = price["name"]
        .as_str()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned);
    Some(Price { monthly_usd, name })
}

impl Price {
    pub fn json(&self) -> Value {
        json!({"monthlyUSD":self.monthly_usd,"name":self.name})
    }

    /// The plan the page values the account by: the owner's price under the
    /// owner's name, else the catalog tier's or the reported plan's.
    pub fn plan(&self, provider: &str, tier: Option<&Plan>, label: Option<&str>) -> Value {
        let id = tier.map_or_else(|| format!("custom.{provider}"), |tier| tier.id.to_owned());
        let name = self
            .name
            .clone()
            .or_else(|| tier.map(|tier| tier.name.to_owned()))
            .or_else(|| label.map(str::to_owned))
            .unwrap_or_else(|| tr!("Custom"));
        json!({"id":id,"name":name,"monthlyUSD":self.monthly_usd,"multiple":null,"shortMultiple":null})
    }
}
