//! What our shapes say of themselves, compared with what serde reads and writes.

use factkeep_conformance::shapes::{agrees, described};
use factkeep_contract::wire::{Commit, Get, Histories, Keys, Records, Refusal, Scan, Since};
use factkeep_contract::{
    Access, AnswerFact, Artifact, Bundle, Change, Changed, Collection, Committed, Dependency, DocumentEdit,
    DocumentPart, Edge, Entry, Face, Folder, Lock, Marks, Member, Message, Page, Playbook, Pointer, Question,
    Recipe, Record, Review, Rules, Run, Seat, Steps, Still, Suggestion, Task, Tip, ToolAnswer, ToolRequest,
    Unreadable, Views, Write,
};
use serde_json::{Value, json};

const AT: &str = "2026-12-25T09:30:00Z";
const ID: &str = "F1042-K9F2A7QX3M";
const HASH: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

fn dependency() -> Value {
    json!({"key": "prices/may", "version": 2})
}

fn fact() -> Value {
    json!({
        "value": {"number": 12.5, "unit": "EUR"}, "text": "From the invoice", "kind": "extracted",
        "status": "supported", "rests_on": [dependency()], "evidence": [{"source": "may.pdf", "quote": "12.50"}],
        "valid": {"from": AT, "until": AT}, "public_at": AT, "due": AT,
    })
}

fn record() -> Value {
    json!({
        "id": ID, "made": {"how": "formula", "words": "a / b"},
        "addresses": [{"key": "june", "to": "july", "version": 1, "commit": 7, "moved_at": AT, "by": {"person": "ana"}}],
        "before": [{"key": "june", "version": 1, "id": ID}],
        "key": "prices/june", "version": 1, "commit": 7, "recorded_at": AT,
        "by": {"agent": "agents/writer", "model": "m", "session": "s", "person": "ana"}, "fact": fact(),
    })
}

fn said() -> Value {
    json!({"by": "ana", "at": AT, "why": "Too early"})
}

#[test]
fn the_look_of_a_page() {
    agrees::<Face>(&[json!({}), json!({"icon": "cup", "color": "yellow", "cover": "sea"})]);
}

#[test]
fn the_store_over_a_wire() {
    agrees::<Get>(&[
        json!({"keys": ["a"]}),
        json!({"keys": [], "at": {"commit": 7}}),
        json!({"keys": [], "at": {"time": AT}}),
    ]);
    agrees::<Scan>(&[json!({"scope": "a", "page": {"after": "a/b", "limit": 3}, "at": "latest"})]);
    agrees::<Since>(&[json!({"after": 3, "limit": 10})]);
    agrees::<Commit>(&[json!({
        "writes": [{"key": "a", "fact": fact()}, {"key": "b", "fact": {"value": null, "kind": "asserted", "status": "proposed"}}],
        "expected": [{"key": "a", "version": null}, {"key": "b", "version": 4}], "by": {"person": "ana"},
    })]);
    agrees::<Records>(&[json!({"records": [record(), null]})]);
    agrees::<Histories>(&[json!({"histories": [[record()], []]})]);
    agrees::<Keys>(&[json!({"keys": ["a", "a/b"]})]);
    agrees::<Committed>(&[json!({"commit": 8, "recorded_at": AT, "versions": [1, 2]})]);
    agrees::<Changed>(&[json!({
        "records": [record()], "unreadable": [{"key": "a", "problem": "line 3"}], "upto": 7, "last": 9,
    })]);
}

#[test]
fn a_move_and_how_a_version_was_made() {
    let recipes = [
        json!({"how": "formula", "words": "a / b"}),
        json!({"how": "query", "words": "q", "ran": {"commit": 7}}),
        json!({"how": "query", "words": "q", "ran": {"time": AT}}),
        json!({"how": "script", "script": {"fact": dependency()}}),
        json!({"how": "script", "script": {"file": {"path": "sum.py", "sha256": HASH}}}),
        json!({"how": "step", "playbook": dependency(), "step": "write", "run": "sys/runs/1"}),
    ];
    agrees::<Recipe>(&recipes);
    agrees::<Write>(&recipes.map(|made| json!({"key": "b", "fact": fact(), "from": "a", "made": made})));
    agrees::<Write>(&[json!({"key": "b", "fact": fact(), "anew": true})]);
}

