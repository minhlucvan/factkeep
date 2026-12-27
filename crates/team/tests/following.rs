//! Work that follows a page: its steps are read from its words, and count once a person said yes to them.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, agent, ana, block_on, key, made, nothing, who};
use factkeep_contract::{Act, Author, Fact, Kind, Stands, Status, Steps, Store, Version, Write};
use factkeep_team::shapes::{
    Around, DecideSteps, Judge, PageSteps, Push, ReadFrom, ReadSteps, Role, SeenBy, SetMember, Verdict,
    Wants, Who,
};
use factkeep_team::{Error, Someone};
use serde_json::json;

over_both! {
    steps_and_what_was_not_understood
    roles_of_a_linked_page
    a_try_writes_nothing
    steps_wait_for_a_yes
    a_yes_to_the_steps_is_none_to_the_page
    a_yes_is_about_what_was_shown
    only_a_person_who_may_approve_decides
    nobody_writes_steps_by_hand
    the_same_words_are_no_new_version
    a_yes_to_the_page_is_none_to_the_steps
    a_changed_text_makes_them_older
    a_changed_list_of_checks_makes_them_older
    a_property_or_a_move_does_not
    a_no_leaves_the_steps_of_before
    a_text_that_changes_before_the_yes
    who_left_does_nothing
    only_words_have_steps
    a_page_that_moved_on_is_not_read
}

const PAGE: &str = "handbook/release";
const CHECKS: &str = "handbook/what-we-check";
const NEWS: &str = "news";
const TEXT: &str = "\
We do it when enough is ready.

- Maker: builder
- Tester: checker
- Owner: Ana

1. The maker puts everything together.
2. The tester tries it on a phone, and goes through [What we check](what-we-check.md).
3. The maker writes what is new, and puts it into [News](../news.md).
4. The owner reads all of it and signs it.
";

fn ben() -> Who {
    who("people/ben", Role::Work, "page")
}

fn around() -> Around {
    let person = |name: &str| Someone { key: key(&format!("people/{name}")), called: name.into() };
    let links = [("what-we-check.md", CHECKS), ("../news.md", NEWS), ("who.md", "handbook/who")];
    Around {
        people: vec![person("ana"), person("ben")],
        links: links.map(|(to, page)| (to.to_owned(), key(page))).into(),
    }
}

/// An office with a page about releases, and two agents.
struct Office<S> {
    world: World<S>,
}

impl<S: Store> Office<S> {
    fn new(world: World<S>) -> Self {
        let office = Self { world };
        for name in ["builder", "checker"] {
            office.member(name, Stands::Team);
        }
        office.page(CHECKS, "- The prices are right.");
        office.page(NEWS, "What is new.");
        office.page(PAGE, TEXT);
        office
    }

    fn member(&self, name: &str, stands: Stands) {
        let ask = SetMember { agent: agent(name).name, stands };
        block_on(self.world.team.set_member(&ana(), &ask)).unwrap();
    }

    /// Writes a page as Ben, who may not approve.
    fn page(&self, name: &str, text: &str) -> Version {
        let saw = self.world.get(name).map(|record| record.version.0);
        let push = Push { artifacts: vec![made(name, saw, text)], ..nothing(None) };
        self.world.push(&ben(), &push).unwrap();
        self.world.get(name).unwrap().version
    }

    fn try_read(&self, who: &Who, is_try: bool) -> Result<ReadFrom, Error> {
        let ask = ReadSteps { key: key(PAGE), saw: None, is_try };
        block_on(self.world.team.read_steps(who, &ask, &around()))
    }

    fn read(&self) -> ReadFrom {
        self.try_read(&ben(), false).unwrap()
    }

    fn try_decide(&self, who: &Who, saw: u64, what: Verdict) -> Result<PageSteps, Error> {
        let text = if what == Verdict::Refuse { "Ben should sign".into() } else { String::new() };
        let ask = DecideSteps { key: key(PAGE), saw: Version(saw), what, text };
        block_on(self.world.team.decide_steps(who, &ask))
    }

