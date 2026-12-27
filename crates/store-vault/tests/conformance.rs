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
    let store = repo.open();
    common::block_on(async {
        factkeep_conformance::write_a_place(&store, 10_000).await;
        factkeep_conformance::moves_all_of_a_place(&store, 10_000, std::time::Duration::from_secs(60)).await;
    });
}