#[test]
fn where_things_stand() {
    const ITEM: &str = "F1042-K9F2A7QX3M";
    let stands = |name: &str, trashed: bool| json!({"parent": ITEM, "name": name, "trashed": trashed});
    agrees::<Entry>(&[
        json!({"item": ITEM, "now": {"name": "teas"}, "commit": 7, "recorded_at": AT}),
        json!({
            "item": ITEM, "shortcut": ITEM, "was": stands("green", false), "now": stands("green.2", true),
            "commit": 7, "recorded_at": AT, "by": {"person": "ana"},
        }),
    ]);
    agrees::<Change>(&[
        json!({"move": {"from": "teas", "to": "drinks"}}),
        json!({"make": {"at": "teas"}}),
        json!({"make": {"at": "teas", "anew": true}}),
        json!({"shortcut": {"at": "desk/teas", "to": "teas"}}),
        json!({"shortcut": {"at": "desk/teas", "to": "teas", "anew": true}}),
        json!({"trash": {"at": "teas"}}),
        json!({"bring_back": {"item": ITEM}}),
        json!({"bring_back": {"item": ITEM, "to": "drinks"}}),
    ]);
    agrees::<Still>(&[json!({"key": "teas/green", "since": 7})]);
    agrees::<Pointer>(&[json!({"key": "types/product"}), json!({"key": "types/product", "id": ITEM})]);
}

/// The shapes from before the tree say what they said, and can say one thing more each.
#[test]
fn the_tree_in_the_old_shapes() {
    const ITEM: &str = "F1042-K9F2A7QX3M";
    let entry = json!({"item": ITEM, "now": {"name": "teas"}, "commit": 7, "recorded_at": AT});
    agrees::<Dependency>(&[dependency(), json!({"key": "teas", "version": 2, "id": ITEM})]);
    let mut place = record();
    (place["trashed"], place["since"]) = (json!(true), json!([3, 7]));
    agrees::<Record>(&[record(), place]);
    agrees::<Unreadable>(&[json!({"key": "a", "problem": "torn", "id": ITEM})]);
    agrees::<Changed>(&[json!({"entries": [entry], "records": [], "unreadable": [], "upto": 7, "last": 9})]);
    agrees::<Page>(&[
        json!({"after": null, "limit": 3}),
        json!({"after": "a", "limit": 3, "which": "words"}),
        json!({"after": "a", "limit": 3, "which": "all"}),
        json!({"after": "sys/ids/f1042-k9f2a7qx3m", "limit": 3, "which": "trash"}),
    ]);
    agrees::<Commit>(&[json!({
        "writes": [], "expected": [], "changes": [{"trash": {"at": "teas"}}],
        "still": [{"key": "teas", "since": 7}], "copied": [entry],
    })]);
}

/// An older program refuses a name that it does not know, so what says nothing new is written as before.
#[test]
fn what_says_nothing_new_looks_as_before() {
    fn same<T: serde::Serialize + serde::de::DeserializeOwned>(old: Value) {
        let read: T = serde_json::from_value(old.clone()).unwrap();
        assert_eq!(serde_json::to_value(read).unwrap(), old);
    }
    same::<Dependency>(dependency());
    same::<Record>(record());
    same::<Unreadable>(json!({"key": "a", "problem": "torn"}));
    same::<Changed>(json!({"records": [], "unreadable": [], "upto": 7, "last": 9}));
    same::<Page>(json!({"after": "a", "limit": 3}));
    same::<Commit>(json!({"writes": [], "expected": [], "by": {"person": "ana"}}));
}

#[test]
fn every_refusal_of_a_store() {
    let refusals = [
        json!({"tree": {"nobody": "a"}}),
        json!({"tree": {"left": {"from": "a", "to": "b"}}}),
        json!({"tree": {"in_trash": "a"}}),
        json!({"tree": {"taken": "a"}}),
        json!({"tree": {"long": {"start": "a", "length": 501}}}),
        json!({"tree": {"moved_since": {"key": "a", "since": 7}}}),
        json!({"tree": {"wrong": {"key": "a", "problem": "it is a shortcut"}}}),
        json!({"conflict": {"key": "a", "expected": null, "actual": 3}}),
        json!({"missing_expectation": "a"}),
        json!({"long_key": {"start": "a", "length": 501}}),
        json!({"reserved_move": {"from": "a", "to": "b"}}),
        json!({"moved": {"from": "a", "to": "b"}}),
        json!({"wrong_move": {"key": "a", "problem": "a page stands there"}}),
        json!({"wrong_recipe": {"key": "a", "problem": "`words` is empty"}}),
        json!({"unreadable": [{"key": "a", "problem": "line 3"}]}),
        json!({"unknown_commit": 9}),
        json!({"backend": "full"}),
    ];
    let refused =
        refusals.map(|store| json!({"code": "x", "message": "y", "current": record(), "store": store}));
    agrees::<Refusal>(&refused);
}

