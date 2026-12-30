//! What a mandate covers, what its built-in rules say, and when it stops itself.
//!
//! Everything here answers from what it is given. Who made a mandate count, and which day it is, the caller knows.

use factkeep_contract::{
    Act, Artifact, Author, Check, Checked, Corrections, Dependency, Fact, Key, Mandate, Record, Review, Rule,
    Ruling, Says, Status, Stopped, StoppedBy, Value, Version,
};

use crate::artifact::{Approval, about, approval, artifacts, by_a_person, that_stand, verdicts};
use crate::power::{has_power, yes_counts};
use crate::tips::Verdicts;

mod amounts;
mod nested;
pub(crate) mod words;

use amounts::{Amount, Apart, short};
pub use nested::{Alone, Together, Unfit, reaches_outside, together};

/// All that is known about one fact before a change: every version of it, of the decision about it and of what mandates
/// said about it, oldest first.
#[derive(Clone, Copy, Debug, Default)]
pub struct Past<'a> {
    /// The versions of the fact.
    pub versions: &'a [Record],
    /// The versions of the decision.
    pub decisions: &'a [Record],
    /// The versions of the ruling.
    pub rulings: &'a [Record],
}

/// A new version that someone wants to write.
#[derive(Clone, Copy, Debug)]
pub struct Offered<'a> {
    /// Where.
    pub key: &'a Key,
    /// What.
    pub fact: &'a Fact,
    /// Who.
    pub by: &'a Author,
    /// The sources that it comes from, such as `sys/sources/tea-news`. The caller must know that this is true, because
    /// anybody can name a source.
    pub sources: &'a [Key],
    /// What was there before.
    pub past: Past<'a>,
}

/// The fact that a rule compares with.
#[derive(Clone, Copy, Debug)]
pub struct Against<'a> {
    /// Its newest version.
    pub record: &'a Record,
    /// The sources that it comes from.
    pub sources: &'a [Key],
    /// Why nobody should rely on it, such as that it is stale.
    pub doubt: Option<&'a str>,
    /// Whether a person wrote or approved this version.
    pub is_from_a_person: bool,
}

/// Whether a person, or a mandate, has to accept what is written so. The status `supported` is no approval of an
/// artifact, but it is all that a fact needs.
#[must_use]
pub fn waits_for_a_yes(fact: &Fact) -> bool {
    fact.status == Status::Proposed || (fact.status == Status::Supported && Artifact::read(fact).is_some())
}

/// What a yes to this mandate means, in one sentence for whoever decides.
#[must_use]
pub fn in_words(mandate: &Mandate) -> String {
    let Mandate { covers, per_day, checks, over_people, .. } = mandate;
    let place = covers.scope.as_ref().map_or("in all open pages".into(), |scope| format!("below {scope}"));
    let from: Vec<&str> = covers.from.iter().map(Key::as_str).collect();
    let from = from.iter().map(|one| if *one == "agents" { "all agents" } else { one });
    let from = from.collect::<Vec<_>>().join(" and ");
    let (changes, count, them) =
        if *per_day == 1 { ("change", "counts", "it") } else { ("changes", "count", "them") };
    let passes = if *per_day == 1 { "it passes" } else { "they pass" };
    let checks = match checks.len() {
        0 => String::new(),
        1 => format!(" if {passes} 1 check"),
        many => format!(" if {passes} {many} checks"),
    };
    let over = if *over_people {
        " That includes new versions of what people wrote or approved, and putting such a page into the trash."
    } else {
        ""
    };
    let has = |is_one: fn(&Rule) -> bool| {
        mandate.checks.iter().any(|check| matches!(check, Check::Rule(rule) if is_one(rule)))
    };
    let quotes = if has(|rule| matches!(rule, Rule::SaidBy { .. })) {
        " The agent itself gives the quote, and nobody compares it with the source."
    } else {
        ""
    };
    let steps = if has(|rule| matches!(rule, Rule::MovesAtMost { .. })) {
        " Many small changes can add up to a big one if nobody has ever approved the value."
    } else {
        ""
    };
    let closed = if covers.scope.is_none() { " Closed spaces need a mandate of their own." } else { "" };
    format!(
        "Up to {per_day} {changes} a day from {from} {place} {count} at once{checks}, and nobody looks at {them} \
         before.{over}{quotes}{steps}{closed}"
    )
}

