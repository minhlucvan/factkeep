//! What a person looks at first, and who did what. Both are worked out, and nobody can write them.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::collections::BTreeMap;

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use common::{World, agent, ana, at, block_on, done, key, made, new, nothing, who};
use factkeep_contract::{
    Act, Artifact, At, Author, Body, Bytes, CommitId, Dependency, Expected, Fact, File, Folder, FromFile,
    Key, Kind, Part, Status, Store, Version, Write, is_views,
};
use factkeep_team::Error;
use factkeep_team::files::Hash;
use factkeep_team::shapes::{
    Answer, Ask, AskPage, Beginning, Did, FolderSoFar, GiveUp, Journal, JournalAsk, Judged, Made, NewTask,
    News, PlaybooksAsk, Push, Reply, Role, SeenBy, Today, Wants, Who,
};
use serde_json::json;

over_both! {
    today_has_three_parts
    a_folder_is_one_line
    what_all_agents_work_by_waits_for_a_yes
    a_folder_that_brings_the_handbook_is_one_line
    the_number_of_a_folder_stays_the_same
    an_approved_page_that_changed_waits
    ones_own_change_is_for_others_to_look_at
    what_a_folder_or_nobody_known_wrote_is_no_change_of_ones_own
    what_came_from_the_folder_is_known
    what_went_to_the_trash_says_so
    the_trash_is_never_told_by_a_task
    how_a_collection_is_shown_is_no_page
    the_journal_calls_the_pages_of_a_folder_as_today_does
    what_an_earlier_keeper_brought_still_came_from_the_folder
    someone_who_only_writes_has_nothing_to_approve
    what_one_has_seen_is_new_for_the_other
    an_answer_is_news_for_whoever_asked
    what_is_refused_waits_no_more
    what_a_person_decided_is_no_news_to_them
    what_the_folder_carried_says_so
    a_new_space_says_how_far_it_is
    each_act_is_there_once
    one_commit_of_many_pages_is_one_entry
    whoever_did_nothing_is_not_there
    the_journal_goes_on_where_it_stopped
    only_people_have_a_day
}

fn bo() -> Who {
    who("people/bo", Role::Work, "page")
}

fn seen(upto: CommitId) -> SeenBy {
    SeenBy { upto, ..SeenBy::default() }
}

/// What a page is called where it stands what a person has seen.
fn named<S: Store>(world: &World<S>, name: &str) -> Key {
    let page = block_on(world.store.get_many(&[key(name)], At::Latest)).unwrap().remove(0).unwrap();
    page.id.unwrap().address()
}

fn today<S: Store>(world: &World<S>, who: &Who, seen: &SeenBy) -> Today {
    block_on(world.team.today(who, seen)).unwrap()
}

fn journal<S: Store>(world: &World<S>, by: Option<&str>) -> Journal {
    let ask = JournalAsk { by: by.map(str::to_owned), ..JournalAsk::default() };
    block_on(world.team.journal(&ana(), &ask)).unwrap()
}

fn beginning<S: Store>(world: &World<S>) -> Beginning {
    block_on(world.team.beginning(&ana())).unwrap()
}

fn page<S: Store>(world: &World<S>, who: &Who, name: &str, saw: Option<u64>, text: &str) {
    world.push(who, &Push { artifacts: vec![made(name, saw, text)], ..nothing(None) }).unwrap();
}

/// A result that waits, a question of an agent, and a page that an agent changed. Gives the draft of the result.
fn a_morning<S: Store>(world: &World<S>) -> Dependency {
    page(world, &ana(), "notes/plan", None, "Buy");
    let tasks = world.assign(vec![NewTask { needs_yes: true, ..new("write") }, new("sort")]);
    let held = world.claim_named(&agent("writer"), &tasks[0]).unwrap().held;
    let offer = Push { artifacts: vec![made("notes/offer", None, "Tea")], ..done(&held) };
    let draft = world.push(&agent("writer"), &offer).unwrap().written.remove(0);
    let held = world.claim_named(&agent("sorter"), &tasks[1]).unwrap().held;
    block_on(
        world.team.ask(
            &agent("sorter"),
            &Ask { held, question: "By name or by date?".into(), questions: Vec::new() },
        ),
    )
    .unwrap();
    page(world, &agent("writer"), "notes/plan", Some(1), "Buy tea");
    draft
}

/// Scenario: team-day: Work is finished
fn today_has_three_parts<S: Store>(world: World<S>) {
    let draft = a_morning(&world);
    let shown = today(&world, &ana(), &SeenBy::default());
    let yes: Vec<_> = shown.yes.iter().map(|one| (one.kind, one.what.clone(), one.by.as_deref())).collect();
    assert_eq!(yes, [(Wants::Result, draft, Some("agents/writer"))]);
    assert_eq!((shown.yes_total, shown.yes[0].title.as_str()), (1, "notes/offer"));
    assert!(shown.yes[0].task.is_some());
    assert_eq!((shown.questions_total, shown.questions[0].title.as_str()), (1, "Do sort"));
    let [News::Page { page: changed, by, .. }] = shown.news.as_slice() else { panic!("{:?}", shown.news) };
    assert_eq!((changed, by.as_deref()), (&at("notes/plan", 2), Some("agents/writer")));

    // An approved page that changed waits too.
    world.judge("notes/plan", 2, Act::Approve);
    page(&world, &agent("writer"), "notes/plan", Some(2), "Buy more tea");
    for (name, kind) in [("agents/sorter", Wants::Agent), ("shop/playbooks/win", Wants::Playbook)] {
        world.put(name, Fact::new(made(name, None, "x").artifact, Kind::Derived, Status::Proposed));
        let shown = today(&world, &ana(), &SeenBy::default());
        assert!(shown.yes.iter().any(|one| one.kind == kind && one.what.key.as_str() == name), "{shown:?}");
    }
    let shown = today(&world, &ana(), &SeenBy::default());
    assert!(shown.yes.iter().any(|one| one.kind == Wants::Page && one.what == at("notes/plan", 3)));
    assert_eq!((shown.yes_total, shown.news_total), (4, 0), "each stands in one part");
}

