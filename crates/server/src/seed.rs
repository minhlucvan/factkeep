//! What a new space has from the start: a handbook to fill in, a page of its own, and the agent admin with its own.
//! A space made before them, or made outside the app, gets the starter pages once, the first time the server opens it.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::Duration;

use factkeep_app::Error;
use factkeep_contract::{Act, Artifact, Body, FileRef, Key, Seat};
use factkeep_team::files::Hash;
use factkeep_team::shapes::{Judge, Made, Push, Role, Who};
use pollster::block_on;

use crate::keys::Keys;
use crate::workspace::Workspace;

const ABOUT: &str = include_str!("seed/about.md");
const HOW_WE_WORK: &str = include_str!("seed/how-we-work.md");
const OFFER: &str = include_str!("seed/offer.md");
/// The page of the person's own that a space starts with.
const START_HERE: &str = include_str!("seed/start-here.md");
/// Its key, among the pages of the person's own.
pub(crate) const START_HERE_KEY: &str = "start-here";
/// The file in a workspace folder that says the starter pages were put into this space (or that it was looked at and
/// had pages of its own). It is never removed, so a page that a person removes does not come back, and a backup
/// copies it with the rest of the space.
pub(crate) const STARTED: &str = "starters";
/// How long the first look at a space waits for its index to know its pages. A space whose index is not ready is left
/// unmarked and looked at again on the next request.
const PATIENCE: Duration = Duration::from_secs(1);
pub(crate) const ADMIN: [(&str, &str); 2] =
    [("AGENTS.md", include_str!("seed/admin.md")), (Seat::FILE, include_str!("seed/agent.toml"))];

