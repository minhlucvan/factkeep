//! What comes before the first round: to look at a folder, and to hand in a rule for it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use factkeep_contract::{
    At, Author, Expected, Fact, Folder, HeldBack, HeldFor, Key, Kind, LeftOut, Part, Status, Store, Version,
    Write,
};
use factkeep_core::{Held, folder_problem, held_name, page_key, part_of};

use crate::disk::{Disk, hash};
use crate::ignored::Ignored;
use crate::index::{self, Kept};
use crate::looked::Looked;
use crate::round::{held_twins, may_write, orders, read_all};
use crate::{Error, Place, rule_key};

/// What stands in a folder, or in the parts of a rule.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Look {
    /// The files that can come in.
    pub files: BTreeSet<String>,
    /// Those of them that are never written from a page: orders for agents, programs and settings. They come in to be
    /// read.
    pub only_in: BTreeSet<String>,
    /// What stays where it is, and why. A folder stands for all below it.
    pub held: BTreeMap<String, String>,
}

impl Look {
    /// Each folder and file at the top, as a part of a rule, with the number of files that can come in.
    pub fn parts(&self) -> Result<Vec<Part>, Error> {
        let whole = whole()?;
        let mut count: BTreeMap<&str, u32> = BTreeMap::new();
        for path in &self.files {
            *count.entry(path.split('/').next().unwrap_or(path)).or_default() += 1;
        }
        let mut taken = BTreeSet::new();
        let part = |(path, files): (&str, u32)| {
            let mut to = page_key(&whole, path, false);
            if !taken.insert(to.clone()) {
                to = page_key(&whole, path, true);
            }
            Part { path: path.into(), to, files }
        };
        Ok(count.into_iter().map(part).collect())
    }

    /// Whether [`Look::parts`] gives two folders. As two parts, no page could move from one to the other.
    pub fn has_folders_side_by_side(&self) -> bool {
        let folders = self.files.iter().filter_map(|path| path.split_once('/'));
        folders.map(|(folder, _)| folder).collect::<BTreeSet<_>>().len() > 1
    }
}

fn whole() -> Result<Part, Error> {
    let to = Key::parse("wiki").map_err(|error| Error::Wrong(error.to_string()))?;
    Ok(Part { path: Folder::WHOLE.into(), to, files: 0 })
}

/// Looks at a whole folder and changes nothing in it. `state` is a folder for ourselves outside of it.
pub fn look(root: &Path, state: &Path) -> Result<Look, Error> {
    let nobody = Key::parse("agents/nobody").map_err(|error| Error::Wrong(error.to_string()))?;
    let rule = Folder { parts: vec![whole()?], out: Vec::new(), held: None, office: false, kept_by: nobody };
    look_at(&Disk::open(root, state.join("trash"))?, state, &rule)
}

fn look_at(disk: &Disk, state: &Path, rule: &Folder) -> Result<Look, Error> {
    let walk = disk.walk(rule, &Ignored::new(disk.root(), state))?;
    let mut look = Look { held: walk.held.clone(), ..Look::default() };
    look.files =
        read_all(disk, &walk, rule.office, &mut Looked::default(), &mut look.held).into_keys().collect();
    look.held.extend(held_twins(look.files.iter().map(|path| &**path)));
    look.files.retain(|path| !look.held.contains_key(path));
    let orders = orders(disk, rule, &walk);
    let is_only_in = |path: &&String| !may_write(path, &orders);
    look.only_in = look.files.iter().filter(is_only_in).cloned().collect();
    Ok(look)
}

/// How much is held back for each reason. The names and the reasons in words stay on this computer, because both can
/// say what is in a file.
fn counted(held: &BTreeMap<String, String>) -> Vec<HeldBack> {
    let known = [
        (Held::KeyFile, HeldFor::Key),
        (Held::KeyInside, HeldFor::Key),
        (Held::Hidden, HeldFor::Hidden),
        (Held::Ignored, HeldFor::Ignored),
        (Held::Link, HeldFor::Link),
        (Held::TooLarge, HeldFor::TooLarge),
        (Held::NoText, HeldFor::NoText),
        (Held::Office, HeldFor::NoText),
    ]
    .map(|(held, why)| (held.to_string(), why));
    let mut count: BTreeMap<HeldFor, u32> = BTreeMap::new();
    for (path, words) in held {
        let why = known.iter().find(|(known, _)| known == words).map(|(_, why)| *why);
        let is_bad = || matches!(held_name(path), Some(Held::BadName(_)));
        let other = || if is_bad() { HeldFor::BadName } else { HeldFor::Other };
        *count.entry(why.unwrap_or_else(other)).or_default() += 1;
    }
    count.into_iter().map(|(why, count)| HeldBack { why, count }).collect()
}

/// Hands in a rule, which lets Office files in only with `office`. Whoever hands it in keeps the folder in step. Nothing
/// comes in before a person approved the version that this gives.
pub async fn suggest<S: Store>(
    store: &S,
    place: &Place<'_>,
    parts: Vec<(String, Key)>,
    out: Vec<LeftOut>,
    office: bool,
    by: Author,
) -> Result<(Version, Folder, Look), Error> {
    let key = rule_key(place.name)?;
    let part = |(path, to)| Part { path, to, files: 0 };
    let kept_by = by.agent.as_deref().and_then(|name| Key::parse(name).ok()).ok_or_else(|| {
        Error::NotKeeper(
            "an agent keeps a folder in step, and this has no name of one: run it again with \
             FACTKEEP_AGENT=agents/folder"
                .into(),
        )
    })?;
    let mut rule = Folder { parts: parts.into_iter().map(part).collect(), out, held: None, office, kept_by };
    if let Some(problem) = folder_problem(&rule) {
        return Err(Error::Wrong(problem));
    }
    let disk = Disk::open(place.root, place.state.join("trash"))?;
    // From now on this computer knows where the folder is.
    Kept::open(place.state, &disk, place.space)?.save()?;
    let look = look_at(&disk, place.state, &rule)?;
    let mut count: BTreeMap<String, u32> = BTreeMap::new();
    for part in look.files.iter().filter_map(|path| part_of(&rule, path)) {
        *count.entry(part.path.clone()).or_default() += 1;
    }
    for part in &mut rule.parts {
        part.files = count.get(&part.path).copied().unwrap_or_default();
        if part.files == 0 {
            return Err(Error::Wrong(format!(
                "nothing in {:?} can come in: write the path from the top of the folder, as `factkeep folder look` \
                 shows it",
                part.path
            )));
        }
    }
    rule.held = Some(counted(&look.held));
    let before = store.get_many(std::slice::from_ref(&key), At::Latest).await?.pop().flatten();
    let fact = Fact::new(rule.to_value(), Kind::Asserted, Status::Proposed);
    let expected = Expected { key: key.clone(), version: before.map(|record| record.version) };
    let done = store.commit(vec![Write::new(key, fact)], vec![expected], by).await?;
    let version = done.versions.first().copied();
    let version = version.ok_or_else(|| Error::Wrong("the space gave no answer".into()))?;
    Ok((version, rule, look))
}

/// Where what we know of one folder is kept: below the settings of the person, apart for each space.
pub fn state_of(settings: &Path, space: &str, name: &str) -> Result<PathBuf, Error> {
    rule_key(name)?;
    let hash = hash(space.as_bytes());
    Ok(settings.join("folders").join(format!("{name}-{}", &hash[..16])))
}

/// Where the folder of the person is, if it was named before on this computer.
pub fn root_of(state: &Path) -> Result<Option<PathBuf>, Error> {
    Ok(index::read_from(state)?.map(|(index, _)| index.root.into()))
}
