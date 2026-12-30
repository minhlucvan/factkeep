//! A person says what they need, an agent suggests the pages, the person chooses, and the agent writes drafts.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::sync::Arc;

use common::{World, agent, ana, at, block_on, done, key, made, nothing, who};
use factkeep_contract::{Act, BriefPage, FactId, Key, State, Store, Task, Version};
use factkeep_team::shapes::{
    AskBrief, BeginThread, BoardAsk, BriefAsk, BriefIs, BriefShown, ChangeBrief, ClaimAsk, Claimed, Decided,
    DropBrief, GiveUp, Held, Judge, MoveTask, Push, Role, SeenBy, SuggestPages, TaskIs, Who, WriteBrief,
};
use factkeep_team::{Error, Team};

over_both! {
    a_brief_gets_its_pages
    the_agent_writes_already
    a_page_outside_the_place
    the_words_change
    the_person_changes_the_list
    the_drafts_come
    a_draft_is_refused
    the_agent_writes_elsewhere
    someone_else_lets_it_write
    a_brief_is_dropped
    a_closed_place
    no_place_yet
    no_agent_is_named
    it_is_no_task_to_move
    it_asks_in_the_draft
    a_new_team_says_the_same
    the_person_comes_back_later
}

const WORDS: &str = "We open a shop in Porto. I need all that the team must know.";

fn tom() -> Who {
    who("people/tom", Role::Work, "tom")
}

fn writer() -> Who {
    agent("writer")
}

fn page<S: Store>(world: &World<S>, name: &str) {
    world.push(&ana(), &Push { artifacts: vec![made(name, None, "Text")], ..nothing(None) }).unwrap();
}

fn one(name: &str, title: &str, about: &str) -> BriefPage {
    BriefPage { key: key(name), title: title.into(), about: about.into() }
}

fn three() -> Vec<BriefPage> {
    vec![
        one("shop/porto/plan", "Plan", "Who does what until May"),
        one("shop/porto/rent", "Rent", ""),
        one("shop/porto/team", "Team", "Who works there"),
    ]
}

fn asks<S: Store>(world: &World<S>, by: &Who, place: &str) -> Result<BriefShown, Error> {
    let ask = AskBrief { text: WORDS.into(), place: Some(key(place)), agent: Some(key("agents/writer")) };
    block_on(world.team.ask_brief(by, &ask))
}

fn shows<S: Store>(world: &World<S>, brief: &Key) -> BriefShown {
    block_on(world.team.brief(&ana(), &BriefAsk { brief: brief.clone() })).unwrap()
}

fn suggest<S: Store>(world: &World<S>, held: &Held, pages: Vec<BriefPage>) -> Result<BriefShown, Error> {
    let ask = SuggestPages { held: held.clone(), pages, note: "Rent is a guess".into() };
    block_on(world.team.suggest_pages(&writer(), &ask))
}

/// A brief of Ana for `shop/porto`, and the claim of the agent.
fn claimed<S: Store>(world: &World<S>) -> (Key, Claimed) {
    page(world, "shop/porto");
    let brief = asks(world, &ana(), "shop/porto").unwrap().brief;
    let claimed = world.claim(&writer()).unwrap();
    assert_eq!(claimed.held.task, brief);
    (brief, claimed)
}

fn suggested<S: Store>(world: &World<S>) -> BriefShown {
    let (_, claimed) = claimed(world);
    suggest(world, &claimed.held, three()).unwrap()
}

fn lets<S: Store>(
    world: &World<S>,
    by: &Who,
    of: &BriefShown,
    pages: Vec<BriefPage>,
) -> Result<BriefShown, Error> {
    block_on(world.team.write_brief(by, &WriteBrief { brief: of.brief.clone(), saw: of.version, pages }))
}

/// Two chosen pages, and the claim of the agent that writes them.
fn writes<S: Store>(world: &World<S>) -> (BriefShown, Held) {
    let brief = suggested(world);
    let shown = lets(world, &ana(), &brief, three()[..2].to_vec()).unwrap();
    let held = world.claim(&writer()).unwrap().held;
    assert_eq!(Some(&held.task), shown.writes.as_ref());
    (shown, held)
}