    fn yes(&self, saw: u64) -> PageSteps {
        self.try_decide(&ana(), saw, Verdict::Approve).unwrap()
    }

    fn steps(&self) -> PageSteps {
        block_on(self.world.team.steps(&agent("reader"), &key(PAGE))).unwrap()
    }

    /// The versions that count and that wait.
    fn stand(&self) -> (Option<u64>, Option<u64>) {
        let steps = self.steps();
        (steps.approved.map(|at| at.version.0), steps.waits.map(|at| at.version.0))
    }

    /// The steps that Today asks this person about, by their key and title.
    fn asked(&self, who: &Who) -> Vec<(String, String)> {
        let seen = SeenBy::default();
        let today = block_on(self.world.team.today(who, &seen)).unwrap();
        let steps = today.yes.into_iter().filter(|one| one.kind == Wants::Steps);
        steps.map(|one| (one.what.key.to_string(), one.title)).collect()
    }

    /// Where the steps of the page are kept.
    fn at(&self) -> String {
        Steps::key(self.world.get(PAGE).unwrap().id.as_ref().unwrap()).to_string()
    }
}

/// Scenario: page-steps: A page with roles and a numbered list
fn steps_and_what_was_not_understood<S: Store>(world: World<S>) {
    let office = Office::new(world);
    let read = office.read();
    let id = |name: &str| office.world.get(name).unwrap().id;
    let who: Vec<_> = read.steps.steps.iter().map(|step| step.who.clone().unwrap().to_string()).collect();
    assert_eq!(who, ["agents/builder", "agents/checker", "agents/builder", "people/ana"]);
    assert_eq!((&read.steps.steps[1].uses, &read.steps.steps[2].to), (&id(CHECKS), &id(NEWS)));
    assert!(read.steps.steps[3].is_yes && read.nobody_signs.is_none() && read.unsure.is_empty());
    let from: Vec<_> =
        read.steps.read_from.iter().map(|one| (Some(one.page.clone()), one.version.0)).collect();
    assert_eq!(from, [(id(PAGE), 1), (id(CHECKS), 1)]);
    assert_eq!(
        (read.steps.read_by.as_str(), read.version, read.is_new),
        ("people/ben", Some(Version(1)), true)
    );

    office.page(PAGE, "1. Someone reads it\n2. The writer writes it into [Old](old.md)");
    let read = office.read();
    let unsure: Vec<_> = read.unsure.iter().map(|one| one.step).collect();
    assert_eq!(unsure, [1, 2, 2], "{:?}", read.unsure);
    assert!(read.nobody_signs.is_some());
    assert!(office.steps().waits.unwrap().nobody_signs.is_some(), "whoever says yes reads it too");
}

/// Scenario: page-steps: The roles stand on another page
fn roles_of_a_linked_page<S: Store>(world: World<S>) {
    let office = Office::new(world);
    office.page("handbook/who", "Who we are.\n\n- Owner: Ana");
    office.page(PAGE, "See [Who does what](who.md).\n\n1. The owner signs it");
    office.read();
    let steps = office.yes(1).approved.unwrap().steps;
    assert_eq!(steps.steps[0].who, Some(key("people/ana")));
    assert_eq!(steps.read_from.len(), 2);
    // Another person in the role changes no steps that count, and is said.
    office.page("handbook/who", "Who we are.\n\n- Owner: Ben");
    let now = office.steps();
    assert!(now.is_older);
    assert_eq!(now.approved.unwrap().steps, steps);
}

