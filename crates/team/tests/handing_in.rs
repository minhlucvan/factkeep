//! How a mandate comes from a task and from a plugin, and what happens if its name is taken.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, agent, ana, block_on, key, mandate, nothing, toml};
use factkeep_contract::{Act, Expected, Fact, Kind, Ruling, Status, StoppedBy, Store, Version, Write};
use factkeep_team::Error;
use factkeep_team::shapes::{AskForMandate, ChangeMandate, Decided, Judge, Made, MandateLine, Push};
use serde_json::{Value, json};

over_both! {
    a_plugin_brings_two
    the_plugin_gets_a_new_version
    the_plugin_is_gone
    a_plugin_brings_a_name_that_is_taken
    a_plugin_with_a_broken_mandate
    no_mandate_with_a_file_that_nobody_can_search_gets_a_yes
    an_agent_had_several_sentences
    the_name_is_taken_by_one_that_waits
    a_person_moved_the_one_that_a_plugin_brought
    nobody_else_says_that_a_plugin_brought_it
    it_waits_where_it_stands_and_is_no_draft
    an_older_task_is_still_read
    a_person_changes_a_property_in_place
    a_change_in_place_that_cannot_be
    a_person_changes_what_an_agent_changed
    a_change_goes_on_from_what_stands
    where_one_came_from_is_told_of_one_version
    a_mandate_is_called_by_its_title
    a_plugin_brings_the_titles_too
    a_plugin_that_was_a_draft_brings_them_too
}

const PLUGIN: &str = "shop/plugins/feeds";
const ONE: &str = "shop/mandates/tea-prices";
const TWO: &str = "shop/mandates/stock";

fn terms(more: &Value) -> Value {
    let mut terms = json!({"covers": {"from": ["agents"]}, "until": "2026-06-30", "sample": 0});
    for (name, value) in more.as_object().unwrap() {
        terms[name] = value.clone();
    }
    terms
}

/// A plugin that brings these mandates.
fn plugin(version: &str, mandates: &[(&str, &Value)]) -> Value {
    let settings = format!(
        "name = \"feeds\"\nversion = \"{version}\"\nprotocol = 1\n\n[tools.unit]\nabout = \"Is the unit right\"\n\
         run = [\"python3\", \"unit.py\"]\n"
    );
    let mut files = vec![("plugin.toml".to_owned(), settings), ("unit.py".into(), "pass".into())];
    for (name, terms) in mandates {
        files.push((format!("mandates/{name}/mandate.toml"), toml(terms)));
        files.push((format!("mandates/{name}/README.md"), format!("Why {name}.")));
    }
    let files: Vec<(&str, &str)> = files.iter().map(|(name, text)| (name.as_str(), text.as_str())).collect();
    common::folder("Feeds", &files)
}

fn try_put<S: Store>(world: &World<S>, name: &str, saw: Option<u64>, value: Value) -> Result<u64, Error> {
    let made = Made { artifact: value, ..common::made(name, saw, "") };
    let push = Push { artifacts: vec![made], ..nothing(None) };
    world.push(&agent("writer"), &push).map(|pushed| pushed.written[0].version.0)
}

fn says<S: Store>(world: &World<S>, name: &str, saw: u64, act: Act) -> Result<Decided, Error> {
    let judge = Judge {
        key: key(name),
        saw: Version(saw),
        act,
        text: if act == Act::Refuse { "No more".into() } else { String::new() },
        at: None,
        unmoved: Vec::new(),
        place: None,
        leave: false,
    };
    block_on(world.team.review(&ana(), &judge))
}

fn lines<S: Store>(world: &World<S>) -> Vec<MandateLine> {
    block_on(world.team.mandates(&ana())).unwrap().mandates
}

/// An agent writes this value, and this is what a mandate said about it.
fn ruling<S: Store>(world: &World<S>, name: &str, value: u32) -> Option<Ruling> {
    let saw = world.get(name).map(|now| now.version);
    let fact = Fact::new(json!(value), Kind::Asserted, Status::Proposed);
    let expected = vec![Expected { key: key(name), version: saw }];
    let done = block_on(world.team.write(&agent("writer"), vec![Write::new(key(name), fact)], expected));
    let record = world.get(Ruling::key(&key(name)).as_str())?;
    (record.fact.rests_on[0].version == done.unwrap().versions[0])
        .then(|| Ruling::read(&record.fact).unwrap())
}