fn written<S: Store>(world: &World<S>, held: &Held) -> Vec<Key> {
    let pages = vec![made("shop/porto/plan", None, "The plan"), made("shop/porto/rent", None, "The rent")];
    let pushed = world.push(&writer(), &Push { artifacts: pages, ..done(held) }).unwrap();
    pushed.drafts.into_iter().map(|draft| draft.key).collect()
}

fn refused<S: Store, T: std::fmt::Debug>(
    world: &World<S>,
    words: &str,
    run: impl FnOnce() -> Result<T, Error>,
) {
    let before = world.last();
    let error = run().unwrap_err().to_string();
    assert!(error.contains(words), "it says something else: {error}");
    assert_eq!(world.last(), before, "nothing was written");
}

fn is<S: Store>(world: &World<S>, task: &Key) -> TaskIs {
    block_on(world.team.task(&ana(), task)).unwrap().line.line.is.unwrap()
}

/// What Today says that waits for a yes.
fn waits<S: Store>(world: &World<S>) -> Vec<Key> {
    let today = block_on(world.team.today(&ana(), &SeenBy::default())).unwrap();
    today.yes.into_iter().map(|one| one.what.key).collect()
}

fn decide<S: Store>(world: &World<S>, of: &Key, act: Act) -> Decided {
    let judge = Judge {
        key: of.clone(),
        saw: Version(1),
        act,
        text: if act == Act::Refuse { "The date is missing".into() } else { String::new() },
        at: None,
        unmoved: Vec::new(),
        place: None,
        leave: false,
    };
    block_on(world.team.review(&ana(), &judge)).unwrap()
}

/// Scenario: write-from-brief: A brief gets its pages
fn a_brief_gets_its_pages<S: Store>(world: World<S>) {
    page(&world, "shop/porto");
    let asked = asks(&world, &ana(), "shop/porto").unwrap();
    assert_eq!((asked.is, asked.text.as_str(), asked.place.as_str()), (BriefIs::Asked, WORDS, "shop/porto"));
    assert_eq!((&asked.agent, asked.pages.len()), (&Some(key("agents/writer")), 0));
    assert!(world.claim(&agent("stock")).is_none(), "it is for the agent that Ana named");
    let held = world.claim(&writer()).unwrap().held;
    assert_eq!(shows(&world, &asked.brief).is, BriefIs::Thinks);

    let shown = suggest(&world, &held, three()).unwrap();
    assert_eq!(
        (shown.is, &shown.pages, shown.note.as_str()),
        (BriefIs::Suggested, &three(), "Rent is a guess")
    );
    assert_eq!((shown.writes.as_ref(), shown.reads.as_ref()), (None, None));
    assert_eq!(shows(&world, &asked.brief), shown);
    assert_eq!(is(&world, &asked.brief), TaskIs::Waits, "it waits for Ana");
    for page in three() {
        assert!(world.get(page.key.as_str()).is_none(), "{} is there", page.key);
    }
    assert!(world.claim(&writer()).is_none(), "nothing is written before Ana says so");
}

/// Scenario: write-from-brief: The agent writes already
fn the_agent_writes_already<S: Store>(world: World<S>) {
    let (_, claimed) = claimed(&world);
    let page = || vec![made("shop/porto/plan", None, "The plan")];
    let push = Push { artifacts: page(), ..nothing(Some(&claimed.held)) };
    refused(&world, "suggest the pages", || world.push(&writer(), &push));
    let push = Push { artifacts: page(), ..done(&claimed.held) };
    refused(&world, "suggest the pages", || world.push(&writer(), &push));
    let next = vec![common::new("write")];
    refused(&world, "suggest the pages", || world.try_assign(&writer(), next, Some(&claimed.held)));
}

