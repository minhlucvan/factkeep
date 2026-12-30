//! What the requests and answers of a team say of themselves, compared with what serde reads and writes.
//!
//! Every type that a program sends or gets has an example here with all of its fields.

use factkeep_conformance::shapes::{agrees, is_written_as_described};
use factkeep_contract::{Dependency, Key, Version};
use factkeep_team::shapes::*;
use serde_json::{Value, json};

const AT: &str = "2026-12-25T09:30:00Z";
const HASH: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

fn held() -> Value {
    json!({"task": "sys/tasks/1", "claim": 2})
}

fn at() -> Value {
    json!({"key": "prices/may", "version": 2})
}

fn tip() -> Value {
    json!({"title": "t", "when": "w", "do": "d", "why": "y", "not_when": "n", "ends_if": "e"})
}

/// What an agent tries, as it comes with a task.
fn own_try() -> Value {
    json!({
        "suggestion": "sys/suggestions/f1042-3-k9f2/agents/writer/1", "page": "agents/writer", "path": "AGENTS.md",
        "edits": [{"old": "one", "new": "two"}], "state": "open", "has": 1, "wants": 6, "said": said_of_try("longer"),
    })
}

fn said_of_try(act: &str) -> Value {
    json!({"act": act, "by": "people/ana", "at": AT, "text": "More", "wrote": {"version": 5, "before": 4}})
}

#[test]
fn trying_something_better() {
    let (on, edits) = ("sys/suggestions/f1042-3-k9f2/agents/writer/1", json!([{"old": "one", "new": "two"}]));
    agrees::<BeginTry>(&[json!({
        "page": "agents/writer", "saw": 4, "path": "AGENTS.md", "edits": edits, "why": "Ana asks for it.",
    })]);
    agrees::<NameResult>(&[json!({"suggestion": on, "result": at()})]);
    agrees::<WithdrawTry>(&[json!({"suggestion": on})]);
    let decide = |act: &str| {
        json!({
            "suggestion": on, "saw": 2, "act": act, "page_saw": 5, "back": 4, "text": "t", "unmoved": [at()],
        })
    };
    agrees::<DecideTry>(&["yes", "longer", "no", "take_back"].map(decide));
    agrees::<TriesAsk>(&[json!({
        "page": "a", "by": "agents/writer", "state": "withdrawn", "after": on, "limit": 5,
    })]);
    let result = with(at(), json!({"title": "t", "good": false, "text": "No"}));
    let one = json!({
        "key": on, "version": 2, "page": at(), "title": "t", "path": "AGENTS.md",
        "edits": [{"old": "one", "new": "two", "stands": true}], "why": "w", "by": "agents/writer", "at": AT,
        "state": "yes", "wants": 3, "results": [result], "hidden": 1, "said": said_of_try("yes"), "decides": "people/ana",
        "can": ["take_back"], "why_not": "It moved", "judged": [at()],
    });
    agrees::<TryShown>(std::slice::from_ref(&one));
    agrees::<Tries>(&[
        json!({"suggestions": [one], "total": 2, "next": on, "unreadable": [{"key": on, "problem": "p"}],
        }),
    ]);
}

#[test]
fn the_talk_with_an_agent() {
    let words = json!({"words": {"text": "x", "now": true}});
    let message = json!({
        "key": "sys/messages/agents/a/1", "version": 2, "says": words, "by": "people/ana", "at": AT,
        "state": {"done": {"at": AT, "text": "t"}},
    });
    agrees::<WriteMessage>(&[json!({"agent": "agents/a", "says": words})]);
    agrees::<HearMessage>(&[
        json!({"message": "sys/messages/agents/a/1", "saw": 1, "became": "given"}),
        json!({"message": "sys/messages/agents/a/1", "saw": 1, "became": "done", "text": "t"}),
        json!({"message": "sys/messages/agents/a/1", "saw": 1, "became": "lost", "text": "t"}),
    ]);
    agrees::<MessagesAsk>(&[json!({"agent": "agents/a", "open": true})]);
    agrees::<Messages>(&[json!({
        "agent": "agents/a", "messages": [message], "more": true, "heard_at": AT, "quiet": true,
        "halted": {"off": true, "by": "people/ana", "at": AT, "why": "w", "arrived": true},
    })]);
    let step = |is: &str| json!({"id": "1", "what": "bash: ls", "is": is});
    let steps = json!([step("runs"), step("done"), step("failed")]);
    agrees::<TellWork>(&[json!({"runs": true, "at": "sys/tasks/1", "steps": steps})]);
    agrees::<Work>(&[json!({"runs": true, "at": "sys/tasks/1", "told_at": AT, "steps": steps})]);
}

