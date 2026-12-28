use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{PageStep, State};

use super::*;
use crate::editing::written::{Dice, page};
use crate::testing::{id, key};
use crate::{RunStage, StepStage, links};

const RELEASE: &str = "\
A release brings everything that is finished to the website, in one go. We do it when enough is ready.

### Who does what

- Lead: planner
- Maker: builder
- Tester: checker
- Words: writer
- Owner: Ana

### Steps

1. The maker puts everything together that is finished.
2. The tester tries it on a phone and on a computer, and goes through [What we check](what-we-check.md).
3. Words: writes in plain words what is new, and puts it into [News](../news.md).
4. The owner reads all of it and signs it.
5. The maker puts it live, and looks at the site once more.

### If something breaks

We go back to the release before. Nobody has to ask for that.
";

fn members() -> Vec<Someone> {
    let one = |at: &str, called: &str| Someone { key: key(at), called: called.into() };
    vec![
        one("agents/builder", "builder"),
        one("agents/checker", "checker"),
        one("agents/planner", "planner"),
        one("agents/writer", "writer"),
        one("people/ana", "Ana"),
        one("people/ben", "Ben"),
    ]
}

fn linked(pages: &[(&str, u64, &str)]) -> BTreeMap<String, LinkedPage> {
    let one = |(to, number, text): &(&str, u64, &str)| {
        (to.to_string(), LinkedPage { page: id(*number), text: text.to_string(), of: None })
    };
    pages.iter().map(one).collect()
}

fn usual() -> BTreeMap<String, LinkedPage> {
    linked(&[("what-we-check.md", 1, "- Prices are right."), ("../news.md", 2, "What is new.")])
}

fn read(text: &str) -> StepsRead {
    read_steps(text, &members(), &usual()).unwrap()
}

fn who(step: &PageStep) -> &str {
    step.who.as_ref().map_or("", |who| who.as_str())
}

fn all_who(read: &StepsRead) -> Vec<&str> {
    read.steps.iter().map(who).collect()
}

fn why(read: &StepsRead) -> String {
    read.unsure.iter().map(|one| format!("{}: {}\n", one.step, one.why)).collect()
}

/// Scenario: page-steps: A page with roles and a numbered list
#[test]
fn how_we_release() {
    let read = read(RELEASE);
    let steps: Vec<_> = read.steps.iter().map(|step| (step.title.as_str(), who(step), step.is_yes)).collect();
    assert_eq!(
        steps,
        [
            ("Puts everything together that is finished", "agents/builder", false),
            ("Tries it on a phone and on a computer", "agents/checker", false),
            ("Writes in plain words what is new", "agents/writer", false),
            ("Reads all of it and signs it", "people/ana", true),
            ("Puts it live", "agents/builder", false),
        ]
    );
    let roles: Vec<_> = read.steps.iter().map(|step| step.role.as_deref().unwrap_or("")).collect();
    assert_eq!(roles, ["Maker", "Tester", "Words", "Owner", "Maker"]);
    assert_eq!(read.lead, Some(key("agents/planner")));
    assert_eq!(read.steps[1].uses, Some(id(1)));
    assert_eq!(
        read.steps[1].says,
        "The tester tries it on a phone and on a computer, and goes through What we check."
    );
    assert_eq!((read.steps[2].to.clone(), read.steps[2].uses.clone()), (Some(id(2)), None));
    assert!(read.steps.iter().enumerate().all(|(place, step)| place == 2 || step.to.is_none()));
    assert_eq!(read.from, BTreeSet::from([id(1)]), "words of News change without the steps getting older");
    assert_eq!(why(&read), "");
}

