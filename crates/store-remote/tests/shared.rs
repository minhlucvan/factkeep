//! Runs the shared store tests over HTTP: all of them against a small server, which adds nothing of its own, and
//! against the real one those that do not choose an author. The real one takes the author from the key.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use factkeep_store_remote::RemoteStore;

/// Scenario: remote-store: Another computer writes first
mod small_server {
    use std::sync::Arc;

    use factkeep_contract::wire::{Commit, Get, Histories, Keys, Records, Refusal, Scan, Since};
    use factkeep_contract::{Clock, Store, StoreError};
    use factkeep_store_memory::MemoryStore;
    use factkeep_store_remote::RemoteStore;
    use serde::Serialize;

    use super::common::{Asked, client, small};

    fn said<T: Serialize>(result: Result<T, StoreError>) -> (String, Vec<u8>) {
        match result {
            Ok(answer) => ("200 OK".into(), serde_json::to_vec(&answer).unwrap()),
            Err(error) => {
                let message = error.to_string();
                let refusal =
                    Refusal { code: "x".into(), message, current: None, store: Some(error), taken: None };
                ("409 Conflict".into(), serde_json::to_vec(&refusal).unwrap())
            }
        }
    }

    fn answer(store: &MemoryStore, asked: &Asked) -> (String, Vec<u8>) {
        use factkeep_conformance::block_on;
        let body = &asked.body;
        match asked.line.split(' ').nth(1).unwrap() {
            "/v1/store/get" => {
                let Get { keys, at } = serde_json::from_slice(body).unwrap();
                said(block_on(store.get_many(&keys, at)).map(|records| Records { records }))
            }
            "/v1/store/history" => {
                let Get { keys, at } = serde_json::from_slice(body).unwrap();
                said(block_on(store.history(&keys, at)).map(|histories| Histories { histories }))
            }
            "/v1/store/scan" => {
                let Scan { scope, page, at } = serde_json::from_slice(body).unwrap();
                said(block_on(store.scan(scope.as_ref(), page, at)).map(|keys| Keys { keys }))
            }
            "/v1/store/changed" => {
                let Since { after, limit } = serde_json::from_slice(body).unwrap();
                said(block_on(store.changed(after, limit)))
            }
            "/v1/store/commit" => {
                let commit: Commit = serde_json::from_slice(body).unwrap();
                said(block_on(store.apply(commit)))
            }
            other => panic!("{other}"),
        }
    }

    fn open(clock: Clock) -> RemoteStore {
        let store = Arc::new(MemoryStore::new(clock));
        RemoteStore::new(client(&small(move |asked| answer(&store, &asked)), "key"))
    }

    factkeep_conformance::store_tests!(|clock| (open(clock), ()));
}

/// Scenario: remote-store: Another computer writes first
mod real_server {
    use factkeep_server::Role;

    use super::{RemoteStore, common};

    factkeep_conformance::store_tests!(@each |clock| {
        let (client, place) = common::real(clock, Role::Approve);
        (RemoteStore::new(client), place)
    };
        reads_back_in_order
        refuses_a_commit_that_saw_an_old_version
        writes_all_or_nothing
        refuses_a_write_without_an_expected_version
        refuses_two_writes_to_one_key
        checks_facts_that_were_only_read
        keeps_old_versions_readable
        refuses_an_unknown_commit
        lists_a_scope_by_whole_segments
        lists_in_pages
        lets_one_of_many_writers_win
        stamps_each_commit
        never_records_backwards
        reads_as_of_a_date
        includes_every_commit_of_that_moment
        is_empty_before_the_first_commit
        hides_what_was_not_recorded_yet
        returns_every_version
        returns_a_history_as_of_a_commit
        returns_numbers_exactly
        refuses_a_value_that_is_too_deep
        accepts_a_value_as_deep_as_allowed
        adds_no_version_for_the_same_fact
        adds_versions_only_for_changed_facts
    );
}