fn by_ana() -> Value {
    json!({"by": "people/ana", "at": AT})
}

fn new_task() -> Value {
    json!({
        "name": "sum", "title": "Sum", "goal": "Add up", "for": "agents/writer", "after": ["read"],
        "inputs": [{"key": "a", "version": 1}], "scope": "prices/", "locks": ["a"], "needs_tip": true,
        "needs_yes": true, "gives": [{"key": "a", "form": "one line"}], "reason": "r", "page": "prices/may", "until": "2026-12-31",
    })
}

fn task() -> Value {
    json!({
        "title": "Sum", "goal": "Add up", "asked_by": "ana", "asked_at": AT, "depth": 0, "tries": 0, "asked": 0,
        "state": "open",
    })
}

fn line() -> Value {
    json!({
        "key": "sys/tasks/1", "version": 1, "title": "Sum", "for": "agents/writer", "scope": "prices",
        "question": {"bundle": at(), "tool": "sum"}, "step": {"run": "sys/runs/1", "step": "a"}, "asked_by": "ana",
        "state": {"waiting": "Which month?"}, "blocked_by": ["sys/tasks/2"], "decide": [at()], "not_for": ["ana"],
        "missing": ["prices/east"], "note": "No list", "changed_at": AT, "is": "waits", "page": "prices/may",
        "own_page": "prices/may/sum", "until": "2026-12-31", "begun": by_ana(), "changed": by_ana(), "by_words": 3,
        "made": [at()],
    })
}

/// A list has the fields of a line and one more.
fn board_line() -> Value {
    let mut line = line();
    line["stage"] = json!("waiting");
    line
}

fn with(mut value: Value, more: Value) -> Value {
    for (name, held) in more.as_object().into_iter().flatten() {
        value[name] = held.clone();
    }
    value
}

#[test]
fn asking_for_work() {
    agrees::<NewTask>(&[new_task(), json!({"name": "a", "title": "A", "goal": "g"})]);
    agrees::<Assign>(&[json!({"tasks": [new_task()], "from": held()})]);
    agrees::<Assigned>(&[json!({"tasks": ["sys/tasks/1"], "existed": [board_line()], "held": held()})]);
    agrees::<ClaimAsk>(&[json!({"task": "sys/tasks/1", "minutes": 5, "runner": true}), json!({})]);
    let you =
        json!({"name": "agents/writer", "role": "work", "instance": "one", "chosen": true, "model": "m"});
    let person = json!({
        "questions": [line()], "questions_total": 1, "artifacts": [at()], "artifacts_total": 1, "facts": [at()],
        "facts_total": 1, "doubted": [with(at(), json!({"because": at()}))], "doubted_total": 1,
    });
    agrees::<Inbox>(&[json!({
        "you": you, "agent": at(), "holds": [line()], "ready": [line()], "ready_total": 1, "person": person,
        "decide_at": "http://localhost",
    })]);
    let given = with(at(), json!({"approved": true, "helped": 1, "judged": 2, "tip": tip()}));
    agrees::<Claimed>(&[json!({
        "held": held(), "task": task(), "tips": [given], "instructions": "i", "from_outside": "f", "on_trial": true,
        "trying": {"note": "n", "suggestions": [own_try()]},
    })]);
    let asks = json!([{"text": "Which month?", "answers": ["May", "June"]}, {"text": "For whom?"}]);
    agrees::<Ask>(&[
        json!({"held": held(), "question": "Which month?"}),
        json!({"held": held(), "questions": asks}),
    ]);
    agrees::<Answer>(&[
        json!({"task": "sys/tasks/1", "saw": 2, "text": "May", "drop": true}),
        json!({"task": "sys/tasks/1", "saw": 2, "answers": [{"question": "Which month?", "answer": "May"}]}),
    ]);
    agrees::<GiveUp>(&[json!({"held": held(), "note": "No access", "drop": true})]);
    agrees::<Outbox>(&[json!({"asked": [line()], "asked_total": 1, "waits_for_approval": [at()]})]);
}