#[test]
fn pages_and_what_people_say_about_them() {
    let page = |body: Value| {
        json!({
            "title": "May", "body": body, "cites": [{"at": {"element": "total"}, "key": "prices/may"}],
            "from_file": {"folder": "sys/folders/notes", "path": "may.md", "sha256": HASH}, "trashed": true,
        })
    };
    agrees::<Artifact>(&[
        page(json!({"markdown": "# May"})),
        page(json!({"table": {"columns": ["a"], "rows": [[1], [null], ["x"]]}})),
        page(json!({"json": {"free": [1]}})),
        page(json!({"file": {"name": "a.pdf", "media": "application/pdf", "bytes": {"base64": "YQ=="}}})),
        page(json!({"file": {"name": "a", "media": "m", "bytes": {"outside": {"sha256": HASH, "size": 9}}}})),
        page(json!({"folder": {"a/b.txt": {"sha256": HASH, "size": 9}}})),
    ]);
    let places = [
        json!({"passage": {"quote": "a", "before": "b", "after": "c"}}),
        json!({"cell": {"row": "a", "column": "b", "heading": "c"}}),
        json!({"element": "total"}),
    ];
    agrees::<Review>(&places.map(|at| json!({"act": "comment", "at": at, "by": "ana", "seal": "s"})));
    agrees::<Views>(&[json!({
        "kinds": {"status": "choice"},
        "views": [{
            "name": "Open", "layout": "board", "by": "status", "hide": ["owner"],
            "only": [{"field": "status", "test": "is_not", "value": "done"}], "sort": {"field": "due", "down": true},
        }],
    })]);
    agrees::<Rules>(&[json!({
        "format": 1, "facts": {"type": "object"}, "before_yes": [{"property": "p-1", "may_be_empty": true}],
    })]);
    let ask = json!({"property": "p-1", "test": "is", "value": "x", "choice": "c-1"});
    agrees::<Collection>(&[json!({
        "format": 2,
        "properties": [{
            "id": "p-1", "name": "Stock left", "field": "stock", "was": ["left"], "type": "date_time",
            "choices": [{"id": "c-1", "word": "Done", "was": ["done"], "removed": true}], "other_side": "Teas",
            "means": "part_of", "unit": "EUR", "min": 0, "max": 99.5, "only_one": true, "removed": true,
            "to": {"key": "types/product", "id": ID},
        }],
        "gives": {"type": {"key": "types/product", "id": ID}},
        "page": {"font": "serif", "wide": true, "small": true, "locked": true},
        "views": [{
            "id": "v-1", "name": "Open", "layout": "table", "by": "p-1", "sort": [{"property": "p-1", "down": true}],
            "only": {"all": [ask, {"any": [ask]}, {"not": ask}]}, "hide": ["p-1"], "order": ["p-1"],
        }],
    })]);
}

