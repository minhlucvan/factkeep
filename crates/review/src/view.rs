//! What the page shows, as data. Nothing here is markup: the page makes every element itself.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::{self, Write};
use std::ops::Range;
use std::time::{Duration, Instant};

use factkeep_contract::{
    Act, Artifact, Body, Cite, Evidence, Fact, Key, Place, Record, Review, Status, Store, StoreError,
    Unreadable, Value, Version, Views, is_views,
};
use factkeep_core::{
    Approval, Block, Grid, Mark, Reason, Shape, Spot, Standing, Style, approval, blocks, find, left_out,
    problems, review, weight,
};
use serde_json::json;

use crate::api::Answer;
use crate::change::{Line, cells, cites_moved, kinds, lines, words_soon};
use crate::desk::{Bad, Desk, Ground, PAGE, Refusal, Reviewed, comment, mark, now, shown, unchecked, under};
use crate::files::{self, Show};
use crate::seal::digest;

/// Above this many bytes an artifact is offered as a download.
pub const TOO_LARGE: u64 = 8 << 20;
/// How many citations and comments are looked up, so that an artifact cannot keep the app busy for ever.
const MANY: usize = 1_000;
/// How many facts that need attention are listed.
const FACTS: usize = 200;
/// How many facts that wait for a person are named by themselves.
const WAITING: usize = 3;
/// How much of a value is shown beside a number.
const SHORT: usize = 2_000;
/// How long the places of agents' comments are looked for.
const SOON: Duration = Duration::from_secs(1);

impl<S: Store> Desk<S> {
    pub(crate) async fn home(&self) -> Result<Value, Refusal> {
        let mut bad = Bad::new();
        let mut all = self.latest(&self.keys(None).await?, &mut bad).await?;
        let mark = mark(&all, &bad);
        // How a collection is shown waits for no decision. Anything else with such a name still does.
        all.retain(|record| !is_views(&record.key) || Views::read(&record.fact).is_none());
        let present: BTreeSet<Key> = all.iter().map(|record| record.key.clone()).collect();
        let decided = |record: &&Record| {
            !Review::is_review_key(&record.key)
                && (Artifact::read(&record.fact).is_some()
                    || present.contains(&Review::decision_key(&record.key)))
        };
        let names: Vec<Key> = all.iter().filter(decided).map(|record| record.key.clone()).collect();
        let reviewed = self.reviewed(&names, &mut bad).await?;
        let reviewed: BTreeMap<Key, Reviewed> = names.into_iter().zip(reviewed).collect();
        self.only_trusted(&mut all, &reviewed);
        let findings = review(&all, now());
        let ground: BTreeMap<_, _> = findings.iter().map(|finding| (&finding.key, finding)).collect();
        let (reviews, facts): (Vec<_>, Vec<_>) =
            all.iter().partition(|record| Review::is_review_key(&record.key));
        let (artifacts, facts): (Vec<_>, Vec<_>) =
            facts.into_iter().partition(|record| Artifact::read(&record.fact).is_some());
        // What rests on a page in the trash is still weighed, but nobody is asked about the page itself.
        let artifacts: Vec<_> = artifacts
            .into_iter()
            .filter(|record| {
                !matches!(Artifact::read(&record.fact), Some(Ok(Artifact { trashed: true, .. })))
            })
            .collect();

        // Comments are counted as the page of the artifact counts them, whatever an agent wrote on top of one.
        let mut open: HashMap<&Key, usize> = HashMap::new();
        let about = |record: &Record| {
            let source =
                record.fact.rests_on.iter().find(|source| comment(&source.key, &record.key).is_some())?;
            reviewed.get_key_value(&source.key).map(|(key, reviewed)| (record.key.clone(), (key, reviewed)))
        };
        let (names, artifacts_of): (Vec<Key>, Vec<_>) =
            reviews.iter().filter_map(|record| about(record)).unzip();
        for (keys, artifacts) in names.chunks(PAGE).zip(artifacts_of.chunks(PAGE)) {
            let histories = self.histories(keys, &mut bad).await?;
            for (history, (key, reviewed)) in histories.iter().zip(artifacts) {
                *open.entry(key).or_default() += usize::from(self.is_open(history, &reviewed.versions));
            }
        }
        let unchecked = unchecked(&all, &bad);
        let artifacts = artifacts.iter().filter_map(|record| Some((record, reviewed.get(&record.key)?)));
        let artifacts = artifacts.map(|(record, reviewed)| {
            let undecided = bad.contains_key(&Review::decision_key(&record.key));
            let stand = self.stand(record, reviewed);
            let under = Ground::of(ground.get(&record.key).copied());
            json!({
                "key": record.key,
                "title": title(&record.fact),
                "kind": kind(&record.fact),
                "version": record.version,
                "recorded_at": record.recorded_at,
                "standing": standing_name(stand.standing),
                "before": before(stand.standing),
                "needs_no_yes": is_only_kept(record, stand.standing),
                "ignored": stand.ignored,
                "moved": under.moved,
                "weak": under.weak,
                "unchecked": undecided || unchecked.contains(&record.key),
                "aside": matches!(record.fact.status, Status::Wrong | Status::Superseded).then_some(record.fact.status),
                "open": open.get(&record.key).copied().unwrap_or_default(),
            })
        });
        let artifacts: Vec<Value> = artifacts.collect();
        // As the inbox of a team counts them.
        let waits = |record: &Record| {
            let stand = reviewed.get(&record.key).map(|reviewed| self.stand(record, reviewed).standing);
            record.fact.status == Status::Proposed
                && !matches!(stand, Some(Standing::Approved | Standing::Refused))
        };
        let mut waiting: Vec<_> = facts.iter().filter(|record| waits(record)).collect();
        waiting.sort_by_key(|record| (record.commit, &record.key));
        let waiting_total = waiting.len();
        let waiting: Vec<Value> = waiting
            .iter()
            .take(WAITING)
            .map(|record| {
                let (value, at) = (short(&record.fact.value), record.recorded_at);
                json!({"key": record.key, "version": record.version, "value": value, "recorded_at": at})
            })
            .collect();
        let mut listed: Vec<_> =
            facts.iter().filter_map(|record| Some((record, *ground.get(&record.key)?))).collect();
        // Only a person can move these on, so they must not be lost behind the first ones.
        listed.sort_by_key(|(record, _)| !waits(record));
        let facts: Vec<Value> = listed
            .iter()
            .take(FACTS)
            .map(|(record, finding)| {
                let reasons: Vec<_> = finding.reasons.iter().map(reason).collect();
                json!({"key": record.key, "version": record.version, "value": short(&record.fact.value), "reasons": reasons})
            })
            .collect();
        Ok(json!({
            "mark": mark,
            "by": self.by,
            "utc_offset": self.room.utc_offset,
            "artifacts": artifacts,
            "facts": facts,
            "facts_total": listed.len(),
            "waiting": waiting,
            "waiting_total": waiting_total,
            "cannot_read": cannot_read(&bad),
            "cannot_read_total": bad.len(),
        }))
    }

