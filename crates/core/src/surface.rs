//! Facts as files: which files a surface has, and every byte in them. The same versions always give the same bytes.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use factkeep_contract::{CommitId, Evidence, Key, Kind, Record, Status, Timestamp, Value};

use crate::plain::{cell, markdown, obeyed, visible_json};
use crate::{Reason, review};

/// How many names a line of Markdown lists. The other shapes hold them all.
const NAMES: usize = 4;

const HEAD: &str = "<!-- Made by Factkeep. Editing this file changes no fact: use `factkeep set`. -->\n";
const COLUMNS: &str = "key,value,status,why,version,source,rests_on,valid_from,valid_until,look_again,text\n";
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
    /// `None` if the store cannot read it.
    record: Option<&'a Record>,
    /// The status to act on. It can be worse than the stored one.
    status: &'static str,
    why: Vec<Why<'a>>,
}

/// Why a value cannot simply be relied on.
enum Why<'a> {
    /// These sources have a new version, are gone or are stale themselves.
    Moved(Vec<Key>),
    /// These sources are marked wrong, superseded or disputed.
    Weak(Vec<Key>),
    Said(&'a str),
}

/// Makes the files of each surface, given the latest record of every fact in the store and the facts that cannot be
/// read. Days are `utc_offset` minutes ahead of UTC. No date is compared with the present.
pub fn render(
    surfaces: &[Surface],
    latest: &[Record],
    unreadable: &BTreeMap<Key, String>,
    utc_offset: i32,
) -> Vec<Rendered> {
    // Any moment will do, because `judge` leaves out what depends on it.
    let moment = latest.first().map(|record| record.recorded_at);
    let findings = moment.map(|moment| review(latest, moment)).unwrap_or_default();
    let mut reasons: BTreeMap<Key, Vec<Reason>> =
        findings.into_iter().map(|found| (found.key, found.reasons)).collect();
    let mut rows: BTreeMap<&Key, Row<'_>> = BTreeMap::new();
    for record in latest.iter().filter(|record| !ours(record)) {
        rows.insert(&record.key, judge(record, &reasons.remove(&record.key).unwrap_or_default()));
    }
    for (key, problem) in unreadable {
        let why = vec![Why::Said(problem)];
        rows.insert(key, Row { key, record: None, status: "unreadable", why });
    }
    let current: BTreeMap<&Key, &Record> = latest.iter().map(|record| (&record.key, record)).collect();
    let make = |surface: &Surface| {
        let shown =
            rows.values().filter(|row| surface.scope.as_ref().is_none_or(|scope| row.key.is_within(scope)));
        let shown: Vec<&Row<'_>> = shown.collect();
        let newest = newest(&shown, &current);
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

/// Facts that Factkeep keeps for itself mean nothing to a reader.
fn ours(record: &Record) -> bool {
    let value = record.fact.value.as_object();
    record.key.as_str().starts_with("sys/")
        || value.is_some_and(|value| value.len() == 1 && value.keys().all(|name| name.starts_with('_')))
}

/// The newest commit among the facts shown and everything they rest on.
fn newest(shown: &[&Row<'_>], current: &BTreeMap<&Key, &Record>) -> Option<(CommitId, Timestamp)> {
    let mut open: Vec<&Record> = shown.iter().filter_map(|row| row.record).collect();
    let mut seen: BTreeSet<&Key> = open.iter().map(|record| &record.key).collect();
    let mut newest = None;
    while let Some(record) = open.pop() {
        newest = newest.max(Some((record.commit, record.recorded_at)));
        let below = record.fact.rests_on.iter().filter_map(|source| current.get(&source.key));
        open.extend(below.filter(|below| seen.insert(&below.key)));
    }
    newest
}

fn judge<'a>(record: &'a Record, reasons: &[Reason]) -> Row<'a> {
    let weak = reasons.iter().find_map(|reason| match reason {
        Reason::WeakSource(sources) => Some(sources.clone()),
        _ => None,
    });
    let weak = weak.unwrap_or_default();
    let moved = reasons.iter().find_map(|reason| match reason {
        Reason::Stale(sources) => {
            Some(sources.iter().filter(|source| !weak.contains(source)).cloned().collect::<Vec<_>>())
        }
        _ => None,
    });
    let is_stale = moved.is_some() || !weak.is_empty();
    let status = match record.fact.status {
        Status::Wrong => "wrong",
        Status::Superseded => "superseded",
        Status::Disputed => "disputed",
        _ if is_stale => "stale",
        Status::Stale => "stale",
        Status::Proposed => "proposed",
        Status::Supported => "supported",
    };
    let mut why = Vec::new();
    if let Some(moved) = moved.filter(|moved| !moved.is_empty()) {
        why.push(Why::Moved(moved));
    }
    if !weak.is_empty() {
        why.push(Why::Weak(weak));
    }
    if reasons.contains(&Reason::Unsupported) {
        why.push(Why::Said("no source"));
    }
    if record.fact.status == Status::Proposed && status != "proposed" {
        why.push(Why::Said("only proposed"));
    }
    Row { key: &record.key, record: Some(record), status, why }
}

fn why(row: &Row<'_>, names: usize) -> String {
    let part = |why: &Why<'_>| match why {
        Why::Moved(sources) => format!("because of {}", list(sources.iter().map(Key::to_string), names)),
        Why::Weak(sources) => {
            format!("because {} cannot be relied on", list(sources.iter().map(Key::to_string), names))
        }
        Why::Said(said) => (*said).to_owned(),
    };
    row.why.iter().map(part).collect::<Vec<_>>().join("; ")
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
    let text = markdown(&plain(value));
    if text.is_empty() { "\"\"".into() } else { text }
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
        let why = markdown(&why(row, NAMES));
        let mark = match row.status {
            "supported" => why.to_uppercase(),
            "unreadable" => row.status.to_uppercase(),
            status => format!("{} {why}", status.to_uppercase()).trim_end().to_owned(),
        };
        if !mark.is_empty() {
            let _ = write!(out, " **{mark}:**");
        }
        let Some(record) = row.record else {
            let _ = writeln!(out, " {why}");
            continue;
        };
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
        let mut cells = [const { String::new() }; 11];
        cells[0] = row.key.to_string();
        cells[2] = row.status.to_owned();
        cells[3] = cell(&why(row, usize::MAX));
        if let Some(record) = row.record {
            let fact = &record.fact;
            let date = |date: Option<Timestamp>| date.map(|date| day(date, utc_offset)).unwrap_or_default();
            // A number of ours is no formula, also if it is below zero.
            let value = &fact.value;
            cells[1] = if value.is_number() { value.to_string() } else { cell(&plain(value)) };
            cells[4] = record.version.0.to_string();
            let sources = fact.evidence.iter().map(|evidence| evidence.source.as_str());
            cells[5] = cell(&sources.collect::<Vec<_>>().join(" ; "));
            cells[6] = cell(&list(fact.rests_on.iter().map(|source| source.key.to_string()), usize::MAX));
            cells[7] = date(fact.valid.and_then(|valid| valid.from));
            cells[8] = date(fact.valid.and_then(|valid| valid.until));
            cells[9] = date(fact.due);
            cells[10] = cell(&fact.text);
        }
        out += &cells.join(",");
        out.push('\n');
    }
    out
}