/// What is wrong with these files of a mandate, if so.
#[must_use]
pub fn mandate_files_problem<'a>(names: impl IntoIterator<Item = &'a str>) -> Option<String> {
    let (file, words) = (Mandate::FILE, Mandate::WORDS);
    let mut has_file = false;
    for name in names {
        match name {
            _ if name == file => has_file = true,
            _ if name == words => {}
            _ if name.starts_with("scripts/") => {
                return Some(format!(
                    "it has `{name}`, and this version of Factkeep runs no scripts of a mandate: take the folder \
                     `scripts` out, and use the checks in `{file}`"
                ));
            }
            _ => {
                return Some(format!(
                    "it has `{name}`, and a mandate holds only `{file}` and `{words}`: put its words into `{words}`"
                ));
            }
        }
    }
    (!has_file).then(|| format!("it has no `{file}`: add one, because only that says what it covers"))
}

/// Why this cannot be a mandate at `key`, if so.
#[must_use]
pub fn mandate_problem(key: &Key, mandate: &Mandate) -> Option<String> {
    if let Some(problem) = mandate.problem() {
        return Some(problem);
    }
    let levels = Mandate::around(key).count() + 1;
    if levels > Mandate::DEEPEST {
        return Some(format!(
            "it would stand {levels} deep, and {} is the most: hand it in further out",
            Mandate::DEEPEST
        ));
    }
    let scope = mandate.covers.scope.as_ref()?;
    if let Some(home) = Mandate::home(key).filter(|home| !scope.is_within(home)) {
        return Some(format!(
            "`scope` is `{scope}`, and a mandate at `{key}` works only below `{home}`: hand it in at `{}/{}`",
            Mandate::FOLDER,
            Mandate::name(key)
        ));
    }
    is_only_for_people(scope).then(|| {
        format!("`scope` is `{scope}`, and that place always needs a person, so nothing there can count by a mandate: name another one")
    })
}

/// Whether all that is below this place always needs a person.
fn is_only_for_people(scope: &Key) -> bool {
    Key::parse(&format!("{scope}/one")).is_ok_and(|one| needs_a_person_always(&one))
}

/// The mandate as it works at `key`: without a scope, it covers the place that holds its `mandates`.
#[must_use]
pub fn works_at(key: &Key, mut mandate: Mandate) -> Mandate {
    mandate.covers.scope = mandate.covers.scope.or_else(|| Mandate::home(key));
    mandate
}

/// Whether nothing at this key can ever count by a mandate, because it gives power or belongs to Factkeep.
#[must_use]
pub fn needs_a_person_always(key: &Key) -> bool {
    key.as_str() == "sys" || key.as_str().starts_with("sys/") || has_power(key)
}

/// Whether this ruling accepts a fact that stands at `now`. A page can come to a place where agents work by it after a
/// mandate accepted it. There only a person says yes, as for any other page. If it moves out again, the ruling counts.
///
/// Every place that shows or counts what is accepted asks this. What a mandate once did is another question.
#[must_use]
pub fn accepts_at(ruling: &Ruling, now: &Key) -> bool {
    ruling.accepted && !needs_a_person_always(now)
}

/// Whether a mandate is about this change. It says nothing about the checks.
#[must_use]
pub fn covers(mandate: &Mandate, offered: &Offered<'_>) -> bool {
    let Offered { key, by, sources, .. } = offered;
    let writer = by.agent.as_ref().or(by.person.as_ref()).and_then(|name| Key::parse(name).ok());
    let comes_from = |from: &Key| writer.iter().chain(*sources).any(|one| one.is_within(from));
    !needs_a_person_always(key)
        && mandate.covers.scope.as_ref().is_none_or(|scope| key.is_within(scope))
        && mandate.covers.from.iter().any(comes_from)
}

/// What a mandate said about this version last, wherever the fact stood then.
#[must_use]
pub fn ruling_on<'a>(
    version: Version,
    versions: &[Record],
    rulings: &'a [Record],
) -> Option<(&'a Record, Ruling)> {
    let newest = versions.last()?;
    rulings.iter().rev().find_map(|record| {
        let ruling = Ruling::read(&record.fact)?;
        (about(record, newest) == Some(version)).then_some((record, ruling))
    })
}