    /// Where each artifact below a scope stands, its newest approved version, and whether a person took back every
    /// approval.
    pub async fn standings(&self, scope: &Key) -> Result<Vec<Value>, Answer> {
        let found = async {
            let keys = self.keys(Some(scope)).await?;
            let reviewed = self.reviewed(&keys, &mut Bad::new()).await?;
            Ok(keys
                .iter()
                .zip(&reviewed)
                .filter_map(|(key, reviewed)| self.standing(key, reviewed))
                .collect())
        };
        found.await.map_err(|error: StoreError| Refusal::from(error).into())
    }

    fn standing(&self, key: &Key, reviewed: &Reviewed) -> Option<Value> {
        let newest = reviewed.versions.last().filter(|record| Artifact::read(&record.fact).is_some())?;
        let stand = self.stand(newest, reviewed);
        // The same function that a claim asks, so that both name the same version.
        let artifacts: Vec<Record> =
            reviewed.versions.iter().filter(|one| Artifact::read(&one.fact).is_some()).cloned().collect();
        let found =
            approval(&artifacts, &reviewed.decisions, |decision| self.decided_by_person(decision, reviewed));
        let approved = if let Approval::Version(version) = found { Some(version) } else { None };
        Some(json!({
            "key": key,
            "title": title(&newest.fact),
            "version": newest.version,
            "recorded_at": newest.recorded_at,
            "standing": standing_name(stand.standing),
            "approved": approved,
            "taken_back": found == Approval::TakenBack,
        }))
    }

    /// Puts the person's own newest decision in the place of each later one that they did not make. The core lists what
    /// needs attention, and it cannot ask who wrote a decision.
    fn only_trusted(&self, all: &mut [Record], reviewed: &BTreeMap<Key, Reviewed>) {
        let mut trusted: HashMap<Key, Option<Fact>> = HashMap::new();
        for (key, reviewed) in reviewed {
            if let Some(newest) = reviewed.versions.last() {
                let decision = self.stand(newest, reviewed).decision;
                trusted.insert(Review::decision_key(key), decision.map(|decision| decision.fact.clone()));
            }
        }
        for record in all.iter_mut().filter(|record| Review::is_review_key(&record.key)) {
            match trusted.remove(&record.key) {
                Some(Some(fact)) => record.fact = fact,
                // The fact stays, because others may rest on it. It only decides nothing.
                Some(None) => record.fact.value = Value::Null,
                // A decision on a fact that is not there, or a comment.
                None => {}
            }
        }
    }

