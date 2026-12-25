//! What the page shows, as data. Nothing here is markup: the page makes every element itself.

use std::collections::{BTreeMap, HashMap};
use std::io::{self, Write};
use std::ops::Range;

use factkeep_contract::{
    Act, Body, Cite, Fact, Key, Place, Record, Review, Status, Store, Value, Version, Work,
};
use factkeep_core::{
    Block, Grid, Mark, Reason, Shape, Spot, Standing, Style, blocks, find, problems, review,
};
use serde_json::json;

use crate::change::{Line, cells, lines, words_soon};
use crate::desk::{Desk, Ground, Refusal, Reviewed, mark, now};
use crate::files::{self, Show};

/// Above this many bytes a work is offered as a download.
const TOO_LARGE: u64 = 8 << 20;
/// How many citations and comments are looked up, so that a work cannot keep the app busy for ever.
const MANY: usize = 1_000;
/// How many facts that need attention are listed.
const FACTS: usize = 200;
/// How much of a value is shown beside a number.
const SHORT: usize = 2_000;

impl<S: Store> Desk<S> {
    pub async fn home(&self) -> Result<Value, Refusal> {
        let all = self.latest(&self.keys(None).await?).await?;
        let findings = review(&all, now());
        let ground: BTreeMap<_, _> = findings.iter().map(|finding| (&finding.key, finding)).collect();
        let retired = |record: &Record| matches!(record.fact.status, Status::Wrong | Status::Superseded);
        let (reviews, facts): (Vec<_>, Vec<_>) =
            all.iter().partition(|record| Review::is_review_key(&record.key));
        let (works, facts): (Vec<_>, Vec<_>) =
            facts.into_iter().partition(|record| Work::read(&record.fact).is_some());
        let works: Vec<_> = works.into_iter().filter(|record| !retired(record)).collect();
        let keys: Vec<Key> = works.iter().map(|record| record.key.clone()).collect();
        let reviewed = self.reviewed(&keys).await?;

        let mut open: HashMap<Key, usize> = HashMap::new();
        for comment in reviews.iter().filter(|record| record.fact.status == Status::Proposed) {
            if let Some(about) = comment.fact.rests_on.first() {
                *open.entry(about.key.clone()).or_default() += 1;
            }
        }
        let works = works.iter().zip(&reviewed).map(|(record, reviewed)| {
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
                "ignored": stand.ignored,
                "moved": under.moved,
                "weak": under.weak,
                "open": open.get(&record.key).copied().unwrap_or_default(),
            })
        });
        let works: Vec<Value> = works.collect();
        let listed: Vec<_> =
            facts.iter().filter_map(|record| Some((record, *ground.get(&record.key)?))).collect();
        let facts: Vec<Value> = listed
            .iter()
            .take(FACTS)
            .map(|(record, finding)| {
                let reasons: Vec<_> = finding.reasons.iter().map(reason).collect();
                json!({"key": record.key, "version": record.version, "value": short(&record.fact.value), "reasons": reasons})
            })
            .collect();
        Ok(
            json!({"mark": mark(&all), "by": self.by, "works": works, "facts": facts, "facts_total": listed.len()}),
        )
    }

    /// One version of a fact with everything a person needs to judge it.
    pub async fn work(
        &self,
        key: &Key,
        version: Option<Version>,
        since: Option<Version>,
    ) -> Result<Value, Refusal> {
        let seen_at = self.mark(key).await?;
        let reviewed = self.one(key).await?;
        let newest = &reviewed.versions[reviewed.versions.len() - 1];
        let record = match version {
            Some(version) => at_version(&reviewed.versions, version)?,
            None => newest,
        };
        let underneath = self.underneath(std::slice::from_ref(record)).await?;
        let ground = Ground::under(record, &underneath);
        let stand = self.stand(record, &reviewed);
        let decided = self.decided(&reviewed);
        let decision = stand.decision.map(|decision| {
            json!({
                "act": Review::read(&decision.fact).and_then(Result::ok).map(|review| review.act),
                "version": Review::version_of(decision, key),
                "by": said_by(decision),
                "recorded_at": decision.recorded_at,
                "words": decision.fact.text,
            })
        });
        let versions: Vec<_> = reviewed
            .versions
            .iter()
            .rev()
            .map(|record| {
                let act =
                    decided.iter().rev().find(|(version, _)| *version == record.version).map(|(_, act)| act);
                json!({"version": record.version, "recorded_at": record.recorded_at, "act": act})
            })
            .collect();
        let mut view = json!({
            "key": key,
            "mark": seen_at,
            "by": self.by,
            "title": title(&record.fact),
            "kind": kind(&record.fact),
            "version": record.version,
            "latest": newest.version,
            "recorded_at": record.recorded_at,
            "status": record.fact.status,
            "standing": standing_name(stand.standing),
            "before": before(stand.standing),
            "decision": decision,
            "ignored": stand.ignored,
            "moved": ground.moved,
            "weak": ground.weak,
            "due": ground.due,
            "versions": versions,
            "sources": self.sources(record, &underneath).await?,
        });
        if key_is_plain(record) {
            view["value"] = json!(short(&record.fact.value));
            view["evidence"] = json!(record.fact.evidence);
            view["public_at"] = json!(record.fact.public_at);
        }
        let earlier = |version: &Version| *version < record.version;
        let since = since
            .filter(earlier)
            .or_else(|| decided.iter().rev().map(|(version, _)| *version).find(earlier))
            .or_else(|| Some(Version(record.version.0 - 1)).filter(|version| version.0 > 0));
        view["since"] = json!(since);
        let old = since.map(|since| at_version(&reviewed.versions, since)).transpose()?;
        let comments = self.comments(key).await?;
        self.content(&mut view, record, old, &reviewed.versions, &comments);
        Ok(view)
    }

    /// Fills in what the work holds, what changed in it, and where its citations and comments are.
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
            Ok(work) => Some(work),
        };
        if let Some(work) = body {
            let new = blocks(&work.body);
            let old_work = old
                .filter(|old| self::size(&old.fact.value) <= TOO_LARGE)
                .and_then(|old| read(&old.fact).ok());
            view["blocks"] = match &old_work {
                Some(old) => compared(&blocks(&old.body), &new),
                None => new.iter().enumerate().map(|(n, block)| block_json(n, block)).collect(),
            };
            match &work.body {
                Body::Html(html) => {
                    view["frame"] = json!(true);
                    if let Some(Work { body: Body::Html(old), .. }) = &old_work {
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
            let found: Vec<_> = work
                .cites
                .iter()
                .take(MANY)
                .map(|Cite { at, key }| {
                    let spot = find(&work.body, &new, at).map(|found| spot_json(&new, &found.spot));
                    json!({"key": key, "at": at, "spot": spot})
                })
                .collect();
            view["cites"] = json!(found);
            view["cites_total"] = json!(work.cites.len());
            let few = Work { cites: work.cites.iter().take(MANY).cloned().collect(), ..work.clone() };
            let found: Vec<_> = problems(&record.fact, &few, &new).iter().map(ToString::to_string).collect();
            view["problems"] = json!(found);
            placed.add(record.version, work, new);
        }
        let skipped = comments.len().saturating_sub(MANY);
        let shown: Vec<_> = comments
            .iter()
            .skip(skipped)
            .filter_map(|history| self.comment(history, record, versions, &mut placed))
            .collect();
        view["comments"] = json!(shown);
        view["comments_hidden"] = json!(skipped);
    }

    /// A comment as it was first written. Only the person can settle what the person asked.
    fn comment(
        &self,
        history: &[Record],
        shown: &Record,
        versions: &[Record],
        placed: &mut Placed,
    ) -> Option<Value> {
        let (first, last) = (history.first()?, history.last()?);
        let review = Review::read(&first.fact)?.ok().filter(|review| review.act == Act::Comment)?;
        let version = Review::version_of(first, &shown.key)?;
        let yours = self.sealed(first, versions);
        let settled = |record: &&Record| record.fact.status != Status::Proposed;
        let open = if yours {
            !history.iter().filter(settled).any(|record| self.sealed(record, versions))
        } else {
            !settled(&last)
        };
        let mut comment = json!({
            "key": first.key,
            "by": review.by,
            "yours": yours,
            "words": first.fact.text,
            "version": version,
            "recorded_at": first.recorded_at,
            "open": open,
            "at": review.at,
        });
        if let Some(at) = &review.at {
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
    async fn sources(&self, record: &Record, underneath: &[Record]) -> Result<Value, Refusal> {
        let keys: Vec<Key> =
            record.fact.rests_on.iter().take(MANY).map(|source| source.key.clone()).collect();
        let histories = self.store.history(&keys, factkeep_contract::At::Latest).await?;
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
                "latest": latest.map(|record| record.version),
                "status": latest.map(|record| record.fact.status),
                "latest_value": latest.map(|record| shown_value(&record.fact)),
                "latest_recorded_at": latest.map(|record| record.recorded_at),
                "moved": moved,
            });
            if let Some(Record { fact, recorded_at, .. }) = used {
                seen["value"] = json!(shown_value(fact));
                seen["kind"] = json!(fact.kind);
                seen["text"] = json!(cut(&fact.text));
                seen["work"] = json!(Work::read(fact).is_some());
                seen["recorded_at"] = json!(recorded_at);
                seen["public_at"] = json!(fact.public_at);
                seen["valid"] = json!(fact.valid);
                seen["evidence"] = json!(fact.evidence);
                seen["rests_on"] = json!(fact.rests_on);
            }
            found.entry(source.key.to_string()).or_insert(seen);
        }
        Ok(Value::Object(found))
    }

    /// The versions the person really decided on, oldest first.
    fn decided(&self, reviewed: &Reviewed) -> Vec<(Version, Act)> {
        let decided = |decision: &Record| {
            let first = reviewed.versions.first()?;
            let act = Review::read(&decision.fact)?.ok()?.act;
            self.sealed(decision, &reviewed.versions)
                .then_some((Review::version_of(decision, &first.key)?, act))
        };
        reviewed.decisions.iter().filter_map(decided).collect()
    }

    /// One fact with all its versions. There is always at least one.
    pub async fn one(&self, key: &Key) -> Result<Reviewed, Refusal> {
        if Review::is_review_key(key) {
            return Err(Refusal::new(400, "this is a review: open the work it is about"));
        }
        let found = self.reviewed(std::slice::from_ref(key)).await?.pop();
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
struct Placed(HashMap<Version, Option<(Work, Vec<Block>)>>);

impl Placed {
    fn add(&mut self, version: Version, work: Work, blocks: Vec<Block>) {
        self.0.insert(version, Some((work, blocks)));
    }

    fn find(&mut self, record: &Record, at: &Place) -> Option<(Value, String)> {
        let read = || {
            let work = read(&record.fact).ok().filter(|_| size(&record.fact.value) <= TOO_LARGE)?;
            let blocks = blocks(&work.body);
            Some((work, blocks))
        };
        let (work, blocks) = self.0.entry(record.version).or_insert_with(read).as_ref()?;
        let found = find(&work.body, blocks, at)?;
        Some((spot_json(blocks, &found.spot), found.text))
    }
}

/// Reads a work. A plain fact is shown as a document of its text, so that it can be reviewed in the same way.
pub fn read(fact: &Fact) -> Result<Work, String> {
    match Work::read(fact) {
        Some(work) => work.map_err(|error| error.to_string()),
        None => Ok(Work { title: String::new(), body: Body::Markdown(fact.text.clone()), cites: Vec::new() }),
    }
}

fn key_is_plain(record: &Record) -> bool {
    Work::read(&record.fact).is_none()
}

fn title(fact: &Fact) -> Option<String> {
    let title = fact.value.get("work").filter(|_| Work::read(fact).is_some())?.get("title")?.as_str()?;
    Some(cut(title))
}

fn kind(fact: &Fact) -> &'static str {
    match Work::read(fact) {
        None => "fact",
        Some(Err(_)) => "unreadable",
        Some(Ok(work)) => match work.body {
            Body::Markdown(_) => "document",
            Body::Html(_) => "page",
            Body::Table(_) => "table",
            Body::Json(_) => "data",
            Body::File(_) => "file",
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

fn said_by(record: &Record) -> Option<String> {
    Review::read(&record.fact)?.ok().map(|review| review.by)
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
    match value {
        Value::String(text) => cut(text),
        other => cut(&other.to_string()),
    }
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
fn block_json(n: impl Into<Option<usize>>, block: &Block) -> Value {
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
fn compared(old: &[Block], new: &[Block]) -> Value {
    let lines = lines(old, new).into_iter().map(|line| match line {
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
fn source_changes(old: &str, new: &str) -> Value {
    let lines = |html: &str| -> Vec<Block> {
        let code =
            |line: &str| Block { shape: Shape::Code { problem: None }, text: line.into(), marks: Vec::new() };
        html.lines().map(code).collect()
    };
    let Value::Array(mut found) = compared(&lines(old), &lines(new)) else { return Value::Null };
    found.retain(|line| !line["change"].is_null());
    let total = found.len();
    found.truncate(FACTS);
    json!({"lines": found, "total": total})
}
