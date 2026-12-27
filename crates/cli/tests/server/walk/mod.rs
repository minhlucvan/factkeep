//! The web app in a real browser. A script walks through the page, which `cargo xtask verify` cannot do, because it
//! must not need a browser. So a person starts these tests, before each release and after a change to the page:
//!
//! ```bash
//! cargo test --release -p factkeep --test server walk:: -- --ignored --test-threads=1
//! ```
//!
//! They use a browser that is on this computer, with an empty profile and without its window. Without one they fail.

mod agents;
mod browser;
mod day;
mod door;
mod folder;
mod frame;
mod holding;
mod journey;
mod news;
mod parts;
mod reading;
mod stand_in;
mod trial;
mod trust;
mod work;
mod writing;

use std::sync::mpsc;
use std::time::Duration;

use serde_json::Value;

use browser::Browser;
use door::Door;

/// How long one walk may take.
const LONGEST: Duration = Duration::from_secs(180);

/// Walks one way through the page, on a server with a workspace of its own.
fn walk(name: &str) {
    let (say, hear) = mpsc::channel();
    go(name, Door::open(say), &hear);
}

fn go(name: &str, door: Door, hear: &mpsc::Receiver<Value>) {
    // Most people let pages move, so most walks do too. Only the one that looks after each key press cannot wait.
    let browser =
        Browser::open(&format!("http://{}/walk?{name}", door.address), ["narrow", "links"].contains(&name));
    door.give(browser);
    let mut last = "it began".to_owned();
    loop {
        let said = hear
            .recv_timeout(LONGEST)
            .unwrap_or_else(|_| panic!("the walk `{name}` stands still. The last that it did: {last}"));
        if let Some(why) = said["failed"].as_str() {
            panic!("the walk `{name}` failed after `{last}`: {why}");
        }
        if let Some(steps) = said["done"].as_u64() {
            assert!(steps > 0, "the walk `{name}` did nothing");
            println!("{name}: {steps} steps");
            return;
        }
        said["step"].as_str().unwrap_or_default().clone_into(&mut last);
    }
}

/// From the first command to the journal, with an invented company. The agents are stand-ins that use only the command
/// line, and only the commands that they are told.
#[test]
#[ignore = "it needs a browser"]
fn the_whole_journey() {
    let (say, hear) = mpsc::channel();
    go("journey", Door::journey(say), &hear);
}

/// Scenario: team-app: A person decides while they look
/// Scenario: team-app: A person makes a key for an agent
#[test]
#[ignore = "it needs a browser"]
fn people_and_agents_work_together() {
    walk("together");
}

/// Scenario: team-app: A person follows an output
#[test]
#[ignore = "it needs a browser"]
fn an_output_opens_at_its_version() {
    walk("output");
}

/// Scenario: team-app: An approved artifact was stored as a proposal
#[test]
#[ignore = "it needs a browser"]
fn the_stored_status_is_not_beside_the_decision() {
    walk("stored");
}

/// Scenario: team-app: An artifact warns about itself
#[test]
#[ignore = "it needs a browser"]
fn a_warning_stands_at_the_top() {
    walk("warnings");
}

/// Scenario: team-app: A person looks at the agents
/// Scenario: team-app: A person ends their own computer
/// Scenario: team-app: A person tries to end what is not theirs
#[test]
#[ignore = "it needs a browser"]
fn a_person_ends_their_own_computers() {
    walk("logins");
}

/// Scenario: first-steps: A person lets a computer in
/// Scenario: first-steps: A person begins
#[test]
#[ignore = "it needs a browser"]
fn a_person_begins() {
    walk("beginning");
}

/// Scenario: team-app: Someone looks at one scope
/// Scenario: team-app: A person looks up the rules of a task
/// Scenario: team-app: Nobody has claimed it yet
/// Scenario: team-app: A task with a scope is asked for again
/// Scenario: team-app: A scope is not allowed
#[test]
#[ignore = "it needs a browser"]
fn a_task_shows_where_it_belongs() {
    walk("scopes");
}

/// Scenario: plugin-bundles: A person approves a newer version
#[test]
#[ignore = "it needs a browser"]
fn a_person_looks_at_the_plugins() {
    walk("plugins");
}

/// Scenario: team-app: A person looks at the tips of one scope
/// Scenario: team-app: A person sees who used a tip
/// Scenario: team-app: A better tip waits
/// Scenario: team-app: A person ends a tip
/// Scenario: team-app: A result in doubt still holds
/// Scenario: team-app: An older result is in doubt
#[test]
#[ignore = "it needs a browser"]
fn a_person_decides_what_agents_learned() {
    walk("tips");
}

/// Scenario: agent-pages: One link for both
#[test]
#[ignore = "it needs a browser"]
fn a_drawn_page_and_its_text_say_the_same() {
    walk("texts");
}