/// Suggests what comes in from the folder, and who keeps it in step.
fn rule<S: Store>(world: &World<S>, by: &str) -> Version {
    let part = Part { path: "Notes".into(), to: key("notes"), files: 3_000 };
    let rule = Folder { parts: vec![part], out: Vec::new(), held: None, office: false, kept_by: key(by) };
    world.put("sys/folders/shop", Fact::new(rule.to_value(), Kind::Derived, Status::Proposed))
}

/// Commits pages as one round of a folder does.
fn round<S: Store>(world: &World<S>, pages: impl Iterator<Item = (String, String, Option<Version>)>) {
    round_by(world, &Author { agent: Some("agents/admin".into()), ..Author::default() }, pages);
}

fn round_by<S: Store>(
    world: &World<S>,
    by: &Author,
    pages: impl Iterator<Item = (String, String, Option<Version>)>,
) {
    let write = |(name, text, saw): (String, String, Option<Version>)| {
        let file = FromFile {
            folder: key("sys/folders/shop"),
            path: format!("{name}.md"),
            sha256: Hash::of(text.as_bytes()).to_string(),
        };
        // A small file that is no Markdown lies in the fact as Base64.
        let body = if name.ends_with(".txt") {
            let bytes = Bytes::Base64(BASE64_STANDARD.encode(&text));
            Body::File(File { name: "a.txt".into(), media: "text/plain".into(), bytes })
        } else {
            Body::Markdown(text)
        };
        let page = Artifact {
            title: name.clone(),
            body,
            cites: Vec::new(),
            from_file: Some(file),
            trashed: false,
            asks: None,
        };
        let write = Write::new(key(&name), Fact::new(page.to_value(), Kind::Extracted, Status::Proposed));
        (Expected { key: write.key.clone(), version: saw }, write)
    };
    let (expected, writes) = pages.map(write).unzip();
    block_on(world.store.commit(writes, expected, by.clone())).unwrap();
}

/// Scenario: decide-today: A page that all agents work by is proposed
fn what_all_agents_work_by_waits_for_a_yes<S: Store>(world: World<S>) {
    let rules = ["handbook/prices", "how-we-work", "policies/travel", "shop/how-we-work"];
    for name in rules.into_iter().chain(["shop/plan", "types/tea"]) {
        page(&world, &agent("writer"), name, None, "Tea");
    }
    let waits = |who: &Who| -> Vec<(Wants, String)> {
        let shown = today(&world, who, &SeenBy::default());
        assert_eq!(shown.yes_total, shown.yes.len());
        let mut all: Vec<_> = shown.yes.into_iter().map(|one| (one.kind, one.what.key.to_string())).collect();
        all.sort();
        all
    };
    assert_eq!(waits(&ana()), rules.map(|name| (Wants::Rule, name.to_owned())));
    assert_eq!(waits(&bo()), []);
    let person = block_on(world.team.inbox(&ana())).unwrap().person.unwrap();
    assert_eq!(person.needs_yes_total, 4, "every count follows the same rule");
    world.judge("handbook/prices", 1, Act::Approve);
    world.judge("policies/travel", 1, Act::Refuse);
    trash(&world, &agent("writer"), "how-we-work");
    assert_eq!(waits(&ana()), [(Wants::Rule, "shop/how-we-work".to_owned())]);
    page(&world, &agent("writer"), "handbook/prices", Some(1), "Coffee");
    page(&world, &agent("writer"), "policies/travel", Some(1), "By train");
    let now: BTreeMap<_, _> = waits(&ana()).into_iter().map(|(kind, name)| (name, kind)).collect();
    assert_eq!((now["handbook/prices"], now["policies/travel"], now.len()), (Wants::Page, Wants::Rule, 3));
}

/// Scenario: decide-today: A folder brings a whole handbook
fn a_folder_that_brings_the_handbook_is_one_line<S: Store>(world: World<S>) {
    rule(&world, "agents/admin");
    world.judge("sys/folders/shop", 1, Act::Approve);
    round(&world, (0..300).map(|one| (format!("handbook/{one}"), format!("Page {one}"), None)));
    let bo = who("people/bo", Role::Approve, "page");
    let shown = today(&world, &bo, &SeenBy::default());
    assert_eq!((shown.yes_total, shown.news_total), (0, 1));
    page(&world, &agent("writer"), "handbook/7", Some(1), "Other words");
    let shown = today(&world, &bo, &SeenBy::default());
    assert_eq!((shown.yes_total, &shown.yes[0].what), (1, &at("handbook/7", 2)));
}

