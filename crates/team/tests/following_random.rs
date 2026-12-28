//! Agents and people do random things with twenty pieces of work that follow one page, over two teams, while its steps are
//! read anew. Then the whole history is checked. A failure names the number that repeats the callers.
#![allow(clippy::unwrap_used, clippy::panic, reason = "a failure should stop the test")]

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

use common::{World, agent, ana, block_on, key, made, nothing, who};
use factkeep_contract::{
    Act, Artifact, At, Dependency, Key, Record, Review, Run, Stands, State, Store, Task, Version,
};
use factkeep_team::shapes::{
    Around, ClaimAsk, DecideSteps, Follow, Followed, GiveStep, PlaceResult, Push, ReadSteps, Role, RunEvent,
    RunIs, SendBack, SetMember, Sign, Signed, StepDone, Stop, Verdict, Who,
};
use factkeep_team::{Error, Someone, Team};

const PAGE: &str = "handbook/release";
const NEWS: &str = "news";
const RUNS: usize = 20;
const CALLERS: u64 = 4;
const TURNS: usize = 220;
const TEXT: &str = "\
- Maker: builder
- Tester: checker
- Owner: Ana

1. The maker plans it.
2. The owner signs the plan.
3. The maker writes what is new, and puts it into [News](../news.md).
4. The tester tries it.
5. The owner signs it.
";

struct Random(u64);

impl Random {
    fn below(&mut self, most: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % u64::try_from(most).unwrap()).unwrap()
    }

    fn step(&mut self) -> String {
        format!("step-{}", self.below(5) + 1)
    }
}

fn ben() -> Who {
    who("people/ben", Role::Work, "page")
}

fn around() -> Around {
    let person = |name: &str| Someone { key: key(&format!("people/{name}")), called: name.into() };
    Around {
        people: vec![person("ana"), person("ben")],
        links: [("../news.md".to_owned(), key(NEWS))].into(),
    }
}

/// What one person named with their signature.
type Named = BTreeSet<(Key, Version)>;

struct Caller<'a, S> {
    team: &'a Team<S>,
    world: &'a World<S>,
    work: &'a [Followed],
    random: Random,
    named: &'a Mutex<Named>,
}