/// Scenario: page-steps: A sentence says where the result goes
#[test]
fn the_place_and_the_page_to_use() {
    for words in ["puts it into", "Puts them in the", "goes to", "put this on"] {
        let read = read(&format!(
            "1. The writer looks at [What we check](what-we-check.md) and {words} [News](../news.md)"
        ));
        assert_eq!((&read.steps[0].uses, &read.steps[0].to), (&Some(id(1)), &Some(id(2))), "{words}");
    }
    let only = read("1. The checker goes through [What we check](what-we-check.md)");
    assert_eq!((&only.steps[0].uses, &only.steps[0].to), (&Some(id(1)), &None));
    let wiki = linked(&[("[[News|our news]]", 2, "")]);
    let read = read_steps("1. writer puts it into [[News|our news]].", &members(), &wiki).unwrap();
    assert_eq!(read.steps[0].to, Some(id(2)));
    assert_eq!(read.steps[0].says, "writer puts it into our news.");
}

#[test]
fn a_link_that_leads_nowhere_is_said() {
    let read = read("1. The writer puts it into [Old news](old.md)");
    assert_eq!(read.steps[0].to, None);
    assert!(why(&read).contains("“Old news”"), "{}", why(&read));
    // An address of the web is a page to look at for people, and not one of ours.
    let web = self::read("1. The writer looks at [the site](https://example.com)");
    assert_eq!(why(&web), "");
}

#[test]
fn a_link_to_a_member_names_them() {
    let mut pages = usual();
    let page = LinkedPage { page: id(9), text: String::new(), of: Some(key("agents/writer")) };
    pages.insert("../agents/writer.md".into(), page);
    let read = read_steps("1. [W](../agents/writer.md) writes it", &members(), &pages).unwrap();
    assert_eq!((who(&read.steps[0]), &read.steps[0].uses), ("agents/writer", &None));
}

/// Scenario: page-steps: The roles stand on another page
#[test]
fn roles_of_another_page() {
    let pages = linked(&[
        ("who.md", 3, "Who we are.\n\n- Tester: checker\n- Maker: writer"),
        ("other.md", 4, "Words"),
    ]);
    let text = "See [Who does what](who.md) and [more](other.md).\n\n- Maker: builder\n\n1. The maker makes it\n2. The tester tries it";
    let read = read_steps(text, &members(), &pages).unwrap();
    assert_eq!(all_who(&read), ["agents/builder", "agents/checker"], "the page itself counts first");
    assert_eq!(read.from, BTreeSet::from([id(3)]));
}

/// Scenario: page-steps: A page without a numbered list
#[test]
fn sentences_that_name_someone() {
    let read = read(
        "# Letters by the writer\n\nWe answer each letter. The writer drafts it. Then Ana reads it and says yes!",
    );
    let says: Vec<_> = read.steps.iter().map(|step| step.says.as_str()).collect();
    assert_eq!(says, ["The writer drafts it.", "Then Ana reads it and says yes!"]);
    assert!(read.steps[1].is_yes);
    // If nobody is named, each sentence is a step for nobody.
    let read = self::read("- Open the shop\n- Count the money. Lock the door.");
    assert_eq!(read.steps.len(), 3);
    assert_eq!(all_who(&read), ["", "", ""]);
}

/// Scenario: page-steps: Nobody can know who is meant
#[test]
fn nobody_is_guessed() {
    let mut two = members();
    two.push(Someone { key: key("agents/ana"), called: "Ana".into() });
    let read = read_steps("1. Ana reads it\n2. Someone reads it\n3. Zoe reads it", &two, &usual()).unwrap();
    assert_eq!(all_who(&read), ["", "", ""]);
    let why = why(&read);
    assert!(why.contains("0: “Ana” can be the person ana or the agent ana:"), "{why}");
    assert!(why.contains("1: ") && why.contains("2: "), "{why}");
    // Of a role too.
    let read = read_steps("- Owner: Ana\n\n1. The owner signs it", &two, &usual()).unwrap();
    assert_eq!((who(&read.steps[0]), read.steps[0].role.as_deref()), ("", Some("Owner")));
    // A role that the page does not fill.
    let read = self::read("- Maker: builder\n\n1. The maker makes it\n2. Tester: tries it");
    assert_eq!((who(&read.steps[1]), read.steps[1].role.as_deref()), ("", Some("Tester")));
    assert_eq!(read.steps[1].title, "Tries it");
}