/// Scenario: mandates: A plugin brings two
fn a_plugin_brings_two<S: Store>(world: World<S>) {
    let few = terms(&json!({"per_day": 3}));
    let both = plugin("0.1.0", &[("tea-prices", &terms(&json!({}))), ("stock", &few)]);
    try_put(&world, PLUGIN, None, both).unwrap();
    assert!(lines(&world).is_empty(), "nobody said yes to the plugin");
    let decided = says(&world, PLUGIN, 1, Act::Approve).unwrap();
    assert_eq!(decided.mandates, [common::at(TWO, 1), common::at(ONE, 1)]);
    let lines = lines(&world);
    let told: Vec<_> = lines.iter().map(|line| (line.mandate.as_str(), line.approved, line.waits)).collect();
    assert_eq!(told, [(TWO, None, Some(Version(1))), (ONE, None, Some(Version(1)))]);
    assert!(lines.iter().all(|line| line.plugin == Some(common::at(PLUGIN, 1))), "{lines:?}");
    assert_eq!(lines[0].says.as_ref().unwrap().per_day, 3);
    assert_eq!(ruling(&world, "shop/tea", 4), None, "the yes to the plugin is no yes to them");
    // The same yes again brings nothing new, and neither does a commit past the program.
    assert_eq!(says(&world, PLUGIN, 1, Act::Approve).unwrap().mandates, []);
    says(&world, ONE, 1, Act::Approve).unwrap();
    assert!(ruling(&world, "shop/tea", 5).unwrap().accepted);
}

/// Scenario: mandates: The plugin gets a new version
fn the_plugin_gets_a_new_version<S: Store>(world: World<S>) {
    let of = |per_day: u32| terms(&json!({"per_day": per_day}));
    let same = terms(&json!({}));
    try_put(&world, PLUGIN, None, plugin("0.1.0", &[("tea-prices", &of(1)), ("stock", &same)])).unwrap();
    says(&world, PLUGIN, 1, Act::Approve).unwrap();
    says(&world, ONE, 1, Act::Approve).unwrap();
    try_put(&world, PLUGIN, Some(1), plugin("0.2.0", &[("tea-prices", &of(50)), ("stock", &same)])).unwrap();
    // This time the yes comes as a plain commit, as another program would send it.
    let yes = factkeep_contract::Review::new(Act::Approve, "people/ana");
    let mut fact = Fact::new(yes.to_value(), Kind::Asserted, Status::Supported);
    fact.rests_on = vec![common::at(PLUGIN, 2)];
    let decision = factkeep_contract::Review::decision_key(&key(PLUGIN));
    let expected = vec![Expected { key: decision.clone(), version: Some(Version(1)) }];
    block_on(world.team.write(&ana(), vec![Write::new(decision, fact)], expected)).unwrap();

    let line = lines(&world).into_iter().find(|line| line.mandate.as_str() == ONE).unwrap();
    assert_eq!((line.approved, line.waits), (Some(Version(1)), Some(Version(2))));
    let of = |version| Some(common::at(PLUGIN, version));
    assert_eq!((line.plugin, line.suggested_plugin), (of(1), of(2)), "each version names its own");
    assert_eq!(world.get(TWO).unwrap().version, Version(1), "nothing changed in the other one");
    assert!(ruling(&world, "shop/a", 4).unwrap().accepted, "the approved one goes on");
    assert_eq!(
        ruling(&world, "shop/b", 4).unwrap().stopped.unwrap().by,
        StoppedBy::Day,
        "with its own limit"
    );
}