/// The ruling by which this version is accepted now. `None` if there is none, if a person refused the version, if
/// someone found out that the value is wrong, or if the fact stands where only a person says yes: see [`accepts_at`].
#[must_use]
pub fn accepted_by(version: Version, past: Past<'_>) -> Option<(&Record, Ruling)> {
    let Past { versions, decisions, rulings } = past;
    let now = versions.last()?.now();
    let (record, ruling) =
        ruling_on(version, versions, rulings).filter(|(_, ruling)| accepts_at(ruling, now))?;
    let value = &versions.iter().find(|one| one.version == version)?.fact.value;
    let is_wrong = |later: &Record| {
        later.version >= version && is_retired(later.fact.status) && later.fact.value == *value
    };
    let is_refused = verdicts(versions, decisions, by_a_person)
        .get(&version)
        .is_some_and(|(act, commit)| *act == Act::Refuse && *commit >= record.commit);
    (!is_refused && !versions.iter().any(is_wrong)).then_some((record, ruling))
}

fn is_retired(status: Status) -> bool {
    matches!(status, Status::Wrong | Status::Superseded)
}

impl<'a> Past<'a> {
    /// The same past as it was before this version came.
    #[must_use]
    pub fn before(self, version: Version) -> Self {
        let Some(place) = self.versions.iter().position(|record| record.version >= version) else {
            return self;
        };
        let commit = self.versions[place].commit;
        let until = |all: &'a [Record]| &all[..all.partition_point(|record| record.commit < commit)];
        Self {
            versions: &self.versions[..place],
            decisions: until(self.decisions),
            rulings: until(self.rulings),
        }
    }

    /// The newest version with a yes that counts where the fact stands: one of a person, or the word of a mandate. This is
    /// the rule for what stands for approved, on the page, in Today and in a file outside.
    ///
    /// [`Approval::Never`] means that nobody ever said yes to any version, wherever the fact stood. If yeses were taken
    /// back or do not count here, it is [`Approval::TakenBack`]. A yes to the trash names the version that is in it.
    #[must_use]
    pub fn approval(self) -> Approval {
        let Some(newest) = self.versions.last() else { return Approval::Never };
        let said = verdicts(self.versions, self.decisions, by_a_person);
        let mut versions = self.versions.iter().rev().map(|record| record.version);
        if let Some(version) = versions.find(|version| self.is_yes(&said, *version)) {
            return Approval::Version(version);
        }
        let is_about_it = |record: &Record| about(record, newest).is_some();
        let was_yes = |record: &&Record| {
            by_a_person(record)
                && matches!(Review::read(&record.fact), Some(Ok(Review { act: Act::Approve, .. })))
        };
        let was_accepted =
            |record: &&Record| Ruling::read(&record.fact).is_some_and(|ruling| ruling.accepted);
        let ever = self.decisions.iter().filter(was_yes).any(is_about_it)
            || self.rulings.iter().filter(was_accepted).any(is_about_it);
        if ever { Approval::TakenBack } else { Approval::Never }
    }

    /// Whether this version has a yes that counts where the fact stands: see [`Past::approval`].
    #[must_use]
    pub fn has_a_yes(self, version: Version) -> bool {
        self.is_yes(&verdicts(self.versions, self.decisions, by_a_person), version)
    }

    fn is_yes(self, said: &Verdicts, version: Version) -> bool {
        said.get(&version).is_some_and(|(act, _)| *act == Act::Approve)
            || accepted_by(version, self).is_some()
    }

    /// The newest version that counts: one that a person approved, that a mandate accepted, or that nobody had to decide
    /// about. A version that waits does not count, or two small steps would do what one large step may not.
    #[must_use]
    pub fn counts(self) -> Option<&'a Record> {
        self.newest(|_| true)
    }

    /// The same without those that only a limit for one step let through, in any mandate. Else many small steps would do
    /// what one large step may not.
    fn settled(self) -> Option<&'a Record> {
        self.newest(|ruling| ruling.checks.iter().all(|one| one.check != Rule::MOVES_AT_MOST))
    }

    /// The newest version that counts. Of those that a mandate accepted, only these.
    fn newest(self, is_one: impl Fn(&Ruling) -> bool) -> Option<&'a Record> {
        let said = verdicts(self.versions, self.decisions, by_a_person);
        self.versions.iter().rev().find(|record| {
            let version = record.version;
            match said.get(&version) {
                Some((act, _)) => *act == Act::Approve,
                None if waits_for_a_yes(&record.fact) => {
                    accepted_by(version, self).is_some_and(|(_, ruling)| is_one(&ruling))
                }
                None => matches!(record.fact.status, Status::Supported | Status::Stale),
            }
        })
    }

    /// The versions that a person ever approved, with the name of who did.
    fn approved(self) -> impl Iterator<Item = (Version, &'a str)> {
        let newest = self.versions.last();
        let said = newest.map(|newest| that_stand(self.decisions, newest, by_a_person)).unwrap_or_default();
        said.into_iter().rev().filter_map(|(decision, act, version)| {
            (act == Act::Approve).then_some((version, decision.by.person.as_deref()?))
        })
    }

    /// Whether this version only brings an earlier one back, because a person took back what came after it.
    fn is_brought_back(self, version: Version) -> bool {
        ruling_on(version, self.versions, self.rulings).is_some_and(|(_, ruling)| ruling.again.is_some())
    }
}

