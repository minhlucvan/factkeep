//! Facts as files: which files a surface has, and every byte in them. The same versions always give the same bytes.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use factkeep_contract::{CommitId, Evidence, Key, Kind, Record, Status, Timestamp, Value};

use crate::plain::{cell, markdown, obeyed, visible_json};
use crate::sources::Sources;
use crate::{Reason, review};

/// How many names a line of Markdown lists. The other shapes hold them all.
const NAMES: usize = 4;

const HEAD: &str = "<!-- Made by Factkeep. Editing this file changes no fact: use `factkeep set`. -->\n";
const COLUMNS: &str =
    "key,value,unit,status,attention,version,source,rests_on,valid_from,valid_until,due,text\n";
const MADE_BY: &str = "Factkeep. Editing this file changes no fact: use `factkeep set`";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    /// A folder with one page for each part of the keys.
    Pages,
    Page,
    Csv,
    Json,
}

/// A place in the project where the facts of a scope stand as files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Surface {
    path: String,
    scope: Option<Key>,
    shape: Shape,
}

/// What a surface should hold now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rendered {
    /// The content of each file, by its path from the project folder.
    pub files: BTreeMap<String, String>,
    /// The newest commit that these files show, and its date.
    pub newest: Option<(CommitId, Timestamp)>,
}

impl Surface {
    /// Reads a path from the project folder. Its ending says the shape. Without a scope, it shows every fact.
    pub fn new(path: &str, scope: Option<Key>) -> Result<Self, String> {
        let clean = path.strip_prefix("./").unwrap_or(path);
        let folder = clean.strip_suffix('/');
        let clean = folder.unwrap_or(clean);
        let refused = |why: &str| Err(format!("`{path}` cannot hold facts: {why}"));
        for part in clean.split('/') {
            if part.is_empty() || part == ".." || part.contains(['\\', ':']) || part.chars().any(obeyed) {
                return refused("write a path inside the project, such as `out/prices.csv` or `out/facts`");
            }
            if part.starts_with('.') {
                return refused("names that begin with a dot are left to other programs");
            }
        }
        let name = clean.rsplit('/').next().unwrap_or(clean);
        let shape = match name.rsplit_once('.').filter(|_| folder.is_none()).map(|(_, ending)| ending) {
            None => Shape::Pages,
            Some("md") => Shape::Page,
            Some("csv") => Shape::Csv,
            Some("json") => Shape::Json,
            Some(_) => {
                return refused(
                    "end it with `.md`, `.csv` or `.json`, or with `/` for a folder of Markdown pages",
                );
            }
        };
        Ok(Self { path: clean.to_owned(), scope, shape })
    }

    /// Where it is, from the project folder.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Which facts it shows.
    pub fn scope(&self) -> Option<&Key> {
        self.scope.as_ref()
    }

    /// Whether it shows a fact. What Factkeep keeps for itself is only shown to who asks for it.
    fn shows(&self, key: &Key) -> bool {
        let ours = |key: &Key| key.as_str() == "sys" || key.as_str().starts_with("sys/");
        match &self.scope {
            Some(scope) => key.is_within(scope),
            None => !ours(key),
        }
    }

    /// Whether a file at this path would belong to it.
    pub fn owns(&self, file: &str) -> bool {
        file == self.path
            || (self.shape == Shape::Pages
                && file.ends_with(".md")
                && file.strip_prefix(&self.path).is_some_and(|rest| rest.starts_with('/')))
    }

    /// Whether both could write the same file, on any computer.
    pub fn meets(&self, other: &Self) -> bool {
        let [one, two] = [self, other].map(|surface| surface.path.to_lowercase() + "/");
        one.starts_with(&two) || two.starts_with(&one)
    }
}

/// One fact, ready for every shape.
struct Row<'a> {
    key: &'a Key,
    /// What the store holds, or why it cannot be read.
    held: Result<&'a Record, &'a str>,
    /// Why it needs attention. `Due` depends on the day, so no file says it.
    reasons: Vec<Reason>,
}

