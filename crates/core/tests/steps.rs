//! Time belongs to no rule, so this test stands outside of the crate.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use factkeep_contract::{FactId, Key};
use factkeep_core::{LinkedPage, Someone, read_steps};

#[test]
fn a_large_page_is_read_quickly() {
    let ana = Someone { key: Key::parse("people/ana").unwrap(), called: "Ana".into() };
    let roles: String = (0..20).map(|at| format!("- Role{at}: Ana\n")).collect();
    // Neither a point nor a name in it, so all of it is one sentence that is looked through to its end.
    let line = "the role7x and [a](a.md) or ".repeat(12_000);
    let many = "Go to [a](a.md). ".repeat(20_000);
    for text in [format!("{roles}\n{line}"), format!("{roles}\n{many}"), "- Ana: Ana\n".repeat(8_000)] {
        let page = FactId::parse("F1042-K9F2A7QX3M").unwrap();
        let linked = BTreeMap::from([("a.md".into(), LinkedPage { page, text: text.clone(), of: None })]);
        let start = Instant::now();
        assert!(read_steps(&text, std::slice::from_ref(&ana), &linked).is_err());
        assert!(start.elapsed() < Duration::from_secs(5), "{:?}", start.elapsed());
    }
}