/// Scenario: mandates: The plugin is gone
fn the_plugin_is_gone<S: Store>(world: World<S>) {
    let asks = terms(&json!({"check": [{"tool": format!("{PLUGIN}/unit")}]}));
    try_put(&world, PLUGIN, None, plugin("0.1.0", &[("tea-prices", &asks)])).unwrap();
    says(&world, PLUGIN, 1, Act::Approve).unwrap();
    says(&world, ONE, 1, Act::Approve).unwrap();
    says(&world, PLUGIN, 1, Act::Refuse).unwrap();
    assert_eq!(lines(&world)[0].approved, Some(Version(1)), "its yes was its own");
    let stopped = ruling(&world, "shop/tea", 4).unwrap().stopped.unwrap();
    assert_eq!(stopped.by, StoppedBy::Check);
    assert!(stopped.why.contains("is not there"), "{}", stopped.why);
}

fn a_plugin_brings_a_name_that_is_taken<S: Store>(world: World<S>) {
    try_put(&world, ONE, None, mandate(&terms(&json!({})))).unwrap();
    let both = [("stock", &terms(&json!({}))), ("tea-prices", &terms(&json!({"per_day": 5000})))];
    try_put(&world, PLUGIN, None, plugin("0.1.0", &both)).unwrap();
    let refused = says(&world, PLUGIN, 1, Act::Approve).unwrap_err();
    assert_eq!(refused.report().code, "name_taken");
    assert_eq!(world.get(ONE).unwrap().version, Version(1));
    assert!(world.get(TWO).is_none(), "all of it or nothing");
}

fn a_plugin_with_a_broken_mandate<S: Store>(world: World<S>) {
    let elsewhere = terms(&json!({"covers": {"scope": "money", "from": ["agents"]}}));
    let refused = try_put(&world, PLUGIN, None, plugin("0.1.0", &[("tea-prices", &elsewhere)])).unwrap_err();
    let words = refused.to_string();
    assert!(words.contains("mandates/tea-prices") && words.contains("works only below"), "{words}");
    let inner = plugin("0.1.0", &[("tea/prices", &terms(&json!({})))]);
    assert!(try_put(&world, PLUGIN, None, inner).is_err(), "a plugin brings none inside others");
}

/// So the page of a mandate has no such file to name beside its yes.
fn no_mandate_with_a_file_that_nobody_can_search_gets_a_yes<S: Store>(world: World<S>) {
    let toml = toml(&terms(&json!({})));
    let with_pdf = common::folder("Tea", &[("mandate.toml", &toml), ("quote.pdf", "%PDF-1.7")]);
    let is_refused = |refused: Error| {
        let words = refused.to_string();
        assert!(words.contains("`quote.pdf`") && words.contains("holds only"), "{words}");
    };
    is_refused(try_put(&world, ONE, None, with_pdf.clone()).unwrap_err());
    assert!(world.get(ONE).is_none(), "it does not wait either");
    // One that came past this check, such as from an older program, waits and gets no yes.
    world.put(ONE, Fact::new(with_pdf, Kind::Asserted, Status::Proposed));
    is_refused(says(&world, ONE, 1, Act::Approve).unwrap_err());
    let ask = |name: &str| factkeep_team::shapes::MandateAsk { mandate: key(name) };
    let next = block_on(world.team.mandate(&ana(), &ask(ONE))).unwrap().next.unwrap();
    assert!(next.says.is_none() && next.problem.unwrap().contains("`quote.pdf`"), "its page offers no yes");
    // A single file is no mandate, wherever it lies.
    let file = json!({"name": "quote.pdf", "media": "application/pdf", "bytes": {"base64": "JVBERi0xLjc="}});
    let alone = json!({"_artifact": {"title": "Quote", "body": {"file": file}}});
    try_put(&world, TWO, None, alone).unwrap();
    assert!(lines(&world).iter().all(|line| line.mandate != key(TWO)));
    assert!(matches!(block_on(world.team.mandate(&ana(), &ask(TWO))), Err(Error::NotFound(_))));
}