#[test]
fn work() {
    let holder = json!({"by": "agents/writer", "instance": "one", "at": AT});
    let applied = json!({"key": "how-we-work", "version": 1, "approved": true});
    let answer = json!({"text": "Yes", "rests_on": [dependency()], "by": "agents/writer", "at": AT});
    let step = json!({
        "run": "sys/runs/1", "name": "write", "part": true, "reads": ["a"], "gives": ["b"], "needs_yes": true,
        "not_by": ["ana"], "stays": [{"key": "a", "version": 1, "why": "same"}], "earlier": [dependency()],
        "is_yes": true, "to": ID,
    });
    let states = [
        json!("open"),
        json!({"claimed": {"by": "agents/writer", "instance": "one", "agent": dependency(), "until": AT}}),
        json!({"waiting": "Which month?"}),
        json!("done"),
        json!({"dropped": "Not needed"}),
    ];
    let told = json!({"question": "Which month?", "answer": "May", "by": "ana", "at": AT});
    agrees::<Task>(&states.map(|state| {
        json!({
            "title": "Sum", "goal": "Add up", "for": "agents/writer", "asked_by": "ana", "asked_at": AT, "number": 2,
            "parent": "sys/tasks/1", "depth": 1, "after": ["sys/tasks/2"],
            "inputs": [{"key": "a", "version": 1, "newest": true}], "scope": "prices", "applies": [applied],
            "tips": {"needed": true, "given": [applied], "more": 2, "used": [dependency()], "learned": [dependency()]},
            "question": {"bundle": dependency(), "tool": "sum", "event": {"on": "time", "trigger": "t", "day": "2026-12-25"}},
            "step": step, "under": {"page": dependency(), "answer": answer, "closed": {"by": "ana", "at": AT}},
            "needs_yes": true, "gives": [{"key": "a", "form": "one line"}], "given": ["a"], "earlier": [dependency()],
            "drafts": [{"key": "sys/drafts/1/1", "place": "a", "stands": dependency(), "stays": true,
                "chosen": {"place": "b", "by": "ana"}, "went_back": true}], "reason": "r", "locks": ["a"],
            "writing": true, "order": {"page": dependency(), "by": "ana", "at": AT, "answers": [told], "only_opened": true},
            "follows": {"page": "handbook/letters", "version": 3, "approved": true},
            "seen": [{"box": "It is short", "is": true, "saw": "152 words", "by": "agents/writer", "at": AT}],
            "questions": [{"text": "Which month?", "answers": ["May", "June"]}], "answered": ["**Which month?** May"],
            "tries": 1, "held_by": [holder], "asked": 1, "state": state, "outputs": [dependency()], "note": "n",
        })
    }));
    // One from before, which says nothing of all this.
    let old = json!({"title": "Sum", "goal": "Add up", "asked_by": "ana", "asked_at": AT, "depth": 0, "tries": 0,
        "asked": 0, "state": "open"});
    let read: Task = serde_json::from_value(old.clone()).unwrap();
    assert!(!read.writing && read.order.is_none() && read.questions.is_empty(), "it is handed over");
    assert_eq!(serde_json::to_value(read).unwrap(), old, "and it is written as it was");
    agrees::<Lock>(&[json!({"task": "sys/tasks/1", "until": AT})]);
    agrees::<Tip>(&[
        json!({"title": "t", "when": "w", "do": "d", "why": "y", "not_when": "n", "ends_if": "e"}),
    ]);
    agrees::<Playbook>(&[json!({
        "title": "t", "when": "w", "owner": "ana", "never": ["n"], "works_on": {"month": "Which one"},
        "steps": [{
            "name": "a", "title": "A", "done_when": "d", "for": "agents/writer", "after": ["b"], "reads": ["r"],
            "gives": ["g"], "needs_yes": true, "not_by": ["b"], "details": "more",
        }],
        "based_on": dependency(),
    })]);
    agrees::<Run>(&[json!({
        "playbook": dependency(), "scope": "prices", "works_on": {"month": "prices/may"}, "started_by": "ana",
        "started_at": AT, "why": "w", "tasks": {"a": "sys/tasks/1"}, "skipped": {"b": said()}, "stopped": said(),
        "page": dependency(), "list": dependency(),
        "sent_back": [{"from": "step-2", "to": "step-1", "said": said(), "gave": [dependency()]}],
    })]);
    agrees::<Steps>(&[json!({
        "read_from": [{"page": ID, "version": 2}], "lead": "agents/planner", "read_by": "ana", "read_at": AT,
        "steps": [{
            "says": "The tester tries it.", "title": "Tries it", "role": "Tester", "who": "agents/checker", "uses": ID,
            "to": ID, "is_yes": true,
        }],
    })]);
}

