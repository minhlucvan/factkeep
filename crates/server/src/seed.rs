//! What a new space has from the start: a handbook to fill in, and the agent admin with its own.

use std::collections::BTreeMap;

use factkeep_app::Error;
use factkeep_contract::{Act, Artifact, Body, FileRef, Key, Seat};
use factkeep_team::files::Hash;
use factkeep_team::shapes::{Judge, Made, Push, Role, Who};
use pollster::block_on;

use crate::workspace::Workspace;

const ABOUT: &str = include_str!("seed/about.md");
const HOW_WE_WORK: &str = include_str!("seed/how-we-work.md");
const OFFER: &str = include_str!("seed/offer.md");
pub(crate) const ADMIN: [(&str, &str); 2] =
    [("AGENTS.md", include_str!("seed/admin.md")), (Seat::FILE, include_str!("seed/agent.toml"))];

/// Fills an empty workspace. It is all approved in the name of the person, because they make the space with it.
pub(crate) fn fill(space: &Workspace, person: &Key) -> Result<(), Error> {
    let broken = |error: String| Error::Invalid(format!("the new space cannot be filled: {error}"));
    let who = Who {
        name: person.clone(),
        role: Role::Manage,
        instance: "begin".into(),
        chosen: false,
        model: None,
    };
    let mut folder = BTreeMap::new();
    for (name, text) in ADMIN {
        let kept = space
            .files
            .put(&mut text.as_bytes(), Some(&Hash::of(text.as_bytes())), text.len() as u64)
            .map_err(|error| broken(error.to_string()))?;
        folder.insert(name.to_owned(), FileRef { sha256: kept.sha256.to_string(), size: kept.size });
    }
    let page = |title: &str, body| Artifact {
        title: title.into(),
        body,
        cites: Vec::new(),
        from_file: None,
        trashed: false,
        asks: None,
    };
    let pages = [
        ("handbook/about", page("About the company", Body::Markdown(ABOUT.into()))),
        ("handbook/how-we-work", page("How we work here", Body::Markdown(HOW_WE_WORK.into()))),
        ("handbook/offer", page("Products and services", Body::Markdown(OFFER.into()))),
        ("agents/admin", page("admin", Body::Folder(folder))),
    ];
    let artifacts = pages.map(|(key, artifact)| {
        let key = Key::parse(key).map_err(|error| broken(error.to_string()))?;
        Ok(Made { key, saw: None, artifact: artifact.to_value() })
    });
    let artifacts = artifacts.into_iter().collect::<Result<Vec<_>, Error>>()?;
    let push = Push {
        held: None,
        used: Vec::new(),
        artifacts,
        edits: Vec::new(),
        rests_on: std::collections::BTreeMap::new(),
        facts: Vec::new(),
        done: false,
        note: String::new(),
        stays: BTreeMap::new(),
        next: Vec::new(),
        words: None,
        order: None,
        seen: Vec::new(),
        dry_run: false,
    };
    let made = block_on(space.team.push(&who, &push)).map_err(|error| broken(error.to_string()))?;
    for page in made.written {
        let judge = Judge {
            key: page.key,
            saw: page.version,
            act: Act::Approve,
            text: String::new(),
            at: None,
            unmoved: Vec::new(),
            place: None,
            leave: false,
        };
        block_on(space.team.review(&who, &judge)).map_err(|error| broken(error.to_string()))?;
    }
    Ok(())
}