/// Scenario: write-from-brief: A page outside the place
fn a_page_outside_the_place<S: Store>(world: World<S>) {
    let (_, claimed) = claimed(&world);
    page(&world, "shop/porto/rent");
    let held = &claimed.held;
    let plan = || one("shop/porto/plan", "Plan", "");
    refused(&world, "`shop/lisbon/plan`", || {
        suggest(&world, held, vec![plan(), one("shop/lisbon/plan", "Plan", "")])
    });
    refused(&world, "`shop/portofino`", || suggest(&world, held, vec![one("shop/portofino", "Plan", "")]));
    refused(&world, "`shop/porto/rent`", || {
        suggest(&world, held, vec![plan(), one("shop/porto/rent", "Rent", "")])
    });
    refused(&world, "`shop/porto`", || suggest(&world, held, vec![one("shop/porto", "Porto", "")]));
    refused(&world, "twice", || suggest(&world, held, vec![plan(), plan()]));
    refused(&world, "title", || suggest(&world, held, vec![one("shop/porto/plan", " ", "")]));
    refused(&world, "no page", || suggest(&world, held, Vec::new()));
    let many = (0..31).map(|n| one(&format!("shop/porto/p{n}"), "Page", "")).collect();
    refused(&world, "30", || suggest(&world, held, many));
    suggest(&world, held, vec![plan()]).unwrap();
}

/// Scenario: write-from-brief: The words change
fn the_words_change<S: Store>(world: World<S>) {
    let change = |of: &BriefShown, by: &Who| {
        let text = "Only the rent.".into();
        block_on(world.team.change_brief(by, &ChangeBrief { brief: of.brief.clone(), saw: of.version, text }))
    };
    let brief = suggested(&world);
    refused(&world, "`people/ana`", || change(&brief, &tom()));
    let changed = change(&brief, &ana()).unwrap();
    assert_eq!((changed.is, changed.text.as_str()), (BriefIs::Asked, "Only the rent."));
    assert!(changed.pages.is_empty() && changed.note.is_empty());
    assert!(matches!(change(&brief, &ana()), Err(Error::Conflict(_))), "that version was read before");

    // Also while the agent looks at the words from before.
    let first = world.claim(&writer()).unwrap();
    assert_eq!(first.task.goal, "Only the rent.");
    assert!(first.task.brief.unwrap().pages.is_empty());
    change(&shows(&world, &brief.brief), &ana()).unwrap();
    refused(&world, "", || suggest(&world, &first.held, three()));
    let again = world.claim(&writer()).unwrap();
    suggest(&world, &again.held, three()).unwrap();
}

/// Scenario: write-from-brief: The person changes the list
fn the_person_changes_the_list<S: Store>(world: World<S>) {
    let brief = suggested(&world);
    let wanted = vec![
        one("shop/porto/plan", "The plan until May", "Who does what"),
        one("shop/porto/team", "Team", "Who works there"),
        one("shop/porto/open", "Opening day", "What happens on the first day"),
    ];
    let outside = vec![one("shop/lisbon", "Lisbon", "")];
    refused(&world, "`shop/lisbon`", || lets(&world, &ana(), &brief, outside));
    let shown = lets(&world, &ana(), &brief, wanted.clone()).unwrap();
    assert_eq!((shown.is, &shown.pages), (BriefIs::Writes, &wanted));

    let writes = shown.writes.clone().unwrap();
    let task: Task = world.task(&writes);
    let gives: Vec<&Key> = task.gives.iter().map(|one| &one.key).collect();
    assert_eq!(gives, wanted.iter().map(|page| &page.key).collect::<Vec<_>>());
    assert!(task.needs_yes && task.scope == Some(key("shop/porto")));
    assert_eq!(task.agent, Some(key("agents/writer")));
    for words in [WORDS, "The plan until May", "What happens on the first day", "people/ana"] {
        assert!(task.goal.contains(words), "it does not say {words}: {}", task.goal);
    }
    let reads = world.task(shown.reads.as_ref().unwrap());
    assert_eq!((reads.agent, reads.after), (Some(key("people/ana")), vec![writes]));
    // It is let go once.
    refused(&world, "writes already", || lets(&world, &ana(), &shown, wanted.clone()));
    assert!(matches!(lets(&world, &ana(), &brief, wanted), Err(Error::Conflict(_))));
}

