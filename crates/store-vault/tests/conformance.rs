//! Runs the shared store tests against a vault in a temporary repository.

mod common;

use common::{Repo, VaultStore};

factkeep_conformance::store_tests!(|clock| {
    let repo = Repo::new();
    (VaultStore::open(&repo.vault, clock).unwrap(), repo)
});

/// Scenario: identity: A place moves with all that is in it
#[test]
fn moves_a_place_of_10000_facts() {
    let repo = Repo::new();
    // Written by hand, because the store makes sure of each new file on the disk, and that alone takes a minute.
    for number in 0..10_000 {
        repo.put(&format!("old/{number:05}.md"), "---\nvalue: 1\nstatus: supported\n---\nWords.\n");
    }
    repo.commit_all();
    let store = repo.open();
    // 16 seconds on a quiet computer, and 76 beside other builds: Git and the file system are most of it.
    let limit = std::time::Duration::from_secs(240);
    common::block_on(factkeep_conformance::moves_all_of_a_place(&store, 10_000, limit));
}
