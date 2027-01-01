//! What the page shows, as data. Nothing here is markup: the page makes every element itself.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::{self, Write};
use std::ops::Range;
use std::time::{Duration, Instant};

use factkeep_contract::{
    Act, Artifact, Body, Cite, Collection, Dependency, Evidence, Fact, Key, Place, Ran, Recipe, Record,
    Review, Script, Status, Store, StoreError, Unreadable, Value, Version, is_views,
};
use factkeep_core::{
    Approval, Block, Grid, Mark, Reason, Shape, Sources, Spot, Standing, Style, about, approval, artifacts,
    blocks, find, has_fields_above, in_words, left_out_but, problems, review, that_stand, weight,
};
use serde_json::json;

use crate::api::Answer;
use crate::change::{Line, cells, cites_moved, kinds, lines, lines_apart, words_soon};
use crate::desk::{
    Bad, Desk, Ground, PAGE, Refusal, Reviewed, commented, mark, now, shown, unchecked, under,
};
use crate::files::{self, Show};
use crate::shapes::{
    ArtifactLine, ArtifactShown, BlockShown, CannotRead, Change, ChartChange, CiteShown, CommentShown,
    Decision, Differs, FactLine, FileInfo, Form, Home, MadeBy, MadeShown, MarkShown, PlaceShown, ShapeShown,
    ShownAs, SourceChanges, SourceShown, SpotShown, Standings, Stood, TableChange, Terms, TextBefore,
    TextShown, UsedShown, VersionShown, WaitingFact, WordsChange, Wrote,
};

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
    /// What waits, and what may have to be looked at again.
    pub async fn home(&self) -> Result<Home, Refusal> {
        let mut bad = Bad::new();
        let mut all = self.latest(&self.keys(None).await?, &mut bad).await?;
        let mark = mark(&all, &bad);
        let mut lost = Vec::new();
        if !bad.is_empty() {
            // A link can still name the old address of one that cannot be read, and only the store knows where that leads.
            let known = Sources::new(all.iter().collect());
            let links = all.iter().flat_map(|record| &record.fact.rests_on);
            lost = links.filter(|link| known.nearest(link).is_none()).cloned().collect();
        }
        let unread = self.follow(&lost, false, &mut Bad::new()).await?.unread;
        // How a collection is shown waits for no decision. Anything else with such a name still does.
        all.retain(|record| !is_views(&record.key) || !matches!(Collection::read(&record.fact), Some(Ok(_))));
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
        let of = |record: &Record| {
            let page = reviewed.get_key_value(&commented(&record.key)?);
            page.map(|page| (record.key.clone(), page))
        };
        let (names, artifacts_of): (Vec<Key>, Vec<_>) =
            reviews.iter().filter_map(|record| of(record)).unzip();
        for (keys, artifacts) in names.chunks(PAGE).zip(artifacts_of.chunks(PAGE)) {
            let histories = self.histories(keys, &mut bad).await?;
            for (history, (key, reviewed)) in histories.iter().zip(artifacts) {
                let both = history.first().zip(reviewed.versions.last());
                let is_about = both.is_some_and(|(first, newest)| about(first, newest).is_some());
                *open.entry(key).or_default() +=
                    usize::from(is_about && self.is_open(history, &reviewed.versions));
            }
        }
        let unchecked = unchecked(&all, &bad, &unread);
        let artifacts = artifacts.iter().filter_map(|record| Some((record, reviewed.get(&record.key)?)));
        let artifacts = artifacts.map(|(record, reviewed)| {
            let undecided = bad.contains_key(&Review::decision_key(&record.key));
            let stand = self.stand(record, reviewed);
            let under = Ground::of(ground.get(&record.key).copied());
            ArtifactLine {
                id: record.id.clone(),
                key: record.key.clone(),
                title: title(&record.fact),
                kind: kind(&record.fact),
                version: record.version,
                recorded_at: record.recorded_at,
                standing: self.stood(record, reviewed, stand.standing),
                before: before(stand.standing),
                needs_no_yes: is_only_kept(record, stand.standing),
                ignored: stand.ignored,
                moved: under.moved,
                weak: under.weak,
                unchecked: undecided || unchecked.contains(&record.key),
                aside: matches!(record.fact.status, Status::Wrong | Status::Superseded)
                    .then_some(record.fact.status),
                open: open.get(&record.key).copied().unwrap_or_default(),
            }
        });
        let artifacts: Vec<ArtifactLine> = artifacts.collect();
        // As the inbox of a team counts them.
        let waits = |record: &Record| {
            let stood = reviewed
                .get(&record.key)
                .map(|reviewed| self.stood(record, reviewed, self.stand(record, reviewed).standing));
            record.fact.status == Status::Proposed && matches!(stood, None | Some(Stood::Waiting))
        };
        let mut waiting: Vec<_> = facts.iter().filter(|record| waits(record)).collect();
        waiting.sort_by_key(|record| (record.commit, &record.key));
        let waiting_total = waiting.len();
        let waiting = waiting
            .iter()
            .take(WAITING)
            .map(|record| WaitingFact {
                id: record.id.clone(),
                key: record.key.clone(),
                version: record.version,
                value: short(&record.fact.value),
                recorded_at: record.recorded_at,
            })
            .collect();
        let mut listed: Vec<_> =
            facts.iter().filter_map(|record| Some((record, *ground.get(&record.key)?))).collect();
        // Only a person can move these on, so they must not be lost behind the first ones.
        listed.sort_by_key(|(record, _)| !waits(record));
        let facts = listed
            .iter()
            .take(FACTS)
            .map(|(record, finding)| FactLine {
                id: record.id.clone(),
                key: record.key.clone(),
                version: record.version,
                value: short(&record.fact.value),
                reasons: finding.reasons.iter().map(reason).collect(),
            })
            .collect();
        Ok(Home {
            mark,
            by: self.by.clone(),
            utc_offset: self.room.utc_offset,
            artifacts,
            facts,
            facts_total: listed.len(),
            waiting,
            waiting_total,
            cannot_read: cannot_read(&bad),
            cannot_read_total: bad.len(),
        })
    }

    /// Where each artifact below a scope stands, its newest approved version, and whether a person took back every
    /// approval.
    pub async fn standings(&self, scope: &Key) -> Result<Vec<Standings>, Answer> {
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

    /// How a version stands, where a mandate can have accepted what no person decided on.
    fn stood(&self, record: &Record, reviewed: &Reviewed, standing: Standing) -> Stood {
        match standing {
            Standing::Approved => Stood::Approved,
            Standing::LetOn => Stood::LetOn,
            Standing::Refused => Stood::Refused,
            Standing::Waiting(_) => match self.ruling(record, reviewed) {
                Some(ruling) if ruling.accepted => Stood::Accepted,
                _ => Stood::Waiting,
            },
        }
    }

    fn standing(&self, key: &Key, reviewed: &Reviewed) -> Option<Standings> {
        let newest = reviewed.versions.last().filter(|record| Artifact::read(&record.fact).is_some())?;
        let stand = self.stand(newest, reviewed);
        // The same function that a claim asks, so that both name the same version.
        let artifacts = artifacts(&reviewed.versions);
        let found =
            approval(&artifacts, &reviewed.decisions, |decision| self.decided_by_person(decision, reviewed));
        let approved = if let Approval::Version(version) = found { Some(version) } else { None };
        Some(Standings {
            key: key.clone(),
            title: title(&newest.fact),
            version: newest.version,
            recorded_at: newest.recorded_at,
            standing: self.stood(newest, reviewed, stand.standing),
            approved,
            taken_back: found == Approval::TakenBack,
        })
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
    pub async fn artifact(
        &self,
        key: &Key,
        version: Option<Version>,
        since: Option<Version>,
    ) -> Result<ArtifactShown, Refusal> {
        let seen_at = self.mark(key).await?;
        let mut bad = Bad::new();
        let reviewed = self.one(key, &mut bad).await?;
        let (key, newest) = (reviewed.now(), reviewed.newest());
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
        let decision = stand.decision.map(|decision| Decision {
            act: Review::read(&decision.fact).and_then(Result::ok).map(|review| review.act),
            version: about(decision, newest),
            by: self.room.trust.by(decision),
            recorded_at: decision.recorded_at,
            words: decision.fact.text.clone(),
        });
        let versions: Vec<_> = reviewed
            .versions
            .iter()
            .rev()
            .map(|record| {
                let act = decided.iter().rev().find(|(version, ..)| *version == record.version);
                VersionShown {
                    version: record.version,
                    recorded_at: record.recorded_at,
                    act: act.map(|(_, act, _)| *act),
                    act_by: act.and_then(|(.., by)| by.clone()),
                    wrote: wrote(record),
                }
            })
            .collect();
        let earlier = |version: &Version| *version < record.version;
        let since = since
            .filter(earlier)
            .or_else(|| decided.iter().rev().map(|(version, ..)| *version).find(earlier))
            .or_else(|| reviewed.versions.iter().rev().map(|one| one.version).find(earlier));
        let old = match since.map(|since| at_version(&reviewed.versions, since)).transpose()? {
            Some(old) => Some(self.named_as_in(old, record).await?),
            None => None,
        };
        let old = old.as_ref();
        let comments = self.comments(key, &mut bad).await?;
        let made = match &record.made {
            Some(recipe) => Some(self.made(recipe).await?),
            None => None,
        };
        let title = title(&record.fact);
        let value = key_is_plain(record).then(|| short(&record.fact.value));
        let rests_on: BTreeSet<_> = record.fact.rests_on.iter().map(|source| &source.key).collect();
        let mut view = ArtifactShown {
            key: key.clone(),
            mark: seen_at,
            by: self.by.clone(),
            utc_offset: self.room.utc_offset,
            unchecked,
            gone,
            title_cut: title.as_ref().is_some_and(|title| title.chars().count() > SHORT),
            title,
            kind: kind(&record.fact),
            version: record.version,
            latest: newest.version,
            recorded_at: record.recorded_at,
            terms: terms(&record.fact),
            shown: shown(record, &under),
            made,
            standing: self.stood(record, &reviewed, stand.standing),
            before: before(stand.standing),
            decision,
            lets_through: self.room.mandate(record).map(|one| in_words(&one)),
            ruling: self.ruling(record, &reviewed),
            ignored: stand.ignored,
            moved: ground.moved,
            weak: ground.weak,
            due: ground.due,
            versions,
            sources,
            sources_total: rests_on.len(),
            evidence: record.fact.evidence.clone(),
            value_cut: value.as_ref().map(|value| value.ends_with('…')),
            text: value.is_none().then(|| record.fact.text.clone()),
            value,
            since,
            also: old.map(|old| also(old, record)),
            cannot_read: cannot_read(&bad),
            cannot_read_total: bad.len(),
            unreadable: None,
            too_large: None,
            not_compared: None,
            left_out: None,
            blocks: None,
            fields_first: false,
            frame: false,
            source: None,
            file: None,
            canvas: None,
            cites: None,
            cites_hidden: None,
            problems: None,
            comments: Vec::new(),
            comments_hidden: 0,
        };
        if let Some(Ok(Artifact { body: Body::Canvas(canvas), .. })) = Artifact::read(&record.fact) {
            view.canvas = Some(canvas);
        }
        self.content(&mut view, record, old, &reviewed.versions, &comments);
        if old.is_some_and(|old| old.fact != record.fact) && says_nothing(&view) {
            view.not_compared = Some(
                "the two versions differ in a way that this page cannot mark: see “Everything that is stored”"
                    .into(),
            );
            if let (Some(old), Some(file)) = (old, &mut view.file) {
                file.only_bytes = only_bytes_differ(&old.fact, &record.fact);
            }
        }
        Ok(view)
    }

    /// An older version with each source under the name that the newer one has for it, or else under that of now. A
    /// source that only moved is no change, and another fact at its old address is one.
    async fn named_as_in(&self, old: &Record, new: &Record) -> Result<Record, StoreError> {
        let mut named = old.clone();
        if old.fact.rests_on == new.fact.rests_on {
            return Ok(named);
        }
        let links: Vec<_> = old.fact.rests_on.iter().chain(&new.fact.rests_on).cloned().collect();
        // What cannot be read is told where the sources are.
        let followed = self.follow(&links, false, &mut Bad::new()).await?;
        let stands = |link: &Dependency| followed.of(link).last().map(|newest| newest.now().clone());
        let newer: BTreeMap<_, _> =
            new.fact.rests_on.iter().filter_map(|link| Some((stands(link)?, &link.key))).collect();
        let mut names = BTreeMap::new();
        for link in &mut named.fact.rests_on {
            let Some(now) = stands(link) else { continue };
            let name = newer.get(&now).map_or(now, |name| (*name).clone());
            names.insert(std::mem::replace(&mut link.key, name.clone()), name);
        }
        if let Some(Ok(mut artifact)) = Artifact::read(&old.fact)
            && artifact.cites.iter().any(|cite| names.get(&cite.key).is_some_and(|name| *name != cite.key))
        {
            for cite in &mut artifact.cites {
                if let Some(name) = names.get(&cite.key) {
                    cite.key = name.clone();
                }
            }
            named.fact.value = artifact.to_value();
        }
        Ok(named)
    }

    /// Fills in what the artifact holds, what changed in it, and where its citations and comments are.
    fn content(
        &self,
        view: &mut ArtifactShown,
        record: &Record,
        old: Option<&Record>,
        versions: &[Record],
        comments: &[Vec<Record>],
    ) {
        let mut placed = Placed::default();
        let size = size(&record.fact.value);
        let body = match read(&record.fact) {
            Err(problem) => {
                view.unreadable = Some(problem);
                None
            }
            Ok(_) if size > TOO_LARGE => {
                view.too_large = Some(size);
                None
            }
            Ok(artifact) => Some(artifact),
        };
        let shown = body.and_then(|artifact| {
            let blocks = shown_blocks(&artifact.body);
            if blocks.is_none() {
                view.too_large = Some(size);
            }
            Some((artifact, blocks?))
        });
        if let Some((artifact, new)) = shown {
            let old_artifact = old.and_then(small);
            if let (Some(old), None) = (old, &old_artifact) {
                let version = old.version.0;
                view.not_compared = Some(format!(
                    "version {version} is too large, or cannot be read, so the two were not compared"
                ));
            }
            let unseen = |record: &Record, artifact: &Artifact| match &artifact.body {
                Body::Markdown(text) => left_out_but(text, &|to, words| {
                    self.names_its_page.as_ref().is_some_and(|names| names(record, artifact, to, words))
                }),
                _ => Vec::new(),
            };
            let left_out = unseen(record, &artifact);
            if let (Some((old, before)), Some(was)) = (&old_artifact, old)
                && old.body != artifact.body
                && matches!(artifact.body, Body::Markdown(_))
                && (*before == new || unseen(was, old) != left_out)
            {
                view.not_compared =
                    Some("the source of the text also changed in a way that this page cannot mark".into());
            }
            view.left_out = Some(left_out);
            let has_fields = has_fields_above(&artifact.body);
            view.fields_first =
                has_fields || old_artifact.as_ref().is_some_and(|(old, _)| has_fields_above(&old.body));
            let blocks = match &old_artifact {
                Some((old, before)) => {
                    let lines = lines_apart((before, has_fields_above(&old.body)), (&new, has_fields));
                    let mut also = |name: &str, was: &str, now: &str| {
                        if let Some(found) = &mut view.also {
                            found.push(Differs { name: name.into(), was: cut(was), now: cut(now) });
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
                None => new.iter().enumerate().map(|(n, block)| block_shown(n, block)).collect(),
            };
            view.blocks = Some(blocks);
            match &artifact.body {
                Body::Html(html) => {
                    view.frame = true;
                    if let Some((Artifact { body: Body::Html(old), .. }, _)) = &old_artifact {
                        view.source = Some(source_changes(old, html));
                    }
                }
                Body::File(file) => {
                    let show = match files::show(file) {
                        Show::Image => ShownAs::Image,
                        Show::Frame => ShownAs::Frame,
                        Show::Nothing => ShownAs::None,
                    };
                    let (name, media) = (file.name.clone(), file.media.clone());
                    view.file =
                        Some(FileInfo { name, media, size: files::size(file), show, only_bytes: false });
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
                    let spot = find(&artifact.body, &new, at).map(|found| spot_shown(&new, &found.spot));
                    CiteShown { key: key.clone(), at: at.clone(), spot }
                })
                .collect();
            view.cites = Some(found);
            view.cites_hidden = Some(artifact.cites.len().saturating_sub(many));
            let few =
                Artifact { cites: artifact.cites.iter().take(many).cloned().collect(), ..artifact.clone() };
            let found: Vec<_> = problems(&record.fact, &few, &new).iter().map(ToString::to_string).collect();
            view.problems = Some(found);
            placed.add(record.version, artifact, new);
        }
        // Agents can write as many comments as they like. Those of the person are always shown.
        let yours = |history: &[Record]| history.first().is_some_and(|first| self.sealed(first, versions));
        let mut skipped = comments.iter().filter(|history| !yours(history)).count().saturating_sub(MANY);
        view.comments_hidden = skipped;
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
        view.comments = shown;
    }

    /// A comment as it was first written. Only the person can settle what the person asked.
    fn comment(
        &self,
        history: &[Record],
        shown: &Record,
        versions: &[Record],
        yours: bool,
        placed: Option<&mut Placed>,
    ) -> Option<CommentShown> {
        let first = history.first()?;
        let review = Review::read(&first.fact)?.ok().filter(|review| review.act == Act::Comment)?;
        let version = about(first, versions.last()?)?;
        let mut comment = CommentShown {
            key: history.last().map_or(&first.key, Record::now).clone(),
            by: self.room.trust.by(first),
            yours,
            words: first.fact.text.clone(),
            version,
            recorded_at: first.recorded_at,
            wrote: wrote(first),
            open: self.is_open(history, versions),
            at: review.at,
            found: None,
        };
        if let (Some(at), Some(placed)) = (&comment.at, placed) {
            let now = placed.find(shown, at);
            let then = versions
                .iter()
                .find(|record| record.version == version)
                .and_then(|record| placed.find(record, at));
            let quote = if let Place::Passage { quote, .. } = at { Some(quote.clone()) } else { None };
            let then = then.map(|(_, text)| text).or(quote);
            let (spot, now) = now.unzip();
            comment.found = Some(PlaceShown { lost: now.is_none(), then, now, spot });
        }
        Some(comment)
    }

    /// How a version was made. What cannot be read says nothing here, because nobody approves it with the page.
    async fn made(&self, recipe: &Recipe) -> Result<MadeShown, StoreError> {
        let mut made =
            MadeShown { how: recipe.how(), words: None, at: None, commit: None, file: None, by: None };
        match recipe {
            Recipe::Formula { words } => made.words = Some(words.clone()),
            Recipe::Query { words, ran } => {
                made.words = Some(words.clone());
                match ran {
                    Ran::Time(at) => made.at = Some(*at),
                    Ran::Commit(commit) => made.commit = Some(*commit),
                }
            }
            Recipe::Script { script: Script::File { path, .. } } => made.file = Some(path.clone()),
            Recipe::Step { step, .. } => made.words = Some(step.clone()),
            Recipe::Script { script: Script::Fact(_) } | Recipe::Hidden { .. } => {}
        }
        if let Some(link) = recipe.names() {
            let found = self.follow(std::slice::from_ref(link), false, &mut Bad::new()).await?;
            let newest = found.of(link).last();
            made.by = Some(MadeBy {
                key: newest.map_or(&link.key, Record::now).clone(),
                version: link.version,
                newer: newest.is_some_and(|newest| newest.version > link.version),
            });
        }
        Ok(made)
    }

    /// The exact version of each fact that a record rests on, and what it is now.
    ///
    /// Also returns the name of their content, made from the same records that are shown.
    async fn sources(
        &self,
        record: &Record,
        underneath: &[Record],
        bad: &mut Bad,
    ) -> Result<(BTreeMap<Key, SourceShown>, String), Refusal> {
        let rests_on = &record.fact.rests_on;
        let links = &rests_on[..rests_on.len().min(MANY)];
        let followed = self.follow(rests_on, true, bad).await?;
        // The history of a removed fact can still be read, and says nothing of its end.
        let keys: BTreeSet<Key> =
            links.iter().filter_map(|link| Some(followed.of(link).last()?.now().clone())).collect();
        let keys: Vec<Key> = keys.into_iter().collect();
        let present: BTreeSet<Key> =
            self.latest(&keys, bad).await?.into_iter().map(|record| record.key).collect();
        let stale = factkeep_core::stale(underneath);
        let mut found = BTreeMap::new();
        for source in links {
            let used = followed.used(source);
            let latest = followed.of(source).last();
            let now = latest.map_or(&source.key, Record::now);
            let moved = latest.is_none_or(|latest| latest.version != source.version) || stale.contains(now);
            let id = used.and_then(|record| record.id.clone());
            let used = used.map(|Record { fact, recorded_at, .. }| UsedShown {
                wrote: used.map(wrote).unwrap_or_default(),
                value: shown_value(fact),
                terms: terms(fact),
                text: cut(&fact.text),
                artifact: Artifact::read(fact).is_some(),
                recorded_at: *recorded_at,
                evidence: fact.evidence.clone(),
                rests_on: fact.rests_on.clone(),
            });
            found.entry(source.key.clone()).or_insert_with(|| SourceShown {
                id,
                key: source.key.clone(),
                stands: latest.map(|_| now.clone()),
                version: source.version,
                missing: used.is_none(),
                problem: followed.unread.get(source).cloned(),
                gone: latest.is_some() && !present.contains(now),
                latest: latest.map(|record| record.version),
                status: latest.map(|record| record.fact.status),
                latest_value: latest.map(|record| shown_value(&record.fact)),
                latest_recorded_at: latest.map(|record| record.recorded_at),
                moved,
                used,
            });
        }
        Ok((found, under(record, &followed)))
    }

    /// The versions that a person really decided on, oldest first, and who it was.
    fn decided(&self, reviewed: &Reviewed) -> Vec<(Version, Act, Option<String>)> {
        let Some(newest) = reviewed.versions.last() else { return Vec::new() };
        let said = that_stand(&reviewed.decisions, newest, |one| self.decided_by_person(one, reviewed));
        said.into_iter().map(|(one, act, version)| (version, act, self.room.trust.by(one))).collect()
    }

    /// One fact with all its versions. There is always at least one.
    pub(crate) async fn one(&self, key: &Key, bad: &mut Bad) -> Result<Reviewed, Refusal> {
        if Review::is_review_key(key) {
            return Err(Refusal::new(400, "this is a review: open the artifact it is about"));
        }
        let found = self.reviewed(std::slice::from_ref(key), bad).await?.pop();
        if let Some(problem) = bad.get(key) {
            let unread = Unreadable::new(key.clone(), problem.clone());
            return Err(StoreError::Unreadable(vec![unread]).into());
        }
        let found = found.filter(|reviewed| !reviewed.versions.is_empty());
        found.ok_or_else(|| Refusal::new(404, format!("there is no fact named `{key}`")))
    }
}

pub fn at_version(versions: &[Record], version: Version) -> Result<&Record, Refusal> {
    let found = versions.iter().find(|record| record.version == version);
    found.ok_or_else(|| {
        let latest = versions.last().map_or(0, |newest| newest.version.0);
        Refusal::new(404, format!("version {} does not exist: the latest is {latest}", version.0))
    })
}

/// Places looked up in several versions. Each version is read once.
#[derive(Default)]
struct Placed(HashMap<Version, Option<(Artifact, Vec<Block>)>>);

impl Placed {
    fn add(&mut self, version: Version, artifact: Artifact, blocks: Vec<Block>) {
        self.0.insert(version, Some((artifact, blocks)));
    }

    fn find(&mut self, record: &Record, at: &Place) -> Option<(SpotShown, String)> {
        let (artifact, blocks) = self.0.entry(record.version).or_insert_with(|| small(record)).as_ref()?;
        let found = find(&artifact.body, blocks, at)?;
        Some((spot_shown(blocks, &found.spot), found.text))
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
            asks: None,
        }),
    }
}

/// The first facts that cannot be read, with what to do about each.
fn cannot_read(bad: &Bad) -> Vec<CannotRead> {
    let first = bad.iter().take(FACTS);
    first.map(|(key, problem)| CannotRead { key: key.clone(), problem: cut(problem) }).collect()
}

/// The blocks of a body, unless they would be too large to show.
pub fn shown_blocks(body: &Body) -> Option<Vec<Block>> {
    (weight(body) <= 4 * TOO_LARGE).then(|| blocks(body))
}

/// Some words in Markdown as they are shown, unless they are too large.
pub fn words_shown(text: &str) -> Option<Vec<BlockShown>> {
    let all = shown_blocks(&Body::Markdown(text.to_owned()))?;
    Some(all.iter().enumerate().map(|(n, block)| block_shown(n, block)).collect())
}

/// An artifact that can be read and is not too large to show.
fn small(record: &Record) -> Option<(Artifact, Vec<Block>)> {
    let artifact = read(&record.fact).ok().filter(|_| size(&record.fact.value) <= TOO_LARGE)?;
    let blocks = shown_blocks(&artifact.body)?;
    Some((artifact, blocks))
}

/// What differs between two versions besides the text, which the page marks where it stands.
fn also(old: &Record, new: &Record) -> Vec<Differs> {
    let mut found = Vec::new();
    let name = |value: Value| value.as_str().map_or_else(|| value.to_string(), str::to_owned);
    let mut compare = |name: &str, was: String, now: String, differ: bool| {
        if differ {
            found.push(Differs { name: name.into(), was: cut(&was), now: cut(&now) });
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

    if !key_is_plain(new) || !key_is_plain(old) {
        compare("text", was.text.clone(), now.text.clone(), was.text != now.text);
    }
    compare("form", name(json!(kind(was))), name(json!(kind(now))), kind(was) != kind(now));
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

/// Whether both are a file, and the same but for its bytes.
fn only_bytes_differ(old: &Fact, new: &Fact) -> bool {
    let (Some(Ok(mut was)), Some(Ok(now))) = (Artifact::read(old), Artifact::read(new)) else { return false };
    let (Body::File(before), Body::File(after)) = (&mut was.body, &now.body) else { return false };
    if before.bytes == after.bytes {
        return false;
    }
    before.bytes = after.bytes.clone();
    let mut same = old.clone();
    same.value = new.value.clone();
    was == now && same == *new
}

/// Whether the page has found no change to show.
fn says_nothing(view: &ArtifactShown) -> bool {
    view.not_compared.is_none()
        && view.also.as_ref().is_none_or(Vec::is_empty)
        && view.source.as_ref().is_none_or(|source| source.lines.is_empty())
        && view.blocks.iter().flatten().all(|block| block.change.is_none())
}

/// What a fact says about itself besides its value. An approval covers it, so the page shows it.
fn terms(fact: &Fact) -> Terms {
    Terms {
        kind: fact.kind,
        status: fact.status,
        valid: fact.valid,
        public_at: fact.public_at,
        due: fact.due,
    }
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

fn kind(fact: &Fact) -> Form {
    match Artifact::read(fact) {
        None => Form::Fact,
        Some(Err(_)) => Form::Unreadable,
        Some(Ok(artifact)) => match artifact.body {
            Body::Markdown(_) => Form::Document,
            Body::Html(_) => Form::Page,
            Body::Table(_) => Form::Table,
            Body::Json(_) => Form::Data,
            Body::File(_) => Form::File,
            Body::Folder(_) => Form::Folder,
            Body::Canvas(_) => Form::Canvas,
        },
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
fn wrote(record: &Record) -> Wrote {
    let names = record.by.names().into_iter();
    names.filter_map(|(what, name)| Some((what.to_owned(), name?.to_owned()))).collect()
}

fn reason(reason: &Reason) -> String {
    let list = |keys: &[Key]| keys.iter().map(Key::as_str).collect::<Vec<_>>().join(", ");
    match reason {
        Reason::Stale(keys) if keys.is_empty() => "marked stale".to_owned(),
        Reason::Stale(keys) => format!("rests on facts that moved: {}", list(keys)),
        Reason::WeakSource(keys) => format!("rests on facts that are wrong or disputed: {}", list(keys)),
        Reason::Unsupported => "supported, but nothing is behind it".to_owned(),
        Reason::Due(date) => format!("due since {date}"),
        Reason::Proposed => "proposed by an agent".to_owned(),
        Reason::Disputed => "disputed".to_owned(),
    }
}

fn shown_value(fact: &Fact) -> String {
    title(fact).unwrap_or_else(|| short(&fact.value))
}

/// A value in words, cut if it is long.
pub fn short(value: &Value) -> String {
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

fn spot_shown(blocks: &[Block], spot: &Spot) -> SpotShown {
    match spot {
        Spot::Text { block, range } => {
            let [start, end] = Units::of(&blocks[*block].text).range(range);
            SpotShown::Words { block: *block, start, end }
        }
        Spot::Cell { block, row, column } => SpotShown::Cell { block: *block, row: *row, column: *column },
        Spot::Element => SpotShown::Element { element: true },
    }
}

fn text_shown(text: &str, marks: &[Mark]) -> TextShown {
    let units = Units::of(text);
    let marks = marks.iter().map(|Mark { range, style }| {
        let [start, end] = units.range(range);
        match style {
            Style::Strong => MarkShown::Look(start, end, "strong"),
            Style::Emphasis => MarkShown::Look(start, end, "em"),
            Style::Code => MarkShown::Look(start, end, "code"),
            Style::Struck => MarkShown::Look(start, end, "s"),
            Style::Link(address) => MarkShown::Link(start, end, "link", address.clone()),
        }
    });
    TextShown { text: text.into(), marks: marks.collect() }
}

/// `n` is the block's place in this version. A block that is gone has none.
pub fn block_shown(n: impl Into<Option<usize>>, block: &Block) -> BlockShown {
    let shape = match &block.shape {
        Shape::Heading(level) => ShapeShown::Heading { level: *level },
        Shape::Paragraph => ShapeShown::Paragraph,
        Shape::Item { depth, marker } => ShapeShown::Item { depth: *depth, marker: marker.clone() },
        Shape::Quote => ShapeShown::Quote,
        Shape::Code { problem } => ShapeShown::Code { problem: problem.clone() },
        Shape::Rule => ShapeShown::Rule,
        Shape::Table(Grid { heading, columns, rows }) => {
            ShapeShown::Table { heading: heading.clone(), columns: columns.clone(), rows: rows.clone() }
        }
        Shape::Chart(chart) => ShapeShown::Chart {
            line: chart.line,
            label: chart.label.clone(),
            value: chart.value.clone(),
            table: chart.table,
            points: chart.points.clone(),
        },
    };
    let text = text_shown(&block.text, &block.marks);
    BlockShown { n: n.into(), text, shape, change: None, table: None, chart: None, words: None }
}

/// The newer version, with each change marked and what is gone in its old place.
pub fn compared(old: &[Block], new: &[Block], lines: Vec<Line>) -> Vec<BlockShown> {
    let same = |line: &Line| match *line {
        Line::Same { old, new } | Line::Changed { old, new } => Some((old, new)),
        _ => None,
    };
    let now: HashMap<usize, usize> = lines.iter().filter_map(same).collect();
    let lines = lines.into_iter().map(|line| match line {
        Line::Gone(before) => BlockShown { change: Some(Change::Gone), ..block_shown(None, &old[before]) },
        Line::New(after) => BlockShown { change: Some(Change::New), ..block_shown(after, &new[after]) },
        Line::Same { old: before, new: after } | Line::Changed { old: before, new: after } => {
            let (before, block) = (&old[before], &new[after]);
            let mut view = block_shown(after, block);
            if let (Shape::Table(before), Shape::Table(grid)) = (&before.shape, &block.shape) {
                let cells = cells(before, grid);
                if !cells.is_same() {
                    view.change = Some(Change::Changed);
                    view.table = Some(TableChange {
                        cells: cells.changed,
                        new_rows: cells.new_rows,
                        gone_rows: cells.gone_rows,
                        new_columns: cells.new_columns,
                        gone_columns: cells.gone_columns,
                        reordered: cells.reordered,
                    });
                }
            } else if let (Shape::Chart(before), Shape::Chart(chart)) = (&before.shape, &block.shape) {
                // The table above marks the numbers. This is what only the chart shows.
                let other_table = now.get(&before.table) != Some(&chart.table);
                if before.line != chart.line || other_table {
                    let drawn = if before.line { "a line" } else { "bars" };
                    view.change = Some(Change::Changed);
                    view.chart = Some(ChartChange {
                        other_table,
                        drawn_before: (before.line != chart.line).then_some(drawn),
                    });
                }
            } else if matches!(line, Line::Changed { .. }) {
                let (ins, del) = words_soon(&before.text, &block.text);
                let text = text_shown(&before.text, &before.marks);
                view.change = Some(Change::Changed);
                view.words = Some(WordsChange {
                    ins: Units::of(&block.text).ranges(&ins),
                    was: TextBefore { text, del: Units::of(&before.text).ranges(&del) },
                });
            }
            view
        }
    });
    lines.collect()
}

/// The lines of a page's source that changed.
pub fn source_changes(old: &str, new: &str) -> SourceChanges {
    let code = |html: &str| -> Vec<Block> {
        let code =
            |line: &str| Block { shape: Shape::Code { problem: None }, text: line.into(), marks: Vec::new() };
        html.lines().map(code).collect()
    };
    let (old, new) = (code(old), code(new));
    let mut found = compared(&old, &new, lines(&old, &new));
    found.retain(|line| line.change.is_some());
    let total = found.len();
    found.truncate(FACTS);
    SourceChanges { lines: found, total }
}