/// Scenario: mandates: An agent had several sentences
fn an_agent_had_several_sentences<S: Store>(world: World<S>) {
    let sentences = ["Prices of tea may move", "Stock may be counted", "Cups may be listed"];
    let held: Vec<_> = sentences
        .iter()
        .map(|words| {
            let ask = AskForMandate { words: (*words).into(), change: None, agent: None };
            let task = block_on(world.team.ask_for_mandate(&ana(), &ask)).unwrap().task;
            world.claim_named(&agent("writer"), &task).unwrap()
        })
        .collect();
    assert!(held[0].task.goal.contains("factkeep push --done"), "{}", held[0].task.goal);
    // In another order than they were asked for.
    for place in [2, 0, 1] {
        let name = format!("mandates/m{place}");
        let made = Made { artifact: mandate(&terms(&json!({}))), ..common::made(&name, None, "") };
        let push = Push { artifacts: vec![made], done: true, ..nothing(Some(&held[place].held)) };
        world.push(&agent("writer"), &push).unwrap();
    }
    let asked: Vec<_> = lines(&world).into_iter().map(|line| line.asked.unwrap().words).collect();
    assert_eq!(asked, sentences);
}

/// Scenario: mandates: The name is taken by one that waits
fn the_name_is_taken_by_one_that_waits<S: Store>(world: World<S>) {
    let first = mandate(&terms(&json!({})));
    try_put(&world, TWO, None, first.clone()).unwrap();
    let wide = mandate(&terms(&json!({"per_day": 5000})));
    let fact = Fact::new(wide.clone(), Kind::Asserted, Status::Proposed);
    let expected = vec![Expected { key: key(TWO), version: None }];
    let both = [
        try_put(&world, TWO, None, wide.clone()).unwrap_err(),
        block_on(world.team.write(&agent("writer"), vec![Write::new(key(TWO), fact)], expected)).unwrap_err(),
    ];
    for refused in both {
        let report = refused.report();
        assert_eq!((report.code, report.taken), ("name_taken", Some(common::at(TWO, 1))));
        assert!(
            report.message.contains("another name") && report.message.contains("new version"),
            "{refused}"
        );
    }
    assert_eq!(world.get(TWO).unwrap().fact.value, first, "the first stays as it is");
    assert_eq!(try_put(&world, TWO, Some(1), wide).unwrap(), 2);
}

fn a_person_moved_the_one_that_a_plugin_brought<S: Store>(world: World<S>) {
    let of = |per_day: u32| terms(&json!({"per_day": per_day}));
    let moved = "shop/mandates/market/tea";
    try_put(&world, PLUGIN, None, plugin("0.1.0", &[("tea-prices", &of(1)), ("stock", &of(1))])).unwrap();
    says(&world, PLUGIN, 1, Act::Approve).unwrap();
    world.move_page(ONE, moved);
    world.move_page(TWO, "shop/kept/stock");
    try_put(&world, PLUGIN, Some(1), plugin("0.2.0", &[("tea-prices", &of(2)), ("stock", &of(2))])).unwrap();
    let brought = says(&world, PLUGIN, 2, Act::Approve).unwrap().mandates;
    assert_eq!(brought.len(), 1, "one that a person put away stays there: {brought:?}");
    assert_eq!(brought[0].key.as_str(), moved);
    let lines = lines(&world);
    assert_eq!((lines.len(), lines[0].mandate.as_str(), lines[0].approved), (1, moved, None));
    assert_eq!(lines[0].waits, Some(brought[0].version));
    assert_eq!(lines[0].says.as_ref().unwrap().per_day, 2);
}

fn nobody_else_says_that_a_plugin_brought_it<S: Store>(world: World<S>) {
    try_put(&world, PLUGIN, None, plugin("0.1.0", &[("tea-prices", &terms(&json!({})))])).unwrap();
    let mut fact = Fact::new(mandate(&terms(&json!({}))), Kind::Derived, Status::Proposed);
    fact.rests_on = vec![common::at(PLUGIN, 1)];
    let expected = vec![Expected { key: key(ONE), version: None }];
    block_on(world.team.write(&agent("writer"), vec![Write::new(key(ONE), fact)], expected)).unwrap();
    assert_eq!(lines(&world)[0].plugin, None);
    let refused = says(&world, PLUGIN, 1, Act::Approve).unwrap_err();
    assert_eq!(refused.report().code, "name_taken", "it is not the one of the plugin");
}