/// Scenario: page-steps: A person with two names
#[test]
fn a_person_is_found_by_the_names_that_people_write() {
    let person = |name: &str| Someone { key: key(&format!("people/{name}")), called: name.into() };
    let who_of = |text: &str, members: &[Someone]| {
        let read = read_steps(text, members, &usual()).unwrap();
        (all_who(&read).join(" "), read.steps[0].title.clone(), why(&read))
    };
    let mut some = vec![person("ana-berg"), person("zoe-long"), person("ben")];
    for text in ["Ana Berg", "Ana berg", "Ana-berg", "ana-berg", "Ana"] {
        let (who, title, why) = who_of(&format!("1. {text} reads all of it and signs it."), &some);
        assert_eq!((who.as_str(), why.as_str()), ("people/ana-berg", ""), "{text}");
        assert_eq!(title, "Reads all of it and signs it", "{text}");
        let (who, _, why) = who_of(&format!("- Owner: {text}\n\n1. The owner signs it"), &some);
        assert_eq!((who.as_str(), why.as_str()), ("people/ana-berg", ""), "{text}");
    }
    assert_eq!(who_of("1. Zoë Long signs it", &some).0, "people/zoe-long");
    // Others, and words that only begin like a name.
    for text in ["Ana Cole", "Ana-Lena", "Anabel", "Berg", "ana", "Zoë Longfellow"] {
        assert_eq!(who_of(&format!("1. {text} signs it"), &some).0, "", "{text}");
    }
    // Two of one first name are told apart by the other one, and else nobody guesses.
    some.push(person("ana-cole"));
    let (who, _, why) = who_of("1. Ana signs it", &some);
    assert_eq!(who, "");
    assert!(why.contains("“Ana” can be the person ana-berg or the person ana-cole:"), "{why}");
    assert_eq!(who_of("1. Ana Cole signs it", &some).0, "people/ana-cole");
    // Whoever has the name alone is meant by it.
    some.push(person("ana"));
    assert_eq!(who_of("1. Ana signs it", &some).0, "people/ana");
    // An agent is still called by its whole name.
    some.push(Someone { key: key("agents/tea-helper"), called: "tea-helper".into() });
    assert_eq!(who_of("1. Tea is made", &some).0, "");
}

#[test]
fn only_whole_names_are_names() {
    let read = read(
        "- Words: writer\n\n1. The rewriter says it in plain words\n2. The writer-in-chief looks\n3. ana looks\n4. Writer looks, then Ana\n5. The words are read",
    );
    assert_eq!(all_who(&read), ["", "", "", "agents/writer", "agents/writer"], "{}", why(&read));
}

/// Scenario: page-steps: An agent should sign
#[test]
fn an_agent_never_signs() {
    let read = read("1. The checker approves it\n2. Ana approves it\n3. Someone signs it\n4. Ana designs it");
    let yes: Vec<_> = read.steps.iter().map(|step| step.is_yes).collect();
    assert_eq!(yes, [false, true, true, false]);
    let said = why(&read);
    assert!(said.contains("0: checker is an agent, and only a person gives a yes"), "{said}");
}

/// Scenario: page-steps: What a person reads has no address
#[test]
fn what_people_read_has_no_address() {
    let mut two = members();
    two.push(Someone { key: key("agents/ana"), called: "Ana".into() });
    let mut said = Vec::new();
    for text in [
        "1. Ana reads it\n2. The checker signs it\n3. Someone `calls` it",
        "- Maker: builder\n\n1. The maker makes it\n2. Tester: tries it",
        "1. The writer puts it into [Old `news`](old.md)",
        "1. The writer reads [News](../news.md) and [What we check](what-we-check.md)",
        "1. The writer runs it\n\n   ```\n   make\n   ```",
    ] {
        let read = read_steps(text, &two, &usual()).unwrap();
        assert!(!read.unsure.is_empty(), "{text}");
        said.extend(read.unsure.into_iter().map(|one| one.why));
    }
    said.push(read_steps("# Only a heading", &two, &usual()).unwrap_err());
    for one in said {
        assert!(!one.contains(['`', '/']), "{one}");
    }
}