/// Scenario: team-day: A folder came in
fn a_folder_is_one_line<S: Store>(world: World<S>) {
    // Its rule waits for a yes.
    rule(&world, "agents/admin");
    let shown = today(&world, &ana(), &SeenBy::default());
    assert_eq!((shown.yes_total, shown.yes[0].kind, shown.yes[0].title.as_str()), (1, Wants::Folder, "shop"));
    world.judge("sys/folders/shop", 1, Act::Approve);
    assert_eq!(today(&world, &ana(), &SeenBy::default()).yes_total, 0);
    for part in 0..3 {
        round(
            &world,
            (0..1_000).map(|number| {
                let end = if number == 7 { ".txt" } else { "" };
                (format!("notes/{part}-{number}{end}"), format!("Page {number}"), None)
            }),
        );
    }
    let shown = today(&world, &who("people/bo", Role::Approve, "page"), &SeenBy::default());
    assert_eq!((shown.yes_total, shown.news_total), (0, 1));
    let [News::Folder { folder, pages, .. }] = shown.news.as_slice() else { panic!("{:?}", shown.news) };
    assert_eq!((folder, *pages), (&key("sys/folders/shop"), 3_000));
    // A page that was here before is told apart from one that is new.
    round(&world, [("notes/0-0".into(), "Other words".into(), Some(Version(1)))].into_iter());
    let shown = today(&world, &who("people/bo", Role::Approve, "page"), &seen(shown.upto));
    let [News::Folder { pages, changed, .. }] = shown.news.as_slice() else { panic!("{:?}", shown.news) };
    assert_eq!((*pages, *changed), (1, 1));
}

/// Scenario: team-day: The number of a folder stays the same
fn the_number_of_a_folder_stays_the_same<S: Store>(world: World<S>) {
    page(&world, &ana(), "agents/admin", None, "Looks after the space");
    rule(&world, "agents/admin");
    world.judge("sys/folders/shop", 1, Act::Approve);
    let before = today(&world, &ana(), &SeenBy::default()).upto;
    round(&world, (0..6).map(|n| (format!("notes/{n}"), "One".into(), None)));
    // How many it brought, how many of them were here before, and what the steps say.
    let line = |seen: &SeenBy| {
        let news = today(&world, &ana(), seen).news;
        let mut lines = news.iter().filter_map(|one| match one {
            News::Folder { pages, changed, trashed, .. } => Some((*pages, *changed, *trashed)),
            _ => None,
        });
        let line = lines.next();
        assert!(lines.next().is_none(), "{news:?}");
        line
    };
    let steps = || block_on(world.team.beginning(&ana())).unwrap().folders[0].pages;
    let mut looked = seen(before);
    assert_eq!((line(&looked), steps()), (Some((6, 0, 0)), 6));
    // Opened, approved, changed by the folder after the yes, changed by this person, and changed by the folder.
    let open = |looked: &mut SeenBy, name: &str| {
        looked.pages.insert(named(&world, name), today(&world, &ana(), &SeenBy::default()).upto);
    };
    open(&mut looked, "notes/0");
    assert_eq!(line(&looked), Some((6, 0, 0)), "it was opened");
    world.judge("notes/1", 1, Act::Approve);
    assert_eq!(line(&looked), Some((6, 0, 0)), "it was approved");
    round(&world, [("notes/1".into(), "Two".into(), Some(Version(1)))].into_iter());
    let waits = today(&world, &ana(), &looked).yes;
    assert!(waits.iter().any(|one| one.what == at("notes/1", 2)), "{waits:?}");
    assert_eq!(line(&looked), Some((6, 0, 0)), "it waits for a yes");
    page(&world, &ana(), "notes/2", Some(1), "Two");
    assert_eq!((line(&looked), steps()), (Some((6, 0, 0)), 6), "this person changed it");
    round(&world, [("notes/3".into(), "Two".into(), Some(Version(1)))].into_iter());
    assert_eq!(line(&looked), Some((6, 0, 0)), "it came and changed before anyone looked");
    trash(&world, &ana(), "notes/2");
    assert_eq!((line(&looked), steps()), (Some((5, 0, 0)), 5), "it is in the trash");
    // Nothing of it is new any more.
    for n in [3, 4, 5] {
        open(&mut looked, &format!("notes/{n}"));
    }
    assert_eq!(line(&looked), None);
    // After a look at all of it, only what comes next counts.
    let looked = seen(today(&world, &ana(), &SeenBy::default()).upto);
    round(&world, [("notes/4".into(), "Two".into(), Some(Version(1)))].into_iter());
    round(&world, [("notes/6".into(), "One".into(), None)].into_iter());
    assert_eq!((line(&looked), steps()), (Some((2, 1, 0)), 6));
}

/// Scenario: team-day: An approved page changed
fn an_approved_page_that_changed_waits<S: Store>(world: World<S>) {
    rule(&world, "agents/admin");
    world.judge("sys/folders/shop", 1, Act::Approve);
    round(&world, [("notes/a".into(), "One".into(), None)].into_iter());
    world.judge("notes/a", 1, Act::Approve);
    round(&world, [("notes/a".into(), "Two".into(), Some(Version(1)))].into_iter());
    // Also from who keeps the folder. That can be an agent, and it says itself which bytes the file has.
    let shown = today(&world, &ana(), &SeenBy::default());
    assert_eq!((shown.yes[0].kind, &shown.yes[0].what), (Wants::Page, &at("notes/a", 2)));
    assert_eq!(shown.news_total, 0, "it is no line of the folder");
    page(&world, &agent("writer"), "notes/a", Some(2), "Three");
    let shown = today(&world, &ana(), &SeenBy::default());
    assert_eq!((shown.yes[0].kind, &shown.yes[0].what), (Wants::Page, &at("notes/a", 3)));
    // The bytes of the file again, but from someone who does not keep the folder.
    page(&world, &agent("writer"), "notes/a", Some(3), "Two");
    let shown = today(&world, &ana(), &SeenBy::default());
    assert_eq!((shown.yes[0].kind, &shown.yes[0].what), (Wants::Page, &at("notes/a", 4)));
    let shown = today(&world, &bo(), &SeenBy::default());
    assert!(matches!(shown.news.as_slice(), [News::Page { .. }]), "{shown:?}");
}