    /// One version of a fact with everything a person needs to judge it.
    pub(crate) async fn artifact(
        &self,
        key: &Key,
        version: Option<Version>,
        since: Option<Version>,
    ) -> Result<Value, Refusal> {
        let seen_at = self.mark(key).await?;
        let mut bad = Bad::new();
        let reviewed = self.one(key, &mut bad).await?;
        let newest = &reviewed.versions[reviewed.versions.len() - 1];
        let record = match version {
            Some(version) => at_version(&reviewed.versions, version)?,
            None => newest,
        };
        let underneath = self.underneath(std::slice::from_ref(record), &mut bad).await?;
        let (sources, under) = self.sources(record, &underneath, &mut bad).await?;
        // So far only the decision and what is underneath were read. A comment is no ground for the artifact.
        let unchecked = !bad.is_empty();
        let gone = self.latest(std::slice::from_ref(key), &mut bad).await?.is_empty();
        let ground = Ground::under(record, &underneath);
        let stand = self.stand(record, &reviewed);
        let decided = self.decided(&reviewed);
        let decision = stand.decision.map(|decision| {
            json!({
                "act": Review::read(&decision.fact).and_then(Result::ok).map(|review| review.act),
                "version": Review::version_of(decision, key),
                "by": self.room.trust.by(decision),
                "recorded_at": decision.recorded_at,
                "words": decision.fact.text,
            })
        });
        let versions: Vec<_> = reviewed
            .versions
            .iter()
            .rev()
            .map(|record| {
                let act = decided.iter().rev().find(|(version, ..)| *version == record.version);
                json!({
                    "version": record.version,
                    "recorded_at": record.recorded_at,
                    "act": act.map(|(_, act, _)| act),
                    "act_by": act.map(|(.., by)| by),
                    "wrote": wrote(record),
                })
            })
            .collect();
        let mut view = json!({
            "key": key,
            "mark": seen_at,
            "by": self.by,
            "utc_offset": self.room.utc_offset,
            "unchecked": unchecked,
            "gone": gone,
            "title": title(&record.fact),
            "title_cut": title(&record.fact).is_some_and(|title| title.chars().count() > SHORT),
            "kind": kind(&record.fact),
            "version": record.version,
            "latest": newest.version,
            "recorded_at": record.recorded_at,
            "terms": terms(&record.fact),
            "shown": shown(record, &under),
            "standing": standing_name(stand.standing),
            "before": before(stand.standing),
            "decision": decision,
            "ignored": stand.ignored,
            "moved": ground.moved,
            "weak": ground.weak,
            "due": ground.due,
            "versions": versions,
            "sources": sources,
            "sources_total": record.fact.rests_on.iter().map(|source| &source.key).collect::<BTreeSet<_>>().len(),
        });
        view["evidence"] = json!(record.fact.evidence);
        if key_is_plain(record) {
            let value = short(&record.fact.value);
            view["value_cut"] = json!(value.ends_with('…'));
            view["value"] = json!(value);
        } else {
            view["text"] = json!(record.fact.text);
        }
        let earlier = |version: &Version| *version < record.version;
        let since = since
            .filter(earlier)
            .or_else(|| decided.iter().rev().map(|(version, ..)| *version).find(earlier))
            .or_else(|| Some(Version(record.version.0 - 1)).filter(|version| version.0 > 0));
        view["since"] = json!(since);
        let old = since.map(|since| at_version(&reviewed.versions, since)).transpose()?;
        let comments = self.comments(key, &mut bad).await?;
        view["cannot_read"] = cannot_read(&bad);
        view["cannot_read_total"] = json!(bad.len());
        if let Some(old) = old {
            view["also"] = Value::Array(also(old, record));
        }
        self.content(&mut view, record, old, &reviewed.versions, &comments);
        if old.is_some_and(|old| old.fact != record.fact) && says_nothing(&view) {
            view["not_compared"] = json!(
                "the two versions differ in a way that this page cannot mark: see “Everything that is stored”"
            );
        }
        Ok(view)
    }

