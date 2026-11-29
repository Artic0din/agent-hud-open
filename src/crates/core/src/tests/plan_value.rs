//! A plan's value at list prices, from the calls on this Mac and the
//! account's reported plan.
use super::*;

#[test]
fn an_accounts_plan_is_valued_from_its_providers_calls_and_kept_with_its_readings() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join(".claude/projects/p");
    fs::create_dir_all(&root).unwrap();
    let now = Utc::now().timestamp_millis();
    let iso = |at: i64| {
        DateTime::<Utc>::from_timestamp_millis(at)
            .unwrap()
            .to_rfc3339()
    };
    let id = "31111111-2222-3333-4444-555555555555";
    let call = |message: &str, model: &str, input: u64| {
        json!({"type":"assistant","sessionId":id,"timestamp":iso(now - 600_000),
            "message":{"id":message,"model":model,"role":"assistant","content":[{"type":"text","text":"Done."}],
            "usage":{"input_tokens":input,"output_tokens":100_000,"cache_creation_input_tokens":0,"cache_read_input_tokens":0}}})
    };
    fs::write(
        root.join(format!("{id}.jsonl")),
        format!(
            "{}\n{}\n",
            call("m1", "claude-opus-4-5", 1_000_000),
            call("m2", "claude-sonnet-4-5", 200_000)
        ),
    )
    .unwrap();
    let mut core = fixture(temp.path());
    core.set_account_projection(AccountProjection {
        accounts: vec![
            json!({"id":"claude:a","provider":"claude","label":"a@example.com","plan":"max_20x"}),
            json!({"id":"deepseek:a","provider":"deepseek","label":"d"}),
        ],
        quotas: vec![
            json!({"id":"claude:a:weekly","vendor":"claude","accountId":"claude:a","name":"Weekly",
                   "usedPercent":12.0,"observedAt":iso(now - 60_000),"resetAt":iso(now + 86_400_000),
                   "windowDurationSeconds":604_800}),
        ],
        ..Default::default()
    });
    let plan: Option<String> = core
        .database
        .as_ref()
        .unwrap()
        .query_row(
            "SELECT plan FROM quota_sample WHERE window_id='claude:a:weekly'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        plan.as_deref(),
        Some("claude.max20x"),
        "the reading keeps its plan"
    );
    core.request("snapshot", json!({})).unwrap();
    let value = core.request("plan_value", json!({})).unwrap();
    assert_eq!(value["kind"], "plan_value");
    assert_eq!(value["checked"], agent_hud_agents::plans::CHECKED);
    let accounts = value["accounts"].as_array().unwrap();
    assert_eq!(
        accounts.len(),
        1,
        "a provider without a plan catalog is left out"
    );
    let account = &accounts[0];
    assert_eq!(account["plan"]["name"], "Ultra");
    assert_eq!(account["plan"]["monthlyUSD"], 200.0);
    let usd = account["value"]["amounts"]["USD"].as_f64().unwrap();
    assert!(usd > 0.0, "{account}");
    assert!((account["ratio"].as_f64().unwrap() - usd / 200.0).abs() < 1e-9);
    assert_eq!(
        account["partial"], true,
        "the ledger begins inside the 30 days"
    );
    assert!(account["advice"].is_null(), "no completed cycles yet");
    assert!(account["unavailable"].is_null());
    assert_eq!(account["providerName"], "Claude");
    let models = account["models"].as_array().unwrap();
    assert_eq!(
        models.iter().map(|model| &model["id"]).collect::<Vec<_>>(),
        [
            "claude-model:claude-opus-4-5",
            "claude-model:claude-sonnet-4-5"
        ],
        "the provider's models, most used first"
    );
    assert_eq!(models[0]["tokens"], 1_100_000);
    assert!(models[0]["name"].as_str().unwrap().contains("Opus"));

    // A model the page hides is left out of the value; with every one
    // hidden there is none.
    let mut without = |hidden: Value| {
        core.request("plan_value", json!({ "hiddenModels": hidden }))
            .unwrap()["accounts"][0]
            .clone()
    };
    let sonnet = without(json!(["claude-model:claude-opus-4-5"]));
    let sonnet_usd = sonnet["value"]["amounts"]["USD"].as_f64().unwrap();
    assert!(sonnet_usd > 0.0 && sonnet_usd < usd, "{sonnet}");
    assert_eq!(sonnet["value"]["tokens"], 300_000);
    assert_eq!(
        sonnet["models"].as_array().unwrap().len(),
        2,
        "hidden models stay listed"
    );
    let none = without(json!([
        "claude-model:claude-opus-4-5",
        "claude-model:claude-sonnet-4-5"
    ]));
    assert!(none["value"].is_null() && none["ratio"].is_null(), "{none}");
    assert!(none["unavailable"].as_str().unwrap().contains("hidden"));
    assert!(core
        .request("plan_value", json!({"hiddenModels": "claude"}))
        .is_err());
}