/// Scenario: team-day: A person changed what they approved
fn ones_own_change_is_for_others_to_look_at<S: Store>(world: World<S>) {
    let cy = who("people/cy", Role::Approve, "page");
    let asked = |who: &Who| today(&world, who, &SeenBy::default()).yes_total;
    page(&world, &agent("writer"), "notes/a", None, "One");
    world.judge("notes/a", 1, Act::Approve);
    page(&world, &ana(), "notes/a", Some(1), "Two");
    page(&world, &ana(), "notes/a", Some(2), "Three");
    assert_eq!((asked(&ana()), asked(&cy)), (0, 1));
    let shown = today(&world, &ana(), &SeenBy::default());
    assert!(shown.news.is_empty(), "one's own change is no news");
    // It is told apart from what asks for a yes, and only to this person.
    let own = |who: &Who| {
        let shown = today(&world, who, &SeenBy::default());
        let own: Vec<_> = shown.own.iter().map(|one| one.what.clone()).collect();
        assert_eq!(own.len(), shown.own_total);
        own
    };
    assert_eq!((own(&ana()), own(&cy)), (vec![at("notes/a", 3)], vec![]));
    page(&world, &agent("writer"), "notes/b", None, "One");
    world.judge("notes/b", 1, Act::Approve);
    page(&world, &ana(), "notes/b", Some(1), "Two");
    assert_eq!(own(&ana()), [at("notes/a", 3), at("notes/b", 2)], "the oldest first");
    world.judge("notes/b", 2, Act::Approve);
    assert_eq!(own(&ana()), [at("notes/a", 3)], "a yes ends it");
    // Someone else in between, and then the person again: they did not write all of it.
    page(&world, &bo(), "notes/a", Some(3), "Four");
    page(&world, &ana(), "notes/a", Some(4), "Five");
    assert_eq!((asked(&ana()), asked(&cy)), (1, 1));
    assert!(own(&ana()).is_empty(), "it asks now, and is not told twice");
    // Whoever changed it did not approve it.
    world.judge("notes/a", 5, Act::Approve);
    page(&world, &cy, "notes/a", Some(5), "Six");
    assert_eq!((asked(&ana()), asked(&cy)), (1, 1));
}

/// Scenario: page-editing: A change is not surely their own
fn what_a_folder_or_nobody_known_wrote_is_no_change_of_ones_own<S: Store>(world: World<S>) {
    let asked = || today(&world, &ana(), &SeenBy::default()).yes_total;
    // The program of the folder works under the name of the person who approves.
    rule(&world, "people/ana");
    world.judge("sys/folders/shop", 1, Act::Approve);
    let ana_ = Author { person: Some("people/ana".into()), ..Author::default() };
    round_by(&world, &ana_, [("notes/a".into(), "One".into(), None)].into_iter());
    world.judge("notes/a", 1, Act::Approve);
    page(&world, &ana(), "notes/a", Some(1), "Two");
    assert_eq!(asked(), 0, "this one is theirs");
    round_by(&world, &ana_, [("notes/a".into(), "Three".into(), Some(Version(2)))].into_iter());
    assert_eq!(asked(), 1, "the folder brought this one");
    world.judge("notes/a", 3, Act::Approve);
    round_by(&world, &Author::default(), [("notes/a".into(), "Four".into(), Some(Version(3)))].into_iter());
    page(&world, &ana(), "notes/a", Some(4), "Five");
    assert_eq!(asked(), 1, "nobody knows who wrote version 4");
}

/// Scenario: page-editing: The folder brings a change
fn what_came_from_the_folder_is_known<S: Store>(world: World<S>) {
    rule(&world, "agents/admin");
    world.judge("sys/folders/shop", 1, Act::Approve);
    round(&world, [("notes/a".into(), "One".into(), None)].into_iter());
    page(&world, &ana(), "notes/a", Some(1), "Two");
    round(&world, [("notes/a".into(), "Three".into(), Some(Version(2)))].into_iter());
    // The bytes of the file, by someone who does not keep the folder.
    page(&world, &agent("writer"), "notes/a", Some(3), "Three");
    let history = block_on(world.store.history(&[key("notes/a")], At::Latest)).unwrap().remove(0);
    let brought = block_on(world.team.brought(&history)).unwrap();
    let folder = key("sys/folders/shop");
    assert_eq!(brought.into_iter().collect::<Vec<_>>(), [(Version(1), folder.clone()), (Version(3), folder)]);
}

/// Someone moves a page to the trash, and what it holds stays.
fn trash<S: Store>(world: &World<S>, who: &Who, name: &str) {
    let old = world.get(name).unwrap();
    let artifact = Artifact { trashed: true, ..Artifact::read(&old.fact).unwrap().unwrap() }.to_value();
    let made = Made { key: key(name), saw: Some(old.version), artifact };
    world.push(who, &Push { artifacts: vec![made], ..nothing(None) }).unwrap();
}