    /// Fills in what the artifact holds, what changed in it, and where its citations and comments are.
    fn content(
        &self,
        view: &mut Value,
        record: &Record,
        old: Option<&Record>,
        versions: &[Record],
        comments: &[Vec<Record>],
    ) {
        let mut placed = Placed::default();
        let size = size(&record.fact.value);
        let body = match read(&record.fact) {
            Err(problem) => {
                view["unreadable"] = json!(problem);
                None
            }
            Ok(_) if size > TOO_LARGE => {
                view["too_large"] = json!(size);
                None
            }
            Ok(artifact) => Some(artifact),
        };
        let shown = body.and_then(|artifact| {
            let blocks = shown_blocks(&artifact.body);
            if blocks.is_none() {
                view["too_large"] = json!(size);
            }
            Some((artifact, blocks?))
        });
        if let Some((artifact, new)) = shown {
            let old_artifact = old.and_then(small);
            if let (Some(old), None) = (old, &old_artifact) {
                let version = old.version.0;
                view["not_compared"] = json!(format!(
                    "version {version} is too large, or cannot be read, so the two were not compared"
                ));
            }
            let unseen = |artifact: &Artifact| match &artifact.body {
                Body::Markdown(text) => left_out(text),
                _ => Vec::new(),
            };
            let left_out = unseen(&artifact);
            if let Some((old, before)) = &old_artifact
                && old.body != artifact.body
                && matches!(artifact.body, Body::Markdown(_))
                && (*before == new || unseen(old) != left_out)
            {
                view["not_compared"] =
                    json!("the source of the text also changed in a way that this page cannot mark");
            }
            view["left_out"] = json!(left_out);
            view["blocks"] = match &old_artifact {
                Some((old, before)) => {
                    let lines = lines(before, &new);
                    let mut also = |name: &str, was: &str, now: &str| {
                        if let Some(found) = view["also"].as_array_mut() {
                            found.push(json!({"name": name, "was": cut(was), "now": cut(now)}));
                        }
                    };
                    let (was, now) = kinds((&old.body, before), (&artifact.body, &new));
                    if !was.is_empty() {
                        also("kinds of value", &was.join("; "), &now.join("; "));
                    }
                    if cites_moved((old, before), (&artifact, &new), &lines, MANY) {
                        let only = |one: &Artifact, other: &Artifact| {
                            let only = one.cites.iter().filter(|cite| !other.cites.contains(cite));
                            let each = only.map(|cite| format!("{} at {}", cite.key, json!(cite.at)));
                            each.collect::<Vec<_>>().join("; ")
                        };
                        also("cited places", &only(old, &artifact), &only(&artifact, old));
                    }
                    compared(before, &new, lines)
                }
                None => new.iter().enumerate().map(|(n, block)| block_json(n, block)).collect(),
            };
            match &artifact.body {
                Body::Html(html) => {
                    view["frame"] = json!(true);
                    if let Some((Artifact { body: Body::Html(old), .. }, _)) = &old_artifact {
                        view["source"] = source_changes(old, html);
                    }
                }
                Body::File(file) => {
                    let show = match files::show(file) {
                        Show::Image => "image",
                        Show::Frame => "frame",
                        Show::Nothing => "none",
                    };
                    view["file"] = json!({"name": file.name, "media": file.media, "size": files::size(file), "show": show});
                }
                _ => {}
            }
            // Each look at an element reads the whole page.
            let many = if matches!(artifact.body, Body::Html(_)) { MANY / 5 } else { MANY };
            let found: Vec<_> = artifact
                .cites
                .iter()
                .take(many)
                .map(|Cite { at, key }| {
                    let spot = find(&artifact.body, &new, at).map(|found| spot_json(&new, &found.spot));
                    json!({"key": key, "at": at, "spot": spot})
                })
                .collect();
            view["cites"] = json!(found);
            view["cites_hidden"] = json!(artifact.cites.len().saturating_sub(many));
            let few =
                Artifact { cites: artifact.cites.iter().take(many).cloned().collect(), ..artifact.clone() };
            let found: Vec<_> = problems(&record.fact, &few, &new).iter().map(ToString::to_string).collect();
            view["problems"] = json!(found);
            placed.add(record.version, artifact, new);
        }
        // Agents can write as many comments as they like. Those of the person are always shown.
        let yours = |history: &[Record]| history.first().is_some_and(|first| self.sealed(first, versions));
        let mut skipped = comments.iter().filter(|history| !yours(history)).count().saturating_sub(MANY);
        view["comments_hidden"] = json!(skipped);
        let started = Instant::now();
        let mut shown = Vec::new();
        for history in comments {
            let yours = yours(history);
            if !yours && skipped > 0 {
                skipped -= 1;
                continue;
            }
            let placed = (yours || started.elapsed() < SOON).then_some(&mut placed);
            shown.extend(self.comment(history, record, versions, yours, placed));
        }
        view["comments"] = json!(shown);
    }

    /// A comment as it was first written. Only the person can settle what the person asked.
    fn comment(
        &self,
        history: &[Record],
        shown: &Record,
        versions: &[Record],
        yours: bool,
        placed: Option<&mut Placed>,
    ) -> Option<Value> {
        let first = history.first()?;
        let review = Review::read(&first.fact)?.ok().filter(|review| review.act == Act::Comment)?;
        let version = Review::version_of(first, &shown.key)?;
        let mut comment = json!({
            "key": first.key,
            "by": self.room.trust.by(first),
            "yours": yours,
            "words": first.fact.text,
            "version": version,
            "recorded_at": first.recorded_at,
            "wrote": wrote(first),
            "open": self.is_open(history, versions),
            "at": review.at,
        });
        if let (Some(at), Some(placed)) = (&review.at, placed) {
            let now = placed.find(shown, at);
            let then = versions
                .iter()
                .find(|record| record.version == version)
                .and_then(|record| placed.find(record, at));
            let quote = if let Place::Passage { quote, .. } = at { Some(quote.clone()) } else { None };
            comment["lost"] = json!(now.is_none());
            comment["then"] = json!(then.map(|(_, text)| text).or(quote));
            comment["now"] = json!(now.as_ref().map(|(_, text)| text));
            comment["spot"] = json!(now.map(|(spot, _)| spot));
        }
        Some(comment)
    }

