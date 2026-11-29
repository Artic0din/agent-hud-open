//! Devin's individual tiers (devin.ai/pricing, checked as of
//! `plans::CHECKED`). The reader reports the plan its cached status names:
//! `Pro` or `Max`. Teams is priced per seat and Enterprise by quote.
use crate::plans::{Catalog, Plan};

pub static CATALOG: Catalog = Catalog {
    provider: "devin",
    plans: &[
        Plan {
            id: "devin.pro",
            name: "Pro",
            monthly_usd: 20.0,
            multiple: None,
            short_multiple: None,
            spellings: &["pro"],
        },
        Plan {
            id: "devin.max",
            name: "Max",
            monthly_usd: 200.0,
            multiple: None,
            short_multiple: None,
            spellings: &["max"],
        },
    ],
};