/// Why a person decides about this change, whatever the checks say: they refused this value, or wrote or approved what is
/// there.
#[must_use]
pub fn kept_by_a_person(mandate: &Mandate, offered: &Offered<'_>) -> Option<Stopped> {
    let Offered { fact, past, .. } = offered;
    let stopped = |why| Some(Stopped { by: StoppedBy::Person, why });
    for (version, (act, _)) in verdicts(past.versions, past.decisions, by_a_person).iter().rev() {
        let is_same =
            |record: &&Record| record.version == *version && is_equal(&record.fact.value, &fact.value);
        if *act == Act::Refuse && past.versions.iter().any(|record| is_same(&record)) {
            return stopped(format!("a person refused this value in version {}", version.0));
        }
    }
    if mandate.over_people {
        return None;
    }
    if let Some((version, name)) = past.approved().next() {
        return stopped(format!("{name} approved version {}, which came before", version.0));
    }
    let is_theirs = |record: &&Record| by_a_person(record) && !past.is_brought_back(record.version);
    let theirs = past.versions.iter().rfind(is_theirs)?;
    let name = theirs.by.person.as_deref().unwrap_or("a person");
    stopped(format!("{name} wrote version {}, which came before", theirs.version.0))
}

/// The fact that this check compares with: the one with the same name in the other scope.
#[must_use]
pub fn compares_with(mandate: &Mandate, check: &Check, key: &Key) -> Option<Key> {
    let Check::Rule(Rule::AgreesWith { scope, .. }) = check else { return None };
    let rest = mandate.covers.scope.as_ref().and_then(|own| key.as_str().strip_prefix(own.as_str()));
    let rest = rest.and_then(|rest| rest.strip_prefix('/')).filter(|rest| !rest.is_empty());
    let name = rest.or_else(|| key.as_str().rsplit('/').next())?;
    Key::parse(&format!("{scope}/{name}")).ok()
}

/// What one check says about a change. `other` is the fact that [`compares_with`] names, if there is one.
///
/// A script or another agent is not asked here. Until something asks them, that is a doubt.
#[must_use]
pub fn checked(check: &Check, offered: &Offered<'_>, other: Option<&Against<'_>>) -> Checked {
    let (says, why) = match check {
        Check::Rule(rule) => ruled(rule, offered, other),
        Check::Tool(_) => (Says::Unsure, "no script can be asked here yet".into()),
        Check::Judge(_) => (Says::Unsure, "no other agent can be asked here yet".into()),
    };
    let with = other.map(|Against { record, .. }| Dependency::new(record.key.clone(), record.version));
    Checked { check: check.name(), says, why, with }
}