    /// The exact version of each fact that a record rests on, and what it is now.
    ///
    /// Also returns the name of their content, made from the same records that are shown.
    async fn sources(
        &self,
        record: &Record,
        underneath: &[Record],
        bad: &mut Bad,
    ) -> Result<(Value, String), Refusal> {
        let rests_on = &record.fact.rests_on;
        let shown = rests_on.len().min(MANY);
        let keys: Vec<Key> = rests_on[..shown].iter().map(|source| source.key.clone()).collect();
        let histories = self.histories(&keys, bad).await?;
        let mut more = record.clone();
        more.fact.rests_on.drain(..shown);
        let mut contents = self.contents(std::slice::from_ref(&more), bad).await?;
        for (source, history) in rests_on.iter().zip(&histories) {
            if let Some(used) = history.iter().find(|record| record.version == source.version) {
                contents.insert((source.key.clone(), source.version), digest(&used.fact));
            }
        }
        // The history of a removed fact can still be read, and says nothing of its end.
        let present: BTreeSet<Key> =
            self.latest(&keys, bad).await?.into_iter().map(|record| record.key).collect();
        let stale = factkeep_core::stale(underneath);
        let mut found = serde_json::Map::new();
        for (source, history) in record.fact.rests_on.iter().zip(&histories) {
            let used = history.iter().find(|record| record.version == source.version);
            let latest = history.last();
            let moved =
                latest.is_none_or(|latest| latest.version != source.version) || stale.contains(&source.key);
            let mut seen = json!({
                "key": source.key,
                "version": source.version,
                "missing": used.is_none(),
                "problem": bad.get(&source.key),
                "gone": !history.is_empty() && !present.contains(&source.key),
                "latest": latest.map(|record| record.version),
                "status": latest.map(|record| record.fact.status),
                "latest_value": latest.map(|record| shown_value(&record.fact)),
                "latest_recorded_at": latest.map(|record| record.recorded_at),
                "moved": moved,
            });
            if let Some(used) = used {
                let Record { fact, recorded_at, .. } = used;
                seen["wrote"] = wrote(used);
                seen["value"] = json!(shown_value(fact));
                seen["terms"] = terms(fact);
                seen["text"] = json!(cut(&fact.text));
                seen["artifact"] = json!(Artifact::read(fact).is_some());
                seen["recorded_at"] = json!(recorded_at);
                seen["evidence"] = json!(fact.evidence);
                seen["rests_on"] = json!(fact.rests_on);
            }
            found.entry(source.key.to_string()).or_insert(seen);
        }
        Ok((Value::Object(found), under(record, &contents)))
    }

    /// The versions that a person really decided on, oldest first, and who it was.
    fn decided(&self, reviewed: &Reviewed) -> Vec<(Version, Act, Option<String>)> {
        let decided = |decision: &Record| {
            let first = reviewed.versions.first()?;
            let act = Review::read(&decision.fact)?.ok()?.act;
            self.decided_by_person(decision, reviewed).then_some((
                Review::version_of(decision, &first.key)?,
                act,
                self.room.trust.by(decision),
            ))
        };
        reviewed.decisions.iter().filter_map(decided).collect()
    }

    /// One fact with all its versions. There is always at least one.
    pub(crate) async fn one(&self, key: &Key, bad: &mut Bad) -> Result<Reviewed, Refusal> {
        if Review::is_review_key(key) {
            return Err(Refusal::new(400, "this is a review: open the artifact it is about"));
        }
        let found = self.reviewed(std::slice::from_ref(key), bad).await?.pop();
        if let Some(problem) = bad.get(key) {
            let unread = Unreadable { key: key.clone(), problem: problem.clone() };
            return Err(StoreError::Unreadable(vec![unread]).into());
        }
        let found = found.filter(|reviewed| !reviewed.versions.is_empty());
        found.ok_or_else(|| Refusal::new(404, format!("there is no fact named `{key}`")))
    }
}

pub fn at_version(versions: &[Record], version: Version) -> Result<&Record, Refusal> {
    let found = versions.iter().find(|record| record.version == version);
    found.ok_or_else(|| {
        Refusal::new(404, format!("version {} does not exist: the latest is {}", version.0, versions.len()))
    })
}

/// Places looked up in several versions. Each version is read once.
#[derive(Default)]
struct Placed(HashMap<Version, Option<(Artifact, Vec<Block>)>>);