/// Scenario: page-steps: There is no step, or there are too many
#[test]
fn what_to_change_in_the_text() {
    let refused = |text: &str| read_steps(text, &members(), &usual()).unwrap_err();
    for none in [
        "",
        "# Only a heading",
        "---\ntitle: Ana\n---\n",
        "```\n1. Ana does it\n```",
        "> [!live] journal\n> Ana",
        "> [!question] Does Ana sign?",
    ] {
        let problem = refused(none);
        assert!(
            problem.contains("no step in this text yet")
                && problem.contains("write what is done first, and what then"),
            "{none}: {problem}"
        );
    }
    let many = |count: usize| "1. Ana does it\n".repeat(count);
    assert!(refused(&many(21)).contains("21 steps"));
    assert_eq!(read(&many(20)).steps.len(), 20);
    let long = refused(&format!("1. Fine\n2. {}", "x".repeat(2_001)));
    assert!(long.contains("step 2") && long.contains("2000"), "{long}");
}

/// Scenario: page-steps: Nobody signs
#[test]
fn that_nobody_signs_is_said() {
    let german = "1. The writer schreibt es\n2. Ana unterschreibt es";
    let agent = "1. The writer writes it\n2. The checker signs it";
    for text in [german, agent] {
        let said = nobody_signs(&read(text).steps).unwrap_or_default();
        assert!(said.contains("Nobody signs") && said.contains("without a yes"), "{text}: {said}");
    }
    assert_eq!(nobody_signs(&read(RELEASE).steps), None);
}

#[test]
fn another_person_in_a_role_makes_the_steps_older() {
    assert!(!same_words("Who we are.\n\n- Owner: Ana", "Who we are.\n\n- Owner: Ben"));
}

#[test]
fn what_stands_below_an_item_belongs_to_it() {
    let read = read(
        "1. The maker opens it:\n   - first the door\n   1. then the window\n2. Ana looks\n\nText.\n\n3. Ben closes it\n\n> [!note] Also\n> 1. The writer tells it\n\n> 1. Ana was quoted",
    );
    let says: Vec<_> = read.steps.iter().map(|step| step.says.as_str()).collect();
    assert_eq!(
        says,
        [
            "The maker opens it: first the door then the window",
            "Ana looks",
            "Ben closes it",
            "The writer tells it"
        ]
    );
}

/// The app fills a live part, and a question is no order. Neither says what is done, wherever it stands.
#[test]
fn a_live_part_is_never_a_part_of_a_step() {
    for not in ["> [!live] journal\n> SECRET", "> [!live]\n> SECRET", "> [!question]- Why?\n> SECRET"] {
        let inside = not.replace("> ", "   > ");
        let read = read(&format!("1. The maker opens it\n\n{inside}\n2. Ana looks\n\n{not}"));
        let says: Vec<_> = read.steps.iter().map(|step| step.says.as_str()).collect();
        assert_eq!(says, ["The maker opens it", "Ana looks"]);
    }
    let read = read("1. The maker opens it\n\n   > [!note] Slowly\n   > and with care\n2. Ana looks");
    assert_eq!(read.steps[0].says, "The maker opens it Slowly and with care");
    assert!(!why(&read).contains("left out"), "the mark is no word that is missing");
}

#[test]
fn code_in_a_step_is_said_to_be_missing() {
    let read = read(
        "1. The maker runs `make all` and <!-- does it twice --> looks\n\n   ```sh\n   rm -r old\n   ```\n2. Ana looks",
    );
    assert_eq!(read.steps[0].says, "The maker runs make all and looks");
    assert!(why(&read).contains("0: ") && why(&read).contains("left out"), "{}", why(&read));
}

#[test]
fn a_block_of_code_in_a_step_is_said_to_be_missing() {
    let read = read("1. The maker runs this:\n\n   ```sh\n   rm -r old\n   ```\n2. Ana looks");
    assert_eq!(read.steps[0].says, "The maker runs this:");
    assert!(why(&read).starts_with("0: ") && why(&read).contains("left out"), "{}", why(&read));
}