fn ruled(rule: &Rule, offered: &Offered<'_>, other: Option<&Against<'_>>) -> (Says, String) {
    let Offered { key, fact, by, sources, past } = offered;
    match rule {
        Rule::MovesAtMost { percent } => match past.counts() {
            None => (Says::Unsure, "no value before it counts, so nobody can tell how far it moves".into()),
            Some(before) => far(&fact.value, before, past.settled(), &percent.to_string()),
        },
        Rule::OneOf { values } => {
            let value = short(&fact.value);
            if values.iter().any(|one| is_equal(one, &fact.value)) {
                (Says::Yes, format!("`{value}` is one of the values"))
            } else {
                let all: Vec<String> = values.iter().map(|one| format!("`{}`", short(one))).collect();
                (Says::No, format!("`{value}` is none of {}", all.join(", ")))
            }
        }
        Rule::AgreesWith { scope, percent, first } => {
            let Some(other) = other else {
                // The same words whether the fact never was or is closed. Any others would tell the two apart.
                return (Says::Unsure, "a check could not be made".into());
            };
            let named = format!("`{}` version {}", other.record.key, other.record.version.0);
            if other.record.key == **key {
                return (Says::Unsure, "it would be compared with itself".into());
            }
            if let Some(doubt) = other.doubt {
                return (Says::Unsure, format!("{named} {doubt}"));
            }
            if is_one_origin((by, sources), (&other.record.by, other.sources)) {
                return (Says::Unsure, format!("{named} comes from the same source, so it proves nothing"));
            }
            let ranks = |scope: &Key| first.as_ref().is_some_and(|first| scope.is_within(first));
            let (says, why) = agrees(
                &fact.value,
                &other.record.fact.value,
                &percent.to_string(),
                &named,
                ranks(scope),
                ranks(key),
            );
            if other.is_from_a_person {
                (says, why)
            } else {
                (says, format!("{why}. It was compared with a value which nobody approved"))
            }
        }
        Rule::SaidBy { names } => said_by(fact, names),
        Rule::NewOnly {} => match past.versions.last() {
            None => (Says::Yes, "it replaces nothing".into()),
            Some(last) => (Says::No, format!("it replaces version {}", last.version.0)),
        },
    }
}

/// Whether both say the same, so 4 is 4.0 and `4 EUR` is `4.00 EUR`.
fn is_equal(one: &Value, other: &Value) -> bool {
    let is_alike = std::mem::discriminant(one) == std::mem::discriminant(other);
    let both = || Amount::read(one).ok().zip(Amount::read(other).ok()).filter(|_| is_alike);
    let is_none_apart = |(one, other): (Amount, Amount)| {
        one.has_the_unit_of(&other) && matches!(one.apart(&other, "0"), Apart::Within(_))
    };
    one == other || both().is_some_and(is_none_apart)
}

/// How far a value moves from the one before, and from the one that counts without such a check.
fn far(value: &Value, before: &Record, start: Option<&Record>, percent: &str) -> (Says, String) {
    let (says, why) = moved(value, before, percent);
    // Without such a start only the step counts, and the sentence of the mandate says that small ones can add up.
    let Some(start) = start.filter(|start| start.version != before.version && says == Says::Yes) else {
        return (says, why);
    };
    match moved(value, start, percent) {
        (Says::Yes, _) => (says, why),
        (says, why) => {
            let version = start.version.0;
            (
                says,
                format!("{why}. That is since version {version}, the last that counts without such a check"),
            )
        }
    }
}

fn moved(value: &Value, before: &Record, percent: &str) -> (Says, String) {
    let (new, old) = match (Amount::read(value), Amount::read(&before.fact.value)) {
        (Ok(new), Ok(old)) => (new, old),
        (Err(why), _) | (_, Err(why)) => return (Says::Unsure, why),
    };
    let moves = format!("it moves from {} to {}", old.shown, new.shown);
    if !new.has_the_unit_of(&old) {
        return (Says::No, format!("{moves}, and that changes more than the number"));
    }
    match new.apart(&old, percent) {
        Apart::Within(by) => (Says::Yes, format!("{moves}, by {by}, and {percent} percent is the limit")),
        Apart::Beyond(by) => (Says::No, format!("{moves}, by {by}, and {percent} percent is the limit")),
        Apart::Unknown(why) => (Says::Unsure, format!("{moves}: {why}")),
    }
}

fn agrees(
    own: &Value,
    other: &Value,
    percent: &str,
    named: &str,
    other_ranks: bool,
    own_ranks: bool,
) -> (Says, String) {
    let both = format!("it says {}, and {named} says {}", short(own), short(other));
    let apart = match (Amount::read(own), Amount::read(other)) {
        _ if own == other => return (Says::Yes, format!("{both}: that is the same")),
        (Ok(one), Ok(two)) if one.has_the_unit_of(&two) => match one.apart(&two, percent) {
            Apart::Within(by) => {
                return (Says::Yes, format!("{both}: {by} apart, and {percent} percent is the limit"));
            }
            Apart::Beyond(by) => format!("{by} apart, and {percent} percent is the limit"),
            Apart::Unknown(why) => return (Says::Unsure, format!("{both}: {why}")),
        },
        (Ok(_), Ok(_)) => return (Says::Unsure, format!("{both}: that is more than another number")),
        (Err(_), Err(_)) => "that is not the same".into(),
        _ => return (Says::Unsure, format!("{both}: only one of them is a number")),
    };
    if other_ranks {
        (Says::No, format!("{both}: {apart}. {named} ranks higher, so {} counts", short(other)))
    } else if own_ranks {
        (Says::Yes, format!("{both}: {apart}. This one ranks higher, so {} counts", short(own)))
    } else {
        (Says::No, format!("{both}: {apart}. Neither ranks higher, so a person decides"))
    }
}

