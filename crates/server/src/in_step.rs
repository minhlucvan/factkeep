//! Whether a page that is a file of a folder outside is the same as that file, by the last round that ended.
//!
//! Only the program on that computer sees both sides, so it tells, and nothing here guesses. What it told is no fact: one
//! line for each folder stands beside the keys, and is lost without harm.

use std::collections::BTreeSet;

use factkeep_app::Error;
use factkeep_contract::{Artifact, At, CommitId, Folder, FromFile, Key, Record, Timestamp, Version};
use factkeep_team::is_looked_at;
use factkeep_team::shapes::{FolderRound, Role};
use pollster::block_on;
use rusqlite::{OptionalExtension, params};
use schemars::JsonSchema;
use serde::Serialize;

use crate::Server;
use crate::caller::Caller;
use crate::kept;
use crate::keys::{Keys, failed};
use crate::refused::Refused;

/// So many pages can be named that are not in step.
const MOST: usize = 1_000;
/// After so many milliseconds without a round, the page says that nobody runs the program.
const SILENT: u64 = 60 * 60 * 1000;

/// What the last round of the folder says about this page.
#[derive(Clone, Debug, JsonSchema, Serialize)]
pub(crate) struct PageRound {
    /// When the round was told of. What changed in the folder since then is not known here.
    at: Timestamp,
    is: InStep,
    /// Whether that is more than an hour ago, so that the program seems to have stopped.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    silent: bool,
}

/// Whether a page and its file are the same.
#[derive(Clone, Copy, Debug, JsonSchema, Serialize)]
#[serde(rename_all = "snake_case")]
enum InStep {
    /// They were the same when the round ended.
    Same,
    /// They were not. `factkeep folder status NAME` says why, on the computer of the folder.
    Apart,
    /// The page changed or moved since the round.
    Changed,
}

/// A round as it is kept.
struct Round {
    rule: Version,
    /// What the program had read.
    upto: CommitId,
    /// The newest commit when it told. What the folder wrote until then came from this round, or from one before.
    told: CommitId,
    at: Timestamp,
    /// The pages that were not the same, by what they are and not by where they stand. Nothing if they were too many.
    apart: Option<BTreeSet<Key>>,
}

impl Keys {
    fn round_ended(&self, workspace: &str, folder: &Key, round: &Round) -> Result<(), Error> {
        let apart = round.apart.as_ref().map(serde_json::to_string).transpose();
        let apart = apart.map_err(|error| failed(rusqlite::Error::ToSqlConversionFailure(error.into())))?;
        let numbers = [i64::try_from(round.rule.0), i64::try_from(round.upto.0), i64::try_from(round.told.0)];
        let [rule, upto, told] = numbers.map(|number| number.unwrap_or(i64::MAX));
        let done = self.lock().execute(
            "INSERT OR REPLACE INTO rounds (workspace, folder, rule, upto, told, at, apart)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![workspace, folder.as_str(), rule, upto, told, round.at.as_millis(), apart],
        );
        done.map(drop).map_err(failed)
    }

    fn last_round(&self, workspace: &str, folder: &Key) -> Result<Option<Round>, Error> {
        type Row = (i64, i64, i64, i64, Option<String>);
        let connection = self.lock();
        let mut query = connection
            .prepare_cached(
                "SELECT rule, upto, told, at, apart FROM rounds WHERE workspace = ?1 AND folder = ?2",
            )
            .map_err(failed)?;
        let row = query.query_row([workspace, folder.as_str()], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?))
        });
        let Some(row) = row.optional().map_err(failed)? else { return Ok(None) };
        let (rule, upto, told, at, apart): Row = row;
        let [rule, upto, told] = [rule, upto, told].map(i64::unsigned_abs);
        // A line that cannot be read is as good as none: the next round writes a new one.
        let apart = apart.map(|text| serde_json::from_str(&text)).transpose();
        let (Ok(at), Ok(apart)) = (Timestamp::from_millis(at), apart) else { return Ok(None) };
        Ok(Some(Round { rule: Version(rule), upto: CommitId(upto), told: CommitId(told), at, apart }))
    }
}