/// Makes the files of each surface, given the latest record of every fact in the store and the facts that cannot be
/// read. Days are `utc_offset` minutes ahead of UTC. No date is compared with the present.
pub fn render(
    surfaces: &[Surface],
    latest: &[Record],
    unreadable: &BTreeMap<Key, String>,
    utc_offset: i32,
) -> Vec<Rendered> {
    // Any moment will do, because no file says what depends on it.
    let moment = latest.first().map(|record| record.recorded_at);
    let findings = moment.map(|moment| review(latest, moment)).unwrap_or_default();
    let mut reasons: BTreeMap<Key, Vec<Reason>> =
        findings.into_iter().map(|found| (found.key, found.reasons)).collect();
    let mut rows: BTreeMap<&Key, Row<'_>> = BTreeMap::new();
    for record in latest {
        let reasons = reasons.remove(&record.key).unwrap_or_default();
        rows.insert(&record.key, Row { key: &record.key, held: Ok(record), reasons });
    }
    for (key, problem) in unreadable {
        rows.insert(key, Row { key, held: Err(problem), reasons: Vec::new() });
    }
    let sources = Sources::new(latest.iter().collect());
    let make = |surface: &Surface| {
        let shown = rows.values().filter(|row| surface.shows(row.key));
        let shown: Vec<&Row<'_>> = shown.collect();
        let newest = newest(&shown, latest, &sources);
        let path = surface.path.clone();
        let files = match surface.shape {
            Shape::Pages => pages(&path, &shown, utc_offset),
            Shape::Page => BTreeMap::from([(path, page(&shown, utc_offset))]),
            Shape::Csv => BTreeMap::from([(path, csv(&shown, utc_offset))]),
            Shape::Json => BTreeMap::from([(path, json(&shown))]),
        };
        Rendered { files, newest }
    };
    surfaces.iter().map(make).collect()
}