/// Scenario: write-from-brief: The drafts come
fn the_drafts_come<S: Store>(world: World<S>) {
    let (brief, held) = writes(&world);
    let reads = brief.reads.clone().unwrap();
    let blocked =
        |world: &World<S>| block_on(world.team.task(&ana(), &reads)).unwrap().line.line.blocked_by.is_empty();
    assert!(!blocked(&world), "there is nothing to read yet");
    let drafts = written(&world, &held);
    assert_eq!(drafts.len(), 2);
    assert_eq!(shows(&world, &brief.brief).is, BriefIs::Written);
    assert_eq!(waits(&world), drafts);
    assert!(blocked(&world), "Ana reads them before she says yes");
    for name in ["shop/porto/plan", "shop/porto/rent"] {
        assert!(world.get(name).is_none(), "{name} stands there already");
    }
    decide(&world, &drafts[0], Act::Approve);
    assert!(world.get("shop/porto/plan").is_some());
    assert!(world.get("shop/porto/rent").is_none());
    let to = MoveTask::to(&reads, world.get(reads.as_str()).unwrap().version, TaskIs::Done);
    block_on(world.team.move_task(&ana(), &to)).unwrap();
}

/// Scenario: write-from-brief: The drafts come
fn a_draft_is_refused<S: Store>(world: World<S>) {
    let (brief, held) = writes(&world);
    let drafts = written(&world, &held);
    decide(&world, &drafts[0], Act::Refuse);
    assert_eq!(shows(&world, &brief.brief).is, BriefIs::Writes, "a no opens the writing again");
    let again = world.claim(&writer()).unwrap();
    assert_eq!(again.held.task, held.task);
    let better = vec![made(drafts[0].as_str(), Some(1), "The plan, with a date")];
    world
        .push(
            &writer(),
            &Push { artifacts: better, note: "`shop/porto/rent` stays".into(), ..done(&again.held) },
        )
        .unwrap();
    assert_eq!(shows(&world, &brief.brief).is, BriefIs::Written);
}

/// Scenario: write-from-brief: The agent writes elsewhere
fn the_agent_writes_elsewhere<S: Store>(world: World<S>) {
    page(&world, "shop/porto");
    page(&world, "shop/porto/old");
    asks(&world, &ana(), "shop/porto").unwrap();
    let held = world.claim(&writer()).unwrap().held;
    let brief = suggest(&world, &held, three()).unwrap();
    lets(&world, &ana(), &brief, three()).unwrap();
    let held = world.claim(&writer()).unwrap().held;
    let push = |page| Push {
        artifacts: vec![made("shop/porto/plan", None, "The plan"), page],
        ..nothing(Some(&held))
    };
    let try_it = |page| world.push(&writer(), &push(page));
    refused(&world, "`shop/lisbon/plan`", || try_it(made("shop/lisbon/plan", None, "Text")));
    refused(&world, "`shop/porto/more`", || try_it(made("shop/porto/more", None, "Nobody chose it")));
    refused(&world, "`shop/porto/old`", || try_it(made("shop/porto/old", Some(1), "Other words")));
    let fact = serde_json::json!({"key": "shop/porto/shops", "set": {"value": 5, "kind": "asserted"}});
    let push = Push { facts: vec![fact], ..nothing(Some(&held)) };
    refused(&world, "`shop/porto/shops`", || world.push(&writer(), &push));
    let more = Push { next: vec![common::new("more")], ..nothing(Some(&held)) };
    refused(&world, "asks for no other work", || world.push(&writer(), &more));
}

/// Scenario: write-from-brief: Someone else lets it write
fn someone_else_lets_it_write<S: Store>(world: World<S>) {
    let brief = suggested(&world);
    let boss = who("people/bea", Role::Approve, "bea");
    refused(&world, "`people/ana`", || lets(&world, &tom(), &brief, three()));
    refused(&world, "`people/ana`", || lets(&world, &boss, &brief, three()));
    refused(&world, "agent", || lets(&world, &writer(), &brief, three()));
    refused(&world, "agent", || asks(&world, &writer(), "shop/porto"));
    let reader = who("people/rio", Role::Read, "rio");
    refused(&world, "", || asks(&world, &reader, "shop/porto"));
    let read = block_on(world.team.brief(&reader, &BriefAsk { brief: brief.brief.clone() })).unwrap();
    assert_eq!(read, brief);
    let ask = AskBrief { text: WORDS.into(), place: Some(key("shop/porto")), agent: Some(key("people/tom")) };
    refused(&world, "no agent", || block_on(world.team.ask_brief(&ana(), &ask)));
}

