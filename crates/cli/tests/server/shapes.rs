//! The browser part of the app writes the shape of a few answers by hand. Each is compared here with a real answer.

use std::collections::BTreeSet;

use serde_json::{Map, Value, json};

use crate::client::{Folder, Server, commit};
use crate::file_find::find_all;
use crate::keys::origin;
use crate::looked_files::{DECK, Office, PLAN, SALES};
use crate::mandates::in_a_month;
use crate::people::sign_in;
use crate::running::sha256;
use crate::starting::give;
use crate::team::keep;

/// TypeScript checks these samples against its types, and we compare them with what the server says.
const SAMPLES: &str = include_str!("../../../../web/client/shapes.test.ts");

/// What kinds of values are where, without the values.
fn shape(value: &Value) -> Value {
    match value {
        Value::Null => json!("nothing"),
        Value::Bool(_) => json!("yes or no"),
        Value::Number(_) => json!("number"),
        Value::String(_) => json!("words"),
        Value::Array(all) => {
            let kinds: BTreeSet<String> = all.iter().map(|one| shape(one).to_string()).collect();
            json!(kinds)
        }
        Value::Object(all) => {
            all.iter().map(|(name, one)| (name.clone(), shape(one))).collect::<Map<_, _>>().into()
        }
    }
}

fn samples() -> Value {
    let inner = SAMPLES.split_once("/* samples */").unwrap().1.split_once("/* end */").unwrap().0;
    serde_json::from_str(inner).expect("the samples are written as JSON")
}

fn answers(server: &Server, key: &str) -> Value {
    let cookie = sign_in(server, key);
    let origin = origin(&server.address);
    let headers = [("Cookie", cookie.as_str()), origin[0], ("Content-Type", "application/json")];
    let ask = |method: &str, path: &str, body: &Value| {
        let body = if method == "GET" { String::new() } else { body.to_string() };
        server.ask(method, path, &headers, body.as_bytes())
    };
    let text = "---\nkind: green\nseen: [ana, ben]\nraw: {a: 1}\nleft:\n---\n\n# Zhu\n";
    let page =
        json!({"key": "teas/zhu", "artifact": {"_artifact": {"title": "Zhu", "body": {"markdown": text}}}});
    let news = |from: Option<&Value>| {
        // The index can be behind what was just saved, and then the news come later. So this waits for them.
        let given = from.map_or_else(|| json!({}), |from| json!({"from": from, "wait": 10}));
        ask("POST", "/v1/ask/news", &given).is(200).json()
    };
    let begun = news(None);
    server.post(key, "/v1/team/push", &json!({"artifacts": [page]})).is(200);
    let mut told = news(Some(&begun["mark"]));
    let all = [&begun["events"], &news(Some(&json!("another.acme:1:approve")))["events"], &told["events"]];
    let all: Vec<Value> = all.iter().flat_map(|events| events.as_array().unwrap().clone()).collect();
    told["events"] = json!(all);
    for one in [json!({"font": "serif"}), json!({"locked": true})] {
        let change = json!({"in": "teas/zhu", "what": {"page": one}});
        server.post(key, "/v1/do/collection.change", &change).is(200);
    }
    let set = |was: &str, now: &str| {
        ask("POST", "/api/page/field", &json!({"key": "teas/zhu", "name": "kind", "was": was, "now": now}))
    };
    let same = json!({"key": "teas/zhu", "saw": 1, "left": [{"same": 0}, {"same": 1}]});
    json!({
        "news": told,
        "head": ask("GET", "/api/activity?since=9007199254740991", &Value::Null).is(200).json(),
        "me": ask("GET", "/v1/me", &Value::Null).is(200).json(),
        "page": ask("GET", "/api/page?key=teas/zhu", &Value::Null).is(200).json(),
        "saved": ask("POST", "/api/page/save", &same).is(200).json(),
        // Before the page changes below.
        "versions": ask("GET", "/v1/page/versions?key=teas/zhu", &Value::Null).is(200).json(),
        "reviewed": ask("GET", "/api/artifact?key=teas/zhu&version=1", &Value::Null).is(200).json(),
        "field": set("green", "black").is(200).json(),
        "refused": set("green", "white").is(409).json(),
    })
}