/// Scenario: page-steps: Someone tries it
fn a_try_writes_nothing<S: Store>(world: World<S>) {
    let office = Office::new(world);
    let last = office.world.last();
    let tried = office.try_read(&ben(), true).unwrap();
    assert_eq!((tried.version, tried.is_new, tried.steps.steps.len()), (None, true, 4));
    assert_eq!(office.world.last(), last);
    assert_eq!((office.asked(&ana()), office.stand()), (vec![], (None, None)));
    let read = office.read();
    assert_eq!(read.steps.steps, tried.steps.steps);
    assert_eq!(office.try_read(&ben(), true).unwrap().version, Some(Version(1)), "it is there already");
}

/// Scenario: page-steps: Steps wait for a yes
fn steps_wait_for_a_yes<S: Store>(world: World<S>) {
    let office = Office::new(world);
    let read = office.try_read(&agent("builder"), false).unwrap();
    assert_eq!(read.steps.read_by, "agents/builder");
    assert_eq!(office.world.get(&office.at()).unwrap().fact.status, Status::Proposed);
    assert_eq!(office.stand(), (None, Some(1)));
    assert_eq!(office.asked(&ana()), [(office.at(), PAGE.to_owned())]);
    let cleo = who("people/cleo", Role::Approve, "page");
    assert_eq!(office.asked(&cleo).len(), 1);
    assert!(office.asked(&ben()).is_empty(), "he may not approve");
    office.yes(1);
    assert!(office.asked(&ana()).is_empty());
}

/// Scenario: page-steps: A person says yes
fn a_yes_to_the_steps_is_none_to_the_page<S: Store>(world: World<S>) {
    let office = Office::new(world);
    office.read();
    let before = office.world.get(PAGE);
    let after = office.yes(1);
    assert_eq!((after.approved.unwrap().version, after.waits, after.is_older), (Version(1), None, false));
    assert_eq!(office.world.get(PAGE), before);
    let decisions = office.world.beside(PAGE);
    assert!(decisions.is_empty(), "{decisions:?}");
}

/// Scenario: page-steps: Other steps were read meanwhile
fn a_yes_is_about_what_was_shown<S: Store>(world: World<S>) {
    let office = Office::new(world);
    office.read();
    office.page(PAGE, &TEXT.replace("The owner reads", "Ben reads"));
    assert_eq!(office.read().version, Some(Version(2)));
    let after = office.yes(1);
    assert_eq!(after.approved.unwrap().steps.steps[3].who, Some(key("people/ana")));
    assert_eq!(after.waits.unwrap().steps.steps[3].who, Some(key("people/ben")));
    assert_eq!(office.asked(&ana()).len(), 1);
    assert!(office.try_decide(&ana(), 3, Verdict::Approve).is_err(), "nobody read a third version");
}

/// Scenario: page-steps: Someone who may not approve
fn only_a_person_who_may_approve_decides<S: Store>(world: World<S>) {
    let office = Office::new(world);
    office.read();
    let boss = who("agents/builder", Role::Manage, "one");
    let last = office.world.last();
    let at = key(&office.at());
    for by in [ben(), agent("builder"), boss] {
        for what in [Verdict::Approve, Verdict::Refuse] {
            assert!(matches!(office.try_decide(&by, 1, what), Err(Error::Forbidden { .. })), "{by:?}");
        }
        let judge = Judge {
            key: at.clone(),
            saw: Version(1),
            act: Act::Approve,
            text: String::new(),
            at: None,
            unmoved: Vec::new(),
            place: None,
            leave: false,
        };
        assert!(matches!(block_on(office.world.team.review(&by, &judge)), Err(Error::Forbidden { .. })));
        let decision = factkeep_contract::Review::decision_key(&at);
        let value = json!({"_review": {"act": "approve", "by": "people/ana"}});
        let mut fact = Fact::new(value, Kind::Asserted, Status::Supported);
        fact.rests_on = vec![common::at(at.as_str(), 1)];
        let write = vec![Write::new(decision, fact)];
        assert!(block_on(office.world.team.write(&by, write, Vec::new())).is_err());
    }
    assert_eq!(office.world.last(), last);
    // One that an agent wrote past the team counts for nothing.
    let value = json!({"_review": {"act": "approve", "by": "people/ana"}});
    let mut fact = Fact::new(value, Kind::Asserted, Status::Supported);
    fact.rests_on = vec![common::at(at.as_str(), 1)];
    let by = Author { agent: Some("agents/builder".into()), ..Author::default() };
    office.world.put_as(by, factkeep_contract::Review::decision_key(&at).as_str(), fact);
    assert_eq!(office.stand(), (None, Some(1)));
}