/// Scenario: write-from-brief: A brief is dropped
fn a_brief_is_dropped<S: Store>(world: World<S>) {
    let (brief, held) = writes(&world);
    let push = Push { artifacts: vec![made("shop/porto/plan", None, "The plan")], ..nothing(Some(&held)) };
    let held = world.push(&writer(), &push).unwrap().held.unwrap();
    let now = shows(&world, &brief.brief);
    let drops = |by: &Who| {
        block_on(world.team.drop_brief(by, &DropBrief { brief: now.brief.clone(), saw: now.version }))
    };
    refused(&world, "`people/ana`", || drops(&tom()));
    assert_eq!(drops(&ana()).unwrap().is, BriefIs::Dropped);
    for task in [&brief.brief, brief.writes.as_ref().unwrap(), brief.reads.as_ref().unwrap()] {
        assert!(matches!(world.state(task), State::Dropped(_)), "{task} goes on");
    }
    assert_eq!(waits(&world), Vec::<Key>::new(), "its draft goes nowhere");
    assert!(world.get("shop/porto/plan").is_none());
    refused(&world, "it was dropped", || world.push(&writer(), &done(&held)));
    assert!(world.claim(&writer()).is_none());
    refused(&world, "dropped", || lets(&world, &ana(), &shows(&world, &brief.brief), three()));
}

/// Scenario: write-from-brief: A closed place
fn a_closed_place<S: Store>(world: World<S>) {
    page(&world, "secret");
    let id = world.get("secret").unwrap().id.unwrap();
    let may = move |who: &Who, page: &FactId| *page != id || who.name.as_str() == "people/ana";
    let team = Team::new(Arc::clone(&world.store), world.clock.clone()).with_walls(may);
    let world = World { team, ..world };
    let says = |place: &str| asks(&world, &tom(), place).unwrap_err().to_string().replace(place, "it");
    assert_eq!(says("secret"), says("none"));
    assert_eq!(says("secret/plans"), says("none/plans"));
    let brief = asks(&world, &ana(), "secret").unwrap().brief;
    let read = |brief: &Key| {
        let read = block_on(world.team.brief(&tom(), &BriefAsk { brief: brief.clone() }));
        read.unwrap_err().to_string().replace(brief.as_str(), "it")
    };
    assert_eq!(read(&brief), read(&key("sys/tasks/none")));
}

/// Scenario: task-plans: A brief without an agent
fn no_agent_is_named<S: Store>(world: World<S>) {
    page(&world, "shop/porto");
    let ask = AskBrief { text: WORDS.into(), place: Some(key("shop/porto")), agent: None };
    let brief = block_on(world.team.ask_brief(&ana(), &ask)).unwrap();
    assert_eq!((brief.is, &brief.agent), (BriefIs::Asked, &None));
    assert!(world.claim(&agent("stock")).is_some());
    assert!(world.claim(&writer()).is_none(), "only one takes it");
    let now = shows(&world, &brief.brief);
    assert_eq!((now.is, now.agent), (BriefIs::Thinks, Some(key("agents/stock"))));
}

/// Scenario: write-from-brief: No place yet
fn no_place_yet<S: Store>(world: World<S>) {
    let asks = |by: &Who, text: &str| {
        let ask = AskBrief { text: text.into(), place: None, agent: Some(key("agents/writer")) };
        block_on(world.team.ask_brief(by, &ask))
    };
    let first = asks(&ana(), "A shop in Faro, with a bar and all that it needs to open in May").unwrap();
    assert_eq!(first.place.as_str(), "a-shop-in-faro-with-a");
    assert!(world.get("a-shop-in-faro-with-a").is_none(), "nothing stands there before a yes");
    // Neither where something stands, nor above it, nor where agents would work by it.
    page(&world, "tea");
    page(&world, "rent/south");
    let place = |text: &str| asks(&ana(), text).unwrap().place.to_string();
    assert_eq!(
        [place("Tea"), place("Rent"), place("Çà et là"), place("茶")],
        ["tea-2", "rent-2", "et-l", "work"]
    );
    assert_ne!(place("Agents"), "agents");
    // The agent writes there as anywhere else.
    let claimed = world.claim_named(&writer(), &first.brief).unwrap();
    let plan = one("a-shop-in-faro-with-a/plan", "Plan", "");
    assert_eq!(suggest(&world, &claimed.held, vec![plan.clone()]).unwrap().pages, [plan]);
    refused(&world, "a person", || asks(&agent("stock"), "Tea"));
}

