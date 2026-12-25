//! Keeps the files of a project in step with its facts.

use std::path::PathBuf;

use factkeep_contract::{Record, Store};
use factkeep_core::{Surface, render};
use factkeep_store_vault::Problem;

use crate::load::Wanted;
use crate::output::{Group, Outcome, Output};
use crate::{Address, Built, Error, Facts, Project, View};

/// How many files a warning names.
const NAMES: usize = 3;

/// The files of the project that names a store.
#[derive(Debug)]
pub struct Surfaces {
    folder: PathBuf,
    store: Address,
    output: Output,
    utc_offset: i32,
}

impl Surfaces {
    /// The files of a project, if it is the one that names this store. The facts of any other store have no place in
    /// them.
    pub fn of(project: &Project, store: &Address, utc_offset: i32) -> Option<Self> {
        let named = Address::parse(&project.store, &project.folder).ok()?;
        let notes = match store {
            Address::Vault(folder) => Some(folder.clone()),
            Address::Memory | Address::Sqlite(_) | Address::Remote(_) => None,
        };
        let output = Output::new(project.folder.clone(), notes);
        (named == *store).then(|| Self {
            folder: project.folder.clone(),
            store: store.clone(),
            output,
            utc_offset,
        })
    }

    /// What the project file names now. A server can run for days, and must not undo what a newer program made.
    fn list(&self) -> Result<Vec<Surface>, Error> {
        let project = Project::find(&self.folder)?.filter(|project| project.folder == self.folder);
        let named = |project: &Project| Self::of(project, &self.store, 0).is_some();
        Ok(project.filter(named).map(|project| project.surfaces).unwrap_or_default())
    }
}

impl<S: Store> Facts<S> {
    pub(crate) fn has_surfaces(&self) -> Result<bool, Error> {
        let Some(surfaces) = &self.surfaces else { return Ok(false) };
        // Without surfaces there can still be files of one that is gone.
        Ok(surfaces.output.has_index() || !surfaces.list()?.is_empty())
    }

    /// Makes every file again that no longer shows its facts.
    pub(crate) async fn make_files(&self, dry_run: bool) -> Result<Built, Error> {
        let Outcome { changed, behind, left } = self.bring_files(dry_run).await?;
        Ok(Built { files: changed, problems: [behind, left].concat() })
    }

    /// Says which files do not show what the store holds.
    pub async fn behind(&self) -> Result<Vec<Problem>, Error> {
        let Outcome { changed, behind, left } = self.bring_files(true).await?;
        let late = changed.first().map(|first| {
            let more = if changed.len() > 1 {
                format!(", like {} more files", changed.len() - 1)
            } else {
                String::new()
            };
            Problem {
                path: first.clone(),
                line: None,
                problem: format!("is behind the facts{more}"),
                fix: "run `factkeep build`".into(),
            }
        });
        Ok(late.into_iter().chain(behind).chain(left).collect())
    }

    /// Makes the files after a change. The facts are stored already, so a failure here is only a warning.
    pub(crate) async fn after_write(&self) -> Vec<String> {
        let behind = match self.bring_files(false).await {
            Ok(outcome) => outcome.behind,
            Err(error) => {
                return vec![format!("the facts are stored, but no file was made from them: {error}")];
            }
        };
        let names: Vec<&str> = behind.iter().take(NAMES).map(|problem| problem.path.as_str()).collect();
        let more = behind.len() - names.len();
        let more = if more > 0 { format!(" and {more} more") } else { String::new() };
        let warning = format!(
            "the facts are stored, but these files do not follow them: {}{more}. `factkeep check` says why",
            names.join(", ")
        );
        if behind.is_empty() { Vec::new() } else { vec![warning] }
    }

    async fn bring_files(&self, dry_run: bool) -> Result<Outcome, Error> {
        let Some(surfaces) = self.surfaces.as_ref().filter(|_| self.view == View::Latest) else {
            return Ok(Outcome::default());
        };
        if !self.has_surfaces()? {
            return Ok(Outcome::default());
        }
        let failed = |problem| Outcome { behind: vec![problem], ..Outcome::default() };
        // Whoever has the lock reads the facts after everyone before it has written theirs.
        let _lock = match surfaces.output.lock(!dry_run) {
            Ok(lock) => lock,
            Err(problem) => return Ok(failed(problem)),
        };
        let list = surfaces.list()?;
        let loaded = self.load(Wanted::Scope(None), false, 0).await?;
        let latest: Vec<Record> = loaded.facts.into_values().map(|seen| seen.record).collect();
        let made = render(&list, &latest, &loaded.unreadable, surfaces.utc_offset);
        let groups: Vec<Group<'_>> = list
            .iter()
            .zip(made)
            .map(|(surface, made)| Group {
                path: surface.path(),
                files: made.files,
                newest: made.newest,
                owns: Box::new(|file| surface.owns(file)),
            })
            .collect();
        Ok(surfaces.output.bring(&groups, dry_run))
    }
}
