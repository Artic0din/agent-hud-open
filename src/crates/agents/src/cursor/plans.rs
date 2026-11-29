//! Cursor's individual tiers (cursor.com/pricing, checked as of
//! `plans::CHECKED`). The reader reports the account's `membershipType`:
//! the legacy `pro`, `pro_plus` and `ultra`, or an X Subscription bundle
//! tier, `plus`, `premium` or `super`. xAI publishes 4x, 15x and 50x Plus
//! multiples for the shared X Subscription pool, but `multiple` stays None
//! here so advice never compares that shared pool with legacy Cursor tiers.
use crate::plans::{Catalog, Plan};

pub static CATALOG: Catalog = Catalog {
    provider: "cursor",
    plans: &[
        Plan {
            id: "cursor.plus",
            name: "Plus",
            monthly_usd: 8.0,
            multiple: None,
            short_multiple: None,
            spellings: &["plus"],
        },
        Plan {
            id: "cursor.pro",
            name: "Pro",
            monthly_usd: 20.0,
            multiple: Some(1.0),
            short_multiple: None,
            spellings: &["pro"],
        },
        Plan {
            id: "cursor.premium",
            name: "Premium",
            monthly_usd: 30.0,
            multiple: None,
            short_multiple: None,
            spellings: &["premium"],
        },
        Plan {
            id: "cursor.proplus",
            name: "Pro+",
            monthly_usd: 60.0,
            multiple: Some(3.0),
            short_multiple: None,
            spellings: &["proplus"],
        },
        Plan {
            id: "cursor.super",
            name: "Super",
            monthly_usd: 100.0,
            multiple: None,
            short_multiple: None,
            spellings: &["super"],
        },
        Plan {
            id: "cursor.ultra",
            name: "Ultra",
            monthly_usd: 200.0,
            multiple: Some(20.0),
            short_multiple: None,
            spellings: &["ultra"],
        },
    ],
};