/// Keeps what a round said. Whoever is not the one that keeps this folder hears the same as if there were none.
pub(crate) fn tell(server: &Server, caller: &Caller, ask: &FolderRound) -> Result<(), Refused> {
    let FolderRound { folder, rule, upto, apart, cut } = ask;
    let keeps = |(now, counts): &(Version, Folder)| {
        now == rule && counts.kept_by == caller.who.name && caller.who.role >= Role::Work
    };
    if !block_on(caller.workspace.team.rule_now(folder))?.is_some_and(|it| keeps(&it)) {
        return Err(Refused::not_found(format!(
            "there is no folder `{folder}` that you keep in step by this version of its rule: look at the rule, and at \
             who keeps it"
        )));
    }
    if apart.len() > MOST {
        return Err(Refused::invalid(format!(
            "`apart` names more than {MOST} pages: leave it empty, and say `cut`"
        )));
    }
    let told = caller.workspace.store.last();
    if *upto > told {
        return Err(Refused::invalid(format!(
            "`upto` is {}, and the newest commit of this space is {}: name the one that the round had read",
            upto.0, told.0
        )));
    }
    let apart = if *cut { None } else { Some(named(caller, folder, apart, *upto)?) };
    let round = Round { rule: *rule, upto: *upto, told, at: server.clock()(), apart };
    Ok(server.folder.keys().round_ended(&caller.key.workspace, folder, &round)?)
}

/// Which pages stood at these addresses at that commit. A page can move without a new version, and then another one can
/// stand there.
fn named(caller: &Caller, folder: &Key, apart: &[Key], upto: CommitId) -> Result<BTreeSet<Key>, Refused> {
    let name = |record: &Record| kept::name(record.id.as_ref(), &record.key);
    let then = caller.store().read(apart, At::Commit(upto))?;
    let (mut names, mut others) = (BTreeSet::new(), Vec::new());
    for (key, record) in apart.iter().zip(then) {
        match record.filter(|record| record.key == *key) {
            Some(record) => _ = names.insert(name(&record)),
            None => others.push(key.clone()),
        }
    }
    // The round itself can have made it, and wrote it after it had read.
    for (key, history) in others.iter().zip(caller.store().read_history(&others, At::Latest)?) {
        let made = history.first().filter(|first| {
            let from = from_file(first);
            first.key == *key && first.commit > upto && from.is_some_and(|from| from.folder == *folder)
        });
        names.extend(made.map(name));
    }
    Ok(names)
}

fn from_file(record: &Record) -> Option<FromFile> {
    Artifact::read(&record.fact)?.ok()?.from_file
}

/// What the page says about its file. Nothing, if nobody told of a round, or if no round looks at this file now.
///
/// `newest` is its newest version, and `brought` says whether the folder wrote it.
pub(crate) fn of(
    server: &Server,
    caller: &Caller,
    newest: &Record,
    from: &FromFile,
    brought: bool,
) -> Result<Option<PageRound>, Refused> {
    let Some(round) = server.folder.keys().last_round(&caller.key.workspace, &from.folder)? else {
        return Ok(None);
    };
    let Some(apart) = &round.apart else { return Ok(None) };
    let Some((_, rule)) =
        block_on(caller.workspace.team.rule_now(&from.folder))?.filter(|(version, _)| *version == round.rule)
    else {
        return Ok(None);
    };
    let is_apart = apart.contains(&kept::name(newest.id.as_ref(), &newest.key));
    if !is_apart && !is_looked_at(&rule, &from.path, &newest.key) {
        return Ok(None);
    }
    let has_moved = newest.addresses.iter().any(|left| left.commit > round.upto);
    // The round had read it, or had written it itself.
    let is_known = newest.commit <= round.upto || brought && newest.commit <= round.told;
    let is = match (has_moved || !is_known, is_apart) {
        (true, _) => InStep::Changed,
        (false, true) => InStep::Apart,
        (false, false) => InStep::Same,
    };
    let silent = server.clock()().as_millis().saturating_sub(round.at.as_millis()).unsigned_abs() > SILENT;
    Ok(Some(PageRound { at: round.at, is, silent }))
}
