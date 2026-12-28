//! Journey 3 over the memory store, with invented data: `cargo run -p factkeep-review --example demo`.
//!
//! Open the link, refuse a number of the summer report with a comment, and wait. An agent that sees only the store
//! fixes the number at its source and writes a new version. Add `hostile` to see artifacts that try to do harm.

mod agent;
mod hostile;
mod world;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use factkeep_contract::Timestamp;
use factkeep_review::{Options, start};
use factkeep_store_memory::MemoryStore;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let now = || {
        let passed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
        Timestamp::from_millis(i64::try_from(passed.as_millis()).unwrap_or_default())
            .unwrap_or_else(|_| unreachable!("today is a date"))
    };
    let store = Arc::new(MemoryStore::new(Arc::new(now)));
    world::fill(&*store);
    if std::env::args().any(|argument| argument == "hostile") {
        hostile::fill(&*store);
    }
    let folder: PathBuf = std::env::temp_dir().join(format!("factkeep-demo-{}", std::process::id()));
    world::agent(&*store, &folder.join("files"))?;
    let options = Options {
        port: std::env::var("PORT").ok().and_then(|port| port.parse().ok()).unwrap_or_default(),
        by: "Mai".into(),
        store: "demo".into(),
        utc_offset: 420,
        seal_key: folder.join("seal"),
        files: Some(folder.join("files")),
        mandate: |_, _| Err(String::new()),
    };
    let app = start(Arc::clone(&store), options)?;
    println!("{}", app.link());

    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_secs(6));
            for line in agent::repair(&*store) {
                println!("agent: {line}");
            }
        }
    });
    app.wait();
    Ok(())
}