impl<S: Store> Caller<'_, S> {
    fn turn(&mut self, turn: usize) -> Result<(), Error> {
        let work = &self.work[self.random.below(self.work.len())];
        let run = work.run.clone();
        match self.random.below(20) {
            0..=8 => return self.agent(turn),
            9..=12 => return self.sign(work),
            13..=14 => {
                let (to, why) = (format!("step-{}", self.random.below(3) + 1), "It is not right".to_owned());
                block_on(self.team.send_back(&ana(), &SendBack { run, to, why, held: None }))?;
            }
            15 => {
                let to =
                    ["agents/builder", "agents/checker", "people/ben", "people/ana"][self.random.below(4)];
                block_on(
                    self.team.give_step(&ben(), &GiveStep { run, step: self.random.step(), to: key(to) }),
                )?;
            }
            16 => {
                let done = StepDone { run, step: self.random.step(), note: "By hand".into() };
                block_on(self.team.step_done(&ben(), &done))?;
            }
            17 => {
                let story = block_on(self.team.run(&ben(), &run))?;
                let Some(one) = story.sign.first() else { return Ok(()) };
                let place = (self.random.below(2) == 0).then(|| key(&format!("archive/{turn}")));
                let ask = PlaceResult { run, result: one.what.key.clone(), saw: one.what.version, place };
                block_on(self.team.place_result(&ben(), &ask))?;
            }
            18 => return self.read_anew(turn),
            _ if self.random.below(12) == 0 => {
                block_on(self.team.stop(&ben(), &Stop { run, why: "We wait".into() }))?;
            }
            // Ben changes a result, perhaps in the moment in which Ana signs it.
            _ => {
                let story = block_on(self.team.run(&ben(), &run))?;
                let Some(one) = story.sign.last() else { return Ok(()) };
                let text = format!("Ben says so in turn {turn}");
                let page = made(one.what.key.as_str(), Some(one.what.version.0), &text);
                block_on(self.team.push(&ben(), &Push { artifacts: vec![page], ..nothing(None) }))?;
            }
        }
        Ok(())
    }

    fn agent(&mut self, turn: usize) -> Result<(), Error> {
        let name = if self.random.below(3) == 0 { "checker" } else { "builder" };
        let me = Who { instance: format!("i{}", self.random.below(3)), ..agent(name) };
        let Some(claimed) = block_on(self.team.claim(&me, &ClaimAsk::default()))? else { return Ok(()) };
        if self.random.below(4) == 0 {
            let run = claimed.task.step.as_ref().unwrap().run.clone();
            let ask = SendBack {
                run,
                to: self.random.step(),
                why: "I found a mistake".into(),
                held: Some(claimed.held.clone()),
            };
            // To a later step it is refused, and the work is handed in instead.
            if block_on(self.team.send_back(&me, &ask)).is_ok() {
                return Ok(());
            }
        }
        let text = format!("{name} says so in turn {turn}, {}", self.random.0);
        let again = claimed.task.outputs.first().filter(|_| self.random.below(3) > 0);
        let mut pages: Vec<_> = again
            .and_then(|one| self.world.get(one.key.as_str()))
            .map(|now| made(now.key.as_str(), Some(now.version.0), &text))
            .into_iter()
            .collect();
        if pages.is_empty() && self.random.below(4) > 0 {
            pages.push(made(&format!("pages/{}", self.random.0), None, &text));
        }
        block_on(self.team.push(&me, &Push { artifacts: pages, ..common::done(&claimed.held) }))?;
        Ok(())
    }

    /// Signs what the run shows, but forgets the last result now and then.
    fn sign(&mut self, work: &Followed) -> Result<(), Error> {
        let story = block_on(self.team.run(&ana(), &work.run))?;
        let Some(step) = story.line.work.as_ref().and_then(|work| work.step.clone()) else { return Ok(()) };
        let results = story.sign.into_iter();
        let results =
            results.map(|one| Signed { key: one.what.key, saw: one.what.version, place: one.place });
        let mut results: Vec<Signed> = results.collect();
        let forgot = self.random.below(5) == 0 && results.pop().is_some();
        // Ben changes one between the look and the signature.
        let page = results.first().filter(|_| self.random.below(4) == 0);
        let text = format!("Ben was faster, {}", self.random.0);
        let page = page.map(|one| made(one.key.as_str(), Some(one.saw.0), &text));
        let changed = page.is_some_and(|page| {
            block_on(self.team.push(&ben(), &Push { artifacts: vec![page], ..nothing(None) })).is_ok()
        });
        let ask = Sign { run: work.run.clone(), step, results, note: String::new() };
        block_on(self.team.sign(&ana(), &ask))?;
        assert!(!forgot, "a signature without one of the results counted");
        assert!(!changed, "a signature counted for a version that nobody saw");
        self.named.lock().unwrap().extend(ask.results.into_iter().map(|one| (one.key, one.saw)));
        Ok(())
    }

    fn read_anew(&mut self, turn: usize) -> Result<(), Error> {
        let saw = self.world.get(PAGE).map(|record| record.version.0);
        let text = TEXT.replace("tries it", &format!("tries it {turn} times"));
        let page = made(PAGE, saw, &text);
        block_on(self.team.push(&ben(), &Push { artifacts: vec![page], ..nothing(None) }))?;
        let ask = ReadSteps { key: key(PAGE), saw: None, is_try: false };
        let read = block_on(self.team.read_steps(&ben(), &ask, &around()))?;
        let Some(saw) = read.version else { return Ok(()) };
        let yes = DecideSteps { key: key(PAGE), saw, what: Verdict::Approve, text: String::new() };
        block_on(self.team.decide_steps(&ana(), &yes)).map(|_| ())
    }
}

fn many_do_random_things<S: Store>(world: &World<S>, seed: u64) {
    for name in ["builder", "checker"] {
        let ask = SetMember { agent: agent(name).name, stands: Some(Stands::Team), undo: None };
        block_on(world.team.set_member(&ana(), &ask)).unwrap();
    }
    for (page, text) in [(NEWS, "What is new."), (PAGE, TEXT)] {
        world.push(&ben(), &Push { artifacts: vec![made(page, None, text)], ..nothing(None) }).unwrap();
    }
    let ask = ReadSteps { key: key(PAGE), saw: None, is_try: false };
    block_on(world.team.read_steps(&ben(), &ask, &around())).unwrap();
    let yes = DecideSteps { key: key(PAGE), saw: Version(1), what: Verdict::Approve, text: String::new() };
    block_on(world.team.decide_steps(&ana(), &yes)).unwrap();
    let start = |number: usize| {
        let ask = Follow { key: key(PAGE), line: format!("Release {number}"), list: None };
        block_on(world.team.follow(&ben(), &ask)).unwrap()
    };
    let work: Vec<Followed> = (0..RUNS).map(start).collect();

    let named = Mutex::new(Named::new());
    let other = Team::new(world.store.clone(), world.clock.clone());
    let teams = [&world.team, &other];
    let went_well: usize = std::thread::scope(|scope| {
        let callers: Vec<_> = (0..CALLERS)
            .map(|number| {
                let team = teams[usize::try_from(number).unwrap() % 2];
                let random = Random((seed + 1) * 0x9E37_79B9 + number * 7_919);
                let mut caller = Caller { team, world, work: &work, random, named: &named };
                scope.spawn(move || (0..TURNS).filter(|turn| caller.turn(*turn).is_ok()).count())
            })
            .collect();
        callers.into_iter().map(|caller| caller.join().unwrap()).sum()
    });
    assert!(went_well > 200, "seed {seed}: only {went_well} turns did something");
    check(world, &work, &named.into_inner().unwrap(), seed);
}