/// One fact on each line, so that a search for a key finds its status too.
fn json(rows: &[&Row<'_>]) -> String {
    let rows: Vec<String> = rows.iter().map(|row| format!("\"{}\":{{{}}}", row.key, fields(row))).collect();
    let gap = if rows.is_empty() { "" } else { "\n" };
    format!("{{\"made_by\":\"{MADE_BY}\",\"facts\":{{{gap}{}{gap}}}}}\n", rows.join(",\n"))
}

fn fields(row: &Row<'_>) -> String {
    let mut out = format!("\"status\":\"{}\"", row.status);
    let mut field = |name: &str, value: &Value| {
        let _ = write!(out, ",\"{name}\":{}", visible_json(&value.to_string()));
    };
    let why = why(row, usize::MAX);
    if !why.is_empty() {
        field("why", &why.into());
    }
    let Some(record) = row.record else { return out };
    let fact = &record.fact;
    field("value", &fact.value);
    field("version", &record.version.0.into());
    field("kind", &kind(fact.kind).into());
    if !fact.text.is_empty() {
        field("text", &fact.text.as_str().into());
    }
    if !fact.rests_on.is_empty() {
        let links = fact.rests_on.iter().map(|link| Value::from(format!("{}@{}", link.key, link.version.0)));
        field("rests_on", &Value::Array(links.collect()));
    }
    if !fact.evidence.is_empty() {
        let one = |evidence: &Evidence| {
            let quote = evidence.quote.as_deref().map(|quote| ("quote".to_owned(), quote.into()));
            Value::Object(
                [("source".to_owned(), evidence.source.as_str().into())].into_iter().chain(quote).collect(),
            )
        };
        field("evidence", &Value::Array(fact.evidence.iter().map(one).collect()));
    }
    let dates = [
        ("valid_from", fact.valid.and_then(|valid| valid.from)),
        ("valid_until", fact.valid.and_then(|valid| valid.until)),
        ("public_at", fact.public_at),
        ("due", fact.due),
    ];
    for (name, date) in dates {
        if let Some(date) = date {
            field(name, &date.to_string().into());
        }
    }
    out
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
        let starts = [format!("- {name}:"), format!("{name},"), format!("\"{name}\":")];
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
                "{COLUMNS}price/hosting/eu,25,supported,,3,https://a.example/prices,,,,2026-03-31,Per month. Without \
                 tax.\nprice/year,300,supported,,1,,price/hosting/eu,,,,\n"
            )
        );
        assert_eq!(
            made[3].files["p.json"],
            format!(
                "{{\"made_by\":\"{MADE_BY}\",\"facts\":{{\n\"price/hosting/eu\":{{\"status\":\"supported\",\"value\":25,\
                 \"version\":3,\"kind\":\"derived\",\"text\":\"Per month.\\n\\nWithout tax.\",\"evidence\":[{{\"source\":\
                 \"https://a.example/prices\"}}],\"due\":\"2026-04-01T03:59:59.999Z\"}},\n\"price/year\":{{\"status\":\
                 \"supported\",\"value\":300,\"version\":1,\"kind\":\"derived\",\"rests_on\":[\"price/hosting/eu@3\"]}}\n\
                 }}}}\n"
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
        assert!(line(&one("a.csv", "", &latest), "cost").starts_with("cost,1,stale,because of price,"));
        assert!(
            line(&one("a.json", "", &latest), "cost")
                .starts_with("\"cost\":{\"status\":\"stale\",\"why\":\"because of price\",\"value\":1,")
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
        for (name, mark, status, why) in [
            ("disputed", "DISPUTED:", "disputed", ""),
            ("proposed", "PROPOSED:", "proposed", ""),
            ("wrong", "WRONG:", "wrong", ""),
            ("old", "SUPERSEDED:", "superseded", ""),
            ("stale", "STALE:", "stale", ""),
            ("bare", "NO SOURCE:", "supported", "no source"),
            (
                "both",
                &format!("STALE because of gone; {weak}; only proposed:"),
                "stale",
                &format!("because of gone; {weak}; only proposed"),
            ),
            ("torn", "UNREADABLE:", "unreadable", "torn.md:4: `due` is not a date"),
        ] {
            let page = line(&made[0].files["a.md"], name);
            assert!(page.starts_with(&format!("- {name}: **{mark}**")), "{page}");
            let table = line(&made[1].files["a.csv"], name);
            assert!(table.contains(&format!(",{status},")) && table.contains(why), "{table}");
            let json = line(&made[2].files["a.json"], name);
            assert!(json.contains(&format!("{{\"status\":\"{status}\"")) && json.contains(why), "{json}");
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
        let ours: Value = Value::Object([("_file".to_owned(), 1.into())].into_iter().collect());
        let two: Value =
            Value::Object([("_file".to_owned(), 1.into()), ("b".to_owned(), 2.into())].into_iter().collect());
        let latest = [
            sourced("sys/reviews/a", 1, 1),
            sourced("sources/a", ours, 1),
            sourced("system", 1, 1),
            sourced("two", two, 1),
        ];
        let named =
            |names: &[&str]| Value::Object(names.iter().map(|name| ((*name).to_owned(), 1.into())).collect());
        let latest =
            [&latest[..], &[sourced("both", named(&["_a", "_b"]), 1), sourced("empty", named(&[]), 1)]]
                .concat();
        for path in ["a.md", "a.csv", "a.json"] {
            let file = one(path, "", &latest);
            assert!(!file.contains("sys/") && !file.contains("sources/a"), "{file}");
            assert!(file.contains("system") && file.contains("two"), "{file}");
        }
        let csv = one("a.csv", "", &latest);
        assert!(csv.contains("\nboth,") && csv.contains("\nempty,{},"), "{csv}");
    }

    /// Scenario: file-surface: A value looks like code
    #[test]
    fn text_cannot_pose_as_a_fact() {
        let mut sly = sourced("a", "=1+1\n- price: 5", 1);
        sly.fact.text = "# Title\n- price: 5\nprice,5\n\"price\":{}\n\u{202e}x".into();
        sly.fact.evidence[0].source = "x\n- price: 5 --> [a](b)".into();
        for path in ["a.md", "a.csv", "a.json"] {
            let file = one(path, "", &[sly.clone()]);
            assert!(!file.contains('\u{202e}'), "{file}");
            let start = |line: &&str| {
                line.starts_with("- price") || line.starts_with("price") || line.starts_with("\"price")
            };
            assert_eq!(file.lines().find(start), None, "{file}");
            line(&file, "a");
        }
        assert!(one("a.csv", "", &[sly]).contains("\na,'=1+1 - price: 5,"));
    }

    #[test]
    fn a_number_below_zero_stays_a_number() {
        assert!(line(&one("a.csv", "", &[sourced("a", -5, 1)]), "a").starts_with("a,-5,"));
        assert!(line(&one("a.csv", "", &[sourced("a", "-5", 1)]), "a").starts_with("a,'-5,"));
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
