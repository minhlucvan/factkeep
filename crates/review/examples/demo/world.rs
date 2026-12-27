//! Invented facts and artifacts about a summer campaign.

use std::collections::BTreeMap;
use std::path::Path;

use factkeep_contract::{
    Act, Artifact, At, Author, Body, Bytes, Cite, Dependency, Evidence, Expected, Fact, File, FileRef, Key,
    Kind, Place, Review, Status, Store, Table, Version, Write,
};
use pollster::block_on;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

pub const REPORT: &str = "reports/summer-spend";

pub fn key(text: &str) -> Key {
    Key::parse(text).unwrap_or_else(|error| panic!("{error}"))
}

/// What the invented agents say about themselves.
pub fn by() -> Author {
    let agent = Some("report-writer".to_owned());
    Author { agent, model: Some("example-model".into()), person: Some("Mai".into()), session: None }
}

/// Writes a fact on top of what is there, and returns its version.
pub fn put(store: &impl Store, name: &str, fact: Fact) -> Version {
    let key = key(name);
    let seen =
        block_on(store.get_many(std::slice::from_ref(&key), At::Latest)).unwrap_or_else(|e| panic!("{e}"));
    let version = seen[0].as_ref().map(|record| record.version);
    let expected = vec![Expected { key: key.clone(), version }];
    let done =
        block_on(store.commit(vec![Write::new(key, fact)], expected, by())).unwrap_or_else(|e| panic!("{e}"));
    done.versions[0]
}

pub fn quoted(value: impl Into<Value>, source: &str, quote: &str, public: &str) -> Fact {
    let mut fact = Fact::new(value, Kind::Extracted, Status::Supported);
    fact.evidence = vec![Evidence { source: source.into(), quote: Some(quote.into()) }];
    fact.public_at = public.parse().ok();
    fact
}

pub fn artifact(title: &str, body: Body, cites: Vec<Cite>, rests_on: &[(&str, u64)]) -> Fact {
    let value = Artifact { title: title.into(), body, cites, from_file: None, trashed: false }.to_value();
    let mut fact = Fact::new(value, Kind::Derived, Status::Proposed);
    fact.rests_on = under(rests_on);
    fact
}

fn under(rests_on: &[(&str, u64)]) -> Vec<Dependency> {
    rests_on.iter().map(|&(name, version)| Dependency { key: key(name), version: Version(version) }).collect()
}

pub fn cell(row: &str, column: &str, source: &str) -> Cite {
    let at = Place::Cell { row: row.into(), column: column.into(), heading: Some("Spend by channel".into()) };
    Cite { at, key: key(source) }
}

fn words(quote: &str, before: &str, source: &str) -> Cite {
    let at = Place::Passage { quote: quote.into(), before: before.into(), after: String::new() };
    Cite { at, key: key(source) }
}

const SUMMER: &str = "\
The summer campaign ran from 1 to 31 July in five channels. We spent **82,200** in all, against a plan of 80,000. \
Search took 41,200, about half of everything.

## Spend by channel

| Channel | Spend | Orders | Cost per order |
| --- | ---: | ---: | ---: |
| Search | 41,200 | 1,648 | 25.00 |
| Video | 18,300 | 412 | 44.42 |
| Social | 12,900 | 530 | 24.34 |
| Affiliates | 7,650 | 341 | 22.43 |
| Email | 2,150 | 287 | 7.49 |

```chart
type: bar
label: Channel
value: Spend
```

## What we saw

- Email brought an order for the least money, but it reaches only people who already buy from us.
- Video cost the most for each order. Its aim was reach, so *orders alone do not settle it*.
- Search grew every week, mostly on the name of the brand.

## What we suggest for August