/// Scenario: page-steps: Someone writes steps by hand
fn nobody_writes_steps_by_hand<S: Store>(world: World<S>) {
    let office = Office::new(world);
    let mut steps = office.read().steps;
    steps.steps[3].who = Some(key("people/ben"));
    let last = office.world.last();
    let at = office.at();
    for by in [ana(), agent("builder")] {
        let write = vec![Write::new(key(&at), steps.fact())];
        let error = block_on(office.world.team.write(&by, write, Vec::new())).unwrap_err();
        assert!(error.to_string().contains("read them from the page"), "{error}");
        let push = Push { artifacts: vec![made(&at, Some(1), "Mine")], ..nothing(None) };
        let error = office.world.push(&by, &push).unwrap_err();
        assert!(error.to_string().contains("read them from the page"), "{error}");
    }
    assert_eq!(office.world.last(), last);
}

/// Scenario: page-steps: Nothing new was read
fn the_same_words_are_no_new_version<S: Store>(world: World<S>) {
    let office = Office::new(world);
    office.read();
    let last = office.world.last();
    office.world.later(5);
    let again = office.try_read(&agent("builder"), false).unwrap();
    assert_eq!((again.version, again.is_new), (Some(Version(1)), false));
    assert_eq!(again.steps.read_by, "people/ben", "it is the version that was there");
    assert_eq!(office.world.last(), last);
    // A line that changes no step is one that a person looked at all the same.
    office.page(PAGE, &format!("{TEXT}\nWe go back if it breaks."));
    let again = office.read();
    assert_eq!((again.version, again.is_new), (Some(Version(2)), true));
}

/// Scenario: page-steps: A yes to the page
fn a_yes_to_the_page_is_none_to_the_steps<S: Store>(world: World<S>) {
    let office = Office::new(world);
    office.read();
    office.world.judge(PAGE, 1, Act::Approve);
    assert_eq!(office.stand(), (None, Some(1)));
    assert_eq!(office.asked(&ana()).len(), 1);
}

/// Scenario: page-steps: The text changes
fn a_changed_text_makes_them_older<S: Store>(world: World<S>) {
    let office = Office::new(world);
    office.read();
    let steps = office.yes(1).approved;
    office.page(PAGE, &TEXT.replace("on a phone", "on two phones"));
    let now = office.steps();
    assert!(now.is_older);
    assert_eq!((now.page.version, now.approved), (Version(2), steps));
    office.read();
    assert!(office.steps().is_older, "nobody decided yet");
    assert!(!office.yes(2).is_older);
}

/// Scenario: page-steps: The list of checks changes
fn a_changed_list_of_checks_makes_them_older<S: Store>(world: World<S>) {
    let office = Office::new(world);
    office.read();
    office.yes(1);
    office.page(NEWS, "What is new.\n\nRelease 13.");
    assert!(!office.steps().is_older, "the place of a result changes with each run");
    office.page(CHECKS, "- The prices are right.\n- The pictures load.");
    assert!(office.steps().is_older);
}