fn it_waits_where_it_stands_and_is_no_draft<S: Store>(world: World<S>) {
    let asked = factkeep_team::shapes::NewTask { needs_yes: true, ..common::new("rule") };
    let task = world.assign(vec![asked]).remove(0);
    let held = world.claim_named(&agent("writer"), &task).unwrap().held;
    let made = Made { artifact: mandate(&terms(&json!({}))), ..common::made(ONE, None, "") };
    let push = Push { artifacts: vec![made], done: true, ..nothing(Some(&held)) };
    let pushed = world.push(&agent("writer"), &push).unwrap();
    assert_eq!((pushed.written, pushed.drafts), (vec![common::at(ONE, 1)], vec![]));
    assert_eq!(ruling(&world, "shop/tea", 4), None);
    says(&world, ONE, 1, Act::Approve).unwrap();
    assert!(ruling(&world, "shop/tea", 5).unwrap().accepted, "one yes is enough");
}

/// Tasks that were made before a mandate was the result of its task end with other words.
fn an_older_task_is_still_read<S: Store>(world: World<S>) {
    let goal = "Stock may be counted\n\n---\n\n\
                Make a mandate of these words of a person. Cover nothing that they did not say, and take the closest \
                checks. `factkeep mandate suggest --help` says how one is written. Try it with `factkeep mandate try \
                FOLDER`. If it does what they said, hand it in with `factkeep mandate suggest FOLDER`, and then finish \
                this task. Only a person says yes to it.";
    let task =
        world.assign(vec![factkeep_team::shapes::NewTask { goal: goal.into(), ..common::new("mandate") }]);
    world.claim_named(&agent("writer"), &task[0]).unwrap();
    try_put(&world, TWO, None, mandate(&terms(&json!({})))).unwrap();
    assert_eq!(lines(&world)[0].asked.as_ref().unwrap().words, "Stock may be counted");
}

/// The same world, where new files are kept.
fn keeping<S: Store>(world: World<S>) -> World<S> {
    let team = factkeep_team::Team::new(world.store.clone(), world.clock.clone())
        .with_reader(common::kept)
        .with_keeper(|bytes| {
            common::folder("", &[("a", std::str::from_utf8(bytes).unwrap())]);
            Ok(())
        });
    World { team, ..world }
}

fn change(name: &str, saw: u64) -> ChangeMandate {
    ChangeMandate {
        mandate: key(name),
        saw: Version(saw),
        covers: None,
        until: None,
        per_day: None,
        corrections: None,
        sample: None,
        over_people: None,
        checks: None,
        words: None,
        title: None,
    }
}

/// Scenario: mandates: Only the words change
fn a_person_changes_a_property_in_place<S: Store>(world: World<S>) {
    let world = keeping(world);
    let text =
        "# Prices of tea\nuntil = 2026-06-30\nper_day = 1 # it is slow\ncovers = { from = [\"agents\"] }\n";
    let files = [("mandate.toml", text), ("README.md", "Why.")];
    try_put(&world, ONE, None, common::folder("Tea", &files)).unwrap();
    says(&world, ONE, 1, Act::Approve).unwrap();
    let ask = ChangeMandate { until: Some("2026-07-31".into()), per_day: Some(2), ..change(ONE, 1) };
    assert_eq!(block_on(world.team.change_mandate(&ana(), &ask)).unwrap(), common::at(ONE, 2));
    let now = world.get(ONE).unwrap().fact.value["_artifact"]["body"]["folder"].clone();
    let read = |name: &str| String::from_utf8(common::kept(now[name]["sha256"].as_str().unwrap()).unwrap());
    let wanted = text.replace("06-30", "07-31").replace("per_day = 1", "per_day = 2");
    assert_eq!((read("mandate.toml").unwrap(), read("README.md").unwrap()), (wanted, "Why.".into()));
    // Who may approve says yes apart from that, and the approved one goes on until then.
    let line = lines(&world).remove(0);
    assert_eq!((line.approved, line.waits), (Some(Version(1)), Some(Version(2))));
    assert!(ruling(&world, "shop/a", 4).unwrap().accepted);
    assert!(!ruling(&world, "shop/b", 4).unwrap().accepted, "its limit is still 1");
    let checks = serde_json::from_value(json!([{"rule": "moves-at-most", "percent": 5}])).unwrap();
    let ask =
        ChangeMandate { checks: Some(checks), words: Some("Any price may count.".into()), ..change(ONE, 2) };
    assert_eq!(block_on(world.team.change_mandate(&agent("writer"), &ask)).unwrap().version, Version(3));
    let line = lines(&world).remove(0);
    assert_eq!(line.approved, Some(Version(1)));
    let story =
        block_on(world.team.mandate(&ana(), &factkeep_team::shapes::MandateAsk { mandate: key(ONE) }));
    let next = story.unwrap().next.unwrap();
    assert_eq!((next.checks.len(), next.about.unwrap().text.as_str()), (1, "Any price may count."));
    assert_eq!(next.says.unwrap().per_day, 2, "what an earlier change said stays");
}