#[test]
fn the_name_of_a_page_names_nobody_and_signs_nothing() {
    let pages = linked(&[("a.md", 1, "")]);
    let read = read_steps("1. [What Ana signs](a.md) is read by the writer", &members(), &pages).unwrap();
    assert_eq!((who(&read.steps[0]), read.steps[0].is_yes), ("agents/writer", false));
    assert_eq!(why(&read), "");
}

#[test]
fn a_title_is_short_and_the_sentence_stays_whole() {
    let read = read(
        "1. Ana: reads every single word of the long letter that came this morning\n2. Then Ana reads it. Twice\n3. Ana",
    );
    let titles: Vec<_> = read.steps.iter().map(|step| step.title.as_str()).collect();
    assert_eq!(titles, ["Reads every single word of the long letter…", "Then Ana reads it", "Ana"]);
    assert!(read.steps[0].says.ends_with("this morning"));
}

/// Scenario: page-steps: Random pages
#[test]
fn random_pages() {
    const MORE: &[&str] = &[
        "- Tester: checker\n- Owner: Ana",
        "1. The tester tries [it](what-we-check.md), and puts it into [News](../news.md).\n2. Ana signs `it`",
        "1. a\n   1. b\n      ~~~~\n      SECRET\n      ~~~~\n   - c\n2. Ana 茶 signs",
        // A page can leave a fence of the other kind open, and then this would be its end.
        "~~~~\n1. SECRET Ana\n~~~~",
        "1. The maker opens it\n\n   > [!live] journal\n   > SECRET\n2. Ana looks",
        "> [!live] journal\n> 1. SECRET Ana",
        "[[News]] and [[What|we]] check. The writer… goes to [[News]]",
    ];
    let mut dice = Dice(0x5eed_1234_5678_9abc);
    let mut found = 0;
    for _ in 0..4_000 {
        let mut text = page(&mut dice);
        for _ in 0..dice.below(4) {
            text.push_str("\n\n");
            text.push_str(dice.of(MORE));
        }
        let pages = links(&text).into_keys().enumerate().map(|(at, to)| {
            (to, LinkedPage { page: id(at as u64 + 1), text: "- Maker: builder".into(), of: None })
        });
        let pages = pages.collect();
        let Ok(read) = read_steps(&text, &members(), &pages) else { continue };
        assert_eq!(read_steps(&text, &members(), &pages).as_ref(), Ok(&read));
        found += read.steps.len();
        assert!((1..=20).contains(&read.steps.len()));
        let letters = |text: &str| text.chars().filter(|letter| letter.is_alphanumeric()).collect::<String>();
        for step in &read.steps {
            assert!(!step.says.contains("SECRET"), "{text}\n{step:?}");
            assert!(!step.title.is_empty() && step.title.chars().count() <= 48, "{step:?}");
            assert!(!step.is_yes || !who(step).starts_with("agents/"), "{step:?}");
            for word in step.says.split_whitespace().map(letters) {
                assert!(letters(&text).contains(&word), "{word}: {text}\n{step:?}");
            }
        }
        assert!(read.unsure.iter().all(|one| one.step < read.steps.len()));
        assert!(same_words(&text, &text));
    }
    assert!(found > 5_000, "{found}");
}

#[test]
fn only_words_make_steps_older() {
    let page = "---\nprice: 1\nicon: cup\n---\n# How\n\n1. Ana [reads](a.md) it\n\n- a\n";
    for same in [
        "# How\n\n1. Ana [reads](a.md) it\n\n- a\n",
        "---\nprice: 2\n---\n# How\n\n1. **Ana** [reads](a.md)\n   it\n\n\n* a",
        "How\n===\n\n1. Ana [reads](a.md \"Title\") it\n\n- a",
    ] {
        assert!(same_words(page, same), "{same}");
    }
    for other in [
        "# How\n\n1. Ben [reads](a.md) it\n\n- a\n",
        "# How\n\n1. Ana [reads](b.md) it\n\n- a\n",
        "# How\n\n- Ana [reads](a.md) it\n\n- a\n",
        "# How\n\n1. Ana [reads](a.md) it\n\n- a\n- b\n",
        "# How\n\n1. Ana [reads](a.md) it\n\n- a\n\n```\nb\n```\n",
        "# How\n\n1. Ana [reads](a.md) it\n2. a\n",
        "",
    ] {
        assert!(!same_words(page, other), "{other}");
    }
}