/// The list of pages, search, reading and history. The editor comes later.
/// Scenario: page-editing: A page is moved to the trash by hand
#[test]
#[ignore = "it needs a browser"]
fn a_person_finds_and_reads_pages() {
    walk("pages");
}

/// Scenario: page-editing: An order in a comment
/// Scenario: page-editing: A name leads to its page
#[test]
#[ignore = "it needs a browser"]
fn a_link_leads_to_its_page() {
    walk("links");
}

/// Scenario: team-day: Work is finished
/// Scenario: team-day: Someone who cannot say yes
/// Scenario: team-day: Someone reads a day
/// Scenario: page-questions: A person chooses another place
/// Scenario: page-questions: Something stands there already
#[test]
#[ignore = "it needs a browser"]
fn a_person_looks_at_their_day() {
    walk("today");
}

/// Scenario: page-questions: A person asks
/// Scenario: page-questions: Nobody is there
/// Scenario: page-questions: The page moved on
/// Scenario: page-questions: It goes into the page
/// Scenario: page-questions: It becomes work
#[test]
#[ignore = "it needs a browser"]
fn a_person_asks_under_a_page() {
    walk("questions");
}

/// Scenario: page-editing: A price moves below an approved page
/// Scenario: page-editing: Still right
#[test]
#[ignore = "it needs a browser"]
fn a_person_says_that_a_page_is_still_right() {
    walk("holds");
}

/// Scenario: page-editing: An ordinary page waits
/// Scenario: page-editing: A yes covers more than the words
/// Scenario: page-editing: A person says no to a page
/// Scenario: page-editing: A comment on some words
/// Scenario: page-editing: Nothing waits
/// Scenario: page-editing: A person changes what they approved
#[test]
#[ignore = "it needs a browser"]
fn a_page_gets_its_yes_where_it_is_read() {
    walk("yes");
}

/// Scenario: page-editing: A page tries to act
#[test]
#[ignore = "it needs a browser"]
fn what_others_wrote_does_nothing() {
    walk("attacks");
}

/// Scenario: agent-onboarding: A person reads the tools
/// Scenario: agent-onboarding: A person reads a handbook before the yes
/// Scenario: folder-sync: A person reads the rule
/// Scenario: folder-sync: A rule gets a second version
#[test]
#[ignore = "it needs a browser"]
fn a_person_looks_after_an_agent() {
    walk("agent");
}

/// The choice of a space, one more space, and what each person may do.
#[test]
#[ignore = "it needs a browser"]
fn a_person_looks_after_spaces() {
    walk("spaces");
}

/// The five views of a folder, its filter, order and groups, and one value at a time.
#[test]
#[ignore = "it needs a browser"]
fn a_person_works_in_a_collection() {
    walk("collection");
}

/// Scenario: page-editing: A large collection
#[test]
#[ignore = "it needs a browser"]
fn a_collection_of_five_thousand_pages_is_quick() {
    walk("many_pages");
}

/// Scenario: team-app: Many facts wait
#[test]
#[ignore = "it needs a browser"]
fn facts_that_wait_stand_on_the_board() {
    walk("facts");
}

/// Scenario: team-app: The server was away
#[test]
#[ignore = "it needs a browser"]
fn the_page_goes_on_after_the_server_was_away() {
    walk("away");
}

/// Scenario: team-app: The server started again
#[test]
#[ignore = "it needs a browser"]
fn words_stay_when_the_server_starts_again() {
    walk("restarted");
}

/// Scenario: team-app: There are 10,000 tasks
#[test]
#[ignore = "it needs a browser"]
fn the_board_stands_with_ten_thousand_tasks() {
    walk("many");
}

/// Scenario: team-app: A phone and a keyboard
#[test]
#[ignore = "it needs a browser"]
fn a_phone_and_a_keyboard_are_enough() {
    walk("narrow");
}

/// Each page of the app has the same look, so that nobody has to learn two.
#[test]
#[ignore = "it needs a browser"]
fn every_page_looks_the_same() {
    walk("look");
}

/// Scenario: page-editing: A person reads the properties of a page
/// Scenario: page-editing: Two places would be called the same
/// Scenario: page-editing: A person and an agent have the same name
/// Scenario: page-editing: A folder with many pages is open
/// Scenario: page-editing: A table is wider than the window
#[test]
#[ignore = "it needs a browser"]
fn names_and_lists_are_for_people() {
    walk("calm");
}

/// Scenario: page-editing: A page has a face
/// Scenario: page-editing: A value repeats across a folder
/// Scenario: page-editing: A property has a name for programs
/// Scenario: page-editing: A person reads when something was done
/// Scenario: page-editing: Someone looks for a page far down at the side
/// Scenario: team-day: A person opens a task
/// Scenario: team-day: A person opens the page of an agent
#[test]
#[ignore = "it needs a browser"]
fn what_a_person_looks_for_stands_first() {
    walk("faces");
}
