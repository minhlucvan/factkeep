//! Whether a page that is a file of a folder outside is the same as that file, by the last round that ended.
//!
//! Only the program on that computer sees both sides, so it tells, and nothing here guesses. What it told is no fact: one
//! line for each folder stands beside the keys, and is lost without harm.

use std::collections::BTreeSet;

use factkeep_app::Error;
use factkeep_contract::{
    Artifact, At, CommitId, Folder, FromFile, Key, Record, Review, Ruling, Timestamp, Version,
};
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
    /// The file has the approved text, and the page a newer one that has no yes. Nobody has to repair anything.
    KeptBack,
    /// The file has a text that nobody approved. A person typed it there, so it stays.
    NotApproved,
    /// They were not the same. `factkeep folder status NAME` says why, on the computer of the folder.
    Apart,
    /// The page changed or moved since the round, or someone decided about what its file should have.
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
    /// Named in the same way.
    kept_back: BTreeSet<Key>,
    not_approved: BTreeSet<Key>,
}

impl Keys {
    fn round_ended(&self, workspace: &str, folder: &Key, round: &Round) -> Result<(), Error> {
        let written = |names: &BTreeSet<Key>| {
            let text = serde_json::to_string(names);
            text.map_err(|error| failed(rusqlite::Error::ToSqlConversionFailure(error.into())))
        };
        let apart = round.apart.as_ref().map(written).transpose()?;
        let numbers = [i64::try_from(round.rule.0), i64::try_from(round.upto.0), i64::try_from(round.told.0)];
        let [rule, upto, told] = numbers.map(|number| number.unwrap_or(i64::MAX));
        let done = self.lock().execute(
            "INSERT OR REPLACE INTO rounds (workspace, folder, rule, upto, told, at, apart, kept_back, not_approved)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                workspace,
                folder.as_str(),
                rule,
                upto,
                told,
                round.at.as_millis(),
                apart,
                written(&round.kept_back)?,
                written(&round.not_approved)?
            ],
        );
        done.map(drop).map_err(failed)
    }

    fn last_round(&self, workspace: &str, folder: &Key) -> Result<Option<Round>, Error> {
        type Row = (i64, i64, i64, i64, Option<String>, String, String);
        let connection = self.lock();
        let mut query = connection
            .prepare_cached(
                "SELECT rule, upto, told, at, apart, kept_back, not_approved FROM rounds WHERE workspace = ?1 AND folder = ?2",
            )
            .map_err(failed)?;
        let row = query.query_row([workspace, folder.as_str()], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?, row.get(6)?))
        });
        let Some(row) = row.optional().map_err(failed)? else { return Ok(None) };
        let (rule, upto, told, at, apart, kept_back, not_approved): Row = row;
        let [rule, upto, told] = [rule, upto, told].map(i64::unsigned_abs);
        // A line that cannot be read is as good as none: the next round writes a new one.
        let read = |text: String| serde_json::from_str::<BTreeSet<Key>>(&text);
        let (Ok(at), Ok(apart), Ok(kept_back), Ok(not_approved)) =
            (Timestamp::from_millis(at), apart.map(read).transpose(), read(kept_back), read(not_approved))
        else {
            return Ok(None);
        };
        let [upto, told] = [upto, told].map(CommitId);
        Ok(Some(Round { rule: Version(rule), upto, told, at, apart, kept_back, not_approved }))
    }
}

/// Keeps what a round said. Whoever is not the one that keeps this folder hears the same as if there were none.
pub(crate) fn tell(server: &Server, caller: &Caller, ask: &FolderRound) -> Result<(), Refused> {
    let FolderRound { folder, rule, upto, apart, kept_back, not_approved, cut } = ask;
    let keeps = |(now, counts): &(Version, Folder)| {
        now == rule && counts.kept_by == caller.who.name && caller.who.role >= Role::Work
    };
    if !block_on(caller.workspace.team.rule_now(folder))?.is_some_and(|it| keeps(&it)) {
        return Err(Refused::not_found(format!(
            "there is no folder `{folder}` that you keep in step by this version of its rule: look at the rule, and at \
             who keeps it"
        )));
    }
    if apart.len() + kept_back.len() + not_approved.len() > MOST {
        return Err(Refused::invalid(format!(
            "`apart`, `kept_back` and `not_approved` name more than {MOST} pages together: leave them empty, and say \
             `cut`"
        )));
    }
    let told = caller.workspace.store.last();
    if *upto > told {
        return Err(Refused::invalid(format!(
            "`upto` is {}, and the newest commit of this space is {}: name the one that the round had read",
            upto.0, told.0
        )));
    }
    let names = |keys: &[Key]| named(caller, folder, keys, *upto);
    let round = Round {
        rule: *rule,
        upto: *upto,
        told,
        at: server.clock()(),
        apart: if *cut { None } else { Some(names(apart)?) },
        kept_back: names(kept_back)?,
        not_approved: names(not_approved)?,
    };
    Ok(server.folder.keys().round_ended(&caller.key.workspace, folder, &round)?)
}

/// Which pages stood at these addresses at that commit. A page can move without a new version, and then another one can
/// stand there.
fn named(caller: &Caller, folder: &Key, keys: &[Key], upto: CommitId) -> Result<BTreeSet<Key>, Refused> {
    let name = |record: &Record| kept::name(record.id.as_ref(), &record.key);
    let then = caller.store().read(keys, At::Commit(upto))?;
    let (mut names, mut others) = (BTreeSet::new(), Vec::new());
    for (key, record) in keys.iter().zip(then) {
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
    let name = kept::name(newest.id.as_ref(), &newest.key);
    let named = [
        (apart, InStep::Apart),
        (&round.kept_back, InStep::KeptBack),
        (&round.not_approved, InStep::NotApproved),
    ];
    let said = named.into_iter().find(|(names, _)| names.contains(&name)).map(|(_, is)| is);
    if said.is_none() && !is_looked_at(&rule, &from.path, &newest.key) {
        return Ok(None);
    }
    let has_moved = newest.addresses.iter().any(|left| left.commit > round.upto);
    // The round had read it, or had written it itself.
    let is_known = newest.commit <= round.upto || brought && newest.commit <= round.told;
    let rests_on_a_yes = matches!(said, Some(InStep::KeptBack | InStep::NotApproved));
    let is = if has_moved || !is_known || rests_on_a_yes && was_decided(caller, newest, round.upto)? {
        InStep::Changed
    } else {
        said.unwrap_or(InStep::Same)
    };
    let silent = server.clock()().as_millis().saturating_sub(round.at.as_millis()).unsigned_abs() > SILENT;
    Ok(Some(PageRound { at: round.at, is, silent }))
}

/// Whether someone decided about this page after the round had read. What a mandate settled together with the version
/// that the round itself wrote was known to it.
fn was_decided(caller: &Caller, newest: &Record, upto: CommitId) -> Result<bool, Refused> {
    let about = [Review::decision_key(&newest.key), Ruling::key(&newest.key)];
    let said = caller.store().read(&about, At::Latest)?;
    Ok(said.iter().flatten().any(|said| said.commit > upto && said.commit != newest.commit))
}
