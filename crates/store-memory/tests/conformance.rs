//! Runs the shared store tests against the memory store.

factkeep_conformance::store_tests!(|clock| (factkeep_store_memory::MemoryStore::new(clock), ()));

/// Scenario: identity: A place moves with all that is in it
#[test]
fn moves_a_place_of_10000_facts() {
    let store = factkeep_store_memory::MemoryStore::new(factkeep_conformance::TestClock::new().clock());
    factkeep_conformance::block_on(async {
        factkeep_conformance::write_a_place(&store, 10_000).await;
        factkeep_conformance::moves_all_of_a_place(&store, 10_000, std::time::Duration::from_secs(60)).await;
    });
}