/// A space with someone who sees, an agent at work with a handbook, and a favourite.
fn of_a_team() -> Value {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    folder.key("acme", "people/ben", "read");
    let writer = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let post = |path: &str, body: &Value| server.post(&ana, path, body).is(200).json();
    let files = json!({
        "AGENTS.md": keep(&server, &ana, "# Role\n\nWrites short texts.\n"),
        "agent.toml": keep(&server, &ana, "place = \"writes\"\nwindow = true\n"),
    });
    let handbook = json!({"_artifact": {"title": "The writer", "body": {"folder": files}}});
    let page = json!({"_artifact": {"title": "Zhu", "body": {"markdown": "---\nicon: leaf\n---\n\n# Zhu\n\nA green tea.\n"}}});
    post(
        "/v1/team/push",
        &json!({"artifacts": [{"key": "agents/writer", "artifact": handbook}, {"key": "teas/zhu", "artifact": page}]}),
    );
    post("/v1/team/review", &json!({"key": "agents/writer", "saw": 1, "act": "approve"}));
    let task = &post(
        "/v1/team/assign",
        &json!({"tasks": [{"name": "sum", "title": "Sum", "goal": "Sum up.", "for": "agents/writer"}]}),
    )["tasks"][0];
    server.post(&writer, "/v1/team/claim", &json!({"task": task})).is(200);
    let cookie = sign_in(&server, &ana);
    let headers =
        [("Cookie", cookie.as_str()), origin(&server.address)[0], ("Content-Type", "application/json")];
    let ask = |method: &str, path: &str, body: &str| {
        server.ask(method, path, &headers, body.as_bytes()).is(200).json()
    };
    let join = |name: &str| server.ask("POST", "/v1/join", &[], name.as_bytes()).is(200).json();
    let waits = |name: &str| {
        let code = json!({"code": join(name)["code"]}).to_string();
        ask("POST", "/api/join", &code)
    };
    ask("POST", "/api/favourites/keep", r#"{"key": "teas/zhu", "keep": true}"#);
    json!({
        "members": ask("POST", "/v1/members", "{}"),
        "agents": ask("POST", "/v1/team/agents", "{}"),
        "at_work": ask("GET", "/api/agents", ""),
        "beginning": ask("POST", "/v1/team/beginning", "{}"),
        "book": ask("GET", "/v1/page/file?key=agents/writer&version=1&path=AGENTS.md", ""),
        "file_opened": ask("GET", "/v1/page/file/edit?key=agents/writer&path=AGENTS.md", ""),
        "file_saved": ask("POST", "/v1/do/page.file.save", r#"{"key": "agents/writer", "path": "AGENTS.md", "saw": 1, "left": [{"same": 0}, {"same": 1}]}"#),
        "start": ask("POST", "/v1/start", r#"{"agent": "agents/writer"}"#),
        "computer": waits(r#"{"computer": "laptop"}"#),
        "nameless": waits("{}"),
        "places": ask("GET", "/api/pages?in=teas&after=", ""),
        "found": ask("GET", "/api/pages/find?words=green", ""),
        "favourites": ask("GET", "/api/favourites", ""),
        "role": ask("POST", "/v1/members/role", r#"{"name": "people/ben", "role": "work"}"#),
        "spaces": ask("GET", "/v1/spaces", ""),
        "made": ask("POST", "/v1/spaces", r#"{"name": "Two"}"#),
    })
}

/// A day with something in each part of Today, and with each kind of news.
fn of_a_day() -> Value {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let writer = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let post = |key: &str, path: &str, body: &Value| server.post(key, path, body).is(200).json();
    let page = |key: &str, saw: Value, words: &str| json!({"key": key, "saw": saw, "artifact": {"_artifact": {"title": "Zhu", "body": {"markdown": format!("---\nicon: leaf\n---\n\n{words}\n")}}}});
    let push = |key: &str, one: Value| post(key, "/v1/team/push", &json!({"artifacts": [one]}));
    let get = |path: &str| {
        let cookie = sign_in(&server, &ana);
        server.ask("GET", path, &[("Cookie", cookie.as_str())], b"").is(200).json()
    };
    let approve = |key: &str| post(&ana, "/v1/team/review", &json!({"key": key, "saw": 1, "act": "approve"}));
    // What an agent changed after a yes waits for one, and what Ana changed is only told.
    push(&writer, page("teas/zhu", Value::Null, "Green."));
    push(&writer, page("teas/mao", Value::Null, "Mild."));
    approve("teas/zhu");
    approve("teas/mao");
    push(&writer, page("teas/zhu", json!(1), "Greener."));
    push(&ana, page("teas/mao", json!(1), "Milder."));
    // A page and an answer are news, and so is what a folder brought.
    push(&writer, page("teas/long", Value::Null, "Strong."));
    let asks = json!({"page": {"key": "teas/long", "version": 1}, "for": "agents/writer", "question": "Is it strong?"});
    post(&ana, "/v1/team/ask_page", &asks);
    let held = post(&writer, "/v1/team/claim", &json!({}))["held"].clone();
    post(&writer, "/v1/team/reply", &json!({"held": held, "text": "Yes.", "rests_on": []}));
    let rule = json!({"_folder": {"kept_by": "agents/writer", "parts": [{"path": "Notes", "to": "notes", "files": 1}]}});
    server.write(&writer, "sys/folders/shop", &rule, "proposed").is(200);
    approve("sys/folders/shop");
    let file = json!({"folder": "sys/folders/shop", "path": "Notes/One.md", "sha256": sha256(b"One")});
    let came = json!({"_artifact": {"title": "One", "body": {"markdown": "One"}, "from_file": file}});
    push(&writer, json!({"key": "notes/one", "artifact": came}));
    let work = json!({"name": "count", "title": "Count", "goal": "Do it.", "for": "agents/writer"});
    let task = post(&ana, "/v1/team/assign", &json!({"tasks": [work]}))["tasks"][0].clone();
    let held = post(&writer, "/v1/team/claim", &json!({"task": task}))["held"].clone();
    post(&writer, "/v1/team/ask", &json!({"held": held, "question": "Which ones?"}));
    let (day, journal) = (get("/v1/today"), get("/v1/journal?limit=2"));
    // A value that waits while an older one counts, and what rests on the older one.
    let write = |one: Value| server.post(&writer, "/v1/store/commit", &one).is(200);
    write(commit("prices/zhu", &json!(4.0), "proposed"));
    approve("prices/zhu");
    let mut offer = commit("prices/offer", &json!(4.2), "proposed");
    offer["writes"][0]["fact"]["rests_on"] = json!([{"key": "prices/zhu", "version": 1}]);
    write(offer);
    let mut newer = commit("prices/zhu", &json!(9), "proposed");
    newer["expected"][0]["version"] = json!(1);
    write(newer);
    json!({"day": day, "journal": journal, "graph": get("/v1/graph")})
}

/// One act in the journal that changed a value.
fn of_a_change() -> Value {
    let folder = Folder::new();
    let (ana, writer) =
        (folder.key("acme", "people/ana", "read").1, folder.key("acme", "agents/writer", "work").1);
    let server = folder.serve();
    for (saw, price) in [(Value::Null, "1.20"), (json!(1), "1.50")] {
        let text = format!("---\nprice: {price}\n---\n");
        let page = json!({"key": "teas/zhu", "saw": saw, "artifact": {"_artifact": {"title": "Zhu", "body": {"markdown": text}}}});
        server.post(&writer, "/v1/team/push", &json!({"artifacts": [page]})).is(200);
    }
    let cookie = sign_in(&server, &ana);
    let journal = server.ask("GET", "/v1/journal?limit=1", &[("Cookie", cookie.as_str())], b"");
    json!({"changes": journal.is(200).json()})
}

/// A mandate that holds and has a newer version, what it accepted and left, and what a person asks for.
fn of_mandates() -> Value {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let writer = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let cookie = sign_in(&server, &ana);
    let headers =
        [("Cookie", cookie.as_str()), origin(&server.address)[0], ("Content-Type", "application/json")];
    let ask = |method: &str, path: &str, body: &str| {
        server.ask(method, path, &headers, body.as_bytes()).is(200).json()
    };
    let act = |path: &str, body: &Value| ask("POST", path, &body.to_string());
    let write = |key: &str, saw: Option<u64>, value: &Value| {
        let mut one = commit(key, value, "proposed");
        one["expected"][0]["version"] = json!(saw);
        one["writes"][0]["fact"]["evidence"] = json!([{"source": "mail/harbour", "quote": "Now 4.1."}]);
        server.post(&writer, "/v1/store/commit", &one).is(200);
    };
    let judge = |key: &str, saw: u64, act: &str| {
        let said = json!({"key": key, "saw": saw, "act": act, "text": "So."});
        server.post(&ana, "/v1/team/review", &said).is(200);
    };
    let place = "mandates/tea-prices";
    let policy = json!({"_artifact": {"title": "Buying", "body": {"markdown": "---\nholds_for: stock\n---\n\nTwo offers."}}});
    server
        .post(&ana, "/v1/team/push", &json!({"artifacts": [{"key": "policies/buying", "artifact": policy}]}))
        .is(200);
    judge("policies/buying", 1, "approve");
    let says = |percent: u64| {
        json!({
            "covers": {"scope": "shop/market", "from": ["agents"]}, "until": in_a_month(), "over_people": true,
            "check": [{"rule": "moves-at-most", "percent": percent}], "per_day": 20, "sample": 100})
    };
    let terms = |percent: u64| server.mandate(&writer, &says(percent));
    write(place, None, &terms(20));
    judge(place, 1, "approve");
    for tea in ["shop/market/mao", "shop/market/zhu"] {
        write(tea, None, &json!(4.0));
        judge(tea, 1, "approve");
        write(tea, Some(1), &json!(4.1));
    }
    let way = ask("GET", "/v1/way?key=shop/market/zhu&version=2", "");
    let accepted = ask("GET", &format!("/v1/accepted?mandate={place}"), "");
    // Somebody corrects one, and the other cannot move so far.
    judge("shop/market/mao", 2, "refuse");
    write("shop/market/zhu", Some(2), &json!(9));
    write("shop/market/gyo", None, &json!(4.0));
    judge("shop/market/gyo", 1, "approve");
    write("shop/market/gyo", Some(1), &json!(4.2));
    let mut offer = commit("shop/offer", &json!(4.2), "proposed");
    offer["writes"][0]["fact"]["rests_on"] = json!([{"key": "shop/market/gyo", "version": 2}]);
    server.post(&writer, "/v1/store/commit", &offer).is(200);
    let left = ask("GET", &format!("/v1/left?mandate={place}"), "");
    let wish = json!({"words": "Move less", "change": place});
    let task = act("/v1/do/mandate.ask", &wish)["task"].clone();
    server.post(&writer, "/v1/team/claim", &json!({"task": task})).is(200);
    write(place, Some(1), &terms(10));
    let asked = act("/v1/do/mandate.ask", &wish);
    let undone = act("/v1/do/mandate.undo", &json!({"mandate": place, "since": "2020-01-01T00:00:00Z"}));
    act("/v1/do/mandate.pause", &json!({}));
    json!({
        "way": way,
        "accepted": accepted,
        "left_over": left,
        "mandate_asked": asked,
        "undone": undone,
        "mandates": ask("GET", "/v1/mandates", ""),
        "mandate": ask("GET", &format!("/v1/mandate?mandate={place}"), ""),
        "tried": act("/v1/ask/mandate", &json!({"says": says(20), "days": 30, "at": place})),
        // The last one, because it makes a newer version of what the others tell.
        "mandate_changed": act("/v1/do/mandate.change", &json!({"mandate": place, "saw": 2, "per_day": 30})),
    })
}

/// A tip that holds with newer words that wait, a computer with an agent on it, and the keys of a space.
fn of_the_rest() -> Value {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let alone = folder.serve();
    let ask = |server: &Server, path: &str| {
        let cookie = sign_in(server, &ana);
        server.ask("GET", path, &[("Cookie", cookie.as_str())], b"").is(200).json()
    };
    let keys = ask(&alone, "/v1/keys");
    let made = json!({"name": "people/ben", "role": "read"});
    let made_key = alone.post(&ana, "/v1/do/key.add", &made).is(200).json();
    drop(alone);
    let writer = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let zhu = json!({"_artifact": {"title": "Zhu", "body": {"markdown": "Green."}}});
    server
        .post(&writer, "/v1/team/push", &json!({"artifacts": [{"key": "teas/zhu", "artifact": zhu}]}))
        .is(200);
    let activity = ask(&server, "/api/activity");
    for (saw, act) in [(Value::Null, "Wait."), (json!(1), "Wait longer.")] {
        let tip = json!({"title": "Water", "when": "You brew.", "do": act, "why": "It burns.", "ends_if": "It is cold."});
        let one = json!({"key": "teas/tips/water", "saw": saw, "artifact": {"_tip": tip}});
        server.post(&writer, "/v1/team/push", &json!({"artifacts": [one]})).is(200);
        if saw.is_null() {
            let yes = json!({"key": "teas/tips/water", "saw": 1, "act": "approve"});
            server.post(&ana, "/v1/team/review", &yes).is(200);
        }
    }
    let laptop = server.post(&ana, "/v1/login/computer", &json!({"computer": "laptop"})).is(200).json();
    let laptop = laptop["secret"].as_str().unwrap();
    server.post(laptop, "/v1/login/agent", &json!({"as": "agents/helper"})).is(200);
    let logins = ask(&server, "/v1/logins");
    for (saw, text, price) in [(Value::Null, "short", "1.20"), (json!(1), "long", "1.50")] {
        let role =
            format!("# Role\n\nWrites {text} texts.\n\n| Tea | Price |\n| --- | --- |\n| Zhu | {price} |\n");
        let files = json!({"AGENTS.md": keep(&server, &ana, &role)});
        let handbook = json!({"_artifact": {"title": "The writer", "body": {"folder": files}}});
        let one = json!({"key": "agents/writer", "saw": saw, "artifact": handbook});
        server.post(&ana, "/v1/team/push", &json!({"artifacts": [one]})).is(200);
    }
    let compared = ask(&server, "/v1/page/file?key=agents/writer&version=2&since=1&path=AGENTS.md");
    let pu = json!({"_artifact": {"title": "Pu", "body": {"markdown": "---\nicon: leaf\ncolor: green\n---\n\nDark.\n"}}});
    server.post(&ana, "/v1/team/push", &json!({"artifacts": [{"key": "teas/pu", "artifact": pu}]})).is(200);
    server.post(&ana, "/v1/do/page.trash", &json!({"key": "teas/pu", "saw": 1})).is(200);
    let trash = ask(&server, "/v1/trash?limit=50");
    json!({
        "keys": keys,
        "made_key": made_key,
        "activity": activity,
        "tips": ask(&server, "/api/tips?scope="),
        "trash": trash,
        "trust": of_policies(),
        "compared": compared,
        "logins": logins,
    })
}

/// A policy that holds while a newer version waits, and one that has ended. Of the rules the first one is enough.
fn of_policies() -> Value {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let writer = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let push = |key: &str, at: &str, saw: Value, title: &str, text: &str| {
        let page = json!({"_artifact": {"title": title, "body": {"markdown": text}}});
        let one = json!({"key": at, "saw": saw, "artifact": page});
        server.post(key, "/v1/team/push", &json!({"artifacts": [one]})).is(200);
    };
    let travel = "---\nicon: leaf\nholds_for: sales\nfrom: 2020-01-01\nuntil: soon\n---\n\nUp to 80.";
    push(&ana, "policies/travel", Value::Null, "Travel", travel);
    push(&ana, "policies/old", Value::Null, "Old", "---\nuntil: 2020-05-31\n---\n\nOver.");
    for at in ["policies/travel", "policies/old"] {
        server.post(&ana, "/v1/team/review", &json!({"key": at, "saw": 1, "act": "approve"})).is(200);
    }
    push(&writer, "policies/travel", json!(1), "Travel", &travel.replace("80", "90"));
    let mut told = server.with(&ana, "GET", "/v1/trust", b"").is(200).json();
    told["rules"].as_array_mut().unwrap().truncate(1);
    told
}

/// Tasks as people and agents leave them: one in a chain that was taken, asked, finished and waits for a yes.
fn of_tasks() -> Value {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let writer = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let post = |key: &str, path: &str, body: &Value| server.post(key, path, body).is(200).json();
    let page = |key: &str| json!({"key": key, "artifact": {"_artifact": {"title": "Zhu", "body": {"markdown": "Green."}}}});
    post(&ana, "/v1/team/push", &json!({"artifacts": [page("teas/zhu"), page("teas/how-we-work")]}));
    let north = json!({"name": "north", "title": "North", "goal": "Write it.", "for": "agents/writer", "scope": "teas", "reason": "Week 48", "needs_yes": true, "inputs": [{"key": "teas/zhu"}], "locks": ["teas/list"]});
    let join = json!({"name": "join", "title": "Join", "goal": "Join them.", "after": ["north"]});
    let made = post(&ana, "/v1/do/task.assign", &json!({"tasks": [north, join]}));
    let task = &made["tasks"][0];
    let held = post(&writer, "/v1/team/claim", &json!({"task": task}))["held"].clone();
    post(&writer, "/v1/team/ask", &json!({"held": held, "question": "Which money?"}));
    let asked = post(&ana, "/v1/team/task", &json!({"task": task}))["line"]["version"].clone();
    let answer = json!({"task": task, "saw": asked, "text": "Euros.", "drop": false});
    let answered = post(&ana, "/v1/do/task.answer", &answer);
    let held = post(&writer, "/v1/team/claim", &json!({"task": task}))["held"].clone();
    let done = json!({"held": held, "done": true, "note": "Done.", "artifacts": [page("teas/north")]});
    post(&writer, "/v1/team/push", &done);
    let get = |path: &str| {
        let cookie = sign_in(&server, &ana);
        server.ask("GET", path, &[("Cookie", cookie.as_str())], b"").is(200).json()
    };
    let mut story = get(&format!("/v1/task?task={}", task.as_str().unwrap()));
    // The check of imports takes a name `from` in quotes for one, so the sample has none. The walks draw these arrows.
    let arrow = &story["arrows"][0];
    assert!(arrow["from"].is_string() && arrow["to"].is_string() && arrow["asked"].is_boolean(), "{story:#}");
    story["arrows"] = json!([]);
    json!({
        "assigned": made,
        "answered": answered,
        "tasks": get("/v1/tasks?limit=1&names=true"),
        "task": story,
        "called": post(&ana, "/v1/ask/names", &json!({"keys": ["teas/zhu"]})),
    })
}

/// Pages with two words for one property, a value that does not fit, a yes, and a view whose property is gone.
fn of_folders() -> Value {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let post = |path: &str, body: &Value| server.post(&ana, path, body).is(200).json();
    let page = |key: &str, front: &str| {
        let text = format!("---\n{front}\n---\n\n# Zhu\n");
        json!({"key": key, "artifact": {"_artifact": {"title": "Zhu", "body": {"markdown": text}}}})
    };
    let pages = json!([
        page("teas/assam", "icon: leaf\nkind: green\nleft: 90\nnote:"),
        page("teas/bai", "kind: green\nleft: many"),
        page("teas/zhu", "kind: black\nleft: 5"),
    ]);
    post("/v1/team/push", &json!({"artifacts": pages}));
    post("/v1/team/review", &json!({"key": "teas/assam", "saw": 1, "act": "approve"}));
    let change = |saw: Option<&Value>, what: Value| {
        let mut asked = json!({"in": "teas", "what": what});
        if let Some(saw) = saw {
            asked["saw"] = saw.clone();
        }
        post("/v1/do/collection.change", &asked)
    };
    let typed = change(None, json!({"type": {"property": "field:left", "type": "number"}}));
    let over = json!({"property": "field:left", "test": "over", "value": "1"});
    let named = typed["collection"]["properties"][0]["id"].clone();
    let saved = change(
        Some(&typed["saw"]),
        json!({"views": [{"id": "", "name": "Many", "layout": "table", "only": {"property": named, "test": "over", "value": "1"}}]}),
    );
    let view = json!({"id": "", "name": "", "layout": "table", "only": over, "sort": [{"property": "field:left", "down": true}]});
    let rows = post("/v1/ask/rows", &json!({"in": "teas", "view": view, "limit": 1}));
    change(Some(&saved["saw"]), json!({"remove": {"property": named}}));
    json!({"rows": rows, "folder_changed": saved, "rows_gone": post("/v1/ask/rows", &json!({"in": "teas"}))})
}

/// Files for Office in words: one cell that changed, a file in a folder, slides, one that is torn, and a search in them.
fn of_files() -> Value {
    let office = Office::new();
    office.file(&office.writer, "sales/may", None, "may.xlsx", SALES);
    let edits =
        json!({"edits": [{"key": "sales/may", "saw": 1, "edits": [{"cell": "May!B7", "value": 443}]}]});
    office.server.tool_as(&office.writer, Some("run-1"), "push", &edits).unwrap();
    let folder = json!({"plans/week.docx": office.keep(&office.writer, PLAN)});
    office.put(&office.writer, "shop", None, "Shop", &json!({"folder": folder}));
    office.file(&office.writer, "decks/milk", None, "milk.pptx", DECK);
    office.file(&office.writer, "sales/torn", None, "torn.xlsx", &SALES[..900]);
    find_all(&office, &office.ana, "boxes");
    let found = office.server.with(&office.ana, "GET", "/api/pages/find?words=boxes", b"").is(200).json();
    json!({
        "looked": office.look("key=sales/may&since=1"),
        "looked_text": office.look("key=shop&path=plans/week.docx"),
        "looked_slides": office.look("key=decks/milk"),
        "looked_broken": office.look("key=sales/torn"),
        "found_in_file": found,
    })
}

/// A page that says how it is done, and one work that follows it and waits for the yes of Ana.
fn of_work() -> Value {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "approve").1;
    let ben = folder.key("acme", "people/ben", "read").1;
    let builder = folder.key("acme", "agents/builder", "work").1;
    let server = folder.serve();
    let act = |action: &str, ask: &Value| server.post(&ana, &format!("/v1/do/{action}"), ask).is(200).json();
    let get = |path: &str| server.with(&ana, "GET", path, b"").is(200).json();
    act("member.place", &json!({"agent": "agents/builder", "stands": "team"}));
    let how = "- Maker: builder\n- Owner: Ana\n\n1. The maker goes through [Checks](checks.md) and puts it into [News](../news.md).\n2. The owner signs it.\n";
    for (key, title, text) in [
        ("handbook/checks", "Checks", "- The prices are right."),
        ("news", "News", "What is new."),
        ("handbook/release", "How we release", how),
    ] {
        act("page.save", &json!({"key": key, "title": title, "text": text}));
    }
    let read = act("steps.read", &json!({"key": "handbook/release"}));
    let wait: Vec<Value> = get("/v1/today")["yes"]["list"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["kind"] == "steps")
        .cloned()
        .collect();
    let decided = act("steps.decide", &json!({"key": "handbook/release", "saw": 1, "what": "approve"}));
    let followed = act("run.follow", &json!({"key": "handbook/release", "line": "Release 14"}));
    let run = followed["run"].as_str().unwrap();
    let tool = |name: &str, given: &Value| server.tool(&builder, name, given).unwrap();
    let held = tool("claim", &json!({}))["held"].clone();
    let page = json!({"key": "release/news", "title": "News of 14", "markdown": "Words"});
    tool("push", &json!({"held": held, "documents": [page], "note": "It is short.", "done": true}));
    // As the app does, with the lines that hold its sign.
    let text = "---\nicon: list\ncolor: blue\n---\n\nThe new photos.";
    let text = json!({"key": followed["page"]["key"], "saw": 1, "title": "Release 14", "text": text});
    act("page.save", &text);
    let story = get(&format!("/v1/run?run={run}"));
    let result = &story["sign"][0];
    let steps = followed["steps"]["key"].as_str().unwrap();
    let mine = get("/v1/today")["mine"]["list"].clone();
    // It waits for Ana, so it is news only for the others.
    let mut news = server.with(&ben, "GET", "/v1/today", b"").is(200).json()["news"]["list"].clone();
    news.as_array_mut().unwrap().retain(|one| one["kind"] == "work");
    let shown = get("/v1/page/steps?key=handbook/release");
    let place = json!({"run": run, "result": result["what"]["key"], "saw": result["what"]["version"], "place": "news/14"});
    let changed = act("run.place", &place);
    let task = get(&format!("/v1/task?task={}", story["steps"][0]["task"].as_str().unwrap()));
    json!({
        "steps_wait": wait,
        "drafts": task["task"]["drafts"],
        "steps_read": read,
        "steps_decided": decided,
        "steps": shown,
        "followable": get("/v1/steps"),
        "followed": followed,
        "runs": get("/v1/runs?of=handbook/release"),
        "found_result": get("/api/pages/find?words=words"),
        "run": story,
        "kept_steps": get(&format!("/v1/page/content?key={steps}&version=1&all=true"))["value"]["_steps"],
        "waits_for_me": mine,
        "work_news": news,
        "run_changed": changed,
        "stored": server.post(&ana, "/v1/store/get", &json!({"keys": ["nowhere"], "at": "latest"})).is(200).json(),
    })
}

/// A plugin with a page, and its agent at work: it answered a message, and then stopped by itself.
fn of_a_harness() -> Value {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    let plugin = "name = \"box\"\nversion = \"0.1.0\"\nprotocol = 1\n\n[harness]\nabout = \"Runs agents\"\nlock = \"package-lock.json\"\nrun = [\"box\"]\n\n[pages.agents]\ntitle = \"DeepAgent\"\nshows = \"agents\"\n";
    let all = [
        (
            "plugins/box",
            json!({"plugin.toml": keep(&server, &ana, plugin), "package-lock.json": keep(&server, &ana, "{}\n")}),
        ),
        (
            "agents/analyst",
            json!({"AGENTS.md": keep(&server, &ana, "# Role\n"), "agent.toml": keep(&server, &ana, "runs = \"plugins/box\"\n")}),
        ),
    ];
    for (key, files) in all {
        let one = json!({"key": key, "artifact": {"_artifact": {"title": "One", "body": {"folder": files}}}});
        server.post(&ana, "/v1/team/push", &json!({"artifacts": [one]})).is(200);
        server.post(&ana, "/v1/team/review", &json!({"key": key, "saw": 1, "act": "approve"})).is(200);
    }
    let secret = |answer: Value| answer["secret"].as_str().unwrap().to_owned();
    let laptop = server.post(&ana, "/v1/login/computer", &json!({"computer": "laptop"})).is(200).json();
    let login =
        server.post(&secret(laptop), "/v1/login/agent", &json!({"as": "agents/analyst"})).is(200).json();
    let login = secret(login);
    let write = |key: &str, says: Value| {
        server.post(key, "/v1/do/message.write", &json!({"agent": "agents/analyst", "says": says})).is(200);
    };
    let talk = || server.get_once(&ana, "/v1/messages?agent=agents/analyst").is(200).json();
    write(&ana, json!({"words": {"text": "Hello", "now": true}}));
    for (became, text) in [("given", ""), ("done", "Here.")] {
        let one = talk()["messages"][0].clone();
        let hear = json!({"message": one["key"], "saw": one["version"], "became": became, "text": text});
        server.post(&login, "/v1/do/message.hear", &hear).is(200);
    }
    write(&login, json!({"stop": {"why": "it used its tokens"}}));
    let uses = json!({"tokens": 900, "tokens_per_day": 1000, "spent": true, "minutes": 240, "starts_per_day": 50, "memory_mb": 2048, "disk_mb": 10_240, "hosts": ["shop.example"]});
    let back = {
        let laptop = server.post(&ana, "/v1/login/computer", &json!({"computer": "desk"})).is(200).json();
        let writer =
            server.post(&secret(laptop), "/v1/login/agent", &json!({"as": "agents/writer"})).is(200).json();
        give(&server, &ana, "report", "agents/writer");
        let bearer = format!("Bearer {}", secret(writer));
        let headers = [("Authorization", bearer.as_str()), ("X-Factkeep-Instance", "old")];
        server.ask("POST", "/v1/do/task.claim", &headers, b"{}").is(200);
        json!({
            "copies": server.get_once(&ana, "/v1/agent/copies?agent=agents/writer").is(200).json(),
            "way": server.post(&ana, "/v1/do/agent.back", &json!({"agent": "agents/writer"})).is(200).json(),
        })
    };
    let work = json!({"runs": true, "at": talk()["messages"][0]["key"], "steps": [{"id": "1", "what": "ls", "is": "done"}], "uses": uses});
    server.post(&login, "/v1/do/work.tell", &work).is(200);
    json!({
        "bundle_pages": server.get_once(&ana, "/v1/bundle/pages").is(200).json(),
        "offered": server.get_once(&ana, "/v1/offers").is(200).json(),
        "agent_setup": server.get_once(&ana, "/v1/agent/setup?agent=agents/analyst").is(200).json(),
        "agent_setup_before": server.get_once(&ana, "/v1/agent/setup?agent=agents/nobody").is(200).json(),
        "agent_copies": back["copies"],
        "way_back": back["way"],
        "harness_agents": server.get_once(&ana, "/v1/bundle/agents?bundle=plugins/box").is(200).json(),
        "vault": server.get_once(&ana, "/v1/vault").is(200).json(),
        "models": server.get_once(&ana, "/v1/models").is(200).json(),
        "agent_access": server.get_once(&ana, "/v1/agent/access?agent=agents/analyst").is(200).json(),
        "launch": server.get_once(&ana, "/v1/launch?agent=agents/analyst&program=claude").is(200).json(),
        "talk": talk(),
    })
}

/// If the server changes one of these, the browser has to change with it.
#[test]
fn the_shapes_that_the_browser_knows_are_those_of_real_answers() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let (known, mut real) = (samples(), answers(&server, &key));
    real.as_object_mut().unwrap().append(of_a_team().as_object_mut().unwrap());
    for more in [
        of_a_day(),
        of_a_change(),
        of_the_rest(),
        of_tasks(),
        of_folders(),
        of_mandates(),
        of_work(),
        of_a_harness(),
        of_files(),
    ] {
        real.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    }
    // All of them at once, as each run needs a build.
    let mut wrong = Vec::new();
    for (name, real) in real.as_object().unwrap() {
        let (known, now) = (shape(&known[name]), shape(real));
        if known != now {
            wrong.push(format!("`{name}`: known {known:#}\nThe server says {real:#}"));
        }
    }
    assert!(wrong.is_empty(), "in web/client/shapes.test.ts: {}", wrong.join("\n\n"));
    assert_eq!(known.as_object().unwrap().len(), real.as_object().unwrap().len());
}