/// Scenario: trash: An approved page goes to the trash
fn what_went_to_the_trash_says_so<S: Store>(world: World<S>) {
    let writer = agent("writer");
    for name in ["notes/a", "notes/b"] {
        page(&world, &writer, name, None, "One");
    }
    world.judge("notes/a", 1, Act::Approve);
    world
        .put("shop/playbooks/win", Fact::new(made("w", None, "x").artifact, Kind::Derived, Status::Proposed));
    for name in ["notes/a", "notes/b", "shop/playbooks/win"] {
        trash(&world, &writer, name);
    }
    let shown = today(&world, &ana(), &SeenBy::default());
    let yes: Vec<_> = shown.yes.iter().map(|one| (one.kind, one.what.clone(), one.trashed)).collect();
    assert_eq!(yes, [(Wants::Page, at("notes/a", 2), true)], "what nobody approved needs no yes to go");
    let mut news: Vec<_> = shown
        .news
        .iter()
        .map(|one| match one {
            News::Page { page, trashed, .. } => (page.key.as_str(), *trashed),
            other => panic!("{other:?}"),
        })
        .collect();
    news.sort_unstable();
    assert_eq!(news, [("notes/b", true), ("shop/playbooks/win", true)]);
    let ask = PlaybooksAsk { scope: None };
    assert!(block_on(world.team.playbooks(&ana(), &ask)).unwrap().playbooks.is_empty());
    let shown = journal(&world, None).entries;
    let of_b = shown.iter().filter(|one| one.pages[0].key.as_str() == "notes/b");
    assert_eq!(of_b.map(|one| one.trashed).collect::<Vec<_>>(), [true, false]);

    world.judge("notes/a", 2, Act::Approve);
    assert_eq!(today(&world, &ana(), &SeenBy::default()).yes_total, 0);
    page(&world, &writer, "notes/b", Some(2), "Two");
    let shown = journal(&world, None).entries;
    assert!(!shown[0].trashed, "it came back");
}

/// Of a folder, the line says how many. In the journal, what went to the trash stands apart from what changed.
fn the_trash_is_never_told_by_a_task<S: Store>(world: World<S>) {
    rule(&world, "agents/admin");
    world.judge("sys/folders/shop", 1, Act::Approve);
    round(&world, (0..5).map(|n| (format!("notes/{n}"), "One".into(), None)));
    (0..2).for_each(|n| trash(&world, &agent("writer"), &format!("notes/{n}")));
    trash(&world, &agent("admin"), "notes/2");
    let news = today(&world, &ana(), &SeenBy::default()).news;
    let lines = |news: &[News]| -> usize {
        news.iter()
            .map(|one| match one {
                News::Folder { pages, trashed, .. } => pages * 10 + trashed,
                News::Page { trashed, .. } => usize::from(*trashed),
                other => panic!("{other:?}"),
            })
            .sum()
    };
    // What its keeper did is one line with the number. What someone else did stands alone.
    assert_eq!((news.len(), lines(&news)), (3, 3 * 10 + 1 + 2), "{news:?}");

    // An agent moves pages to the trash as its work, and changes another one.
    let task = world.assign(vec![new("tidy")]).remove(0);
    let held = world.claim_named(&agent("writer"), &task).unwrap().held;
    let old = world.get("notes/3").unwrap();
    let artifact = Artifact { trashed: true, ..Artifact::read(&old.fact).unwrap().unwrap() }.to_value();
    let gone = Made { key: key("notes/3"), saw: Some(old.version), artifact };
    let push = Push { artifacts: vec![gone, made("notes/4", Some(1), "Two")], ..done(&held) };
    world.push(&agent("writer"), &push).unwrap();
    let shown = journal(&world, None).entries;
    let trashed: Vec<_> = shown.iter().filter(|one| one.trashed).flat_map(|one| &one.pages).collect();
    assert_eq!(
        trashed,
        [&at("notes/3", 2), &at("notes/2", 2), &at("notes/1", 2), &at("notes/0", 2)],
        "{shown:?}"
    );
    assert!(shown.iter().any(|one| one.task == Some(task.clone())));
}

/// Scenario: team-day: Someone changes how a collection is shown
fn how_a_collection_is_shown_is_no_page<S: Store>(world: World<S>) {
    let writer = agent("writer");
    let task = world.assign(vec![new("tidy")]).remove(0);
    let held = world.claim_named(&writer, &task).unwrap().held;
    // Of the whole space, and in one commit with a page. No task tells about it, or it could hide there.
    let all = vec![
        made("collection.views", None, "x"),
        made("teas/collection.views", None, "x"),
        made("teas/a", None, "x"),
    ];
    world.push(&writer, &Push { artifacts: all, ..done(&held) }).unwrap();
    page(&world, &writer, "teas/collection.views", Some(1), "y");
    trash(&world, &writer, "teas/collection.views");

    let news = today(&world, &ana(), &SeenBy::default()).news;
    assert!(
        matches!(news.as_slice(), [News::Page { page, .. }] if page.key.as_str() == "teas/a"),
        "{news:?}"
    );
    let shown = journal(&world, None).entries;
    let (views, others): (Vec<_>, Vec<_>) =
        shown.into_iter().partition(|one| one.words.starts_with("changed how"));
    let views: Vec<_> = views
        .iter()
        .map(|one| (one.title.as_str(), one.words.as_str(), one.pages.len(), one.trashed))
        .collect();
    let teas = ("teas", "changed how teas is shown", 0, false);
    assert_eq!(
        views,
        [teas, teas, teas, ("the whole space", "changed how the whole space is shown", 0, false)]
    );
    assert!(others.iter().flat_map(|one| &one.pages).all(|page| !is_views(&page.key)), "{others:?}");
}