#[test]
fn handing_in() {
    agrees::<Push>(&[
        json!({
            "held": held(), "used": [at()], "artifacts": [{"key": "a", "saw": 1, "artifact": {"free": 1}}],
            "edits": [{"key": "a", "saw": 1, "edits": [{"old": "a", "new": "b"}]}], "facts": [{"free": 1}], "done": true,
            "note": "n", "stays": {"prices/may": "Still right"}, "next": [new_task()], "dry_run": true, "order": 3,
            "seen": [{"box": "It fits on one page", "is": false, "saw": "Two pages"}],
        }),
        json!({}),
    ]);
    let edited = json!({"key": "a", "version": 2, "changes": [{"line": 3, "old": "a", "new": "b"}]});
    agrees::<Pushed>(&[json!({
        "written": [at()], "drafts": [{"key": "sys/drafts/1/1", "place": "a"}], "edited": [edited],
        "tasks": ["sys/tasks/1"], "existed": [board_line()], "held": held(),
    })]);
    let place = json!({"cell": {"row": "a", "column": "b"}});
    agrees::<Judge>(&[json!({
        "key": "a", "saw": 1, "act": "refuse", "text": "Too low", "at": place, "unmoved": [at()], "place": "b",
        "leave": true,
    })]);
    let step = json!({"run": "sys/runs/1", "step": "a"});
    agrees::<Decided>(&[with(
        at(),
        json!({
            "opened": [step], "begun": [step], "opened_tasks": ["a"], "begun_tasks": ["a"], "stands": at(),
        }),
    )]);
    agrees::<Origin>(&[json!({
        "version": 1, "task": "sys/tasks/1", "step": step, "by": "agents/writer", "instance": "one", "agent": at(),
        "inputs": [{"key": "a"}],
    })]);
}

#[test]
fn seeing_where_work_stands() {
    agrees::<BoardAsk>(&[json!({
        "stage": "ready", "for": "agents/writer", "scope": "prices/", "asked_by": "ana", "questions": true, "names": true,
        "needs_yes": true, "after": "sys/tasks/1", "limit": 5,
    })]);
    agrees::<Board>(&[json!({
        "counts": {"ready": 2, "done": 1}, "lines": [board_line()], "total": 3, "next": "sys/tasks/1", "upto": 9,
        "agents": {"agents/writer": 1}, "askers": {"ana": 1}, "scopes": {"prices": 1},
    })]);
    agrees::<Story>(&[json!({
        "line": board_line(), "task": task(),
        "steps": [{"version": 1, "at": AT, "by": {"person": "ana"}, "state": "open", "note": "n"}], "above": [line()],
        "below": [line()], "cut": true,
    })]);
    let changed = json!({"key": "a", "version": 1, "status": "proposed", "commit": 7, "at": AT, "by": {}});
    agrees::<Changes>(&[json!({
        "changed": [changed], "unreadable": [{"key": "a", "problem": "line 3"}], "upto": 9, "more": true,
    })]);
}

#[test]
fn tools_and_tips() {
    agrees::<Query>(&[json!({"tool": "sys/bundles/shop/sum", "question": "q", "event": "e"})]);
    agrees::<TriggerAsk>(&[json!({"bundles": {"sys/bundles/shop": HASH}})]);
    agrees::<Triggered>(&[json!({"asked": ["a"], "stopped": ["b"], "quiet": {"c": "It is off"}})]);
    agrees::<ToolList>(&[json!({"tools": [{"tool": "a", "about": "b", "bundle": at()}]})]);
    let answer = json!({
        "key": "a", "version": 1, "report": "r", "rests_on": [at()], "facts": [{"key": "a", "version": 1, "value": 3}],
    });
    agrees::<Queried>(&[json!({
        "task": "sys/tasks/1", "tool": "a", "bundle": at(), "stage": "done", "why": "w", "for": "agents/writer",
        "blocked_by": ["a"], "answer": answer,
    })]);
    agrees::<TipsAsk>(&[json!({"scope": "prices/"})]);
    agrees::<TipList>(&[json!({"tips": [with(at(), json!({
        "reach": "shadow", "why": "w", "waits": 2, "by": "ana", "helped": 1, "judged": 2, "used_by": {"m": 1},
        "tip": tip(),
    }))]})]);
}

