//! Reads the page that a link leads to. A person copies the link from the browser, or a stored text holds it, so it
//! could lead anywhere: a key goes only to a server that this computer is logged in to.

use std::path::Path;

use factkeep_app::{Address, Error};
use factkeep_contract::Author;
use serde_json::json;

use crate::Said;
use crate::locate::{client, instance_at, named_store};
use crate::problem::Problem;
use crate::settings::Logins;

pub fn page(link: &str, here: &Path, author: &Author) -> Result<Said, Problem> {
    let mut known: Vec<String> = Logins::read()?.keys.into_keys().collect();
    known.extend(named_store(None)?.map(|named| named.trim_end_matches('/').to_owned()));
    let Found { server, path } = find(link, known)?;
    let instance = instance_at(here, &Address::Remote(server.clone()), author)?;
    let text = client(&server, None, here, author, &instance)?.0.page(&path)?;
    let from = format!("From {server}. If an address in this text begins with `/`, put that in front.");
    Ok(Said::new(format!("{from}\n\n{text}"), json!({"address": link, "server": server, "text": text})))
}

#[derive(Debug, PartialEq)]
struct Found {
    /// The address of a login, just as it was kept.
    server: String,
    path: String,
}

/// Which of the servers that are known has this page.
fn find(link: &str, known: Vec<String>) -> Result<Found, Problem> {
    let wrong = || {
        let help = "this is not the address of a page: copy it from the browser, such as \
                    https://facts.example.com/pages/reports/may";
        Error::Address(help.into())
    };
    let link = link.split('#').next().unwrap_or_default();
    let (origin, rest) = split(link).ok_or_else(wrong)?;
    let below = |server: String| {
        let (its_origin, folder) = split(&server)?;
        let path = rest.strip_prefix(folder).filter(|_| its_origin == origin)?;
        let path = match path.chars().next() {
            Some('/') => path.to_owned(),
            Some('?') | None => format!("/{path}"),
            // A server at /team does not have what lies at /teams.
            Some(_) => return None,
        };
        Some((folder.len(), Found { server, path }))
    };
    let found = known.into_iter().filter_map(below).max_by_key(|(depth, _)| *depth);
    let (_, found) = found.ok_or_else(|| {
        Problem::new(
            "no_key",
            format!(
                "nobody on this computer is logged in to {origin}, so nothing was sent there. A link can lead \
                 anywhere: ask the person you work for. If they trust this server, they run `factkeep login {origin}`"
            ),
        )
    })?;
    // With `..` a link could leave the folder of the server, for something else on the same computer.
    let path = found.path.split('?').next().unwrap_or_default();
    let is_plain = path.chars().all(|sign| sign.is_ascii_alphanumeric() || "/._-".contains(sign));
    if !is_plain || path.contains("/.") || path.contains("//") {
        return Err(wrong().into());
    }
    Ok(found)
}

/// The start of an address in the one way to write it, and what follows. Nothing if a browser and this program could
/// read the name of the server in two ways.
fn split(address: &str) -> Option<(String, &str)> {
    let (scheme, rest) = address.split_once("://")?;
    let (name, rest) = rest.split_at(rest.find(['/', '?']).unwrap_or(rest.len()));
    let (scheme, name) = (scheme.to_ascii_lowercase(), name.to_ascii_lowercase());
    let usual = match scheme.as_str() {
        "https" => ":443",
        "http" => ":80",
        _ => return None,
    };
    let name = name.strip_suffix(usual).unwrap_or(&name);
    let is_plain = name.chars().all(|sign| sign.is_ascii_alphanumeric() || ".-:[]".contains(sign));
    (is_plain && !name.is_empty()).then(|| (format!("{scheme}://{name}"), rest))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(link: &str, known: &[&str]) -> Result<(String, String), String> {
        let found = find(link, known.iter().map(|known| (*known).to_owned()).collect());
        found.map(|found| (found.server, found.path)).map_err(|problem| problem.code)
    }

    #[test]
    fn a_link_belongs_to_the_server_with_its_whole_name() {
        let known = ["https://facts.example.com", "https://Example.com:443/team", "http://127.0.0.1:4600"];
        for (link, server, path) in [
            ("https://facts.example.com", known[0], "/"),
            ("https://FACTS.example.com:443/w/a?v=2#b", known[0], "/w/a?v=2"),
            ("https://facts.example.com?state=ready", known[0], "/?state=ready"),
            ("https://example.com/team/w/a", known[1], "/w/a"),
            ("https://example.com/team?v=1", known[1], "/?v=1"),
            ("http://127.0.0.1:4600/t/2026-05-01-ab/a", known[2], "/t/2026-05-01-ab/a"),
        ] {
            assert_eq!(found(link, &known), Ok((server.into(), path.into())), "{link}");
        }
        for link in [
            "http://facts.example.com/w/a",
            "https://facts.example.com.evil.example/w/a",
            "https://facts.example.com:444/w/a",
            "https://evil.example/https://facts.example.com/w/a",
            "https://example.com/teams/w/a",
            "https://example.com/w/a",
            "http://127.0.0.1:46000/w/a",
            "http://localhost:4600/w/a",
        ] {
            assert_eq!(found(link, &known), Err("no_key".into()), "{link}");
        }
        for link in [
            "https://facts.example.com@evil.example/w/a",
            "https://facts.example.com\\@evil.example/w/a",
            "https://facts.example.com\r\n/w/a",
            "https://f\u{430}cts.example.com/w/a",
            "https:///w/a",
            "ftp://facts.example.com/w/a",
            "https://example.com/team/../other/w/a",
            "https://example.com/team/%2e%2e/other",
            "https://example.com/team/..\\other",
            "https://example.com/team//evil.example/w/a",
            "https://example.com/team/w/a b",
        ] {
            assert_eq!(found(link, &known), Err("address".into()), "{link}");
        }
    }

    #[test]
    fn the_nearest_server_counts() {
        let known = ["https://example.com", "https://example.com/team"];
        let found = found("https://example.com/team/w/a", &known);
        assert_eq!(found, Ok((known[1].into(), "/w/a".into())));
    }
}