/// The starter pages of a space: the three of the Company handbook and the page of the person's own, each with its
/// key, its title and its text.
fn starter_pages() -> [(&'static str, &'static str, &'static str); 4] {
    [
        ("handbook/about", "About the company", ABOUT),
        ("handbook/how-we-work", "How we work here", HOW_WE_WORK),
        ("handbook/offer", "Products and services", OFFER),
        (START_HERE_KEY, "Start here", START_HERE),
    ]
}

/// A page as the push carries it, with its key as `made`.
fn made_page(key: &str, title: &str, body: Body) -> Result<Made, String> {
    let key = Key::parse(key).map_err(|error| error.to_string())?;
    let artifact = Artifact {
        title: title.into(),
        body,
        cites: Vec::new(),
        from_file: None,
        trashed: false,
        asks: None,
    };
    Ok(Made { key, saw: None, artifact: artifact.to_value() })
}

/// Pushes the pages and approves each one that was written, in the name of `person`, as the person who made the space.
fn write(
    space: &Workspace,
    person: &Key,
    pages: Vec<(&'static str, &'static str, Body)>,
) -> Result<(), String> {
    if pages.is_empty() {
        return Ok(());
    }
    let who = Who {
        name: person.clone(),
        role: Role::Manage,
        instance: "begin".into(),
        chosen: false,
        model: None,
    };
    let artifacts = pages
        .into_iter()
        .map(|(key, title, body)| made_page(key, title, body))
        .collect::<Result<Vec<_>, String>>()?;
    let push = Push {
        held: None,
        used: Vec::new(),
        artifacts,
        edits: Vec::new(),
        rests_on: BTreeMap::new(),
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
    let made = block_on(space.team.push(&who, &push)).map_err(|error| error.to_string())?;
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
        block_on(space.team.review(&who, &judge)).map_err(|error| error.to_string())?;
    }
    Ok(())
}

/// Fills a new space: its handbook, the page of the person's own and the built-in admin, in the name of the person
/// who makes it. It marks the space, so the starter pages are never written there again.
pub(crate) fn fill(path: &Path, space: &Workspace, person: &Key) -> Result<(), Error> {
    let broken = |error: String| Error::Invalid(format!("the new space cannot be filled: {error}"));
    let mut folder = BTreeMap::new();
    for (name, text) in ADMIN {
        let kept = space
            .files
            .put(&mut text.as_bytes(), Some(&Hash::of(text.as_bytes())), text.len() as u64)
            .map_err(|error| broken(error.to_string()))?;
        folder.insert(name.to_owned(), FileRef { sha256: kept.sha256.to_string(), size: kept.size });
    }
    let mut pages: Vec<(&'static str, &'static str, Body)> = starter_pages()
        .into_iter()
        .map(|(key, title, markdown)| (key, title, Body::Markdown(markdown.into())))
        .collect();
    pages.push(("agents/admin", "admin", Body::Folder(folder)));
    write(space, person, pages).map_err(broken)?;
    mark(path)
}

/// Fills a space that was not made with the starter pages, the first time the server opens it. A blank space gets
/// the starter pages it is missing, in the name of the first person who may manage it; a space with a page of its
/// own is left as it is. Either way the space is marked, so it is looked at once, and a page that a person removes
/// never comes back. A space with no person, or with an index that is not ready, is left unmarked and looked at
/// again on the next request.
pub(crate) fn once(path: &Path, workspace: &str, space: &Workspace, keys: &Keys) -> Result<(), Error> {
    if marked(path) {
        return Ok(());
    }
    let failed = |error: String| Error::Invalid(format!("the starter pages cannot be added: {error}"));
    let Some(known) = space.index.wait(space.store.last(), PATIENCE).ok() else {
        return Ok(());
    };
    // A space with a page of its own is no blank space to fill: it is marked and never looked at again.
    if known.pages.keys().any(|key| !is_apart(key)) {
        return mark(path);
    }
    let Some(person) = person_of(keys, workspace).map_err(|error| failed(error.to_string()))? else {
        return Ok(());
    };
    let mut missing = Vec::new();
    for (name, title, markdown) in starter_pages() {
        let key = Key::parse(name).map_err(|error| failed(error.to_string()))?;
        // A page that is there, or that a person threw away, stays as it is.
        if known.pages.contains_key(&key) || known.trash.contains_key(&key) {
            continue;
        }
        missing.push((name, title, Body::Markdown(markdown.into())));
    }
    write(space, &person, missing).map_err(failed)?;
    mark(path)
}

/// Whether a key is no page of the person's own: the Company places and the other apart places, the starter page
/// itself, and what Factkeep keeps for itself.
fn is_apart(key: &Key) -> bool {
    let name = key.as_str();
    if name == START_HERE_KEY {
        return true;
    }
    matches!(
        name.split('/').next().unwrap_or_default(),
        "handbook"
            | "policies"
            | "mandates"
            | "types"
            | "views"
            | "skills"
            | "agents"
            | "sys"
            | "space-builds"
    )
}

/// The first person who may manage the space, or else the first person with a good key. An agent never writes the
/// starter pages in its own name.
fn person_of(keys: &Keys, workspace: &str) -> Result<Option<Key>, Error> {
    let good = keys.good_ones(workspace)?;
    let people: Vec<_> = good.iter().filter(|line| !line.is_agent()).collect();
    let chosen = people.iter().find(|line| line.role >= Role::Manage).or_else(|| people.first());
    Ok(chosen.map(|line| line.name.clone()))
}

/// Whether the starter pages were put into this space, or it was looked at and had pages of its own.
fn marked(path: &Path) -> bool {
    path.join(STARTED).is_file()
}

/// Leaves the mark in the workspace folder: a small file, written whole and synced with its folder.
fn mark(path: &Path) -> Result<(), Error> {
    let file = path.join(STARTED);
    let failed = |error: std::io::Error| {
        Error::Address(format!(
            "{} cannot be saved: {error}: check that the disk has room and you may write in the folder",
            file.display()
        ))
    };
    fs::write(&file, "1\n").map_err(failed)?;
    if let Ok(handle) = fs::File::open(&file) {
        let _ = handle.sync_all();
    }
    if let Ok(folder) = fs::File::open(path) {
        let _ = folder.sync_all();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use factkeep_contract::{At, Clock, Store as _, Timestamp};

    /// Scenario: company-starters: An old space with only a handbook page completes the set
    #[test]
    fn an_old_space_with_only_a_handbook_page_completes_the_set() {
        let dir = std::env::temp_dir().join(format!("factkeep-seed-{}", crate::keys::random().unwrap()));
        fs::create_dir(&dir).unwrap();
        let clock: Clock = std::sync::Arc::new(|| Timestamp::from_millis(0).unwrap());
        let folder = crate::folder::Folder::init(&dir, clock.clone()).unwrap();
        folder.add_workspace("acme").unwrap();
        folder.add_key("acme", &Key::parse("people/ana").unwrap(), Role::Manage, None).unwrap();
        let path = folder.workspace("acme");
        let space = Workspace::open(&path, "", &clock, folder.keys()).unwrap();
        // An old space: only How we work here is there, as its first version, and there is no mark.
        let ana = Key::parse("people/ana").unwrap();
        write(
            &space,
            &ana,
            vec![("handbook/how-we-work", "How we work here", Body::Markdown(HOW_WE_WORK.into()))],
        )
        .unwrap();
        assert!(!marked(&path));
        // Let the index take the page in, as the space's first look finds it.
        space.index.wait(space.store.last(), Duration::from_secs(2)).unwrap();
        once(&path, "acme", &space, folder.keys()).unwrap();
        assert!(marked(&path), "the space is marked");
        let known = space.index.wait(space.store.last(), Duration::from_secs(2)).unwrap();
        let keys: Vec<String> = known.pages.keys().map(|key| key.as_str().to_owned()).collect();
        assert_eq!(keys, ["handbook/about", "handbook/how-we-work", "handbook/offer", START_HERE_KEY]);
        // The old page keeps its words and its version; the others are there for the first time.
        let wants: Vec<Key> = ["handbook/about", "handbook/how-we-work", "handbook/offer", START_HERE_KEY]
            .iter()
            .map(|name| Key::parse(name).unwrap())
            .collect();
        let records = block_on(space.store.get_many(&wants, At::Latest)).unwrap();
        for (key, record) in wants.iter().zip(records) {
            let record = record.unwrap_or_else(|| panic!("{key} is not there"));
            let artifact = Artifact::read(&record.fact).unwrap().unwrap();
            assert_eq!(record.version.0, 1, "{key}");
            let title = match key.as_str() {
                "handbook/about" => "About the company",
                "handbook/how-we-work" => "How we work here",
                "handbook/offer" => "Products and services",
                _ => "Start here",
            };
            assert_eq!(artifact.title, title, "{key}");
        }
        let how = block_on(space.store.get_many(&[Key::parse("handbook/how-we-work").unwrap()], At::Latest))
            .unwrap()
            .remove(0)
            .unwrap();
        let how = Artifact::read(&how.fact).unwrap().unwrap();
        assert_eq!(how.body, Body::Markdown(HOW_WE_WORK.into()), "How we work here lost its words");
        // The built-in admin comes with a space made in the app, not with the starter pages of one that exists.
        assert!(!known.pages.contains_key(&Key::parse("agents/admin").unwrap()));
        let _ = fs::remove_dir_all(&dir);
    }
}