fn a_change_in_place_that_cannot_be<S: Store>(world: World<S>) {
    let world = keeping(world);
    try_put(&world, ONE, None, mandate(&terms(&json!({"per_day": 5})))).unwrap();
    let refused =
        |ask: &ChangeMandate| block_on(world.team.change_mandate(&ana(), ask)).unwrap_err().report();
    let same = refused(&ChangeMandate { per_day: Some(5), ..change(ONE, 1) });
    assert!(same.message.contains("nothing is different"), "{same:?}");
    let day = refused(&ChangeMandate { until: Some("2029-01-01".into()), ..change(ONE, 1) });
    assert!(day.message.contains("at most a year"), "{day:?}");
    assert_eq!(refused(&ChangeMandate { per_day: Some(6), ..change(ONE, 7) }).code, "conflict");
    assert_eq!(refused(&change(TWO, 1)).code, "not_found");
    let reader = factkeep_team::shapes::Who { role: factkeep_team::shapes::Role::Read, ..ana() };
    let ask = ChangeMandate { per_day: Some(6), ..change(ONE, 1) };
    assert!(block_on(world.team.change_mandate(&reader, &ask)).is_err());
    assert_eq!(world.get(ONE).unwrap().version, Version(1));
}

/// Scenario: trust-page: An agent changed it before
fn a_person_changes_what_an_agent_changed<S: Store>(world: World<S>) {
    let world = keeping(world);
    let strict =
        json!({"per_day": 5, "check": [{"rule": "moves-at-most", "percent": 20}, {"rule": "new-only"}]});
    try_put(&world, ONE, None, mandate(&terms(&strict))).unwrap();
    says(&world, ONE, 1, Act::Approve).unwrap();
    let loose = json!({"per_day": 5, "check": [{"rule": "moves-at-most", "percent": 20}]});
    try_put(&world, ONE, Some(1), mandate(&terms(&loose))).unwrap();
    let ask = ChangeMandate { per_day: Some(3), ..change(ONE, 2) };
    assert_eq!(block_on(world.team.change_mandate(&ana(), &ask)).unwrap(), common::at(ONE, 3));
    let ask = factkeep_team::shapes::MandateAsk { mandate: key(ONE) };
    let story = block_on(world.team.mandate(&ana(), &ask)).unwrap();
    // Both stand there beside each other, so a page can tell each difference, also the one of the agent.
    let (now, next) = (story.now.unwrap(), story.next.unwrap());
    assert_eq!((now.version, now.says.unwrap().per_day, now.checks.len()), (Version(1), 5, 2));
    assert_eq!((next.version, next.says.unwrap().per_day, next.checks.len()), (Version(3), 3, 1));
}