/// Scenario: team-day: A folder brought many pages
fn the_journal_calls_the_pages_of_a_folder_as_today_does<S: Store>(world: World<S>) {
    let folders = |world: &World<S>| {
        let shown = journal(world, None).entries.into_iter();
        let told = shown.filter(|one| one.judged.is_none());
        told.map(|one| (one.folder.map(|folder| folder.to_string()), one.pages.len(), one.trashed))
            .collect::<Vec<_>>()
    };
    let shop = || Some("sys/folders/shop".to_owned());
    rule(&world, "agents/admin");
    round(&world, (0..3).map(|n| (format!("notes/{n}"), format!("Page {n}"), None)));
    assert_eq!(folders(&world), [(None, 3, false), (None, 1, false)], "nobody approved the rule");
    world.judge("sys/folders/shop", 1, Act::Approve);
    trash(&world, &agent("admin"), "notes/2");
    // Someone else has the same bytes, and did not bring them from the folder.
    trash(&world, &agent("writer"), "notes/1");
    page(&world, &agent("admin"), "notes/plan", None, "Buy");
    // The oldest is the rule itself.
    let rule = (None, 1, false);
    let expected = [(None, 1, false), (None, 1, true), (shop(), 1, true), (shop(), 3, false), rule];
    assert_eq!(folders(&world), expected);

    // What stands in one commit with another page is not all from the folder.
    let away = |name: &str| {
        let old = world.get(name).unwrap();
        let artifact = Artifact { trashed: true, ..Artifact::read(&old.fact).unwrap().unwrap() }.to_value();
        Made { key: key(name), saw: Some(old.version), artifact }
    };
    let artifacts = vec![away("notes/0"), away("notes/plan")];
    world.push(&agent("admin"), &Push { artifacts, ..nothing(None) }).unwrap();
    assert_eq!(folders(&world)[0], (None, 2, true));
}

/// Else a new keeper would make 3,000 pages new.
fn what_an_earlier_keeper_brought_still_came_from_the_folder<S: Store>(world: World<S>) {
    let came = |world: &World<S>| {
        let news = today(world, &ana(), &SeenBy::default()).news;
        matches!(news.as_slice(), [News::Folder { pages: 2, .. }])
    };
    let pages = |saw| (0..2).map(move |n| (format!("notes/{n}"), format!("Page {n}"), saw));
    round(&world, pages(None));
    assert!(!came(&world), "there is no rule");
    rule(&world, "agents/admin");
    assert!(!came(&world), "nobody approved it");
    world.judge("sys/folders/shop", 1, Act::Approve);
    assert!(came(&world));
    let version = rule(&world, "agents/writer");
    world.judge("sys/folders/shop", version.0, Act::Approve);
    assert!(came(&world));
    world.judge("sys/folders/shop", 1, Act::Refuse);
    assert!(!came(&world), "a person took it back");
}

/// Scenario: team-day: A person decided on it themself
fn what_a_person_decided_is_no_news_to_them<S: Store>(world: World<S>) {
    let news = |who: &Who| today(&world, who, &SeenBy::default()).news_total;
    page(&world, &agent("writer"), "notes/tea", None, "Green");
    page(&world, &agent("writer"), "notes/milk", None, "Sour");
    assert_eq!((news(&ana()), news(&bo())), (2, 2));
    world.judge("notes/tea", 1, Act::Approve);
    world.judge("notes/milk", 1, Act::Refuse);
    assert_eq!((news(&ana()), news(&bo())), (0, 2), "it is still new for the other one");
    // A yes to an older version says nothing about the next one.
    page(&world, &agent("writer"), "notes/milk", Some(1), "Fresh");
    assert_eq!((news(&ana()), news(&bo())), (1, 2));
}

/// Scenario: team-day: The folder carries a change
fn what_the_folder_carried_says_so<S: Store>(world: World<S>) {
    let shop = Some(key("sys/folders/shop"));
    rule(&world, "agents/admin");
    world.judge("sys/folders/shop", 1, Act::Approve);
    round(&world, [("notes/tea".to_owned(), "Green".to_owned(), None)].into_iter());
    world.judge("notes/tea", 1, Act::Approve);
    round(&world, [("notes/tea".to_owned(), "Black".to_owned(), Some(Version(1)))].into_iter());
    let waits = |world: &World<S>| today(world, &ana(), &SeenBy::default()).yes.remove(0);
    assert_eq!((waits(&world).what, waits(&world).folder), (at("notes/tea", 2), shop));
    // What an agent writes itself did not come from there.
    page(&world, &agent("admin"), "notes/tea", Some(2), "White");
    assert_eq!((waits(&world).what, waits(&world).folder), (at("notes/tea", 3), None));
}