impl Placed {
    fn add(&mut self, version: Version, artifact: Artifact, blocks: Vec<Block>) {
        self.0.insert(version, Some((artifact, blocks)));
    }

    fn find(&mut self, record: &Record, at: &Place) -> Option<(Value, String)> {
        let (artifact, blocks) = self.0.entry(record.version).or_insert_with(|| small(record)).as_ref()?;
        let found = find(&artifact.body, blocks, at)?;
        Some((spot_json(blocks, &found.spot), found.text))
    }
}

/// Reads an artifact. A plain fact is shown as a document of its text, so that it can be reviewed in the same way.
pub fn read(fact: &Fact) -> Result<Artifact, String> {
    match Artifact::read(fact) {
        Some(artifact) => artifact.map_err(|error| error.to_string()),
        None => Ok(Artifact {
            title: String::new(),
            body: Body::Markdown(fact.text.clone()),
            cites: Vec::new(),
            from_file: None,
            trashed: false,
        }),
    }
}

/// The first facts that cannot be read, with what to do about each.
fn cannot_read(bad: &Bad) -> Value {
    bad.iter().take(FACTS).map(|(key, problem)| json!({"key": key, "problem": cut(problem)})).collect()
}

/// The blocks of a body, unless they would be too large to show.
pub fn shown_blocks(body: &Body) -> Option<Vec<Block>> {
    (weight(body) <= 4 * TOO_LARGE).then(|| blocks(body))
}

/// An artifact that can be read and is not too large to show.
fn small(record: &Record) -> Option<(Artifact, Vec<Block>)> {
    let artifact = read(&record.fact).ok().filter(|_| size(&record.fact.value) <= TOO_LARGE)?;
    let blocks = shown_blocks(&artifact.body)?;
    Some((artifact, blocks))
}

/// What differs between two versions besides the text, which the page marks where it stands.
fn also(old: &Record, new: &Record) -> Vec<Value> {
    let mut found = Vec::new();
    let mut compare = |name: &str, was: String, now: String, differ: bool| {
        if differ {
            found.push(json!({"name": name, "was": cut(&was), "now": cut(&now)}));
        }
    };
    let (was, now) = (&old.fact, &new.fact);
    match (Artifact::read(was), Artifact::read(now)) {
        (Some(Ok(was)), Some(Ok(now))) => {
            compare("title", was.title.clone(), now.title.clone(), was.title != now.title);
        }
        // `5` and `"5"` read the same as words.
        (None, None) if full(&was.value) == full(&now.value) => {
            compare("value", was.value.to_string(), now.value.to_string(), was.value != now.value);
        }
        (None, None) => compare("value", full(&was.value), full(&now.value), was.value != now.value),
        _ => {}
    }
    compare("form", kind(was).into(), kind(now).into(), kind(was) != kind(now));
    if !key_is_plain(new) || !key_is_plain(old) {
        compare("text", was.text.clone(), now.text.clone(), was.text != now.text);
    }
    let name = |value: Value| value.as_str().map_or_else(|| value.to_string(), str::to_owned);
    compare("known by", name(json!(was.kind)), name(json!(now.kind)), was.kind != now.kind);
    compare("status", name(json!(was.status)), name(json!(now.status)), was.status != now.status);
    let only = |one: &Fact, other: &Fact| {
        let only = one.rests_on.iter().filter(|source| !other.rests_on.contains(source));
        only.map(|source| format!("{} version {}", source.key, source.version.0))
            .collect::<Vec<_>>()
            .join(", ")
    };
    compare("sources", only(was, now), only(now, was), was.rests_on != now.rests_on);
    let evidence = |fact: &Fact| {
        let one = |item: &Evidence| match &item.quote {
            Some(quote) => format!("{}: “{quote}”", item.source),
            None => item.source.clone(),
        };
        fact.evidence.iter().map(one).collect::<Vec<_>>().join("; ")
    };
    compare("evidence", evidence(was), evidence(now), was.evidence != now.evidence);
    let date = |value: Value| if value.is_null() { String::new() } else { name(value) };
    compare("true during", date(json!(was.valid)), date(json!(now.valid)), was.valid != now.valid);
    compare(
        "public date",
        date(json!(was.public_at)),
        date(json!(now.public_at)),
        was.public_at != now.public_at,
    );
    compare("due", date(json!(was.due)), date(json!(now.due)), was.due != now.due);
    found
}

/// Whether the page has found no change to show.
fn says_nothing(view: &Value) -> bool {
    let none = |found: &Value| found.as_array().is_none_or(Vec::is_empty);
    let marked = |blocks: &Value| {
        blocks.as_array().is_some_and(|blocks| blocks.iter().any(|block| !block["change"].is_null()))
    };
    view["not_compared"].is_null()
        && none(&view["also"])
        && none(&view["source"]["lines"])
        && !marked(&view["blocks"])
}