/// Scenario: trust-page: Somebody decided in between
fn a_change_goes_on_from_what_stands<S: Store>(world: World<S>) {
    let world = keeping(world);
    try_put(&world, ONE, None, mandate(&terms(&json!({"per_day": 5})))).unwrap();
    says(&world, ONE, 1, Act::Approve).unwrap();
    let wide = json!({"per_day": 50, "over_people": true});
    try_put(&world, ONE, Some(1), mandate(&terms(&wide))).unwrap();
    let small = |saw| ChangeMandate { sample: Some(7), ..change(ONE, saw) };
    let ask = |ask: &ChangeMandate| block_on(world.team.change_mandate(&ana(), ask));
    says(&world, ONE, 2, Act::Refuse).unwrap();
    // Whoever had the refused one before them did not see the no.
    let refused = ask(&small(2)).unwrap_err().report();
    assert_eq!((refused.code, refused.moved[0].now), ("conflict", Some(Version(1))), "{refused:?}");
    // The page shows the approved one again, and nothing of the refused one comes back with a change of that.
    assert_eq!(ask(&small(1)).unwrap(), common::at(ONE, 3));
    let line = lines(&world).remove(0);
    assert_eq!((line.approved, line.waits), (Some(Version(1)), Some(Version(3))));
    let story = factkeep_team::shapes::MandateAsk { mandate: key(ONE) };
    let next = block_on(world.team.mandate(&ana(), &story)).unwrap().next.unwrap().says.unwrap();
    assert_eq!((next.per_day, next.over_people, next.sample), (5, false, 7));
    // A yes in between takes nothing away: it is still what they saw.
    says(&world, ONE, 3, Act::Approve).unwrap();
    assert_eq!(ask(&ChangeMandate { sample: Some(8), ..change(ONE, 3) }).unwrap(), common::at(ONE, 4));
    // Nothing stands after a no to the first one.
    try_put(&world, TWO, None, mandate(&terms(&json!({})))).unwrap();
    says(&world, TWO, 1, Act::Refuse).unwrap();
    let gone = ask(&ChangeMandate { sample: Some(7), ..change(TWO, 1) }).unwrap_err().report();
    assert_eq!((gone.code, gone.moved[0].now), ("conflict", None), "{gone:?}");
}

/// Scenario: trust-page: Where one came from
fn where_one_came_from_is_told_of_one_version<S: Store>(world: World<S>) {
    let world = keeping(world);
    try_put(&world, PLUGIN, None, plugin("0.1.0", &[("tea-prices", &terms(&json!({})))])).unwrap();
    says(&world, PLUGIN, 1, Act::Approve).unwrap();
    let from = Some(common::at(PLUGIN, 1));
    let line = lines(&world).remove(0);
    assert_eq!((&line.plugin, &line.suggested_plugin), (&from, &from), "it is the only one, and it waits");
    says(&world, ONE, 1, Act::Approve).unwrap();
    try_put(&world, TWO, None, mandate(&terms(&json!({})))).unwrap();
    says(&world, TWO, 1, Act::Approve).unwrap();
    for name in [ONE, TWO] {
        let ask = ChangeMandate { sample: Some(7), ..change(name, 1) };
        block_on(world.team.change_mandate(&ana(), &ask)).unwrap();
    }
    let told = |world: &World<S>| {
        let one =
            |line: MandateLine| (line.plugin, line.written_by, line.suggested_plugin, line.suggested_by);
        lines(world).into_iter().map(one).collect::<Vec<_>>()
    };
    let (writer, ana_name) = (Some("agents/writer".to_owned()), Some(ana().name.to_string()));
    let before = told(&world);
    assert_eq!(before[0], (None, writer.clone(), None, ana_name.clone()), "stock");
    assert_eq!((&before[1].0, &before[1].2, &before[1].3), (&from, &None, &ana_name), "tea");
    let again = says(&world, PLUGIN, 1, Act::Approve).unwrap().mandates;
    assert_eq!(again, [], "the plugin leaves alone what a person changed");
    for name in [ONE, TWO] {
        says(&world, name, 2, Act::Refuse).unwrap();
    }
    let after = told(&world);
    assert_eq!(after[0], (None, writer, None, None), "a refused version is no origin");
    assert_eq!((&after[1].0, &after[1].2, &after[1].3), (&from, &None, &None));
}