/// Scenario: team-day: A new space
fn a_new_space_says_how_far_it_is<S: Store>(world: World<S>) {
    let shop = |approved, pages| FolderSoFar { key: key("sys/folders/shop"), approved, pages };
    assert_eq!(beginning(&world), Beginning::default(), "a space without admin was made in another way");
    page(&world, &ana(), "agents/admin", None, "I help");
    assert_eq!(beginning(&world), Beginning { is_new: true, folders: Vec::new() });
    rule(&world, "agents/admin");
    assert_eq!(beginning(&world).folders, [shop(false, 0)]);
    world.judge("sys/folders/shop", 1, Act::Approve);
    assert_eq!(beginning(&world).folders, [shop(true, 0)]);
    round(&world, (0..3).map(|n| (format!("notes/{n}"), format!("Page {n}"), None)));
    trash(&world, &agent("admin"), "notes/2");
    assert_eq!(beginning(&world).folders, [shop(true, 2)]);
    // A new version of the handbook of admin does not make the space new again.
    page(&world, &ana(), "agents/admin", Some(1), "I help more");
    world.later(14 * 24 * 60);
    assert_eq!(beginning(&world), Beginning::default());
}

/// Scenario: team-day: Someone who cannot say yes
fn someone_who_only_writes_has_nothing_to_approve<S: Store>(world: World<S>) {
    a_morning(&world);
    let shown = today(&world, &bo(), &SeenBy::default());
    assert_eq!((shown.yes_total, shown.yes.len(), shown.questions_total), (0, 0, 1));
    assert_eq!(shown.news_total, 1, "a draft is no page yet, so only the plan is news");
    page(&world, &ana(), "notes/tea", None, "Green");
    world.judge("notes/tea", 1, Act::Approve);
    page(&world, &agent("writer"), "notes/tea", Some(1), "Black");
    let shown = today(&world, &bo(), &SeenBy::default());
    assert_eq!((shown.yes_total, shown.news_total), (0, 2), "what waits for others is news for them");
}

/// Scenario: team-day: Two people
fn what_one_has_seen_is_new_for_the_other<S: Store>(world: World<S>) {
    a_morning(&world);
    page(&world, &agent("writer"), "notes/tea", None, "Green");
    let shown = today(&world, &bo(), &SeenBy::default());
    assert_eq!(today(&world, &bo(), &seen(shown.upto)).news_total, 0);
    assert_eq!(today(&world, &ana(), &SeenBy::default()).news_total, 2);
    let one =
        SeenBy { pages: BTreeMap::from([(named(&world, "notes/plan"), shown.upto)]), ..SeenBy::default() };
    assert_eq!(today(&world, &bo(), &one).news_total, 1, "only this page was seen");
    page(&world, &agent("writer"), "notes/plan", Some(2), "Buy coffee");
    assert_eq!(today(&world, &bo(), &one).news_total, 2);
    assert_eq!(today(&world, &bo(), &seen(shown.upto)).news_total, 1);
    // The store went back to a backup, so what was seen is ahead of it.
    assert_eq!(today(&world, &bo(), &seen(CommitId(9_999))).news_total, 2);
}

fn an_answer_is_news_for_whoever_asked<S: Store>(world: World<S>) {
    page(&world, &ana(), "notes/plan", None, "Buy");
    let ask = AskPage { page: at("notes/plan", 1), agent: key("agents/writer"), question: "Why?".into() };
    block_on(world.team.ask_page(&ana(), &ask)).unwrap();
    let held = world.claim(&agent("writer")).unwrap().held;
    let reply = Reply { held, text: "It is cheap.".into(), rests_on: Vec::new() };
    block_on(world.team.reply(&agent("writer"), &reply)).unwrap();
    let shown = today(&world, &ana(), &SeenBy::default());
    let [News::Answer { by, page, .. }] = shown.news.as_slice() else { panic!("{:?}", shown.news) };
    assert_eq!((by.as_str(), page), ("agents/writer", &at("notes/plan", 1)));
    assert_eq!(today(&world, &ana(), &seen(shown.upto)).news_total, 0);
    let theirs = today(&world, &bo(), &SeenBy::default());
    assert!(matches!(theirs.news.as_slice(), [News::Page { .. }]), "{theirs:?}");
    let told = journal(&world, Some("agents/writer")).entries;
    assert_eq!(told[0].under, Some(key("notes/plan")), "it answered, and finished no other work: {told:?}");
}

fn what_is_refused_waits_no_more<S: Store>(world: World<S>) {
    let draft = a_morning(&world);
    world.judge(draft.key.as_str(), 1, Act::Refuse);
    assert_eq!(today(&world, &ana(), &SeenBy::default()).yes_total, 0);

    // A no that comes after the next task has begun opens nothing, and the person has decided all the same.
    let tasks =
        world.assign(vec![NewTask { needs_yes: true, ..new("cook") }, common::after("serve", &["cook"])]);
    let held = world.claim_named(&agent("cook"), &tasks[0]).unwrap().held;
    let soup = Push { artifacts: vec![made("notes/soup", None, "Hot")], ..done(&held) };
    let draft = world.push(&agent("cook"), &soup).unwrap().written.remove(0);
    assert_eq!(today(&world, &ana(), &SeenBy::default()).yes_total, 1);
    world.judge(draft.key.as_str(), 1, Act::Approve);
    world.claim_named(&agent("waiter"), &tasks[1]).unwrap();
    world.judge("notes/soup", 1, Act::Refuse);
    assert_eq!(world.state(&tasks[0]), factkeep_contract::State::Done);
    assert_eq!(today(&world, &ana(), &SeenBy::default()).yes_total, 0);
}