const WEEK_MS: i64 = 7 * 86_400_000;

fn at(ms: i64) -> String {
    DateTime::<Utc>::from_timestamp_millis(ms)
        .unwrap()
        .to_rfc3339()
}

/// A Claude account with one Opus call on this Mac ten minutes ago, and its
/// weekly window's readings.
fn claude_account(home: &Path, plan: Value, quotas: Vec<Value>) -> AgentHudCore {
    let root = home.join(".claude/projects/p");
    fs::create_dir_all(&root).unwrap();
    let id = "41111111-2222-3333-4444-555555555555";
    let call = json!({"type":"assistant","sessionId":id,"timestamp":at(Utc::now().timestamp_millis() - 600_000),
        "message":{"id":"m1","model":"claude-opus-4-5","role":"assistant","content":[{"type":"text","text":"Done."}],
        "usage":{"input_tokens":1_000_000,"output_tokens":100_000,"cache_creation_input_tokens":0,"cache_read_input_tokens":0}}});
    fs::write(root.join(format!("{id}.jsonl")), format!("{call}\n")).unwrap();
    let mut core = fixture(home);
    core.set_account_projection(AccountProjection {
        accounts: vec![
            json!({"id":"claude:a","provider":"claude","label":"a@example.com","plan":plan}),
        ],
        quotas,
        ..Default::default()
    });
    core.request("snapshot", json!({})).unwrap();
    core
}

fn valued(core: &mut AgentHudCore) -> Value {
    core.request("plan_value", json!({})).unwrap()["accounts"][0].clone()
}

fn set_plan_prices(core: &mut AgentHudCore, prices: Value) -> u64 {
    core.request(
        "set_setting",
        json!({"key":"customPlanPrices","value":prices}),
    )
    .unwrap()["statisticsRevision"]
        .as_u64()
        .unwrap()
}

#[test]
fn an_owners_monthly_price_values_an_account_whose_plan_has_no_list_price() {
    let temp = tempfile::tempdir().unwrap();
    let mut core = claude_account(temp.path(), Value::Null, vec![]);
    let unpriced = valued(&mut core);
    assert!(
        unpriced["plan"].is_null() && unpriced["ratio"].is_null(),
        "{unpriced}"
    );
    assert!(unpriced["custom"].is_null());
    let usd = unpriced["value"]["amounts"]["USD"].as_f64().unwrap();
    assert!(usd > 0.0);

    let before = core.request("snapshot", json!({})).unwrap()["statisticsRevision"]
        .as_u64()
        .unwrap();
    let after = set_plan_prices(&mut core, json!({"claude:a":{"monthlyUSD":50.0}}));
    assert_ne!(
        after, before,
        "the pages that show plan value read it again"
    );
    let priced = valued(&mut core);
    assert_eq!(priced["plan"]["id"], "custom.claude");
    assert_eq!(priced["plan"]["name"], "Custom");
    assert_eq!(priced["plan"]["monthlyUSD"], 50.0);
    assert_eq!(priced["custom"], json!({"monthlyUSD":50.0,"name":null}));
    assert_eq!(priced["ratio"].as_f64(), Some(usd / 50.0));

    set_plan_prices(
        &mut core,
        json!({"claude:a":{"monthlyUSD":25.0,"name":" Team seat "}}),
    );
    let named = valued(&mut core);
    assert_eq!(named["plan"]["name"], "Team seat");
    assert_eq!(named["ratio"].as_f64(), Some(usd / 25.0));
}