#[test]
fn playbooks() {
    let said = json!({"by": "ana", "at": AT, "why": "Too early"});
    agrees::<Start>(&[json!({"playbook": "a", "scope": "prices/", "works_on": {"month": "b"}, "why": "w"})]);
    agrees::<Started>(&[json!({"run": "sys/runs/1", "playbook": at(), "tasks": {"a": "sys/tasks/1"}})]);
    agrees::<Skip>(&[json!({"run": "sys/runs/1", "step": "a", "why": "w"})]);
    agrees::<Stop>(&[json!({"run": "sys/runs/1", "why": "w"})]);
    agrees::<PlaybooksAsk>(&[json!({"scope": "prices/"}), json!({})]);
    agrees::<RunsAsk>(&[json!({"scope": "prices/", "going": true, "of": "handbook/release"})]);
    let run = json!({
        "run": "sys/runs/1", "playbook": at(), "scope": "prices", "stage": "going", "started_by": "ana",
        "started_at": AT, "decide": [at()], "work": work_at(),
    });
    agrees::<RunList>(&[json!({"runs": [run]})]);
    agrees::<RunStory>(&[with(
        run,
        json!({
            "works_on": {"month": "b"}, "why": "w", "stopped": said, "sign": [to_sign()],
            "happened": [{
                "what": "sent_back", "at": AT, "by": "x", "step": "step-2", "to": "step-1", "why": "w", "gave": [at()],
            }],
            "steps": [{
                "name": "a", "title": "A", "says": "A, and B", "made": [to_sign()], "task": "sys/tasks/1", "stage": "undecided", "is_yes": true, "for": "agents/writer", "by": ["x"],
                "gave": [at()], "stays": [{"key": "a", "version": 1, "why": "w"}], "blocked_by": ["a"], "decide": [at()],
                "not_for": ["x"], "why": "w", "skipped": said, "noes": 1,
            }],
        }),
    )]);
    agrees::<PlaybookList>(&[json!({"playbooks": [{
        "key": "a", "approved": 1, "newer": 2, "playbook": {"title": "t", "when": "w"}, "problem": "p",
        "runs": {"going": 1, "kept": 1, "skipped": 0, "stopped": 0},
        "steps": {"a": {"noes": 1, "decided": 2, "waited": 60}},
    }]})]);
}

#[test]
fn people_and_their_pages() {
    agrees::<AskPage>(&[json!({"page": at(), "for": "agents/writer", "question": "q"})]);
    agrees::<AskedPage>(&[json!({"question": "sys/tasks/1"})]);
    agrees::<Reply>(&[json!({"held": held(), "text": "t", "rests_on": [at()]})]);
    agrees::<UnderAsk>(&[json!({"page": "a"})]);
    let answer = json!({"text": "Yes", "rests_on": [at()], "by": "agents/writer", "at": AT});
    agrees::<Under>(&[json!({
        "questions": [{
            "question": "sys/tasks/1", "version": 1, "about": 1, "text": "t", "asked_by": "ana", "asked_at": AT,
            "for": "agents/writer", "heard_at": AT, "quiet": true, "stage": "done", "answer": answer, "work": ["a"],
        }],
        "total": 1, "newest": 2,
    })]);
    agrees::<Keep>(&[json!({"question": "a", "saw": 1, "page": 2, "text": "t"})]);
    agrees::<MakeWork>(&[json!({
        "question": "a", "saw": 1, "for": "agents/writer", "title": "t", "goal": "g", "needs_yes": true,
    })]);
    agrees::<CloseQuestion>(&[json!({"question": "a", "saw": 1})]);
    agrees::<SetMember>(&[json!({"agent": "agents/writer", "stands": {"trial": {"results": 3}}, "undo": 2})]);
    agrees::<AgentList>(&[json!({"agents": [{
        "agent": "agents/writer", "approved": 1, "waits": 2, "job": "j", "stands": "team", "decided": 2, "heard_at": AT, "quiet": true,
        "seat": {"place": "writes", "window": true, "tools": {}},
        "trial": {"results": 3, "good": 1, "sent_back": 1, "decide": false},
    }]})]);
}

