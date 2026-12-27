//! Addresses that the server answers and that nobody described.

use std::collections::BTreeSet;
use std::io;
use std::path::Path;

use crate::{Finding, notes};

/// The one place for addresses.
const TABLE: &str = "crates/server/src/api/table.rs";
/// Where addresses could be answered beside it.
const LOOK_IN: &[&str] = &["crates/server/src", "crates/review/src"];
/// It gives the answer for an address that does not exist.
const REST: &str = "/v1/{*rest}";
/// Other ways to add routes, which this check cannot follow.
const HIDDEN: &[&str] = &[".nest(", ".nest_service(", ".route_service("];

/// How many addresses may be older than the table. When some go, lower it. It never goes up.
const MOST_OLD: usize = 86;

/// The addresses that are older than the table. Each one goes when its action is in the table, and none may be added.
/// The program is not released with one of them.
const OLD: &[&str] = &[
    "/api/activity",
    "/api/agents",
    "/api/artifact",
    "/api/chain",
    "/api/collection",
    "/api/collection/save",
    "/api/comment",
    "/api/content",
    "/api/decide",
    "/api/doubts",
    "/api/favourites",
    "/api/favourites/keep",
    "/api/file",
    "/api/frame",
    "/api/home",
    "/api/join",
    "/api/join/allow",
    "/api/join/refuse",
    "/api/keys",
    "/api/keys/add",
    "/api/keys/end",
    "/api/logins",
    "/api/logins/end",
    "/api/made",
    "/api/names",
    "/api/page",
    "/api/page/back",
    "/api/page/field",
    "/api/page/keep",
    "/api/page/save",
    "/api/page/seen",
    "/api/page/still",
    "/api/page/trash",
    "/api/page/under",
    "/api/pages",
    "/api/pages/find",
    "/api/plugins",
    "/api/pulse",
    "/api/settle",
    "/api/start",
    "/api/tips",
    "/api/trash",
    "/api/trash/back",
    "/v1/login/agent",
    "/v1/login/computer",
    "/v1/members",
    "/v1/members/role",
    "/v1/spaces",
    "/v1/start",
    "/v1/team/agents",
    "/v1/team/answer",
    "/v1/team/ask",
    "/v1/team/ask_page",
    "/v1/team/assign",
    "/v1/team/beginning",
    "/v1/team/board",
    "/v1/team/changed",
    "/v1/team/claim",
    "/v1/team/close",
    "/v1/team/give_up",
    "/v1/team/inbox",
    "/v1/team/journal",
    "/v1/team/keep",
    "/v1/team/make_work",
    "/v1/team/member",
    "/v1/team/outbox",
    "/v1/team/playbook",
    "/v1/team/playbooks",
    "/v1/team/push",
    "/v1/team/queried",
    "/v1/team/query",
    "/v1/team/renew",
    "/v1/team/reply",
    "/v1/team/review",
    "/v1/team/run",
    "/v1/team/runs",
    "/v1/team/seen",
    "/v1/team/skip",
    "/v1/team/start",
    "/v1/team/stop",
    "/v1/team/task",
    "/v1/team/tips",
    "/v1/team/today",
    "/v1/team/tools",
    "/v1/team/trigger",
    "/v1/team/under",
];

/// Every address is in the table, or on the list of old ones that only gets shorter.
pub fn described(root: &Path) -> io::Result<Vec<Finding>> {
    let mut found = Vec::new();
    let mut used = BTreeSet::new();
    for folder in LOOK_IN {
        for file in notes::files(&root.join(folder), "rs")? {
            let at = notes::relative(root, &file);
            if at != TABLE {
                look(&at, &std::fs::read_to_string(&file)?, OLD, &mut used, &mut found);
            }
        }
    }
    found.extend(gone(OLD, &used));
    if OLD.len() > MOST_OLD {
        found.push(Finding::new(
            "xtask/src/routes.rs",
            format!("there are {} old addresses, and {MOST_OLD} is the most", OLD.len()),
            format!("describe the new one in {TABLE}"),
        ));
    }
    Ok(found)
}

fn look(at: &str, text: &str, old: &[&str], used: &mut BTreeSet<String>, found: &mut Vec<Finding>) {
    let text = text.split("#[cfg(test)]").next().unwrap_or_default();
    let line = |place: usize| format!("{at}:{}", text[..place].matches('\n').count() + 1);
    let fix = format!("add a line to {TABLE} instead");
    for (place, call) in text.match_indices(".route(") {
        let rest = text[place + call.len()..].trim_start();
        let Some(path) = rest.strip_prefix('"').and_then(|rest| rest.split('"').next()) else {
            found.push(Finding::new(line(place), "a route whose address is not written here", &fix));
            continue;
        };
        if path != REST {
            check(path, line(place), old, used, found, &fix);
        }
    }
    // The old app looks at addresses by hand, so any mention of one counts.
    for (place, _) in text.match_indices("\"/api/") {
        let path = text[place + 1..].split(['"', '?']).next().unwrap_or_default();
        if path != "/api/" {
            check(path, line(place), old, used, found, &fix);
        }
    }
    for hidden in HIDDEN {
        for (place, _) in text.match_indices(hidden) {
            found.push(Finding::new(
                line(place),
                format!("`{hidden}` hides which addresses there are"),
                &fix,
            ));
        }
    }
}

fn check(
    path: &str,
    at: String,
    old: &[&str],
    used: &mut BTreeSet<String>,
    found: &mut Vec<Finding>,
    fix: &str,
) {
    if old.contains(&path) {
        used.insert(path.to_owned());
    } else {
        found.push(Finding::new(at, format!("`{path}` is not described"), fix));
    }
}

fn gone(old: &[&str], used: &BTreeSet<String>) -> Vec<Finding> {
    let gone = old.iter().filter(|path| !used.contains(**path));
    gone.map(|path| {
        Finding::new(
            "xtask/src/routes.rs",
            format!("`{path}` is on the list of old addresses, and nobody answers it"),
            "take it off the list, and lower `MOST_OLD`",
        )
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Scenario: one-interface: Someone adds an address and does not describe it
    #[test]
    fn a_route_beside_the_table_is_named() {
        let text = r#"
            Router::new()
                .route("/v1/old", post(old))
                .route(
                    "/v1/new",
                    get(new),
                )
                .route("/v1/{*rest}", any(nothing))
                .route(ADDRESS, get(hidden))
                .nest("/v1/more", more())
            let is_data = path.starts_with("/api/");
            (true, "/api/old" | "/api/new") => 1,
            self.ask("/api/old?all=1")
            #[cfg(test)]
            .route("/v1/only-in-a-test", get(it))
        "#;
        let (mut used, mut found) = (BTreeSet::new(), Vec::new());
        look("a.rs", text, &["/v1/old", "/api/old", "/api/left"], &mut used, &mut found);
        let said: Vec<_> = found.iter().map(|one| (one.at.as_str(), one.problem.as_str())).collect();
        assert_eq!(
            said,
            [
                ("a.rs:4", "`/v1/new` is not described"),
                ("a.rs:9", "a route whose address is not written here"),
                ("a.rs:12", "`/api/new` is not described"),
                ("a.rs:10", "`.nest(` hides which addresses there are"),
            ]
        );
        let gone = gone(&["/v1/old", "/api/old", "/api/left"], &used);
        assert_eq!(gone.len(), 1);
        assert!(gone[0].problem.contains("/api/left"));
    }
}