fn history<S: Store>(world: &World<S>, key: &Key) -> Vec<Record> {
    block_on(world.store.history(std::slice::from_ref(key), At::Latest)).unwrap().remove(0)
}

fn text(record: &Record) -> String {
    serde_json::to_string(&Artifact::read(&record.fact).unwrap().unwrap().body).unwrap()
}

fn check<S: Store>(world: &World<S>, work: &[Followed], named: &Named, seed: u64) {
    let (mut signatures, mut returns, mut placed, mut over) = (0, 0, 0, 0);
    for one in work {
        let runs: Vec<Run> = history(world, &one.run).iter().filter_map(|now| Run::read(&now.fact)).collect();
        let last = runs.last().unwrap();
        assert!(
            runs.iter().all(|run| run.playbook == last.playbook && run.tasks == last.tasks),
            "seed {seed}: a run changed its steps"
        );
        returns += last.sent_back.len();
        let story = block_on(world.team.run(&ana(), &one.run)).unwrap();
        over += usize::from(story.line.stage == RunIs::Kept);
        let of = |what| story.happened.iter().filter(|one| one.what == what).count();
        assert_eq!(of(RunEvent::SentBack), last.sent_back.len(), "seed {seed}");

        let mut signed = 0;
        for task in last.tasks.values() {
            let records = history(world, task);
            let read = |now: &Record| Task::read(&now.fact).unwrap();
            let tasks: Vec<Task> = records.iter().map(read).collect();
            let now = tasks.last().unwrap();
            assert!(
                tasks.iter().all(|task| task.goal == now.goal),
                "seed {seed}: a step says something else"
            );
            // Whatever a step ever gave is with it still, or stands where a person put it.
            let stands: BTreeMap<&Key, &Key> = now
                .drafts
                .iter()
                .filter_map(|draft| Some((&draft.key, &draft.stands.as_ref()?.key)))
                .collect();
            let is_here = |key: &Key| now.outputs.iter().any(|output| output.key == *key);
            for output in tasks.iter().flat_map(|task| &task.outputs) {
                let key = stands.get(&output.key).copied().unwrap_or(&output.key);
                assert!(is_here(key), "seed {seed}: `{}` of `{task}` is lost", output.key);
            }
            for (draft, place) in stands {
                let page = history(world, place).remove(0);
                let from = history(world, draft);
                // The place adds the sign of a document, and not one other word.
                let signed = |from: &Record| {
                    text(from).replacen("\":\"", "\":\"---\\nicon: doc\\ncolor: grey\\n---\\n\\n", 1)
                };
                let from = from.iter().find(|from| signed(from) == text(&page)).unwrap();
                assert!(
                    named.contains(&(draft.clone(), from.version)),
                    "seed {seed}: `{place}` is there and nobody signed it"
                );
                placed += 1;
            }
            let is_yes = now.step.as_ref().unwrap().is_yes;
            let ends = tasks.iter().zip(&records).skip(1).zip(&tasks);
            let ends =
                ends.filter(|((task, _), before)| task.state == State::Done && before.state != State::Done);
            for ((_, record), _) in ends.filter(|_| is_yes) {
                assert!(record.by.agent.is_none(), "seed {seed}: an agent signed");
                signed += 1;
            }
            for output in &now.outputs {
                for yes in history(world, &Review::decision_key(&output.key)) {
                    let Some(Ok(Review { act: Act::Approve, .. })) = Review::read(&yes.fact) else {
                        continue;
                    };
                    let about: &Dependency = &yes.fact.rests_on[0];
                    let before =
                        history(world, &output.key).into_iter().filter(|one| one.commit < yes.commit);
                    let newest = before.max_by_key(|one| one.version).map(|one| one.version);
                    assert!(
                        newest.is_none_or(|newest| newest == about.version),
                        "seed {seed}: `{}` got a yes when it was newer already",
                        output.key
                    );
                    let is_placed = now.drafts.iter().any(|draft| draft.stands.as_ref() == Some(about));
                    assert!(
                        is_placed || named.contains(&(output.key.clone(), about.version)),
                        "seed {seed}: `{}` has a yes that nobody gave it",
                        output.key
                    );
                }
            }
        }
        assert_eq!(of(RunEvent::Signed), signed, "seed {seed}");
        signatures += signed;
    }
    // Otherwise the checks above say nothing.
    let enough = signatures > 5 && returns > 3 && placed > 1 && over > 0;
    assert!(enough, "seed {seed}: {signatures} signed, {returns} back, {placed} placed, {over} over");
}

#[test]
fn in_memory() {
    for seed in 0..4 {
        many_do_random_things(&common::in_memory(), seed);
    }
}

#[test]
fn in_a_file() {
    let folder = tempfile::tempdir().unwrap();
    many_do_random_things(&common::in_a_file(&folder), 7);
}