#[test]
fn the_day() {
    let wants = json!([with(
        at(),
        json!({
            "kind": "result", "title": "t", "by": "x", "at": AT, "task": "a", "place": "b", "folder": "c", "trashed": true,
        })
    )]);
    let news = json!([
        {"kind": "page", "page": at(), "title": "t", "by": "ana", "at": AT, "trashed": true},
        {"kind": "folder", "folder": "a", "pages": 1, "at": AT, "changed": 1, "trashed": 1},
        {"kind": "answer", "question": "a", "page": at(), "by": "x", "at": AT},
        {
            "kind": "work", "run": "sys/runs/1", "page": at(), "title": "Release 14", "doing": "Tries it",
            "what": "sent_back", "at": AT, "by": "x", "step": "step-2", "to": "step-1", "why": "w", "gave": [at()],
        },
    ]);
    let mine = with(work_at(), json!({"run": "sys/runs/1", "is_yes": true, "why": "w", "at": AT}));
    agrees::<Today>(&[json!({
        "yes": wants, "yes_total": 1, "own": wants, "own_total": 1, "mine": [mine], "mine_total": 1,
        "questions": [line()], "questions_total": 1,
        "news": news, "news_total": 4, "upto": 9,
    })]);
    agrees::<SeenAsk>(&[json!({"upto": 9, "page": "a"})]);
    agrees::<Beginning>(&[json!({"is_new": true, "folders": [{"key": "a", "approved": true, "pages": 3}]})]);
    agrees::<JournalAsk>(&[json!({"by": "ana", "before": "b", "limit": 5})]);
    agrees::<Journal>(&[json!({
        "entries": [{
            "at": AT, "by": "ana", "act": "not_sure", "title": "t", "words": "w", "pages": [at()], "folder": "a",
            "task": "b", "under": "c", "judged": "approved", "suggestion": "sys/suggestions/f1042-3-k9f2/agents/writer/1", "tried": "took_back", "trashed": true,
        }],
        "next": "n",
    })]);
}

/// Nobody sends these, so only what is written counts.
#[test]
fn plugins() {
    let key = Key::parse("sys/bundles/shop").unwrap();
    let at = AT.parse().unwrap();
    let asked = Asked {
        task: key.clone(),
        version: Version(1),
        tool: "sum".into(),
        title: "t".into(),
        event: Some(factkeep_contract::Event::Query { name: "q".into() }),
        asked_by: "ana".into(),
        asked_at: at,
        stage: Stage::Done,
        why: Some("w".into()),
        refused: false,
    };
    let trigger = TriggerLine {
        asked: 1,
        most: 5,
        last: vec![asked.clone()],
        stopped: Some(Stopped { by: StoppedBy::Failures, why: "w".into() }),
    };
    let version = PluginVersion {
        version: Version(1),
        state: Judged::Waiting,
        by: None,
        at,
        decided_by: Some("ana".into()),
        decided_at: Some(at),
        bundle: serde_json::from_value(json!({"name": "shop", "version": "1", "protocol": 1})).unwrap(),
        problem: Some("p".into()),
        files: vec![PluginFile { path: "a".into(), size: 3, change: Some(FileChange::New) }],
    };
    is_written_as_described(&PluginList {
        plugins: vec![PluginLine {
            key,
            versions: vec![version],
            problem: Some("p".into()),
            answered: 1,
            failed: 0,
            open: 0,
            last: vec![asked],
            triggers: [("t".to_owned(), trigger)].into(),
            seen: Some(Seen { by: "ana".into(), at }),
        }],
    });
    is_written_as_described(&Dependency::new(Key::parse("a").unwrap(), Version(1)));
}

