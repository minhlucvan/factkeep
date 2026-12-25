//! Runs the shared store tests against the memory store.

factkeep_conformance::store_tests!(|clock| (factkeep_store_memory::MemoryStore::new(clock), ()));