/// Whether both come from one place. Two facts by one agent are one opinion, unless each comes from a source of its own.
fn is_one_origin(one: (&Author, &[Key]), other: (&Author, &[Key])) -> bool {
    if one.1.is_empty() || other.1.is_empty() {
        let name = |by: &Author| by.agent.clone().or_else(|| by.person.clone());
        return name(one.0) == name(other.0);
    }
    one.1.iter().any(|source| other.1.contains(source))
}

fn said_by(fact: &Fact, names: &[Key]) -> (Says, String) {
    let quotes = || {
        fact.evidence.iter().filter(|one| one.quote.as_ref().is_some_and(|words| !words.trim().is_empty()))
    };
    let is_named = |source: &str| {
        names.iter().any(|name| {
            source == name.as_str() || Key::parse(source).is_ok_and(|source| source.is_within(name))
        })
    };
    match (quotes().find(|one| is_named(&one.source)), quotes().next()) {
        (Some(said), _) => (Says::Yes, format!("it quotes `{}`", said.source)),
        (None, Some(other)) => {
            (Says::No, format!("it quotes `{}`, which the mandate does not name", other.source))
        }
        (None, None) => (Says::Unsure, "it quotes nobody".into()),
    }
}

/// The version of a mandate that counts, and the decision that says so: the newest that a person approved where it stands
/// now, and that nobody took back. What it says is in its files, and those the caller reads.
///
/// In the trash it does not count. What came before that does not count again either, so whoever brings it back asks for a
/// new yes.
#[must_use]
pub fn mandate_that_counts<'a>(
    versions: &'a [Record],
    decisions: &'a [Record],
) -> Option<(&'a Record, &'a Record)> {
    let newest = versions.last()?;
    if !Mandate::is_place(newest.now()) || newest.trashed {
        return None;
    }
    let trashed = versions.iter().rfind(|record| Artifact::is_trashed(&record.fact));
    let of = artifacts(versions);
    let Approval::Version(version) = approval(&of, decisions, by_a_person) else { return None };
    let record = versions.iter().find(|record| record.version == version)?;
    if trashed.is_some_and(|trashed| record.version <= trashed.version) {
        return None;
    }
    let (_, commit) = verdicts(&of, decisions, by_a_person).remove(&version)?;
    let decision = decisions.iter().find(|decision| decision.commit == commit)?;
    let is_here = newest.since.is_empty()
        || yes_counts(newest.now(), &newest.since, versions[0].commit, decision.commit);
    // Who says yes in the commit that writes it was shown nothing.
    (is_here && decision.commit > record.commit).then_some((record, decision))
}

/// Whether people corrected or took back this version: they refused it, or the next version is one of a person with
/// another value, or says that it is wrong. That does not become untrue later.
#[must_use]
pub fn is_corrected(version: Version, versions: &[Record], decisions: &[Record]) -> bool {
    let (Some(newest), Some(place)) =
        (versions.last(), versions.iter().position(|record| record.version == version))
    else {
        return false;
    };
    let refuses = |decision: &Record| {
        let act = Review::read(&decision.fact).and_then(Result::ok).map(|review| review.act);
        by_a_person(decision) && act == Some(Act::Refuse) && about(decision, newest) == Some(version)
    };
    let corrects = |next: &Record| {
        let is_same = is_equal(&next.fact.value, &versions[place].fact.value);
        by_a_person(next)
            && (!is_same || is_retired(next.fact.status) || next.fact.status == Status::Disputed)
    };
    decisions.iter().any(refuses) || versions.get(place + 1).is_some_and(corrects)
}

/// Whether so many corrections stop a mandate.
#[must_use]
pub fn stops(corrected: usize, corrections: Corrections) -> bool {
    corrected > corrections.allowed as usize
}

#[cfg(test)]
mod tests;
