//! Antigravity.
pub mod account;
mod cli;
mod hooks;
pub mod permissions;
pub mod plans;
pub mod process;
pub mod proto;
mod quotas;
mod reducer;
pub mod statusline;
pub mod transcript;

use crate::Discovery;
use crate::{Agent, Carries, Channel, PerOs, Support};
use crate::{Base, Location, Profiles, Source};

/// Antigravity's running language server, found and called on loopback: its
/// quota, and the permission requests it waits on. Platform runs it in
/// `platform/src/clients/antigravity/`.
pub static LOCAL_SERVICE: Channel = Channel {
    name: "Antigravity's local language server",
    carries: &[Carries::Requests, Carries::Quota],
    support: PerOs {
        macos: Support::Verified(()),
        windows: Support::Unverified(()),
        linux: Support::Unverified(()),
    },
};

/// Account reads are independently qualified from the permission observer and
/// remote control operations. Windows currently supports read-only discovery.
pub static ACCOUNT_SERVICE: Channel = Channel {
    name: "Antigravity's local account service",
    carries: &[Carries::Quota],
    support: PerOs {
        macos: Support::Verified(()),
        windows: Support::Unverified(()),
        linux: Support::Unverified(()),
    },
};

/// T3 Code runs Antigravity with a folder of its own per provider instance,
/// `~/.t3/userdata/providers/antigravity/<hash>`, holding `path`.
const fn t3_code(path: &'static str) -> Location {
    Location {
        base: Base::Home,
        env: &["T3CODE_HOME"],
        folders: &[".t3"],
        profiles: Some(Profiles::OnlyInside("userdata/providers/antigravity")),
        path,
        not_if: None,
    }
}

static SOURCES: [Source; 7] = [
    Source {
        reads_as: "antigravity",
        location: Location::home(&["GEMINI_CLI_HOME"], &[".gemini"], "antigravity-cli"),
    },
    Source {
        reads_as: "antigravity",
        location: Location::home(
            &["GEMINI_CLI_HOME"],
            &[".gemini"],
            "antigravity-cli/conversations",
        ),
    },
    Source {
        reads_as: "antigravity",
        location: Location::home(&["GEMINI_CLI_HOME"], &[".gemini"], "antigravity"),
    },
    Source {
        reads_as: "antigravity",
        location: Location::home(
            &["GEMINI_CLI_HOME"],
            &[".gemini"],
            "antigravity/conversations",
        ),
    },
    Source {
        reads_as: "antigravity",
        location: Location::home(&["GEMINI_CLI_HOME"], &[".gemini"], "antigravity-ide"),
    },
    Source {
        reads_as: "antigravity",
        location: t3_code("antigravity-acp"),
    },
    Source {
        reads_as: "antigravity",
        location: t3_code("antigravity-cli"),
    },
];
static DISCOVERY: Discovery = Discovery {
    storage: &[
        Location::home(&["GEMINI_CLI_HOME"], &[".gemini"], "antigravity"),
        Location::home(&["GEMINI_CLI_HOME"], &[".gemini"], "antigravity-cli"),
        Location::home(&["GEMINI_CLI_HOME"], &[".gemini"], "antigravity-ide"),
        t3_code("antigravity-acp"),
        t3_code("antigravity-cli"),
    ],
    settings: &[Location::home(
        &["GEMINI_CLI_HOME"],
        &[".gemini"],
        "config/hooks.json",
    )],
    sessions: &[
        Location::home(
            &["GEMINI_CLI_HOME"],
            &[".gemini"],
            "antigravity/conversations",
        ),
        Location::home(&["GEMINI_CLI_HOME"], &[".gemini"], "antigravity/brain"),
        Location::home(
            &["GEMINI_CLI_HOME"],
            &[".gemini"],
            "antigravity-cli/conversations",
        ),
        Location::home(&["GEMINI_CLI_HOME"], &[".gemini"], "antigravity-cli/brain"),
        Location::home(
            &["GEMINI_CLI_HOME"],
            &[".gemini"],
            "antigravity-ide/conversations",
        ),
        Location::home(&["GEMINI_CLI_HOME"], &[".gemini"], "antigravity-ide/brain"),
        t3_code("antigravity-acp/conversations"),
        t3_code("antigravity-acp/brain"),
        t3_code("antigravity-cli/conversations"),
        t3_code("antigravity-cli/brain"),
    ],
    commands: &["agy", "antigravity"],
    apps: &["Antigravity", "Antigravity IDE"],
    session_target: Some(conversation_target),
    ..Discovery::NONE
};

/// An Antigravity session opens on its conversation in the app, with its
/// folder; its CLI and T3 Code's ACP sessions have none there to open.
fn conversation_target(
    id: &str,
    cwd: Option<&str>,
    client: Option<&str>,
) -> Option<serde_json::Value> {
    let id = id.strip_prefix("antigravity:")?;
    (!matches!(client, Some("CLI" | "ACP")))
        .then(|| serde_json::json!({"kind":"antigravity-conversation","id":id,"cwd":cwd}))
}

pub static AGENT: Agent = Agent {
    id: "antigravity",
    name: "Antigravity",
    sessions: true,
    hooks: Some(&hooks::HOOKS),
    observer: None,
    channel: Some(&LOCAL_SERVICE),
    program: Some(process::PROGRAM),
    replies: None,
    turns: Some(&transcript::TURNS),
    items: Some(&transcript::ITEMS),
    sources: crate::everywhere(&SOURCES),
    discovery: &DISCOVERY,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Os;

    #[test]
    fn local_service_runs_on_all_supported_desktop_oses() {
        for os in [Os::MacOs, Os::Windows, Os::Linux] {
            assert!(LOCAL_SERVICE.runs_on(os), "{os:?}");
            assert_ne!(LOCAL_SERVICE.support.on(os).label(), "unsupported");
        }
    }

    #[test]
    fn cli_and_t3_code_sessions_open_nowhere() {
        let open = |client| conversation_target("antigravity:c1", Some("/w"), client);
        assert!(open(Some("CLI")).is_none());
        assert!(open(Some("ACP")).is_none());
        assert_eq!(open(Some("Desktop")).unwrap()["id"], "c1");
    }
}