/// What a fact says about itself besides its value. An approval covers it, so the page shows it.
fn terms(fact: &Fact) -> Value {
    json!({
        "kind": fact.kind,
        "status": fact.status,
        "valid": fact.valid,
        "public_at": fact.public_at,
        "due": fact.due,
    })
}

fn key_is_plain(record: &Record) -> bool {
    Artifact::read(&record.fact).is_none()
}

fn title(fact: &Fact) -> Option<String> {
    // An artifact has one single name. It may be unreadable, and its title may still be there.
    let artifact = fact.value.as_object().filter(|_| Artifact::read(fact).is_some())?.values().next()?;
    let title = artifact.get("title")?.as_str()?;
    Some(cut(title))
}

fn kind(fact: &Fact) -> &'static str {
    match Artifact::read(fact) {
        None => "fact",
        Some(Err(_)) => "unreadable",
        Some(Ok(artifact)) => match artifact.body {
            Body::Markdown(_) => "document",
            Body::Html(_) => "page",
            Body::Table(_) => "table",
            Body::Json(_) => "data",
            Body::File(_) => "file",
            Body::Folder(_) => "folder",
        },
    }
}

fn standing_name(standing: Standing) -> &'static str {
    match standing {
        Standing::Waiting(_) => "waiting",
        Standing::Approved => "approved",
        Standing::Refused => "refused",
    }
}

fn before(standing: Standing) -> Option<Version> {
    if let Standing::Waiting(before) = standing { before } else { None }
}

/// Whether a folder brought this page and nobody ever approved it. A folder can bring thousands, and all of them count
/// without a yes. A folder with files of its own, such as an agent, still needs one.
fn is_only_kept(record: &Record, standing: Standing) -> bool {
    let is_from_a_file = matches!(
        Artifact::read(&record.fact),
        Some(Ok(Artifact { from_file: Some(_), body, .. })) if !matches!(body, Body::Folder(_))
    );
    is_from_a_file && matches!(standing, Standing::Waiting(None))
}

/// What the writer of a version said about itself, each name with what it is. Anyone can claim any name.
fn wrote(record: &Record) -> Value {
    record.by.names().into_iter().filter_map(|(what, name)| Some(json!([what, name?]))).collect()
}

fn reason(reason: &Reason) -> Value {
    let list = |keys: &[Key]| keys.iter().map(Key::as_str).collect::<Vec<_>>().join(", ");
    json!(match reason {
        Reason::Stale(keys) if keys.is_empty() => "marked stale".to_owned(),
        Reason::Stale(keys) => format!("rests on facts that moved: {}", list(keys)),
        Reason::WeakSource(keys) => format!("rests on facts that are wrong or disputed: {}", list(keys)),
        Reason::Unsupported => "supported, but nothing is behind it".to_owned(),
        Reason::Due(date) => format!("due since {date}"),
        Reason::Proposed => "proposed by an agent".to_owned(),
        Reason::Disputed => "disputed".to_owned(),
    })
}

fn shown_value(fact: &Fact) -> String {
    title(fact).unwrap_or_else(|| short(&fact.value))
}

fn short(value: &Value) -> String {
    cut(&full(value))
}

fn full(value: &Value) -> String {
    value.as_str().map_or_else(|| value.to_string(), str::to_owned)
}

fn cut(text: &str) -> String {
    match text.char_indices().nth(SHORT) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_owned(),
    }
}

