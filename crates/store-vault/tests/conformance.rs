//! Runs the shared store tests against a vault in a temporary repository.

mod common;

use common::{Repo, VaultStore};

factkeep_conformance::store_tests!(|clock| {
    let repo = Repo::new();
    (VaultStore::open(&repo.vault, clock).unwrap(), repo)
});