/// Scenario: page-steps: Only a property changes
fn a_property_or_a_move_does_not<S: Store>(world: World<S>) {
    let office = Office::new(world);
    office.read();
    office.yes(1);
    office.page(
        PAGE,
        &format!("---\nicon: cup\n---\n{}", TEXT.replace("puts everything", "**puts** everything")),
    );
    assert!(!office.steps().is_older);
    office.world.move_page(CHECKS, "checks");
    assert!(!office.steps().is_older);
    office.world.move_page(PAGE, "how-we-release");
    let moved = block_on(office.world.team.steps(&ana(), &key("how-we-release"))).unwrap();
    assert!(!moved.is_older && moved.approved.is_some());
}

/// Scenario: page-steps: A person says no
fn a_no_leaves_the_steps_of_before<S: Store>(world: World<S>) {
    let office = Office::new(world);
    office.read();
    office.yes(1);
    office.page(PAGE, &TEXT.replace("The owner reads", "Ben reads"));
    office.read();
    let after = office.try_decide(&ana(), 2, Verdict::Refuse).unwrap();
    assert_eq!((after.approved.unwrap().version, after.waits, after.is_older), (Version(1), None, false));
    assert!(office.asked(&ana()).is_empty());
    office.page(PAGE, TEXT);
    assert!(office.steps().is_older, "the person saw other words");
}

/// Scenario: page-steps: The text changes before the yes
fn a_text_that_changes_before_the_yes<S: Store>(world: World<S>) {
    let office = Office::new(world);
    office.read();
    office.page(PAGE, &TEXT.replace("everything", "all"));
    let after = office.yes(1);
    assert!(after.is_older);
    assert!(after.approved.unwrap().steps.steps[0].says.contains("everything"));
}

/// Scenario: page-steps: Nobody can know who is meant
fn who_left_does_nothing<S: Store>(world: World<S>) {
    let office = Office::new(world);
    office.member("checker", Stands::Out);
    office.member("builder", Stands::Trial { results: 3 });
    office.member("ben", Stands::Team);
    office.page(PAGE, &format!("{TEXT}5. Ben looks once more"));
    let read = office.read();
    let who: Vec<_> = read.steps.steps.iter().map(|step| step.who.is_some()).collect();
    assert_eq!(who, [true, false, true, true, false], "one is out, and one name is of a person and an agent");
    assert_eq!(read.unsure.iter().map(|one| one.step).collect::<Vec<_>>(), [2, 5]);
}

/// Scenario: page-steps: There is no step, or there are too many
fn only_words_have_steps<S: Store>(world: World<S>) {
    let office = Office::new(world);
    let last = office.page(PAGE, "```\n1. Ana signs it\n```");
    let error = office.try_read(&ben(), false).unwrap_err();
    assert!(error.to_string().contains("no step"), "{error}");
    assert_eq!(office.world.get(PAGE).unwrap().version, last);
    let table = json!({"_artifact": {"title": "T", "body": {"table": {"columns": ["a"], "rows": [["b"]]}}}});
    office.world.put(PAGE, Fact::new(table, Kind::Asserted, Status::Proposed));
    let error = office.try_read(&ben(), false).unwrap_err();
    assert!(error.to_string().contains("Markdown"), "{error}");
    let ask = ReadSteps { key: key("nothing"), saw: None, is_try: true };
    let missing = block_on(office.world.team.read_steps(&ben(), &ask, &Around::default()));
    assert!(matches!(missing, Err(Error::NotFound(_))));
    // One who only reads makes no proposal.
    let sees = who("people/cleo", Role::Read, "page");
    assert!(matches!(office.try_read(&sees, false), Err(Error::Forbidden { .. })));
}

fn a_page_that_moved_on_is_not_read<S: Store>(world: World<S>) {
    let office = Office::new(world);
    office.page(PAGE, &TEXT.replace("The owner reads", "Ben reads"));
    let ask = ReadSteps { key: key(PAGE), saw: Some(Version(1)), is_try: false };
    let read = block_on(office.world.team.read_steps(&ben(), &ask, &around()));
    assert!(matches!(read, Err(Error::Conflict(_))), "{read:?}");
    assert_eq!(office.stand(), (None, None));
}
