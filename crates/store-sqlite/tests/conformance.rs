//! Runs the shared store tests against the SQLite store.

use factkeep_store_sqlite::SqliteStore;

factkeep_conformance::store_tests!(|clock| {
    let folder = tempfile::tempdir().unwrap();
    (SqliteStore::open(&folder.path().join("facts.db"), clock).unwrap(), folder)
});

/// Scenario: identity: A place moves with all that is in it
#[test]
fn moves_a_place_of_10000_facts() {
    let folder = tempfile::tempdir().unwrap();
    let clock = factkeep_conformance::TestClock::new().clock();
    let store = factkeep_store_sqlite::SqliteStore::open(&folder.path().join("facts.db"), clock).unwrap();
    factkeep_conformance::block_on(async {
        factkeep_conformance::write_a_place(&store, 10_000).await;
        factkeep_conformance::moves_all_of_a_place(&store, 10_000, std::time::Duration::from_secs(60)).await;
    });
}