#[test]
fn an_owners_monthly_price_replaces_a_tiers_list_price_and_its_advice() {
    let temp = tempfile::tempdir().unwrap();
    let now = Utc::now().timestamp_millis();
    // Four completed weeks on Max 5x, two of them run out; the fifth runs.
    let start = now - 4 * WEEK_MS - 12 * 3_600_000;
    let window = json!({"id":"claude:a:weekly","vendor":"claude","accountId":"claude:a","name":"Weekly",
        "usedPercent":5.0,"observedAt":at(now - 60_000),"resetAt":at(start + 5 * WEEK_MS),
        "windowDurationSeconds":604_800,"allModels":true});
    let mut core = claude_account(temp.path(), json!("max_5x"), vec![window]);
    {
        let db = core.database.as_ref().unwrap();
        for (week, peak) in [100.0, 40.0, 97.0, 60.0, 10.0].iter().enumerate() {
            for hour in 0..168 {
                let observed = start + week as i64 * WEEK_MS + hour * 3_600_000;
                if observed >= now - 60_000 {
                    break;
                }
                db.execute(
                    "INSERT OR REPLACE INTO quota_sample(window_id,observed_at_ms,remaining,plan) VALUES(?1,?2,?3,?4)",
                    rusqlite::params!["claude:a:weekly", observed, 100.0 - peak * hour as f64 / 167.0, "claude.max5x"],
                )
                .unwrap();
            }
        }
    }
    let listed = valued(&mut core);
    assert_eq!(listed["plan"]["monthlyUSD"], 100.0);
    assert_eq!(listed["advice"]["plan"]["id"], "claude.max20x", "{listed}");
    let usd = listed["value"]["amounts"]["USD"].as_f64().unwrap();

    set_plan_prices(&mut core, json!({"claude:a":{"monthlyUSD":80.0}}));
    let custom = valued(&mut core);
    assert_eq!(custom["plan"]["id"], "claude.max5x");
    assert_eq!(custom["plan"]["name"], listed["plan"]["name"]);
    assert_eq!(custom["plan"]["monthlyUSD"], 80.0);
    assert_eq!(custom["ratio"].as_f64(), Some(usd / 80.0));
    assert!(
        custom["advice"].is_null(),
        "list-price advice would mislead"
    );

    set_plan_prices(&mut core, json!({}));
    let restored = valued(&mut core);
    assert_eq!(restored["plan"], listed["plan"]);
    assert_eq!(restored["ratio"].as_f64(), Some(usd / 100.0));
    assert!(restored["custom"].is_null());
}

#[test]
fn a_monthly_price_must_be_positive_bounded_and_an_object() {
    let temp = tempfile::tempdir().unwrap();
    let mut core = fixture(temp.path());
    for invalid in [
        json!({"claude:a":{"monthlyUSD":0.0}}),
        json!({"claude:a":{"monthlyUSD":0.001}}),
        json!({"claude:a":{"monthlyUSD":-5.0}}),
        json!({"claude:a":{"monthlyUSD":100_001.0}}),
        json!({"claude:a":{"monthlyUSD":"20"}}),
        json!({"claude:a":20.0}),
        json!({"claude:a":{"monthlyUSD":20.0,"name":"x".repeat(81)}}),
        json!({"claude:a":{"monthlyUSD":20.0,"name":"a\nb"}}),
        json!({"":{"monthlyUSD":20.0}}),
        json!([{"monthlyUSD":20.0}]),
        json!(null),
    ] {
        let set = core.request(
            "set_setting",
            json!({"key":"customPlanPrices","value":invalid}),
        );
        assert!(set.is_err(), "{invalid}");
    }
    assert_eq!(core.settings["customPlanPrices"], json!({}));
    assert!(core
        .request(
            "set_setting",
            json!({"key":"customPlanPrices","value":{"claude:a":{"monthlyUSD":0.01}}})
        )
        .is_ok());
    core.request("set_setting", json!({"key":"customPlanPrices","value":{}}))
        .unwrap();
    let many = (0..101)
        .map(|n| (format!("a{n}"), json!({"monthlyUSD":1.0})))
        .collect::<serde_json::Map<_, _>>();
    assert!(core
        .request(
            "set_setting",
            json!({"key":"customPlanPrices","value":many})
        )
        .is_err());
}