#[test]
fn tools_and_members() {
    let events = [
        json!({"on": "changed", "trigger": "t", "key": "a", "version": 1}),
        json!({"on": "approved", "trigger": "t", "key": "a", "version": 1}),
        json!({"on": "time", "trigger": "t", "day": "2026-12-25"}),
        json!({"on": "query", "name": "q"}),
    ];
    agrees::<Question>(
        &events.clone().map(|event| json!({"bundle": dependency(), "tool": "sum", "event": event})),
    );
    let given = json!({"key": "a", "version": 1, "value": [1], "text": "t", "status": "supported"});
    agrees::<ToolRequest>(&events.map(|event| {
        json!({
            "protocol": 1, "tool": "sum", "question": "q", "event": event, "facts": [given],
            "inputs": [{"tool": "t", "key": "a", "version": 1, "report": "r", "facts": [given]}],
        })
    }));
    agrees::<ToolAnswer>(&[
        json!({"protocol": 1, "report": "r", "facts": [{"name": "n", "value": 1, "rests_on": []}]}),
    ]);
    agrees::<AnswerFact>(&[json!({"name": "n", "value": null, "text": "t", "rests_on": ["a"]})]);
    agrees::<Bundle>(&[json!({
        "name": "n", "version": "1", "protocol": 1,
        "tools": {"sum": {
            "about": "a", "run": ["x"], "reads": ["a"], "env": ["E"], "time_limit": 5, "agent": "agents/writer",
            "instructions": "i", "first": ["f"],
        }},
        "triggers": {"t": {"on": "time", "ask": "sum", "question": "q", "scope": "a", "at": "09:00", "per_day": 1}},
    })]);
    agrees::<Marks>(&[
        json!({"t": {"upto": 3, "time": "09:00", "day": "2026-12-25", "asked": 1, "approval": 1, "last": ["a"]}}),
    ]);
    agrees::<Seat>(&[json!({"place": "sees", "window": false, "tools": {"sum": "asks"}})]);
    let stands = [json!("team"), json!({"trial": {"results": 3}}), json!("out")];
    agrees::<Member>(&stands.map(|stands| json!({"stands": stands, "by": "ana", "at": AT})));
    agrees::<Access>(&[
        json!({"members": {"people/ana": "manage", "people/ben": "read", "agents/writer": "work"}}),
        json!({"shared": ["F7-K9F2A7QX3M"]}),
    ]);
    agrees::<Suggestion>(&[
        json!({"edits": [{"old": "a", "new": "b"}], "why": "w", "wants": 3}),
        json!({
            "path": "AGENTS.md", "edits": [{"old": "a", "new": ""}], "why": "w", "wants": 6, "results": [dependency()],
            "withdrawn": true, "said": {"act": "yes", "by": "people/ana", "at": AT, "text": "x",
            "wrote": {"version": 5, "before": 4}},
        }),
    ]);
    let message =
        |says: Value, state: Value| json!({"says": says, "by": "people/ana", "at": AT, "state": state});
    agrees::<Message>(&[
        message(json!({"words": {"text": "x", "now": true}}), json!({"waits": {}})),
        message(json!({"stop": {"why": "w"}}), json!({"given": {"at": AT}})),
        message(json!({"go_on": {}}), json!({"done": {"at": AT, "text": "t"}})),
        message(json!({"off": {}}), json!({"lost": {"at": AT, "why": "w"}})),
        message(json!({"on": {}}), json!({"waits": {}})),
    ]);
    agrees::<Edge>(&[json!({"ledger": "l", "workspace": "w", "scope": "a", "commit": 3, "recorded_at": AT})]);
    agrees::<Folder>(&[json!({
        "parts": [{"path": "p", "to": "a", "files": 3}], "out": [{"path": "o", "why": "w"}],
        "held": [{"why": "no_text", "count": 1}], "kept_by": "ana",
    })]);
}

/// Scenario: agent-documents: One address for reading and changing
#[test]
fn a_part_of_a_document_and_an_edit() {
    let parts = [
        "May!B7",
        "'May''s sales'!A1:C20",
        "# Prices",
        "lines 200-400",
        "line 7",
        "slide 2",
        "paragraphs 1-9",
    ];
    agrees::<DocumentPart>(&parts.map(|part| json!(part)));
    agrees::<DocumentEdit>(&[
        json!({"old": "440 pots", "new": "443 pots"}),
        json!({"old": "zoom = 2", "new": "", "file": "app.js"}),
        json!({"old": "40 boxes", "new": "55 boxes", "slide": 2}),
        json!({"cell": "May!B7", "value": 443}),
        json!({"cell": "May!B7", "value": null, "file": "plans/may.xlsx"}),
        json!({"cell": "May!B7", "value": "sold out"}),
    ]);
}

/// These stand by name in the description, each once, and say what a program must send.
#[test]
fn keys_versions_and_dates_have_a_name() {
    let [read, _] = described::<Records>();
    for (name, word, says) in [
        ("Key", "pattern", json!(factkeep_contract::Key::PATTERN)),
        ("FactId", "pattern", json!(factkeep_contract::FactId::PATTERN)),
        ("Version", "minimum", json!(0)),
        ("Timestamp", "format", json!("date-time")),
    ] {
        assert_eq!(read["$defs"][name][word], says, "{name}: {}", read["$defs"]);
    }
}
