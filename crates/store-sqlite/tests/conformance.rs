//! Runs the shared store tests against the SQLite store.

use factkeep_store_sqlite::SqliteStore;

factkeep_conformance::store_tests!(|clock| {
    let folder = tempfile::tempdir().unwrap();
    (SqliteStore::open(&folder.path().join("facts.db"), clock).unwrap(), folder)
});