/// The newest commit that changed or moved one of the facts shown, or something they rest on.
fn newest(shown: &[&Row<'_>], latest: &[Record], sources: &Sources<'_>) -> Option<(CommitId, Timestamp)> {
    let mut open: Vec<&Record> = shown.iter().filter_map(|row| row.held.ok()).collect();
    let mut seen: BTreeSet<&Key> = open.iter().map(|record| &record.key).collect();
    let mut newest = None;
    while let Some(record) = open.pop() {
        let moved = record.addresses.last().map(|left| (left.commit, left.moved_at));
        newest = newest.max(Some((record.commit, record.recorded_at))).max(moved);
        let below =
            record.fact.rests_on.iter().filter_map(|link| sources.nearest(link)).map(|place| &latest[place]);
        open.extend(below.filter(|below| seen.insert(&below.key)));
    }
    newest
}

/// What speaks against a value, in words: first the word that counts, then why. Both are empty if nothing does.
fn attention(row: &Row<'_>, names: usize) -> (&'static str, String) {
    let record = match row.held {
        Ok(record) => record,
        Err(problem) => return ("unreadable", problem.to_owned()),
    };
    let sources = |wanted: fn(&Reason) -> Option<&Vec<Key>>| row.reasons.iter().find_map(wanted);
    let moved = sources(|reason| if let Reason::Stale(sources) = reason { Some(sources) } else { None });
    let weak = sources(|reason| if let Reason::WeakSource(sources) = reason { Some(sources) } else { None });
    let status = record.fact.status;
    let first = match status {
        Status::Wrong => "wrong",
        Status::Superseded => "superseded",
        Status::Disputed => "disputed",
        _ if moved.is_some() || weak.is_some() => "stale",
        Status::Proposed => "proposed",
        _ if row.reasons.contains(&Reason::Unsupported) => "no source",
        _ => "",
    };
    // A source that is wrong has most often moved as well. Once is enough.
    let moved = moved.into_iter().flatten().filter(|source| weak.is_none_or(|weak| !weak.contains(source)));
    let moved: Vec<String> = moved.map(Key::to_string).collect();
    let mut why = Vec::new();
    if !moved.is_empty() {
        why.push(format!("because of {}", list(moved.into_iter(), names)));
    }
    if let Some(weak) = weak {
        why.push(format!("because {} cannot be relied on", list(weak.iter().map(Key::to_string), names)));
    }
    if status == Status::Proposed && first != "proposed" {
        why.push("only proposed".to_owned());
    }
    (first, why.join("; "))
}

/// The first of these names, and how many more there are.
fn list(names: impl ExactSizeIterator<Item = String>, most: usize) -> String {
    let more = names.len().saturating_sub(most);
    let first = names.take(most).collect::<Vec<_>>().join(", ");
    if more == 0 { first } else { format!("{first} and {more} more") }
}

/// The day of a moment, where days are this many minutes ahead of UTC.
fn day(moment: Timestamp, utc_offset: i32) -> String {
    let there = Timestamp::from_millis(moment.as_millis() + i64::from(utc_offset) * 60_000);
    there.unwrap_or(moment).to_string().chars().take(10).collect()
}

/// A value as text: strings without quotes, the rest as JSON.
fn plain(value: &Value) -> String {
    value.as_str().map_or_else(|| value.to_string(), str::to_owned)
}

/// A value in a page. An empty text would look like a mistake of ours.
fn shown(value: &Value) -> String {
    let text = match amount(value) {
        Some((number, unit)) => format!("{number} {}", markdown(unit)),
        None => markdown(&plain(value)),
    };
    if text.is_empty() { "\"\"".into() } else { text }
}

/// The number and the unit of a value that holds these two and nothing else.
fn amount(value: &Value) -> Option<(String, &str)> {
    let parts = value.as_object().filter(|parts| parts.len() == 2)?;
    let number = parts.get("number").filter(|number| number.is_number())?;
    Some((number.to_string(), parts.get("unit")?.as_str()?))
}

/// A key stands on the page of the part above it, so no other page can have the same name.
fn pages(folder: &str, rows: &[&Row<'_>], utc_offset: i32) -> BTreeMap<String, String> {
    let mut pages: BTreeMap<String, Vec<&Row<'_>>> = BTreeMap::new();
    for row in rows {
        let name = row.key.as_str().rsplit_once('/').map_or(row.key.as_str(), |(above, _)| above);
        pages.entry(format!("{folder}/{name}.md")).or_default().push(row);
    }
    pages.into_iter().map(|(name, rows)| (name, page(&rows, utc_offset))).collect()
}

fn page(rows: &[&Row<'_>], utc_offset: i32) -> String {
    let mut out = format!("{HEAD}\n");
    for row in rows {
        // A word that Markdown acts on is rare in a key, so most keys stay bare.
        let _ = write!(out, "- {}:", markdown(row.key.as_str()));
        let (first, why) = attention(row, NAMES);
        let record = match row.held {
            Ok(record) => record,
            Err(problem) => {
                let _ = writeln!(out, " **{}:** {}", first.to_uppercase(), markdown(problem));
                continue;
            }
        };
        if !first.is_empty() {
            let gap = if why.is_empty() { "" } else { " " };
            let _ = write!(out, " **{}{gap}{}:**", first.to_uppercase(), markdown(&why));
        }
        let _ = writeln!(out, " {} ({})", shown(&record.fact.value), origin(record, utc_offset));
        for line in record.fact.text.lines().map(markdown).filter(|line| !line.is_empty()) {
            let _ = writeln!(out, "  > {line}");
        }
    }
    out
}

/// The version of a fact, where it comes from and its dates.
fn origin(record: &Record, utc_offset: i32) -> String {
    let fact = &record.fact;
    let mut parts = vec![format!("v{}", record.version.0)];
    if !fact.rests_on.is_empty() {
        parts
            .push(format!("from {}", list(fact.rests_on.iter().map(|source| source.key.to_string()), NAMES)));
    }
    if !fact.evidence.is_empty() {
        let sources = fact.evidence.iter().map(|evidence| markdown(&evidence.source));
        parts.push(format!("source {}", list(sources, NAMES)));
    }
    if let Some(valid) = fact.valid {
        let end =
            |name: &str, end: Option<Timestamp>| end.map(|end| format!(" {name} {}", day(end, utc_offset)));
        let ends = [end("from", valid.from), end("until", valid.until)];
        parts.push(format!("true{}", ends.into_iter().flatten().collect::<String>()));
    }
    if let Some(due) = fact.due {
        parts.push(format!("look again by {}", day(due, utc_offset)));
    }
    parts.join("; ")
}

fn csv(rows: &[&Row<'_>], utc_offset: i32) -> String {
    let mut out = COLUMNS.to_owned();
    for row in rows {
        let (first, why) = attention(row, usize::MAX);
        let gap = if why.is_empty() {
            ""
        } else if row.held.is_err() {
            ": "
        } else {
            " "
        };
        let attention = cell(&format!("{first}{gap}{why}"));
        let cells = match row.held {
            Err(_) => {
                [row.key.as_str(), "", "", "", &attention, "", "", "", "", "", "", ""].map(str::to_owned)
            }
            Ok(Record { key, version, fact, .. }) => {
                let date =
                    |date: Option<Timestamp>| date.map(|date| day(date, utc_offset)).unwrap_or_default();
                let sources = fact.evidence.iter().map(|evidence| evidence.source.as_str());
                let (value, unit) = match (&fact.value, amount(&fact.value)) {
                    (_, Some((number, unit))) => (number, cell(unit)),
                    // A number is no formula, also if it is below zero.
                    (value, _) if value.is_number() => (value.to_string(), String::new()),
                    (value, _) => (cell(&plain(value)), String::new()),
                };
                [
                    key.to_string(),
                    value,
                    unit,
                    status(fact.status).to_owned(),
                    attention,
                    version.0.to_string(),
                    cell(&sources.collect::<Vec<_>>().join(" ; ")),
                    cell(&list(fact.rests_on.iter().map(|source| source.key.to_string()), usize::MAX)),
                    date(fact.valid.and_then(|valid| valid.from)),
                    date(fact.valid.and_then(|valid| valid.until)),
                    date(fact.due),
                    cell(&fact.text),
                ]
            }
        };
        out += &cells.join(",");
        out.push('\n');
    }
    out
}

/// The facts as the MCP tool `get` gives them, each on its own line, so that a search for a key finds the rest too.
fn json(rows: &[&Row<'_>]) -> String {
    let rows: Vec<String> = rows.iter().map(|row| format!("\n{{{}}}", fields(row))).collect();
    let end = if rows.is_empty() { "" } else { "\n" };
    format!("{{\"made_by\":\"{MADE_BY}\",\"facts\":[{}{end}]}}\n", rows.join(","))
}

fn fields(row: &Row<'_>) -> String {
    let mut out = format!("\"key\":\"{}\"", row.key);
    let mut field = |name: &str, value: &Value| {
        let _ = write!(out, ",\"{name}\":{}", visible_json(&value.to_string()));
    };
    let record = match row.held {
        Ok(record) => record,
        Err(problem) => {
            field(
                "attention",
                &Value::Array(vec![object([("reason", "unreadable".into()), ("problem", problem.into())])]),
            );
            return out;
        }
    };
    let fact = &record.fact;
    field("version", &record.version.0.into());
    field("status", &status(fact.status).into());
    // Before the value, so that a line that is cut does not lose it.
    let attention: Vec<Value> = row.reasons.iter().filter_map(reason).collect();
    if !attention.is_empty() {
        field("attention", &Value::Array(attention));
    }
    field("kind", &kind(fact.kind).into());
    field("value", &fact.value);
    if !fact.text.is_empty() {
        field("text", &fact.text.as_str().into());
    }
    if !fact.evidence.is_empty() {
        let one = |evidence: &Evidence| {
            let quote = evidence.quote.as_deref().map(|quote| ("quote", quote.into()));
            object([("source", evidence.source.as_str().into())].into_iter().chain(quote))
        };
        field("evidence", &Value::Array(fact.evidence.iter().map(one).collect()));
    }
    if !fact.rests_on.is_empty() {
        let links = fact.rests_on.iter().map(|link| Value::from(format!("{}@{}", link.key, link.version.0)));
        field("rests_on", &Value::Array(links.collect()));
    }
    let date = |name, date: Option<Timestamp>| date.map(|date| (name, Value::from(date.to_string())));
    if let Some(valid) = fact.valid {
        field("valid", &object([date("from", valid.from), date("until", valid.until)].into_iter().flatten()));
    }
    for (name, date) in [date("public_at", fact.public_at), date("due", fact.due)].into_iter().flatten() {
        field(name, &date);
    }
    out
}

fn object<'a>(parts: impl IntoIterator<Item = (&'a str, Value)>) -> Value {
    Value::Object(parts.into_iter().map(|(name, value)| (name.to_owned(), value)).collect())
}

/// A reason that the status beside it does not say already, as `get` gives it.
fn reason(reason: &Reason) -> Option<Value> {
    let named = |name: &str, sources: &[Key]| {
        let sources = sources.iter().map(|source| source.as_str().into()).collect();
        object([("reason", name.into()), ("sources", Value::Array(sources))])
    };
    match reason {
        Reason::Stale(sources) => Some(named("stale", sources)),
        Reason::WeakSource(sources) => Some(named("weak_source", sources)),
        Reason::Unsupported => Some(object([("reason", "unsupported".into())])),
        Reason::Due(_) | Reason::Proposed | Reason::Disputed => None,
    }
}

fn status(status: Status) -> &'static str {
    match status {
        Status::Proposed => "proposed",
        Status::Supported => "supported",
        Status::Stale => "stale",
        Status::Disputed => "disputed",
        Status::Superseded => "superseded",
        Status::Wrong => "wrong",
    }
}

fn kind(kind: Kind) -> &'static str {
    match kind {
        Kind::Observed => "observed",
        Kind::Extracted => "extracted",
        Kind::Derived => "derived",
        Kind::Asserted => "asserted",
    }
}

#[cfg(test)]
mod tests {
    use factkeep_contract::Version;

    use super::*;
    use crate::testing::{key, record, time};

    fn surface(path: &str, scope: &str) -> Surface {
        Surface::new(path, (!scope.is_empty()).then(|| key(scope))).unwrap()
    }

    fn one(path: &str, scope: &str, latest: &[Record]) -> String {
        let made = render(&[surface(path, scope)], latest, &BTreeMap::new(), 0).remove(0);
        made.files.into_values().collect()
    }

    fn sourced(name: &str, value: impl Into<Value>, version: u64) -> Record {
        let mut sourced = record(name, version, &[]);
        sourced.fact.value = value.into();
        sourced.fact.evidence = vec![Evidence { source: "https://a.example/prices".into(), quote: None }];
        sourced
    }

    /// The only line with this key at its place.
    fn line<'a>(file: &'a str, name: &str) -> &'a str {
        let starts = [format!("- {name}:"), format!("{name},"), format!("{{\"key\":\"{name}\"")];
        let mut found = file.lines().filter(|line| starts.iter().any(|start| line.starts_with(start)));
        let line = found.next().unwrap_or_else(|| panic!("no {name} in:\n{file}"));
        assert!(found.next().is_none(), "{name} is there twice");
        line
    }

    #[test]
    fn a_path_says_its_shape() {
        for (path, shape) in [
            ("out", Shape::Pages),
            ("./out/v1.2/", Shape::Pages),
            ("facts.md", Shape::Page),
            ("a/b.csv", Shape::Csv),
            ("a/b.json", Shape::Json),
        ] {
            assert_eq!(surface(path, "").shape, shape, "{path}");
        }
        for bad in [
            "",
            ".",
            "/",
            "/etc/a.csv",
            "../a.csv",
            "a/../b.csv",
            "a//b.csv",
            ".git/a.csv",
            "a.xlsx",
            "a.CSV",
            "c:\\a.csv",
            "a\\b.csv",
            "a\n.csv",
        ] {
            assert!(Surface::new(bad, None).is_err(), "{bad:?} was accepted");
        }
        let said = Surface::new("a.xlsx", None).unwrap_err();
        assert!([".md", ".csv", ".json", "folder"].iter().all(|known| said.contains(known)), "{said}");
    }

    #[test]
    fn surfaces_that_share_a_file_meet() {
        let meet = |one: &str, two: &str| surface(one, "").meets(&surface(two, ""));
        assert!(meet("out", "out/a.csv") && meet("out/a.csv", "Out") && meet("a.csv", "A.csv"));
        assert!(!meet("out", "out2") && !meet("out/a.csv", "out/b.csv"));
        assert!(surface("out", "").owns("out/a/b.md"));
        for foreign in ["out/a.txt", "out2/a.md", "out.md", "README.md"] {
            assert!(!surface("out", "").owns(foreign), "{foreign}");
        }
    }

    /// Scenario: file-surface: One scope in three shapes
    #[test]
    fn each_shape_holds_the_scope_and_no_more() {
        let mut dated = sourced("price/hosting/eu", 25, 3);
        dated.fact.due = Some("2026-04-01T03:59:59.999Z".parse().unwrap());
        dated.fact.text = "Per month.\n\nWithout tax.".into();
        let mut cost = record("price/year", 1, &[("price/hosting/eu", 3)]);
        cost.fact.value = 300.into();
        let latest = [dated, cost, sourced("prices", 1, 1), sourced("team/size", "four", 1)];
        let surfaces = [
            surface("out", "price"),
            surface("p.md", "price"),
            surface("p.csv", "price"),
            surface("p.json", "price"),
        ];
        let made = render(&surfaces, &latest, &BTreeMap::new(), -240);
        let names: Vec<Vec<&String>> = made.iter().map(|made| made.files.keys().collect()).collect();
        assert_eq!(
            names,
            [vec!["out/price.md", "out/price/hosting.md"], vec!["p.md"], vec!["p.csv"], vec!["p.json"]]
        );
        assert_eq!(
            made[1].files["p.md"],
            format!(
                "{HEAD}\n- price/hosting/eu: 25 (v3; source `https://a.example/prices`; look again by 2026-03-31)\n  \
                 > Per month.\n  > Without tax.\n- price/year: 300 (v1; from price/hosting/eu)\n"
            )
        );
        assert_eq!(
            made[2].files["p.csv"],
            format!(
                "{COLUMNS}price/hosting/eu,25,,supported,,3,https://a.example/prices,,,,2026-03-31,Per month. Without \
                 tax.\nprice/year,300,,supported,,1,,price/hosting/eu,,,,\n"
            )
        );
        assert_eq!(
            made[3].files["p.json"],
            format!(
                "{{\"made_by\":\"{MADE_BY}\",\"facts\":[\n{{\"key\":\"price/hosting/eu\",\"version\":3,\"status\":\
                 \"supported\",\"kind\":\"derived\",\"value\":25,\"text\":\"Per month.\\n\\nWithout tax.\",\
                 \"evidence\":[{{\"source\":\"https://a.example/prices\"}}],\"due\":\"2026-04-01T03:59:59.999Z\"}},\n\
                 {{\"key\":\"price/year\",\"version\":1,\"status\":\"supported\",\"kind\":\"derived\",\"value\":300,\
                 \"rests_on\":[\"price/hosting/eu@3\"]}}\n]}}\n"
            )
        );
    }

    /// Scenario: file-surface: A source changes
    #[test]
    fn a_stale_fact_says_so_before_its_value() {
        let latest = [sourced("price", 25, 2), record("cost", 1, &[("price", 1)])];
        assert!(
            line(&one("a.md", "", &latest), "cost").starts_with("- cost: **STALE because of price:** 1 ")
        );
        assert!(
            line(&one("a.csv", "", &latest), "cost")
                .starts_with("cost,1,,supported,stale because of price,1,")
        );
        assert!(line(&one("a.json", "", &latest), "cost").contains(
            "\"attention\":[{\"reason\":\"stale\",\"sources\":[\"price\"]}],\"kind\":\"derived\",\"value\":1,"
        ));
    }

    /// Scenario: staleness: A source has another address
    #[test]
    fn a_moved_source_still_says_how_new_a_file_is() {
        let at = |mut record: Record, commit: u64| {
            (record.commit, record.recorded_at) = (CommitId(commit), time(commit as i64 * 10));
            record
        };
        let latest = [
            at(record("team/pace", 1, &[("spend", 2)]), 2),
            crate::testing::moved(1, at(record("costs/spend", 2, &[]), 5), &[("spend", 2, 7)]),
            at(crate::testing::after(record("spend", 3, &[]), 2, "spend", 2, 1), 9),
        ];
        let made = render(&[surface("a.md", "team")], &latest, &BTreeMap::new(), 0).remove(0);
        assert_eq!(
            made.newest,
            Some((CommitId(7), time(7))),
            "the move of its source, and not the other fact"
        );
    }

    /// Scenario: file-surface: A change far below
    #[test]
    fn a_change_is_seen_at_any_depth_and_in_another_scope() {
        let mut price = sourced("price", 25, 2);
        price.commit = CommitId(9);
        price.recorded_at = time(90);
        let latest = [price, record("cost/a", 1, &[("price", 1)]), record("plan/b", 1, &[("cost/a", 1)])];
        let made = render(&[surface("a.md", "plan")], &latest, &BTreeMap::new(), 0).remove(0);
        assert!(line(&made.files["a.md"], "plan/b").contains("**STALE because of cost/a:**"));
        assert_eq!(made.newest, Some((CommitId(9), time(90))));
    }

    /// Scenario: file-surface: Every reason not to trust a value
    #[test]
    fn each_reason_stands_in_the_line_of_its_key() {
        let marked = |name: &str, status| {
            let mut marked = sourced(name, 1, 1);
            marked.fact.status = status;
            marked
        };
        let mut both = record("both", 1, &[("disputed", 1), ("wrong", 1), ("gone", 4)]);
        both.fact.status = Status::Proposed;
        let latest = [
            marked("disputed", Status::Disputed),
            marked("proposed", Status::Proposed),
            marked("wrong", Status::Wrong),
            marked("old", Status::Superseded),
            marked("stale", Status::Stale),
            record("bare", 1, &[]),
            both,
        ];
        let unreadable = BTreeMap::from([(key("torn"), "torn.md:4: `due` is not a date".to_owned())]);
        let surfaces = [surface("a.md", ""), surface("a.csv", ""), surface("a.json", "")];
        let made = render(&surfaces, &latest, &unreadable, 0);
        let weak = "because disputed, wrong cannot be relied on";
        for (name, mark, words, json) in [
            ("disputed", "DISPUTED:", "disputed", "\"status\":\"disputed\""),
            ("proposed", "PROPOSED:", "proposed", "\"status\":\"proposed\""),
            ("wrong", "WRONG:", "wrong", "\"status\":\"wrong\""),
            ("old", "SUPERSEDED:", "superseded", "\"status\":\"superseded\""),
            ("stale", "STALE:", "stale", "{\"reason\":\"stale\",\"sources\":[]}"),
            ("bare", "NO SOURCE:", "no source", "{\"reason\":\"unsupported\"}"),
            (
                "both",
                &format!("STALE because of gone; {weak}; only proposed:"),
                &format!("stale because of gone; {weak}; only proposed"),
                "{\"reason\":\"weak_source\",\"sources\":[\"disputed\",\"wrong\"]}",
            ),
            (
                "torn",
                "UNREADABLE:",
                "unreadable: torn.md:4: `due` is not a date",
                "{\"problem\":\"torn.md:4: `due` is not a date\",\"reason\":\"unreadable\"}",
            ),
        ] {
            let page = line(&made[0].files["a.md"], name);
            assert!(page.starts_with(&format!("- {name}: **{mark}**")), "{page}");
            let table = line(&made[1].files["a.csv"], name);
            assert!(
                table.contains(&format!(",{words},")) || table.contains(&format!(",\"{words}\",")),
                "{table}"
            );
            assert!(
                line(&made[2].files["a.json"], name).contains(json),
                "{name}: {}",
                made[2].files["a.json"]
            );
        }
    }

    /// Scenario: file-surface: Time passes
    #[test]
    fn a_date_is_shown_and_never_judged() {
        let mut dated = sourced("a", 1, 1);
        dated.fact.due = Some(time(1));
        let page = one("a.md", "", &[dated]);
        assert!(
            line(&page, "a").starts_with("- a: 1 (") && page.contains("look again by 1970-01-01"),
            "{page}"
        );
    }

    /// Scenario: file-surface: Our own facts
    #[test]
    fn our_own_facts_are_left_out() {
        let latest = [sourced("sys/reviews/a", 1, 1), sourced("sys/b", 1, 1), sourced("system", 1, 1)];
        let unreadable = BTreeMap::from([(key("sys/torn"), "torn".to_owned())]);
        for path in ["a.md", "a.csv", "a.json"] {
            let shown = |scope: &str| {
                let scope = surface(path, scope);
                let file = render(&[scope], &latest, &unreadable, 0).remove(0).files.remove(path).unwrap();
                ["sys/reviews/a", "sys/b", "sys/torn", "system"].map(|name| file.contains(name))
            };
            assert_eq!(shown(""), [false, false, false, true]);
            assert_eq!(shown("sys"), [true, true, true, false]);
            assert_eq!(shown("sys/reviews"), [true, false, false, false]);
        }
    }

    /// Scenario: file-surface: A value looks like code
    #[test]
    fn no_text_passes_for_a_fact_or_hides_a_mark() {
        let nasty = [
            "\n- other: 5 (v9)",
            "<!--",
            "--> <!--",
            "```",
            "~~~\n",
            "</li><b>",
            "<script>",
            "\r- other: 1",
            "\u{2028}- other: 1",
            "**",
            "> x\n\n- other: 1",
            "[a]: b",
            "`",
            "``` `",
            "<details>",
            "$$",
            "%%",
            "***\n---",
        ];
        for text in nasty {
            let mut stale = record("cost", 1, &[("price", 1)]);
            stale.fact.value = text.into();
            stale.fact.text = format!("{text}\n{text}");
            stale.fact.evidence = vec![Evidence { source: text.into(), quote: Some(text.into()) }];
            // It comes first, so all that it leaves open would reach the others.
            let mut first = stale.clone();
            first.key = key("a");
            let latest = [first, sourced("price", 2, 2), stale];
            let unreadable = BTreeMap::from([(key("torn"), text.to_owned())]);
            let page = render(&[surface("a.md", "")], &latest, &unreadable, 0).remove(0).files.remove("a.md");
            let page = page.unwrap();
            let facts: Vec<&str> =
                page.lines().skip(1).filter(|line| !line.is_empty() && !line.starts_with("  > ")).collect();
            let starts = [
                "- a: **STALE because of price:** ",
                "- cost: **STALE because of price:** ",
                "- price: 2 (v2;",
                "- torn: **UNREADABLE:** ",
            ];
            assert_eq!(facts.len(), starts.len(), "{page}");
            assert!(facts.iter().zip(starts).all(|(line, start)| line.starts_with(start)), "{page}");
            // What is left outside of code holds nothing that opens or closes HTML or a block.
            for line in page.lines().skip(1) {
                let mut bare = String::new();
                let mut rest = line;
                while let Some(at) = rest.find('`') {
                    bare += &rest[..at];
                    let fence = rest[at..].len() - rest[at..].trim_start_matches('`').len();
                    let after = &rest[at + fence..];
                    let end = after
                        .match_indices(&"`".repeat(fence))
                        .map(|(end, _)| end)
                        .find(|end| !after[end + fence..].starts_with('`') && !after[..*end].ends_with('`'));
                    rest = &after[end.expect("code that is opened is closed on its line") + fence..];
                }
                bare += rest;
                assert!(
                    !bare.contains(['<', '~', '[']) && bare.matches("**").count().is_multiple_of(2),
                    "{line}"
                );
            }
        }
    }

    /// Scenario: file-surface: Time passes
    #[test]
    fn a_date_long_past_is_shown_and_not_judged() {
        let mut old = sourced("a", 1, 1);
        old.fact.due = Some("2000-01-01T12:00:00Z".parse().unwrap());
        old.recorded_at = "2026-01-01T12:00:00Z".parse().unwrap();
        let latest = [old];
        assert!(one("a.json", "", &latest).contains("\"due\":\"2000-01-01T12:00:00Z\""));
        assert!(!one("a.json", "", &latest).contains("attention"));
        assert!(line(&one("a.csv", "", &latest), "a").starts_with("a,1,,supported,,1,"));
        assert!(line(&one("a.md", "", &latest), "a").starts_with("- a: 1 (v1;"));
    }

    /// Scenario: file-surface: A value with a unit
    #[test]
    fn a_unit_has_its_own_column() {
        let object = |parts: &[(&str, Value)]| {
            Value::Object(parts.iter().map(|(name, value)| ((*name).to_owned(), value.clone())).collect())
        };
        let (number, unit) = (("number", Value::from(-20)), ("unit", Value::from("EUR, net")));
        let row = |value: Value| line(&one("a.csv", "", &[sourced("a", value, 1)]), "a").to_owned();
        let amount = object(&[number.clone(), unit.clone()]);
        assert!(row(amount.clone()).starts_with("a,-20,\"EUR, net\",supported,"));
        assert!(row(object(&[number.clone(), ("unit", "=1".into())])).starts_with("a,-20,'=1,"));
        for other in [
            object(std::slice::from_ref(&number)),
            object(&[number.clone(), ("unit", 5.into())]),
            object(&[("number", "20".into()), unit.clone()]),
            object(&[number, unit, ("more", 1.into())]),
            Value::Array(vec![1.into(), 2.into()]),
            Value::Null,
        ] {
            let cells = format!("a,{},,supported,", cell(&other.to_string()));
            assert!(row(other).starts_with(&cells), "{cells}");
        }
        assert!(line(&one("a.md", "", &[sourced("a", amount, 1)]), "a").starts_with("- a: -20 EUR, net (v1"));
    }

    #[test]
    fn the_columns_keep_their_places() {
        // Only ever add to the end of this line. Sheets that count columns depend on it.
        let fixed = "key,value,unit,status,attention,version,source,rests_on,valid_from,valid_until,due,text";
        assert!(COLUMNS.starts_with(fixed));
    }

    #[test]
    fn a_number_below_zero_stays_a_number() {
        assert!(line(&one("a.csv", "", &[sourced("a", -5, 1)]), "a").starts_with("a,-5,,"));
        assert!(line(&one("a.csv", "", &[sourced("a", "-5", 1)]), "a").starts_with("a,'-5,,"));
    }

    #[test]
    fn a_long_list_is_cut_only_in_a_page() {
        let names: Vec<String> = (0..9).map(|number| format!("s{number}")).collect();
        let sources: Vec<(&str, u64)> = names.iter().map(|name| (name.as_str(), 1)).collect();
        let latest = [record("all", 1, &sources)];
        let page = one("a.md", "all", &latest);
        assert!(
            page.contains("because of s0, s1, s2, s3 and 5 more:")
                && page.contains("from s0, s1, s2, s3 and 5 more")
        );
        assert!(
            one("a.csv", "all", &latest).contains("s8") && one("a.json", "all", &latest).contains("s8@1")
        );
        assert_eq!(latest[0].version, Version(1));
        assert_eq!(latest[0].fact.kind, Kind::Derived);
    }
}