/// How long a value is as JSON, without keeping the text.
fn size(value: &Value) -> u64 {
    struct Count(u64);
    impl Write for Count {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0 += bytes.len() as u64;
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let mut count = Count(0);
    serde_json::to_writer(&mut count, value).map_or(u64::MAX, |()| count.0)
}

/// Turns places in bytes into places in the page's own count, which is UTF-16.
struct Units(Option<Vec<usize>>);

impl Units {
    fn of(text: &str) -> Self {
        if text.is_ascii() {
            return Self(None);
        }
        let mut units = vec![0; text.len() + 1];
        let mut passed = 0;
        for (at, c) in text.char_indices() {
            units[at] = passed;
            passed += c.len_utf16();
        }
        units[text.len()] = passed;
        Self(Some(units))
    }

    fn range(&self, range: &Range<usize>) -> [usize; 2] {
        [range.start, range.end].map(|at| self.0.as_ref().map_or(at, |units| units[at]))
    }

    fn ranges(&self, ranges: &[Range<usize>]) -> Vec<[usize; 2]> {
        ranges.iter().map(|range| self.range(range)).collect()
    }
}

fn spot_json(blocks: &[Block], spot: &Spot) -> Value {
    match spot {
        Spot::Text { block, range } => {
            let [start, end] = Units::of(&blocks[*block].text).range(range);
            json!({"block": block, "start": start, "end": end})
        }
        Spot::Cell { block, row, column } => json!({"block": block, "row": row, "column": column}),
        Spot::Element => json!({"element": true}),
    }
}

fn text_json(text: &str, marks: &[Mark]) -> Value {
    let units = Units::of(text);
    let marks: Vec<Value> = marks
        .iter()
        .map(|Mark { range, style }| {
            let [start, end] = units.range(range);
            match style {
                Style::Strong => json!([start, end, "strong"]),
                Style::Emphasis => json!([start, end, "em"]),
                Style::Code => json!([start, end, "code"]),
                Style::Struck => json!([start, end, "s"]),
                Style::Link(address) => json!([start, end, "link", address]),
            }
        })
        .collect();
    json!({"text": text, "marks": marks})
}

/// `n` is the block's place in this version. A block that is gone has none.
pub fn block_json(n: impl Into<Option<usize>>, block: &Block) -> Value {
    let mut view = text_json(&block.text, &block.marks);
    view["n"] = json!(n.into());
    let (shape, more) = match &block.shape {
        Shape::Heading(level) => ("heading", json!({"level": level})),
        Shape::Paragraph => ("paragraph", json!({})),
        Shape::Item { depth, marker } => ("item", json!({"depth": depth, "marker": marker})),
        Shape::Quote => ("quote", json!({})),
        Shape::Code { problem } => ("code", json!({"problem": problem})),
        Shape::Rule => ("rule", json!({})),
        Shape::Table(Grid { heading, columns, rows }) => {
            ("table", json!({"heading": heading, "columns": columns, "rows": rows}))
        }
        Shape::Chart(chart) => (
            "chart",
            json!({"line": chart.line, "label": chart.label, "value": chart.value, "table": chart.table,
                "points": chart.points}),
        ),
    };
    view["shape"] = json!(shape);
    if let (Value::Object(view), Value::Object(more)) = (&mut view, more) {
        view.extend(more);
    }
    view
}

/// The newer version, with each change marked and what is gone in its old place.
pub fn compared(old: &[Block], new: &[Block], lines: Vec<Line>) -> Value {
    let same = |line: &Line| match *line {
        Line::Same { old, new } | Line::Changed { old, new } => Some((old, new)),
        _ => None,
    };
    let now: HashMap<usize, usize> = lines.iter().filter_map(same).collect();
    let lines = lines.into_iter().map(|line| match line {
        Line::Gone(before) => {
            let mut view = block_json(None, &old[before]);
            view["change"] = json!("gone");
            view
        }
        Line::New(after) => {
            let mut view = block_json(after, &new[after]);
            view["change"] = json!("new");
            view
        }
        Line::Same { old: before, new: after } | Line::Changed { old: before, new: after } => {
            let (before, block) = (&old[before], &new[after]);
            let mut view = block_json(after, block);
            if let (Shape::Table(before), Shape::Table(grid)) = (&before.shape, &block.shape) {
                let cells = cells(before, grid);
                if !cells.is_same() {
                    view["change"] = json!("changed");
                    view["cells"] = json!(cells.changed);
                    view["new_rows"] = json!(cells.new_rows);
                    view["gone_rows"] = json!(cells.gone_rows);
                    view["new_columns"] = json!(cells.new_columns);
                    view["gone_columns"] = json!(cells.gone_columns);
                    view["reordered"] = json!(cells.reordered);
                }
            } else if let (Shape::Chart(before), Shape::Chart(chart)) = (&before.shape, &block.shape) {
                // The table above marks the numbers. This is what only the chart shows.
                let other_table = now.get(&before.table) != Some(&chart.table);
                if before.line != chart.line || other_table {
                    view["change"] = json!("changed");
                    view["other_table"] = json!(other_table);
                    view["drawn_before"] = json!((before.line != chart.line).then_some(if before.line {
                        "a line"
                    } else {
                        "bars"
                    }));
                }
            } else if matches!(line, Line::Changed { .. }) {
                let (ins, del) = words_soon(&before.text, &block.text);
                view["change"] = json!("changed");
                view["ins"] = json!(Units::of(&block.text).ranges(&ins));
                view["was"] = text_json(&before.text, &before.marks);
                view["was"]["del"] = json!(Units::of(&before.text).ranges(&del));
            }
            view
        }
    });
    lines.collect()
}

/// The lines of a page's source that changed.
pub fn source_changes(old: &str, new: &str) -> Value {
    let code = |html: &str| -> Vec<Block> {
        let code =
            |line: &str| Block { shape: Shape::Code { problem: None }, text: line.into(), marks: Vec::new() };
        html.lines().map(code).collect()
    };
    let (old, new) = (code(old), code(new));
    let Value::Array(mut found) = compared(&old, &new, lines(&old, &new)) else { return Value::Null };
    found.retain(|line| !line["change"].is_null());
    let total = found.len();
    found.truncate(FACTS);
    json!({"lines": found, "total": total})
}