/// Scenario: team-day: A day of three agents
fn each_act_is_there_once<S: Store>(world: World<S>) {
    let draft = a_morning(&world);
    world.later(7);
    let decided = (world.clock)();
    world.judge(draft.key.as_str(), 1, Act::Refuse);
    let tip = json!({"_tip": {"title": "Ask first", "when": "Always", "do": "Ask", "why": "So", "ends_if": "Never"}});
    let tip = Made { key: key("notes/tips/ask"), saw: None, artifact: tip };
    world.push(&agent("writer"), &Push { artifacts: vec![tip], ..nothing(None) }).unwrap();
    let ask = AskPage { page: at("notes/plan", 2), agent: key("agents/reader"), question: "Why tea?".into() };
    let question = block_on(world.team.ask_page(&ana(), &ask)).unwrap().question;
    let held = world.claim_named(&agent("reader"), &question).unwrap().held;
    let reply = Reply { held, text: "It is cheap.".into(), rests_on: vec![at("notes/plan", 2)] };
    block_on(world.team.reply(&agent("reader"), &reply)).unwrap();

    let shown = journal(&world, None).entries;
    let acts: Vec<_> = shown.iter().map(|one| (one.by.as_str(), one.act, one.title.as_str())).collect();
    assert_eq!(
        acts,
        [
            ("agents/reader", Did::Did, "Why tea?"),
            ("agents/writer", Did::Learned, "Ask first"),
            ("people/ana", Did::Did, "notes/offer"),
            ("agents/writer", Did::Did, "notes/plan"),
            ("agents/sorter", Did::NotSure, "Do sort"),
            ("agents/writer", Did::Did, "Do write"),
            ("people/ana", Did::Did, "notes/plan"),
        ]
    );
    let words = |place: usize| shown[place].words.as_str();
    assert_eq!(
        (words(0), words(2), words(4), words(5)),
        ("It is cheap.", "Not yet", "By name or by date?", "Finished")
    );
    assert_eq!((shown[2].judged, &shown[2].pages), (Some(Judged::Refused), &vec![draft.clone()]));
    assert_eq!(shown[2].at, decided, "this is when the person said so, and not when the page was written");
    assert_eq!(shown[5].pages, [draft], "the page stands with the task that made it");
    assert!(shown[5].task.is_some());

    let theirs = journal(&world, Some("agents/writer")).entries;
    assert_eq!(theirs.len(), 3);
    assert!(theirs.iter().all(|one| one.by == "agents/writer"));

    // A question that was answered was asked all the same.
    let task = shown[4].task.clone().unwrap();
    let saw = world.get(task.as_str()).unwrap().version;
    block_on(
        world
            .team
            .answer(&ana(), &Answer { task, saw, text: "By date".into(), drop: false, answers: Vec::new() }),
    )
    .unwrap();
    let after = journal(&world, Some("agents/sorter")).entries;
    assert_eq!(after, [shown[4].clone()]);
}

fn one_commit_of_many_pages_is_one_entry<S: Store>(world: World<S>) {
    round(&world, (0..100).map(|number| (format!("notes/{number:03}"), format!("Page {number}"), None)));
    let shown = journal(&world, None).entries;
    assert_eq!((shown.len(), shown[0].pages.len(), shown[0].title.as_str()), (1, 100, "notes/000"));
}

/// Scenario: team-day: Nobody did anything
fn whoever_did_nothing_is_not_there<S: Store>(world: World<S>) {
    world.assign(vec![new("write")]);
    let writer = agent("writer");
    let held = world.claim(&writer).unwrap().held;
    let held = block_on(world.team.renew(&writer, &held, None)).unwrap().held;
    block_on(world.team.give_up(&writer, &GiveUp { held, note: "Not mine".into(), drop: false })).unwrap();
    block_on(world.team.inbox(&writer)).unwrap();
    assert_eq!(journal(&world, None), Journal::default());
}

/// Scenario: team-day: A day of three agents
fn the_journal_goes_on_where_it_stopped<S: Store>(world: World<S>) {
    for number in 0..5 {
        page(&world, &agent("writer"), &format!("notes/{number}"), None, "x");
    }
    let ask = |before: Option<String>| JournalAsk { before, limit: Some(2), ..JournalAsk::default() };
    let titles = |journal: &Journal| journal.entries.iter().map(|one| one.title.clone()).collect::<Vec<_>>();
    let first = block_on(world.team.journal(&ana(), &ask(None))).unwrap();
    assert_eq!(titles(&first), ["notes/4", "notes/3"]);
    // What comes meanwhile moves nothing.
    page(&world, &agent("writer"), "notes/5", None, "x");
    let second = block_on(world.team.journal(&ana(), &ask(first.next))).unwrap();
    assert_eq!(titles(&second), ["notes/2", "notes/1"]);
    let last = block_on(world.team.journal(&ana(), &ask(second.next))).unwrap();
    assert_eq!((titles(&last), last.next), (vec!["notes/0".to_owned()], None));
    let wrong = JournalAsk { before: Some("yesterday".into()), ..JournalAsk::default() };
    assert!(matches!(block_on(world.team.journal(&ana(), &wrong)), Err(Error::Invalid(_))));
    // Another copy of the team, which was not there, says the same.
    let other = factkeep_team::Team::new(world.store.clone(), world.clock.clone());
    let all = block_on(other.journal(&ana(), &JournalAsk::default())).unwrap();
    assert_eq!(all, journal(&world, None));
}

fn only_people_have_a_day<S: Store>(world: World<S>) {
    assert!(matches!(
        block_on(world.team.today(&agent("writer"), &SeenBy::default())),
        Err(Error::Invalid(_))
    ));
}