#[test]
fn work_that_follows_a_page() {
    let id = "F1042-K9F2A7QX3M";
    let page = json!({"id": id, "key": "handbook/release", "version": 2});
    let steps = json!({
        "read_from": [{"page": id, "version": 2}], "lead": "agents/planner", "read_by": "people/ana", "read_at": AT,
        "steps": [{
            "says": "The tester tries it.", "title": "Tries it", "role": "Tester", "who": "agents/checker", "uses": id,
            "to": id, "is_yes": true,
        }],
    });
    let shown = json!({"version": 1, "steps": steps, "nobody_signs": "n"});
    agrees::<ReadSteps>(&[json!({"key": "handbook/release", "saw": 2, "try": true})]);
    agrees::<ReadFrom>(&[json!({
        "page": page, "steps": steps, "version": 1, "is_new": true, "unsure": [{"step": 1, "why": "w"}],
        "nobody_signs": "n",
    })]);
    agrees::<DecideSteps>(&[json!({"key": "handbook/release", "saw": 1, "what": "refuse", "text": "t"})]);
    agrees::<PageSteps>(&[
        json!({"page": page, "approved": shown, "waits": shown, "is_older": true, "at": [0, 2], "beside": 1,
        "run": "sys/runs/1", "is_list": true}),
    ]);
    agrees::<Followable>(&[json!({"page": page, "title": "t", "steps": 4, "going": 1})]);
    agrees::<Follow>(&[json!({"key": "handbook/release", "line": "Release 14", "list": "releases"})]);
    agrees::<Followed>(&[json!({
        "run": "sys/runs/1", "page": page, "list": page, "steps": at(), "tasks": {"step-1": "sys/tasks/1"},
    })]);
    agrees::<GiveStep>(&[json!({"run": "sys/runs/1", "step": "step-1", "to": "agents/checker"})]);
    agrees::<StepDone>(&[json!({"run": "sys/runs/1", "step": "step-1", "note": "n"})]);
    let signed = json!({"key": "sys/drafts/1/1", "saw": 1, "place": "news/fourteen"});
    agrees::<Sign>(&[json!({"run": "sys/runs/1", "step": "step-4", "results": [signed], "note": "n"})]);
    agrees::<PlaceResult>(&[json!({
        "run": "sys/runs/1", "result": "sys/drafts/1/1", "saw": 1, "place": "news/fourteen",
    })]);
    agrees::<ToSign>(&[to_sign()]);
    agrees::<SendBack>(&[json!({"run": "sys/runs/1", "to": "step-1", "why": "w", "held": held()})]);
}

fn to_sign() -> Value {
    json!({
        "what": at(), "title": "t", "is_draft": true, "place": "news/fourteen", "chosen_by": "people/ben", "why": "w",
    })
}

fn work_at() -> Value {
    json!({
        "page": {"id": "F1042-K9F2A7QX3M", "key": "releases/release-14", "version": 1}, "title": "Release 14",
        "stage": "waits", "step": "step-4", "doing": "Reads all of it", "who": "people/ana", "trashed": true,
    })
}

#[test]
fn doing_tasks_by_hand() {
    let task = "sys/tasks/1";
    for to in ["to_do", "in_work", "waits", "done", "dropped"] {
        agrees::<MoveTask>(&[
            json!({"task": task, "saw": 1, "to": to, "note": "n", "for_nobody": true, "writing": true}),
        ]);
    }
    let all = json!({
        "task": task, "saw": 1, "title": "t", "goal": "g", "for": "people/tom", "page": "a", "until": "2026-12-31",
        "follows": "handbook/letters", "add_boxes": true,
    });
    let none = json!({"task": task, "saw": 1, "for": null, "page": null, "until": null, "follows": null});
    agrees::<ChangeTask>(&[all.clone(), none.clone(), json!({"task": task, "saw": 1})]);
    let undo = json!({"task": task, "saw": 2, "to": "to_do"});
    agrees::<MovedTask>(&[json!({"line": line(), "undo": undo})]);
    agrees::<ChangedTask>(&[json!({"line": line(), "undo": none, "works_by_older": "agents/writer"})]);
    agrees::<OpenTask>(&[json!({"task": task, "saw": 1})]);
    agrees::<OpenedTask>(&[json!({"line": line(), "page": at()})]);
    agrees::<AddResult>(&[json!({"task": task, "saw": 1, "page": at()})]);
    agrees::<MyTasksAsk>(&[json!({"day": "2026-12-29"})]);
    agrees::<MyTasks>(&[json!({
        "this_week": [line()], "this_week_total": 1, "later": [line()], "later_total": 1, "asked": [line()],
        "asked_total": 1, "days": [{"task": "sys/tasks/1", "day": "2026-12-29"}], "done": [line()], "done_total": 1,
    })]);
    agrees::<NewWords>(&[json!({"version": 3, "by": "people/ana", "title": "t", "goal": "g", "order": 4})]);
}

