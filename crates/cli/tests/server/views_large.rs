//! What a view costs with 10,000 pages. It is a measurement of the release program, as the other costs of this tree
//! are: `cargo test --release -p factkeep --test server views_large -- --ignored --nocapture`. The unoptimized build
//! takes longer than the server's two seconds and answers that it is too slow.

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Folder, Server};

const SEED: &str = "types/seed";
const LOW: &str = "views/large";

fn page(key: &str, title: &str, body: &Value) -> Value {
    json!({"key": key, "artifact": {"_artifact": {"title": title, "body": body}}})
}

const FILE: &str = r#"view = 1
title = "Seeds"

[read.seeds]
kind = "seed"
sort = { property = "Stock", down = true }
fields = ["title", "Stock"]

[work.count]
of = "seeds"
how = "count"

[work.total]
of = "seeds"
how = "sum"
field = "Stock"

[[show]]
look = "number"
value = "{count}"
label = "seeds"

[[show]]
look = "number"
value = "{total}"
label = "in stock"

[[show]]
look = "table"
rows = "seeds"
most = 20
"#;

/// What one view costs over 10,000 pages: `cargo test -p factkeep --test server views_large -- --ignored --nocapture`.
#[test]
#[ignore = "it measures 10,000 pages, and takes a while"]
fn views_large() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "approve").1;
    let agent = folder.key("acme", "agents/sorter", "work").1;
    let server: Server = folder.serve();
    let has = json!({"format": 2, "properties": [
        {"id": "s", "name": "Stock", "field": "stock", "type": "number", "unit": "g"},
    ]});
    let gives = json!({"format": 2, "gives": {"type": {"key": SEED}}});
    let pages = json!([
        page(SEED, "Seed", &json!({"markdown": "What we grow.\n"})),
        page(&format!("{SEED}/collection.views"), "Views", &json!({"json": has})),
        page("seeds/collection.views", "Views", &json!({"json": gives})),
    ]);
    server.post(&ana, "/v1/team/push", &json!({"artifacts": pages})).is(200);
    let seeds: Vec<Value> = (0..10_000)
        .map(|at| {
            let text = format!("---\nstock: {}\n---\n\nSeed.\n", at % 1_000);
            page(&format!("seeds/s{at}"), &format!("Seed {at}"), &json!({"markdown": text}))
        })
        .collect();
    for part in seeds.chunks(250) {
        server.post(&ana, "/v1/team/push", &json!({"artifacts": part})).is(200);
    }
    let saved = act(&server, &agent, "view.save", &json!({"view": LOW, "file": FILE, "words": "# Large\n"}));
    let version = saved.is(200).json()["version"].as_u64().unwrap();
    act(&server, &ana, "view.approve", &json!({"view": LOW, "version": version})).is(200);
    let ask = json!({"view": LOW});
    let once = || {
        let start = std::time::Instant::now();
        let answer = server.post(&ana, "/v1/ask/view", &ask);
        let took = start.elapsed().as_millis();
        assert_eq!(
            answer.status,
            200,
            "a view over 10,000 pages did not answer in {took} ms: {}",
            answer.text()
        );
        let shown = answer.is(200).json();
        assert_eq!(shown["title"], "Seeds");
        took
    };
    let cold = once();
    let mut took: Vec<u128> = (0..9).map(|_| once()).collect();
    took.sort_unstable();
    println!(
        "10,000 pages: first answer {cold} ms; then {} ms, median of 9 ({} ms at worst)",
        took[4], took[8]
    );
    assert!(took[4] <= 300, "a view over 10,000 pages answered in {} ms, and the target is 300 ms", took[4]);
}