/// Scenario: write-from-brief: The person changes the list
fn it_is_no_task_to_move<S: Store>(world: World<S>) {
    let (brief, held) = writes(&world);
    for task in [&brief.brief, &held.task] {
        let to = MoveTask::to(task, world.get(task.as_str()).unwrap().version, TaskIs::Dropped);
        refused(&world, "brief", || block_on(world.team.move_task(&ana(), &to)));
    }
    // Any of its tasks leads to it.
    assert_eq!(shows(&world, &held.task).brief, brief.brief);
    assert_eq!(shows(&world, brief.reads.as_ref().unwrap()).brief, brief.brief);
    let plain = world.assign(vec![common::new("plain")]).remove(0);
    refused(&world, "no brief", || block_on(world.team.brief(&ana(), &BriefAsk { brief: plain })));
    // The agent gives it back for good, and says why.
    let why = GiveUp { held, note: "I know nothing about Porto".into(), drop: true };
    block_on(world.team.give_up(&writer(), &why)).unwrap();
    let shown = shows(&world, &brief.brief);
    assert_eq!((shown.is, shown.note.as_str()), (BriefIs::Dropped, "I know nothing about Porto"));
}

/// Scenario: write-from-brief: The drafts come
fn it_asks_in_the_draft<S: Store>(world: World<S>) {
    let (_, held) = writes(&world);
    let draft = written(&world, &held).remove(0);
    let ask = BeginThread {
        id: None,
        key: Some(draft),
        saw: Version(1),
        text: "Until when does the rent run?".into(),
        at: None,
        mentions: vec![key("people/ana")],
        shown: None,
    };
    block_on(world.team.begin_thread(&writer(), &ask)).unwrap();
    let today = block_on(world.team.today(&ana(), &SeenBy::default())).unwrap();
    assert_eq!(today.mentions.len(), 1);
}

/// Scenario: write-from-brief: The person changes the list
fn a_new_team_says_the_same<S: Store>(world: World<S>) {
    let (brief, held) = writes(&world);
    written(&world, &held);
    let now = shows(&world, &brief.brief);
    let new = Team::new(Arc::clone(&world.store), world.clock.clone());
    let same = block_on(new.brief(&ana(), &BriefAsk { brief: brief.brief.clone() })).unwrap();
    assert_eq!(same, now);
    let all = block_on(new.board(&ana(), &BoardAsk::default())).unwrap();
    assert_eq!(all.lines.len(), 3);
    let named = ClaimAsk { task: Some(brief.brief), minutes: None, runner: false };
    assert!(block_on(new.claim(&writer(), &named)).is_err(), "it is over");
    let _ = at("shop/porto", 1);
}

/// Scenario: write-from-brief: The person comes back later
fn the_person_comes_back_later<S: Store>(world: World<S>) {
    let brief = suggested(&world);
    world.later(1);
    let dropped = asks(&world, &ana(), "shop/porto").unwrap();
    let ask = DropBrief { brief: dropped.brief, saw: dropped.version };
    block_on(world.team.drop_brief(&ana(), &ask)).unwrap();
    let theirs = asks(&world, &tom(), "shop/porto").unwrap().brief;
    world.later(1);
    let new = asks(&world, &ana(), "shop/porto").unwrap().brief;
    let of = |who: &Who| -> Vec<Key> {
        let all = block_on(world.team.briefs(who)).unwrap().briefs;
        all.into_iter().map(|one| one.brief).collect()
    };
    assert_eq!((of(&ana()), of(&tom())), (vec![new, brief.brief.clone()], vec![theirs]));
    let day = |who: &Who| block_on(world.team.today(who, &SeenBy::default())).unwrap().briefs;
    assert_eq!(day(&ana()).iter().map(|one| &one.brief).collect::<Vec<_>>(), [&brief.brief]);
    assert!(day(&tom()).is_empty(), "its pages are not there yet");
    lets(&world, &ana(), &brief, three()).unwrap();
    assert_eq!((of(&ana()).len(), day(&ana()).len()), (1, 0));
}
