//! xAI's tiers that Grok Bot spends (x.ai/grok, checked as of
//! `plans::CHECKED`): the legacy SuperGrok and SuperGrok Heavy, and the X
//! Subscription bundle tiers Premium, Super and Ultra. The reader reports the
//! Bot's plan label. xAI publishes 4x, 15x and 50x Plus multiples for the
//! shared X Subscription pool, but `multiple` stays None so advice never
//! compares that shared pool with legacy SuperGrok allowances.
use crate::plans::{Catalog, Plan};

pub static CATALOG: Catalog = Catalog {
    provider: "grok-bot",
    plans: &[
        Plan {
            id: "grok.supergrok",
            name: "SuperGrok",
            monthly_usd: 30.0,
            multiple: None,
            short_multiple: None,
            spellings: &["supergrok"],
        },
        Plan {
            id: "grok.premium",
            name: "Premium",
            monthly_usd: 30.0,
            multiple: None,
            short_multiple: None,
            spellings: &["premium"],
        },
        Plan {
            id: "grok.super",
            name: "Super",
            monthly_usd: 100.0,
            multiple: None,
            short_multiple: None,
            spellings: &["super"],
        },
        Plan {
            id: "grok.ultra",
            name: "Ultra",
            monthly_usd: 200.0,
            multiple: None,
            short_multiple: None,
            spellings: &["ultra"],
        },
        Plan {
            id: "grok.heavy",
            name: "SuperGrok Heavy",
            monthly_usd: 300.0,
            multiple: None,
            short_multiple: None,
            spellings: &["supergrokheavy"],
        },
    ],
};