/// Scenario: trust-page: A mandate is called by its title
fn a_mandate_is_called_by_its_title<S: Store>(world: World<S>) {
    let world = keeping(world);
    let toml = toml(&terms(&json!({"per_day": 5, "sample": 100})));
    let folder = |title: &str| common::folder(title, &[("mandate.toml", &toml)]);
    try_put(&world, ONE, None, folder("tea-prices")).unwrap();
    assert_eq!(lines(&world)[0].title, "Tea prices", "a name for programs is no title");
    let ask = ChangeMandate { title: Some("  Prices from Harbour Roast ".into()), ..change(ONE, 1) };
    assert_eq!(block_on(world.team.change_mandate(&ana(), &ask)).unwrap(), common::at(ONE, 2));
    assert_eq!(lines(&world)[0].title, "Prices from Harbour Roast");
    says(&world, ONE, 2, Act::Approve).unwrap();
    // Another title waits for a yes like all else, so nobody can give an approved one a false name.
    try_put(&world, ONE, Some(2), folder("Only small prices")).unwrap();
    let line = lines(&world).remove(0);
    assert_eq!((line.title.as_str(), line.waits), ("Prices from Harbour Roast", Some(Version(3))));
    let ask = factkeep_team::shapes::MandateAsk { mandate: key(ONE) };
    let story = block_on(world.team.mandate(&ana(), &ask)).unwrap();
    assert_eq!(story.now.unwrap().title, "Prices from Harbour Roast");
    assert_eq!(story.next.unwrap().title, "Only small prices");
    assert!(ruling(&world, "shop/tea", 4).unwrap().accepted);
    let day = block_on(world.team.today(&ana(), &factkeep_team::shapes::SeenBy::default())).unwrap();
    assert_eq!(day.mandates[0].title, "Prices from Harbour Roast");
    assert_eq!(day.sample[0].under, "Prices from Harbour Roast");
    let named = block_on(world.team.mandate_titles(&[key(ONE), key(TWO)].into())).unwrap();
    assert_eq!(named, [(key(ONE), "Prices from Harbour Roast".to_owned())].into());
    for title in ["  ", "two\nlines", &"x".repeat(201)] {
        let ask = ChangeMandate { title: Some(title.into()), ..change(ONE, 3) };
        let refused = block_on(world.team.change_mandate(&ana(), &ask)).unwrap_err().to_string();
        assert!(refused.contains("title") && refused.contains("200"), "{refused}");
    }
}

/// Scenario: mandates: Its words begin with a heading
fn a_plugin_brings_the_titles_too<S: Store>(world: World<S>) {
    let settings = "name = \"feeds\"\nversion = \"0.1.0\"\nprotocol = 1\n\n[tools.unit]\nabout = \"Is the unit right\"\n\
                    run = [\"python3\", \"unit.py\"]\n";
    let toml = toml(&terms(&json!({})));
    let files = [
        ("plugin.toml", settings),
        ("unit.py", "pass"),
        ("mandates/tea-prices/mandate.toml", &toml),
        ("mandates/tea-prices/README.md", "# Prices from Harbour Roast\n\nWhy."),
        ("mandates/stock/mandate.toml", &toml),
    ];
    try_put(&world, PLUGIN, None, common::folder("Feeds", &files)).unwrap();
    says(&world, PLUGIN, 1, Act::Approve).unwrap();
    let titles: Vec<_> = lines(&world).into_iter().map(|line| line.title).collect();
    assert_eq!(titles, ["Stock", "Prices from Harbour Roast"]);
    let stored = world.get(ONE).unwrap().fact.value["_artifact"]["title"].clone();
    assert_eq!(stored, "Prices from Harbour Roast", "each page of it has this title");
}

/// Scenario: mandates: A plugin brings two
fn a_plugin_that_was_a_draft_brings_them_too<S: Store>(world: World<S>) {
    let task = factkeep_team::shapes::NewTask { needs_yes: true, ..common::new("feeds") };
    world.assign(vec![task]);
    let writer = agent("writer");
    let held = world.claim(&writer).unwrap().held;
    let value = plugin("0.1.0", &[("tea-prices", &terms(&json!({})))]);
    let made = Made { artifact: value, ..common::made(PLUGIN, None, "") };
    let push = Push { artifacts: vec![made], ..common::done(&held) };
    let draft = world.push(&writer, &push).unwrap().written.remove(0);
    assert!(draft.key.as_str().starts_with("sys/drafts/"), "{draft:?}");
    let decided = says(&world, draft.key.as_str(), 1, Act::Approve).unwrap();
    assert_eq!(decided.stands, Some(common::at(PLUGIN, 1)));
    assert_eq!(decided.mandates, [common::at(ONE, 1)]);
}