/// What a page says about the work that it is, and what a claim says about the page.
#[test]
fn a_page_that_is_work() {
    let page = json!({"id": "F1042-K9F2A7QX3M", "key": "handbook/letters", "version": 3});
    let inside = json!([{"key": "handbook/letters/examples", "title": "Examples"}]);
    let follows =
        json!({"page": page, "title": "Letters", "approved": true, "works_by": 2, "inside": inside});
    let seen = json!({"box": "It is short", "is": true, "saw": "152 words", "by": "agents/writer", "at": AT});
    let work = json!({
        "task": with(line(), json!({"writing": true, "nobody_took": true, "asks": 2})), "is": "waits", "writing": true,
        "may_give": true, "order": {"version": 2, "by": "people/ana", "at": AT},
        "changed": {"version": 3, "by": "agents/checker", "at": AT}, "works_by": 1, "follows": follows, "boxes_to_add": 1,
        "boxes": [{"box": "It is short", "heading": "Done when", "ticked": false, "seen": seen}],
        "questions": [{"text": "Which month?", "answers": ["May"]}], "questions_by": "agents/writer",
    });
    agrees::<WorkPage>(&[work]);
    agrees::<GiveTask>(&[json!({"task": "sys/tasks/1", "saw": 2, "plan": true})]);
    let gone = |why: &str| json!({"approved": false, "missing": why});
    agrees::<FollowedPage>(&[follows, gone("gone"), gone("closed")]);
    let answer = json!({"question": "Which month?", "answer": "May", "by": "people/ana", "at": AT});
    agrees::<OrderText>(&[json!({
        "page": at(), "by": "people/ana", "at": AT, "title": "A letter", "text": "Write it", "answers": [answer],
        "boxes": ["It is short"], "other_words": true,
    })]);
    agrees::<BeginJob>(&[json!({"title": "A letter", "writing": true}), json!({"text": "Write a letter"})]);
}

/// To take the last day away is not the same as to say nothing about it.
#[test]
fn nothing_is_not_none() {
    let read = |value: Value| serde_json::from_value::<ChangeTask>(value).unwrap();
    let said = read(json!({"task": "sys/tasks/1", "saw": 1, "until": null}));
    assert_eq!((&said.until, &said.page), (&Some(None), &None));
    assert_eq!(read(json!(said)), said);
}

#[test]
fn talking_in_threads() {
    let (thread, place) = ("sys/reviews/a/c1", json!({"passage": {"quote": "42 shops"}}));
    agrees::<ThreadsAsk>(&[json!({"page": "a", "resolved": true})]);
    let said = json!({
        "key": thread, "version": 1, "by": "people/ana", "at": AT, "text": "t", "mentions": ["agents/writer"],
        "is_answer": true, "rests_on": [at()], "work": ["sys/tasks/2"], "kept": 3, "doc": {"type": "doc"},
        "links": [],
    });
    let asked = json!({
        "agent": "agents/writer", "question": "sys/tasks/1", "stage": "ready", "heard_at": AT, "quiet": true,
    });
    let one = json!({
        "thread": thread, "about": 2, "at": place, "said": [said], "asked": [asked], "resolved": by_ana(),
        "may_resolve": true,
    });
    agrees::<Threads>(&[json!({"threads": [one], "open": 1, "resolved": 1, "newest": 2})]);
    agrees::<BeginThread>(&[json!({
        "key": "a", "saw": 2, "text": "t", "at": place, "mentions": ["people/tom"], "shown": HASH,
    })]);
    agrees::<ReplyInThread>(&[json!({"thread": thread, "text": "t", "mentions": ["people/tom"]})]);
    agrees::<TurnThread>(&[json!({"thread": thread})]);
    agrees::<SaidInThread>(&[json!({
        "key": "a", "version": 2, "thread": thread, "said": thread, "questions": ["sys/tasks/1"],
    })]);
    agrees::<Mentioned>(&[
        json!({"thread": thread, "page": at(), "by": "people/ana", "at": AT, "text": "t"}),
    ]);
}

