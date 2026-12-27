//! The behaviour every store must show, as one shared test suite.
//!
//! A store runs all of it with one line in its own tests:
//! `factkeep_conformance::store_tests!(|clock| (MyStore::new(clock), ()));`

mod behaviours;
mod clock;
mod damage;
pub mod shapes;

use factkeep_contract::Clock;

pub use behaviours::*;
pub use clock::TestClock;
pub use damage::{keeps_a_long_part_readable, names_what_cannot_be_read};
pub use pollster::block_on;

/// Makes one test per behaviour.
///
/// The closure gets a [`Clock`](factkeep_contract::Clock) and returns a new, empty store with anything that must
/// live as long as it does, such as a temporary folder. If there is nothing, return `()`.
#[macro_export]
macro_rules! store_tests {
    ($make:expr) => {
        $crate::store_tests!(@each $make;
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
            returns_everything_an_author_wrote
            returns_numbers_exactly
            refuses_a_key_that_is_too_long
            refuses_a_part_of_a_key_that_is_too_long
            refuses_a_value_that_is_too_deep
            accepts_a_value_as_deep_as_allowed
            refuses_a_value_with_an_unknown_name_of_ours
            refuses_a_key_in_an_unknown_place_of_ours
            accepts_the_names_it_knows
            leaves_data_that_only_looks_reserved
            adds_no_version_for_the_same_fact
            adds_versions_only_for_changed_facts
            every_version_shows_its_author
            repeating_a_fact_keeps_its_author
            refuses_a_name_that_misleads
            says_what_changed_after_a_commit
            says_what_changed_in_parts
        );
    };
    (@each $make:expr; $($behaviour:ident)*) => {
        $(
            #[test]
            fn $behaviour() {
                let clock = $crate::TestClock::new();
                let (store, _guard) = $crate::open(clock.clock(), $make);
                $crate::block_on($crate::$behaviour(store, clock));
            }
        )*
    };
}

/// Calls a store's opening closure. Used by [`store_tests!`].
#[doc(hidden)]
pub fn open<S, G>(clock: Clock, make: impl FnOnce(Clock) -> (S, G)) -> (S, G) {
    make(clock)
}

#[cfg(test)]
mod tests {
    /// A behaviour left out of the macro would never run, and nothing else would notice.
    #[test]
    fn every_behaviour_is_in_the_macro() {
        let listed: Vec<_> = include_str!("lib.rs").lines().map(str::trim).collect();
        let behaviours = include_str!("behaviours.rs").lines().filter_map(|line| {
            line.strip_prefix("pub async fn ").and_then(|rest| rest.split_once('(')).map(|(name, _)| name)
        });
        let missing: Vec<_> = behaviours.filter(|name| !listed.contains(name)).collect();
        assert!(missing.is_empty(), "add these to store_tests!: {missing:?}");
    }
}