#[test]
fn a_number_before_a_line_makes_it_a_step() {
    assert!(!same_words("1. Ana reads it", "- Ana reads it"));
    assert!(same_words("1. Ana reads it", "2. Ana reads it"));
}

#[test]
fn a_return_opens_all_up_to_now() {
    assert_eq!(opened_again(3, 1), Some(1..=3));
    assert_eq!(opened_again(1, 0), Some(0..=1));
    assert_eq!(opened_again(2, 2), None);
    assert_eq!(opened_again(1, 4), None);
}

#[test]
fn what_the_list_says() {
    let (agent, person) = (key("agents/writer"), key("people/ana"));
    let going = |stage, who| work_stage(RunStage::Going, Some((stage, who)));
    for stage in [StepStage::Ready, StepStage::Claimed, StepStage::Blocked] {
        assert_eq!(going(stage, Some(&agent)), WorkStage::Running, "{stage:?}");
        assert_eq!(going(stage, Some(&person)), WorkStage::WaitsForAPerson, "{stage:?}");
    }
    for stage in [StepStage::Waiting, StepStage::Undecided] {
        assert_eq!(going(stage, Some(&agent)), WorkStage::WaitsForAPerson, "{stage:?}");
    }
    assert_eq!(going(StepStage::Ready, None), WorkStage::WaitsForAPerson, "a person must choose");
    assert_eq!(work_stage(RunStage::Kept, None), WorkStage::Done);
    assert_eq!(work_stage(RunStage::Skipped, None), WorkStage::Done);
    assert_eq!(work_stage(RunStage::Stopped, Some((StepStage::Dropped, Some(&agent)))), WorkStage::Stopped);
}

#[test]
fn a_yes_is_about_what_came_since_the_last_one() {
    let step = |is_yes, is_left_out| Signs { is_yes, is_left_out };
    let (work, yes) = (step(false, false), step(true, false));
    let all = [work, yes, work, yes];
    assert_eq!([0, 1, 2, 3].map(|at| signed_at(&all, at)), [Some(1), Some(3), Some(3), None]);
    let first_left_out = [work, step(true, true), work, yes];
    assert_eq!(signed_at(&first_left_out, 0), Some(3), "nobody gave the first one");
    assert_eq!(signed_at(&[step(false, true), yes], 0), None, "it made no result");
    assert_eq!(signed_at(&[work, step(true, true)], 0), None);
    assert_eq!(signed_at(&all, 4), None);

    let dropped = State::Dropped("Nobody asked".into());
    assert!(
        step_is_over(&State::Done, false)
            && step_is_over(&dropped, false)
            && step_is_over(&State::Open, true)
    );
    assert!(!step_is_over(&State::Open, false) && !is_left_out(&State::Done, false));
    assert!(is_left_out(&dropped, false) && is_left_out(&State::Done, true));
}

#[test]
fn a_run_of_older_steps_is_counted_by_its_sentence() {
    let now = read(RELEASE).steps;
    assert_eq!(counted_at(1, &now[1], &now), Some(1));
    assert_eq!(counted_at(0, &now[1], &now), Some(1), "a step was put before it");
    let other = PageStep { says: "The tester guesses.".into(), ..now[1].clone() };
    assert_eq!(counted_at(1, &other, &now), None);
    // Two steps can have the same sentence.
    let twice = [now[0].clone(), now[1].clone(), now[0].clone()];
    assert_eq!(counted_at(2, &now[0], &twice), Some(2));
}