#[test]
fn deciding_with_what_changes() {
    agrees::<WaitingAsk>(&[json!({"key": "a"})]);
    agrees::<Waiting>(&[json!({
        "kind": "page", "key": "a", "version": 2, "title": "t", "by": "agents/writer", "at": AT, "before": 1,
        "changes": [{"property": "shops", "called": "Shops", "type": "number", "unit": "m", "before": "42", "after": "40"}], "more": 1, "reason": "r",
        "from": [at()], "holds_up": [{"task": "sys/tasks/1", "title": "t", "for": "agents/writer"}],
        "reaches": [at()], "reaches_total": 1, "shown": HASH,
    })]);
    let one = json!({"kind": "page", "key": "a", "version": 2, "title": "t", "at": AT, "more": 0, "reaches_total": 0});
    agrees::<AllAlike>(&[json!({"groups": [{"by": "agents/stock", "properties": ["Stock"], "of": [one]}]})]);
    let taken = json!({"task": "sys/tasks/1", "day": "2026-12-29"});
    agrees::<TakeForDay>(&[taken.clone(), json!({"task": "sys/tasks/1"})]);
    agrees::<WasTakenForDay>(&[with(taken, json!({"undo": {"task": "sys/tasks/1"}}))]);
    let aside = json!({"key": "a", "version": 2, "until": "2027-01-04"});
    agrees::<PutAside>(&[aside.clone(), at(), with(aside.clone(), json!({"offset": 420}))]);
    agrees::<WasPutAside>(&[with(aside.clone(), json!({"undo": at()}))]);
    agrees::<Aside>(&[with(aside, json!({"title": "t"}))]);
    agrees::<DayAsk>(&[json!({"day": "2026-12-28"}), json!({"day": "2026-12-28", "offset": -300})]);
    let entry =
        json!({"at": AT, "by": "ana", "act": "did", "title": "t", "pages": [at()], "judged": "approved"});
    agrees::<PastDay>(&[json!({
        "day": "2026-12-28", "decided": [entry], "decided_total": 1, "finished": [entry], "finished_total": 1,
        "without": [{"mandate": "mandates/tea", "title": "t", "accepted": 1, "some": [at()]}],
    })]);
    agrees::<TakeBack>(&[json!({"key": "a", "decision": 3})]);
    agrees::<TookBack>(&[json!({
        "key": "a", "version": 2, "trashed": {"key": "b", "version": 2}, "closed_tasks": ["sys/tasks/1"],
    })]);
}

#[test]
fn writing_from_a_brief() {
    let (brief, pages) =
        ("sys/tasks/1", json!([{"key": "a/plan", "title": "Plan", "about": "Who does what"}]));
    agrees::<AskBrief>(&[
        json!({"text": "t", "place": "a", "for": "agents/writer"}),
        json!({"text": "t", "for": "agents/writer"}),
    ]);
    agrees::<SuggestPages>(&[json!({"held": held(), "pages": pages, "note": "n"})]);
    agrees::<ChangeBrief>(&[json!({"brief": brief, "saw": 2, "text": "t"})]);
    agrees::<WriteBrief>(&[json!({"brief": brief, "saw": 2, "pages": pages})]);
    agrees::<DropBrief>(&[json!({"brief": brief, "saw": 2})]);
    agrees::<BriefAsk>(&[json!({"brief": brief})]);
    for is in ["asked", "thinks", "suggested", "writes", "written", "dropped"] {
        let shown = json!({
            "brief": brief, "version": 2, "is": is, "text": "t", "place": "a", "for": "agents/writer",
            "heard_at": AT, "quiet": true, "pages": pages, "note": "n", "writes": "sys/tasks/2",
            "reads": "sys/tasks/3",
        });
        agrees::<Briefs>(&[json!({"briefs": [shown]})]);
        agrees::<BriefShown>(&[shown]);
    }
}