1. Keep search at the level of the last week of July.
2. Move 3,000 from video to social, and compare after two weeks.
3. Ask the agency for a report that separates [new and returning buyers](https://example.com/new-and-returning).

> The July invoice lists all charges before refunds.
";

pub fn fill(store: &impl Store) {
    let invoice = "agency/invoice-july.pdf";
    for (channel, value, quote) in [
        ("search", 41_200, "Search, 1–31 July: 41,200.00"),
        ("video", 18_300, "Video, 1–31 July: 18,300.00"),
        ("social", 12_900, "Social, 1–31 July: 12,900.00"),
        ("affiliates", 7_650, "Affiliates, 1–31 July: 7,650.00"),
        ("email", 2_150, "Email, 1–31 July: 2,150.00"),
    ] {
        put(store, &format!("spend/{channel}"), quoted(value, invoice, quote, "2026-08-04T09:00:00Z"));
    }
    let refund = "Refund for invalid clicks, search: 1,400.00";
    put(store, "refunds/search", quoted(1_400, "agency/credit-note-08.pdf", refund, "2026-08-12T09:00:00Z"));
    let plan = "Media, July: 80,000";
    put(store, "plan/july", quoted(80_000, "plans/2026.xlsx, sheet Media", plan, "2026-05-02T08:00:00Z"));

    let mut total = Fact::new(82_200, Kind::Derived, Status::Supported);
    total.text = "The sum of the five channels.".into();
    let channels =
        ["search", "video", "social", "affiliates", "email"].map(|channel| format!("spend/{channel}"));
    let sources: Vec<(&str, u64)> = channels.iter().map(|name| (name.as_str(), 1)).collect();
    total.rests_on = under(&sources);
    put(store, "spend/total", total);

    let mut cites: Vec<Cite> = ["Search", "Video", "Social", "Affiliates", "Email"]
        .iter()
        .map(|channel| cell(channel, "Spend", &format!("spend/{}", channel.to_lowercase())))
        .collect();
    cites.push(words("82,200", "We spent ", "spend/total"));
    cites.push(words("80,000", "a plan of ", "plan/july"));
    cites.push(words("41,200", "Search took ", "spend/search"));
    let mut rests_on = sources.clone();
    rests_on.extend([("spend/total", 1), ("plan/july", 1)]);
    put(
        store,
        REPORT,
        artifact("What the summer campaign cost", Body::Markdown(SUMMER.into()), cites, &rests_on),
    );

    let page = "<!doctype html><html lang=\"en\"><style>body{font:16px/1.5 system-ui;margin:2.5rem;color:#223}\
        .big{font-size:3rem;font-weight:700;letter-spacing:-.02em}.row{display:flex;gap:3rem;flex-wrap:wrap}\
        p{max-width:34rem}</style><h1>Summer on one page</h1><div class=\"row\"><div><div class=\"big\" id=\"total\">82,200\
        </div>spent in July</div><div><div class=\"big\" id=\"plan\">80,000</div>planned</div></div>\
        <p>Search carried the month. Email was the cheapest way to an order.</p></html>";
    let element = |id: &str, source: &str| Cite { at: Place::Element(id.into()), key: key(source) };
    let cites = vec![element("total", "spend/total"), element("plan", "plan/july")];
    let page = artifact(
        "Summer on one page",
        Body::Html(page.into()),
        cites,
        &[("spend/total", 1), ("plan/july", 1)],
    );
    put(store, "pages/summer", page);

    let days = (1..=31).map(|day| {
        let spent = 1_900 + day * 47 + (day * day * 31) % 380;
        vec![json!(format!("{day} July")), json!(spent), json!(spent / 26)]
    });
    let table = Table { columns: vec!["Day".into(), "Spend".into(), "Orders".into()], rows: days.collect() };
    put(
        store,
        "tables/daily",
        artifact("Spend by day", Body::Table(table), Vec::new(), &[("spend/total", 1)]),
    );

    let limits = json!({"alerts": {"daily_spend": 4_000, "cost_per_order": 45}, "owners": ["Mai", "Jonas"], "pause_at_limit": true});
    let rates = artifact("Limits for August", Body::Json(limits), Vec::new(), &[("plan/july", 1)]);
    put(store, "data/limits", rates);

    let drawing = "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 200 80'><rect width='200' height='80' fill='#e5eefb'/>\
        <circle cx='40' cy='40' r='22' fill='#1d5cb8'/><text x='76' y='46' font-family='sans-serif' font-size='18'>Summer</text></svg>";
    let bytes = Bytes::Base64(base64(drawing.as_bytes()));
    let file = File { name: "badge.svg".into(), media: "image/svg+xml".into(), bytes };
    put(store, "files/badge", artifact("Campaign badge", Body::File(file), Vec::new(), &[]));

    // An agent that approves its own artifact. The app must say so and not count it.
    let terms = "The agency can change its fee with 30 days of notice.\n\nPayment is due 14 days after the invoice.\n";
    put(
        store,
        "notes/agency-terms",
        artifact("Terms of the agency", Body::Markdown(terms.into()), Vec::new(), &[]),
    );
    let review = Review { act: Act::Approve, at: None, by: "Mai".into(), seal: Some("0".repeat(64)) };
    let mut forged = Fact::new(review.to_value(), Kind::Asserted, Status::Supported);
    forged.rests_on = under(&[("notes/agency-terms", 1)]);
    put(store, "sys/reviews/notes/agency-terms/decision", forged);
}

/// An agent as a folder of files, in two versions. The bytes lie beside the store under their hash.
pub fn agent(store: &impl Store, files: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(files)?;
    let first = "# Reporter\n\nWrite the weekly report from the facts.\n\n- Name the source of every number.\n\n\
                 | Report | Day |\n| - | - |\n| Spend | Monday |\n| Orders | Tuesday |\n";
    let second = first.replace("weekly", "daily").replace("Tuesday", "Friday");
    let check = "import sys\n\ndef check(total, parts):\n    return total == sum(parts)\n";
    let page =
        "<!doctype html><style>body{font:16px sans-serif}</style><h1>Report</h1><p>Here goes the text.</p>";
    let dot = "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 40 40'><circle cx='20' cy='20' r='16' fill='#1d5cb8'/></svg>";
    let versions: [&[(&str, &str)]; 2] = [
        &[
            ("AGENTS.md", first),
            ("skills/check/check.py", check),
            ("skills/check/SKILL.md", "Check the sum.\n"),
            ("old.md", "Old.\n"),
        ],
        &[
            ("AGENTS.md", &second),
            ("logo.svg", dot),
            ("skills/check/check.py", &check.replace("==", "<=")),
            ("skills/check/SKILL.md", "Check the sum.\n"),
            ("template.html", page),
        ],
    ];
    for version in versions {
        let mut folder = BTreeMap::new();
        for (path, text) in version {
            let sha256: String = Sha256::digest(text).iter().map(|byte| format!("{byte:02x}")).collect();
            std::fs::write(files.join(&sha256), text)?;
            folder.insert((*path).to_owned(), FileRef { sha256, size: text.len() as u64 });
        }
        put(store, "agents/reporter", artifact("Reporter", Body::Folder(folder), Vec::new(), &[]));
    }
    Ok(())
}

/// Enough of base64 for the demo, so that it needs no more crates.
pub fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::new();
    for part in bytes.chunks(3) {
        let bits =
            part.iter().fold(0_u32, |bits, byte| bits << 8 | u32::from(*byte)) << (8 * (3 - part.len()));
        for place in 0..4 {
            let letter = LETTERS[(bits >> (18 - 6 * place)) as usize & 63] as char;
            text.push(if place <= part.len() { letter } else { '=' });
        }
    }
    text
}