#[test]
fn a_newer_price_catalog_reprices_saved_session_checkpoints_on_launch() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join(".claude/projects/p");
    fs::create_dir_all(&root).unwrap();
    let id = "51111111-2222-3333-4444-555555555555";
    let call = json!({"type":"assistant","sessionId":id,"timestamp":at(Utc::now().timestamp_millis() - 600_000),
        "message":{"id":"m1","model":"claude-fable-5-2","role":"assistant","content":[{"type":"text","text":"Done."}],
        "usage":{"input_tokens":1_000_000,"output_tokens":100_000,"cache_creation_input_tokens":0,"cache_read_input_tokens":0}}});
    let log_path = root.join(format!("{id}.jsonl"));
    fs::write(&log_path, format!("{call}\n")).unwrap();

    let mut first = fixture(temp.path());
    first.request("snapshot", json!({})).unwrap();
    let recorded: String = first
        .database
        .as_ref()
        .unwrap()
        .query_row(
            "SELECT value FROM ingestion_meta WHERE key='pricing_checked_on'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(recorded, crate::pricing::catalog_fingerprint());

    // Simulate a database saved under an older catalog where Fable 5.2 had no list price.
    {
        let db = first.database.as_ref().unwrap();
        let head = first.logs.get_mut(&log_path).unwrap();
        head.list_cost = None;
        head.priced_cost = None;
        head.unpriced_tokens = Some(1_100_000);
        head.list_cost_priced = true;
        let encoded = serde_json::to_string(&*head).unwrap();
        let updated = db
            .execute(
                "UPDATE ingestion_logs SET head=?1 WHERE path=?2",
                rusqlite::params![
                    encoded,
                    crate::log_files::native_path(&log_path).to_string_lossy()
                ],
            )
            .unwrap();
        assert_eq!(updated, 1, "the stale head is saved under the log's key");
        db.execute(
            "UPDATE ingestion_meta SET value='2026-10-26' WHERE key='pricing_checked_on'",
            [],
        )
        .unwrap();
    }
    drop(first);

    let mut reopened = fixture(temp.path());
    assert!(
        !reopened.logs[&log_path].list_cost_priced,
        "older catalog snapshot invalidates saved session costs"
    );
    assert!(
        reopened.indexing(),
        "collector stays on the fast schedule while repricing work remains"
    );
    reopened.request("snapshot", json!({})).unwrap();
    let head = &reopened.logs[&log_path];
    assert!(head.list_cost_priced);
    assert!(!reopened.indexing());
    assert_eq!(head.unpriced_tokens, Some(0));
    assert_eq!(
        head.list_cost,
        Some(12_000_000_000_000),
        "1M input ($8) + 100K output ($4) = $12"
    );
    let updated: String = reopened
        .database
        .as_ref()
        .unwrap()
        .query_row(
            "SELECT value FROM ingestion_meta WHERE key='pricing_checked_on'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(updated, crate::pricing::catalog_fingerprint());
}

#[test]
fn a_failed_reprice_write_leaves_checkpoint_eligible_and_holds_catalog_marker() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join(".claude/projects/p");
    fs::create_dir_all(&root).unwrap();
    let id = "61111111-2222-3333-4444-555555555555";
    let call = json!({"type":"assistant","sessionId":id,"timestamp":at(Utc::now().timestamp_millis() - 600_000),
        "message":{"id":"m1","model":"claude-fable-5-2","role":"assistant","content":[{"type":"text","text":"Done."}],
        "usage":{"input_tokens":1_000_000,"output_tokens":100_000,"cache_creation_input_tokens":0,"cache_read_input_tokens":0}}});
    let log_path = root.join(format!("{id}.jsonl"));
    fs::write(&log_path, format!("{call}\n")).unwrap();

    let mut first = fixture(temp.path());
    first.request("snapshot", json!({})).unwrap();
    {
        let db = first.database.as_ref().unwrap();
        let head = first.logs.get_mut(&log_path).unwrap();
        head.list_cost = None;
        head.priced_cost = None;
        head.unpriced_tokens = Some(1_100_000);
        head.list_cost_priced = true;
        let encoded = serde_json::to_string(&*head).unwrap();
        let updated = db
            .execute(
                "UPDATE ingestion_logs SET head=?1 WHERE path=?2",
                rusqlite::params![
                    encoded,
                    crate::log_files::native_path(&log_path).to_string_lossy()
                ],
            )
            .unwrap();
        assert_eq!(updated, 1, "the stale head is saved under the log's key");
        db.execute(
            "UPDATE ingestion_meta SET value='2026-10-26' WHERE key='pricing_checked_on'",
            [],
        )
        .unwrap();
    }
    drop(first);

    let mut reopened = fixture(temp.path());
    assert!(!reopened.logs[&log_path].list_cost_priced);
    reopened
        .database
        .as_ref()
        .unwrap()
        .execute(
            "CREATE TRIGGER block_head_update BEFORE UPDATE ON ingestion_logs
             BEGIN SELECT RAISE(ABORT, 'disk full'); END;",
            [],
        )
        .unwrap();
    let before = reopened.request("snapshot", json!({})).unwrap()["statisticsRevision"]
        .as_u64()
        .unwrap();
    assert!(
        !reopened.logs[&log_path].list_cost_priced,
        "failed checkpoint write keeps the log eligible for retry"
    );
    assert!(
        !reopened.indexing(),
        "stalled pass stops fast polling until next launch or price edit"
    );
    let stalled = reopened
        .request("snapshot", json!({"changesOnly": true}))
        .unwrap();
    assert_eq!(
        stalled["unchanged"], true,
        "no persisted repricing leaves the snapshot unchanged"
    );
    let marker: String = reopened
        .database
        .as_ref()
        .unwrap()
        .query_row(
            "SELECT value FROM ingestion_meta WHERE key='pricing_checked_on'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(marker, "2026-10-26");

    // Once writes succeed again, a subsequent `changesOnly` snapshot persists the cost,
    // invalidates the render guard, and advances the catalog marker.
    reopened
        .database
        .as_ref()
        .unwrap()
        .execute("DROP TRIGGER block_head_update", [])
        .unwrap();
    let recovered = reopened
        .request("snapshot", json!({"changesOnly": true}))
        .unwrap();
    assert_ne!(recovered["unchanged"], true);
    assert!(recovered["statisticsRevision"].as_u64().unwrap() > before);
    assert!(reopened.logs[&log_path].list_cost_priced);
    let saved_head: Value = serde_json::from_str(
        &reopened
            .database
            .as_ref()
            .unwrap()
            .query_row::<String, _, _>(
                "SELECT head FROM ingestion_logs WHERE path=?1",
                rusqlite::params![crate::log_files::native_path(&log_path).to_string_lossy()],
                |row| row.get(0),
            )
            .unwrap(),
    )
    .unwrap();
    assert_eq!(saved_head["list_cost"], 12_000_000_000_000i64);
    assert_eq!(saved_head["unpriced_tokens"], 0);
    let updated: String = reopened
        .database
        .as_ref()
        .unwrap()
        .query_row(
            "SELECT value FROM ingestion_meta WHERE key='pricing_checked_on'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(updated, crate::pricing::catalog_fingerprint());
}
