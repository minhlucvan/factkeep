//! A person gives a job, an agent writes its plan, and only the yes of a person makes the tasks from it.

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Folder, Server};
use crate::commands::{Someone, person};
use crate::people::sign_in;
use crate::reads::look;

const WORDS: &str = "Our holiday rules are in nine files. Make one page of them.";
const PLAN: &str = "\
1. **Write the page about holidays.** The writer makes one page of the files.
   - Writes: [Holidays](/people/holidays)
2. **Say who answers for it.** Ana chooses a person.
";

struct Office {
    server: Server,
    ana: String,
    tom: String,
    reader: String,
    admin: String,
    writer: String,
    stranger: String,
    /// The server works in it.
    _folder: Folder,
}

fn office() -> Office {
    let folder = Folder::new();
    let key = |space: &str, name: &str, role: &str| folder.key(space, name, role).1;
    let (ana, tom) = (key("acme", "people/ana", "approve"), key("acme", "people/tom", "work"));
    let (admin, writer) = (key("acme", "agents/admin", "work"), key("acme", "agents/writer", "work"));
    let (reader, stranger) = (key("acme", "people/guest", "read"), key("beta", "people/bo", "manage"));
    let server = folder.serve();
    // Whoever is named must be known here, and an agent is by its handbook.
    let known = ["agents/admin", "agents/writer"].map(|agent| {
        json!({"key": agent, "artifact": {"_artifact": {"title": agent, "body": {"markdown": "What it does"}}}})
    });
    server.post(&ana, "/v1/team/push", &json!({"artifacts": known})).is(200);
    for agent in ["agents/admin", "agents/writer"] {
        let yes = json!({"key": agent, "saw": 1, "act": "approve"});
        act(&server, &ana, "page.decide", &yes).is(200);
    }
    Office { server, ana, tom, reader, admin, writer, stranger, _folder: folder }
}

impl Office {
    fn begins(&self) -> Value {
        let ask = json!({"text": format!("@admin {WORDS}"), "plan": true,
            "done_when": ["A new colleague finds the number of days"]});
        act(&self.server, &self.ana, "job.begin", &ask).is(200).json()
    }

    fn job(&self, task: &Value) -> Value {
        look(&self.server, &self.ana, &Self::address(task)).is(200).json()
    }

    fn address(task: &Value) -> String {
        format!("job?task={}", encoded(task))
    }

    /// A job whose plan the agent handed in over MCP.
    fn planned(&self) -> Value {
        let job = self.begins();
        let claimed = self.server.tool(&self.admin, "claim", &json!({})).unwrap();
        let how = claimed["hand_in"].as_str().unwrap();
        assert!(how.contains("\"plan\"") && how.contains("Writes:"), "{how}");
        let give = json!({"held": claimed["held"], "do": "plan", "text": PLAN});
        self.server.tool(&self.admin, "hold", &give).unwrap();
        self.job(&job["task"])
    }
}

fn encoded(key: &Value) -> String {
    key.as_str().unwrap().replace('/', "%2F")
}

fn yes_to(job: &Value) -> Value {
    json!({"task": job["task"], "saw": job["plan"]["page"]["version"], "seal": job["plan"]["seal"]})
}

/// Scenario: task-plans: The yes
#[test]
fn a_job_from_the_message_to_its_tasks() {
    let office = office();
    let job = office.planned();
    assert_eq!(
        (&job["want"], &job["is"]),
        (&json!(format!("@admin {WORDS}")), &json!("plan_waits")),
        "{job}"
    );
    let today = look(&office.server, &office.ana, "today").is(200).json();
    let line = &today["yes"]["list"][0];
    assert_eq!((&line["kind"], &line["task"]), (&json!("plan"), &job["task"]), "{today}");

    let started = act(&office.server, &office.ana, "plan.start", &yes_to(&job)).is(200).json();
    assert_eq!(started["tasks"].as_array().unwrap().len(), 2, "{started}");
    let claimed = office.server.tool(&office.writer, "claim", &json!({})).unwrap();
    assert_eq!(claimed["held"]["task"], started["tasks"][0]["key"], "{claimed}");
    let again = act(&office.server, &office.ana, "plan.start", &yes_to(&job)).is(200).json();
    assert_eq!(again["tasks"].as_array().unwrap().len(), 2, "{again}");
}

/// The ordinary yes on the page would say "Approved" while nobody works.
#[test]
fn the_yes_of_the_page_starts_no_plan() {
    let office = office();
    let job = office.planned();
    let page = &job["plan"]["page"];
    let ask = json!({"key": page["key"], "saw": page["version"], "act": "approve"});
    let refused = act(&office.server, &office.ana, "page.decide", &ask);
    refused.refused(400, "invalid");
    assert!(refused.text().contains("plan.start"), "{}", refused.text());
    assert_eq!(office.job(&job["task"]), job, "nothing was written");
}

/// Scenario: task-plans: An agent says yes
#[test]
fn who_may_not_start_a_plan() {
    let office = office();
    let job = office.planned();
    let yes = yes_to(&job);
    for who in [&office.admin, &office.writer, &office.reader, &office.tom] {
        act(&office.server, who, "plan.start", &yes).refused(403, "forbidden");
    }
    act(&office.server, "none", "plan.start", &yes).refused(401, "no_key");
    let begin = json!({"text": WORDS});
    let change = json!({"task": job["task"], "saw": 1, "text": "Call it Leave"});
    let answer = json!({"task": job["task"], "question": "Which year?", "answer": "This one"});
    for (action, ask) in [("job.begin", &begin), ("plan.change", &change), ("plan.answer", &answer)] {
        act(&office.server, &office.admin, action, ask).refused(403, "forbidden");
        act(&office.server, &office.reader, action, ask).refused(403, "forbidden");
    }
    assert_eq!(office.job(&job["task"]), job, "nothing was written");
}

/// Scenario: task-plans: Another space
#[test]
fn another_space_hears_of_no_plan() {
    let office = office();
    let job = office.planned();
    let there = look(&office.server, &office.stranger, &Office::address(&job["task"]));
    let nowhere = look(&office.server, &office.stranger, "job?task=sys%2Ftasks%2Fnone%2Fjob");
    there.refused(404, "not_found");
    nowhere.refused(404, "not_found");
    let give = json!({"held": {"task": job["task"], "claim": 1}, "text": PLAN});
    let change = json!({"task": job["task"], "saw": 1, "text": "Call it Leave"});
    let answer = json!({"task": job["task"], "question": "Which year?", "answer": "This one"});
    let yes = yes_to(&job);
    for (action, ask) in [("start", &yes), ("give", &give), ("change", &change), ("answer", &answer)] {
        act(&office.server, &office.stranger, &format!("plan.{action}"), ask).refused(404, "not_found");
    }
    assert_eq!(office.job(&job["task"]), job, "nothing was written");
}

/// Scenario: task-plans: The yes
#[test]
fn a_job_on_the_command_line() {
    let office = office();
    let ana = person(&office.server, &office.ana);
    let admin = Someone::logged_in(&office.server, &office.admin);
    let job = ana.json(&["job", "begin", WORDS, "--plan"]);
    let task = job["task"].as_str().unwrap();
    let work = tempfile::tempdir().unwrap();
    let folder = work.path().join("job");
    admin.json(&["pull", "--into", folder.to_str().unwrap()]);
    let said = std::fs::read_to_string(folder.join("TASK.md")).unwrap();
    assert!(said.contains(WORDS) && said.contains("factkeep plan give"), "{said}");
    std::fs::create_dir_all(folder.join("scratch")).unwrap();
    std::fs::write(folder.join("scratch/plan.md"), PLAN).unwrap();
    admin.json_in(&folder, &["plan", "give", "scratch/plan.md"]);

    let shown = ana.json(&["job", "show", task]);
    assert_eq!(shown["is"], "plan_waits", "{shown}");
    let seal = shown["plan"]["seal"].as_str().unwrap();
    let started = ana.json(&["plan", "start", task, "--saw", "1", "--seal", seal]);
    assert_eq!(started["tasks"].as_array().unwrap().len(), 2, "{started}");
}

/// Scenario: work-pages: What came of a message
#[test]
fn what_an_agent_makes_of_a_message_waits_for_a_yes() {
    let office = office();
    let waits = |task: &Value| {
        let claimed = office.server.tool(&office.writer, "claim", &json!({})).unwrap();
        assert_eq!(claimed["held"]["task"], *task, "{claimed}");
        let made = json!([{"key": "people/holidays", "title": "Holidays", "markdown": "Thirty days"}]);
        let push = json!({"held": claimed["held"], "done": true, "note": "One page", "documents": made});
        office.server.tool(&office.writer, "push", &push).unwrap();
        let page = office.server.with(&office.ana, "GET", "/v1/page?key=people%2Fholidays", b"");
        page.is(404);
        let today = look(&office.server, &office.ana, "today").is(200).json();
        let waiting = today["yes"]["list"].as_array().unwrap();
        assert!(waiting.iter().any(|one| one["task"] == *task), "{today}");
    };
    let job = act(&office.server, &office.ana, "job.begin", &json!({"text": WORDS})).is(200).json();
    waits(&job["task"]);
    let ana = person(&office.server, &office.ana);
    waits(&ana.json(&["job", "begin", WORDS])["task"]);
}

/// Scenario: work-pages: Pages inside and links
/// Scenario: work-pages: More lies in it than comes along
/// Scenario: work-pages: A file put in while an agent works
#[test]
fn a_real_file_comes_with_the_work() {
    let office = office();
    let ana = person(&office.server, &office.ana);
    let writer = Someone::logged_in(&office.server, &office.writer);
    let ask = json!({"title": "Prices", "text": "Read the list.", "writing": true});
    let job = act(&office.server, &office.ana, "job.begin", &ask).is(200).json();
    let own = job["page"]["key"].as_str().unwrap().to_owned();
    let bytes: Vec<u8> = (0..=255).cycle().take(3000).collect();
    std::fs::write(ana.work.join("list.pdf"), &bytes).unwrap();
    std::fs::write(ana.work.join("note.md"), "# Note\n\nFor May.\n").unwrap();
    ana.json(&["artifact", "put", &format!("{own}/a-list"), "list.pdf"]);
    let give = json!({"task": job["task"], "saw": job["page"]["version"]});
    act(&office.server, &office.ana, "task.give", &give).is(200);

    writer.json(&["pull", "--into", "job"]);
    let folder = writer.work.join("job");
    let came = std::fs::read(folder.join(format!("inputs/{own}/a-list.pdf"))).unwrap();
    assert_eq!(came, bytes, "each byte is there");
    let said = std::fs::read_to_string(folder.join("TASK.md")).unwrap();
    assert!(said.contains(&format!("{own}/a-list")) && !said.contains("more page"), "{said}");

    // What Ana puts in now is linked in her new words, and one command brings it, a page or a file.
    ana.json(&["artifact", "put", &format!("{own}/later"), "list.pdf"]);
    ana.json(&["artifact", "put", &format!("{own}/note"), "note.md"]);
    let text = format!("Read [the list](/{own}/later) too.");
    let page = json!({"key": own, "saw": 1, "artifact": {"_artifact": {"title": "Prices", "body": {"markdown": text}}}});
    office.server.post(&office.ana, "/v1/team/push", &json!({"artifacts": [page]})).is(200);
    let renewed = writer.run_in(&folder, &["renew"]);
    let told = String::from_utf8(renewed.stdout).unwrap();
    assert!(
        told.contains("Read [the list]") && told.contains("factkeep artifact get KEY --into scratch/NAME.md"),
        "{told}"
    );
    for name in ["later", "note"] {
        writer.json(&["artifact", "get", &format!("{own}/{name}")]);
    }
    assert_eq!(std::fs::read(writer.work.join("later.pdf")).unwrap(), bytes);
    assert!(std::fs::read_to_string(writer.work.join("note.md")).unwrap().contains("For May."));
}

/// Scenario: work-pages: More lies in it than comes along
#[test]
fn what_does_not_come_along_is_said() {
    let office = office();
    let gives = || {
        let ask = json!({"title": "Prices", "text": "Read them all.", "writing": true});
        let job = act(&office.server, &office.ana, "job.begin", &ask).is(200).json();
        let own = job["page"]["key"].as_str().unwrap().to_owned();
        let page = |n: usize| json!({"key": format!("{own}/p{n:02}"), "artifact": {"_artifact": {"title": "One", "body": {"markdown": "Words"}}}});
        let pages: Vec<Value> = (0..23).map(page).collect();
        office.server.post(&office.ana, "/v1/team/push", &json!({"artifacts": pages})).is(200);
        let give = json!({"task": job["task"], "saw": job["page"]["version"]});
        act(&office.server, &office.ana, "task.give", &give).is(200);
        own
    };
    let own = gives();
    let claimed = office.server.tool(&office.writer, "claim", &json!({})).unwrap();
    let left = &claimed["not_here"];
    assert_eq!((&left["page"], &left["more"]), (&json!(own), &json!(3)), "{claimed}");
    assert_eq!(left["pages"][0]["key"], json!(format!("{own}/p20")), "{left}");

    let own = gives();
    let writer = Someone::logged_in(&office.server, &office.writer);
    writer.json(&["pull", "--into", "job"]);
    let said = std::fs::read_to_string(writer.work.join("job/TASK.md")).unwrap();
    let line =
        said.lines().find(|line| line.contains("more pages lie in")).unwrap_or_else(|| panic!("{said}"));
    assert!(
        line.starts_with("3 more") && line.contains("factkeep artifact get KEY --into scratch/NAME.md"),
        "{line}"
    );
    for name in ["p20", "p21", "p22"] {
        assert!(line.contains(&format!("`{own}/{name}`")), "{line}");
    }
}

/// Work with a page that an agent may take now, and the address of the page.
fn a_letter(office: &Office) -> String {
    let ask = json!({"title": "Spring letter to our customers", "text": "Write to them.\n\nIn few words.", "writing": true});
    let job = act(&office.server, &office.ana, "job.begin", &ask).is(200).json();
    let give = json!({"task": job["task"], "saw": job["page"]["version"]});
    act(&office.server, &office.ana, "task.give", &give).is(200);
    job["page"]["key"].as_str().unwrap().to_owned()
}

/// Scenario: work-pages: A result in the place of its order
/// An agent that asked first, got answers and gives its letter the name of the order does what the refusal says, to the
/// letter, and it works.
#[test]
fn a_folder_gives_the_result_a_name_of_its_own() {
    // It writes a file of its own, or over the one that it was given.
    for wrong in ["outputs", "inputs"] {
        let office = office();
        let own = a_letter(&office);
        let writer = Someone::logged_in(&office.server, &office.writer);
        let held = office.server.tool(&office.writer, "claim", &json!({})).unwrap()["held"].clone();
        let ask = json!({"held": held, "do": "ask", "questions": [{"text": "Who signs?"}]});
        office.server.tool(&office.writer, "hold", &ask).unwrap();
        let task = look(&office.server, &office.ana, &format!("task?task={}", encoded(&held["task"])));
        let answer = json!({"task": held["task"], "saw": task.is(200).json()["line"]["version"],
            "answers": [{"question": "Who signs?", "answer": "Ana, the gardener"}]});
        office.server.post(&office.ana, "/v1/team/answer", &answer).is(200);
        let order =
            office.server.with(&office.ana, "GET", &format!("/v1/page?key={own}"), b"").is(200).json();

        writer.json(&["pull", "--into", "job"]);
        let folder = writer.work.join("job");
        let task = std::fs::read_to_string(folder.join("TASK.md")).unwrap();
        let named = format!("outputs/{own}/result.md");
        assert!(task.contains(&named) && task.contains(&format!("`outputs/{own}.md`")), "{task}");
        assert!(!task.contains("reports"), "no name of another work: {task}");

        let wrong = format!("{wrong}/{own}.md");
        std::fs::create_dir_all(folder.join("outputs")).unwrap();
        std::fs::write(folder.join(&wrong), "# Dear customer\n").unwrap();
        let done = ["push", "--done", "--note", "It is there"];
        let refused = writer.refused_in(&folder, &done).to_string();
        assert!(!refused.contains("Ana, the gardener"), "no word about answers: {refused}");
        let names: Vec<&str> = refused.split('`').skip(1).step_by(2).collect();
        assert!(names.contains(&&*wrong), "{refused}");
        let to = refused.split("Rename your file to `").nth(1).unwrap().split('`').next().unwrap();
        assert_eq!(to, named);
        std::fs::create_dir_all(folder.join(to).parent().unwrap()).unwrap();
        std::fs::rename(folder.join(&wrong), folder.join(to)).unwrap();
        writer.json_in(&folder, &done);
        let now = office.server.with(&office.ana, "GET", &format!("/v1/page?key={own}"), b"").is(200).json();
        assert!(order["version"].is_u64() && now["version"] == order["version"], "{now}");
    }
}

/// Scenario: work-pages: An agent sees its own mistake
/// Scenario: work-pages: A person has decided
#[test]
fn an_agent_corrects_its_letter_from_the_same_folder() {
    let office = office();
    let own = a_letter(&office);
    let writer = Someone::logged_in(&office.server, &office.writer);
    writer.json(&["pull", "--into", "job"]);
    let folder = writer.work.join("job");
    let said = std::fs::read_to_string(folder.join("TASK.md")).unwrap();
    assert!(said.contains("push the same file again, as long as no person has decided"), "{said}");
    assert!(said.contains("`[[KEY]]`"), "{said}");
    let file = folder.join(format!("outputs/{own}/result.md"));
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, "# Dear custommer\n").unwrap();
    let sent = writer.run_in(&folder, &["push", "--done", "--note", "The day is open"]);
    let sent = String::from_utf8(sent.stdout).unwrap();
    assert!(sent.contains("push again, as long as no person has decided"), "{sent}");
    let line = |office: &Office| {
        let ask = format!("/v1/page?key={own}");
        office.server.with(&office.ana, "GET", &ask, b"").is(200).json()["work"]["task"].clone()
    };
    let text = format!("# Dear customer\n\nSee [the page](inputs/{own}.md).\n");
    std::fs::write(&file, text).unwrap();
    writer.json_in(&folder, &["push"]);
    let waits = line(&office)["decide"].clone();
    assert_eq!((waits.as_array().unwrap().len(), &waits[0]["version"]), (1, &json!(2)), "{waits}");
    let yes = json!({"key": waits[0]["key"], "saw": 2, "act": "approve"});
    office.server.post(&office.ana, "/v1/team/review", &yes).is(200);
    let cookie = sign_in(&office.server, &office.ana);
    let ask = format!("/api/page?key={own}/result");
    let links = office.server.ask("GET", &ask, &[("Cookie", &cookie)], b"").is(200).json()["links"].clone();
    assert_eq!(links[format!("/{own}.md")]["to"], json!(own), "a link to a file leads to its page: {links}");
    std::fs::write(&file, "# Dear customers\n").unwrap();
    let refused = writer.refused_in(&folder, &["push"]).to_string();
    let way = refused.split('`').find(|part| part.starts_with("factkeep thread begin")).unwrap().to_owned();
    assert!(refused.contains("decided") && way.contains(&format!("{own}/result@1")), "{refused}");
    // What it names works, so the word reaches the person.
    let at = format!("{own}/result@1");
    writer.json(&["thread", "begin", &at, "It says customer, and there are many"]);
}

/// Scenario: work-pages: A result in the place of its order
#[test]
fn an_agent_over_mcp_gives_the_result_a_name_of_its_own() {
    let office = office();
    let own = a_letter(&office);
    let claimed = office.server.tool(&office.writer, "claim", &json!({})).unwrap();
    let below = format!("{own}/result");
    assert!(claimed["order"]["results"].as_str().unwrap().contains(&format!("`{below}`")), "{claimed}");
    let page = |key: &str, saw: Value| json!([{"key": key, "saw": saw, "title": "Letter", "markdown": "Dear customer"}]);
    let edit = json!([{"key": own, "saw": 1, "edits": [{"old": "Write to them.", "new": "Dear customer"}]}]);
    for (what, given) in
        [("documents", page(&own, json!(1))), ("documents", page(&own, json!(null))), ("edits", edit)]
    {
        let mut push = json!({"held": claimed["held"], "done": true, "note": "It is there"});
        push[what] = given;
        let refused = office.server.tool(&office.writer, "push", &push).unwrap_err().to_string();
        assert!(refused.contains("page with your order") && refused.contains(&below), "{refused}");
    }
    let push = json!({"held": claimed["held"], "done": true, "note": "It is there", "documents": page(&below, json!(null))});
    office.server.tool(&office.writer, "push", &push).unwrap();
}

/// Scenario: work-pages: An answer with several lines
#[test]
fn a_terminal_shows_a_job_in_lines() {
    let office = office();
    let ana = person(&office.server, &office.ana);
    let job = ana.json(&["job", "begin", "Write to them.\n\n- In few words\n- By Friday\u{1b}[31m"]);
    let shown = ana.run(&["job", "show", job["task"].as_str().unwrap()]);
    let shown = String::from_utf8(shown.stdout).unwrap();
    assert!(shown.contains("\n  - In few words\n  - By Friday\\u{1b}[31m\n"), "{shown}");
    assert!(!shown.contains("u{a}"), "{shown}");
}

/// Scenario: work-pages: The list at the side
/// Scenario: work-pages: Put into another page
#[test]
fn a_page_of_work_without_a_place_is_with_the_tasks() {
    let office = office();
    let page = |key: &str, title: &str| {
        let page =
            json!({"key": key, "artifact": {"_artifact": {"title": title, "body": {"markdown": "Words"}}}});
        office.server.post(&office.ana, "/v1/team/push", &json!({"artifacts": [page]})).is(200);
    };
    page("fairs", "Fairs");
    let ask = json!({"title": "A letter", "text": WORDS, "writing": true});
    let job = act(&office.server, &office.ana, "job.begin", &ask).is(200).json();
    let own = job["page"]["key"].as_str().unwrap();
    assert!(!own.contains('/'), "{job}");
    page(&format!("{own}/cable"), "The cable");
    let list = |key: &str, path: &str| office.server.with(key, "GET", path, b"").is(200).json();
    let names = |list: &Value| -> Vec<String> {
        list["places"].as_array().unwrap().iter().map(|one| one["key"].as_str().unwrap().to_owned()).collect()
    };
    let side = list(&office.ana, "/api/pages");
    assert!(names(&side).contains(&"fairs".to_owned()), "{side}");
    assert!(!names(&side).iter().any(|key| key == own), "{side}");
    assert_eq!(side["total"], names(&side).len(), "{side}");

    let all = list(&office.writer, "/v1/pages");
    let found = |key: &str| all["places"].as_array().unwrap().iter().find(|one| one["key"] == key).unwrap();
    assert_eq!((&found(own)["task"], &found(own)["below"]), (&job["task"], &json!(1)), "{all}");
    assert!(found("fairs").get("task").is_none(), "{all}");

    let story =
        look(&office.server, &office.ana, &format!("task?task={}", encoded(&job["task"]))).is(200).json();
    let line = &story["line"];
    let put = json!({"task": job["task"], "saw": line["version"], "title": line["title"], "until": null,
        "page": "fairs"});
    act(&office.server, &office.ana, "task.change", &put).is(200);
    // There it is with the tasks too, and what lies in it goes with it. An ordinary page stays.
    page("fairs/plan", "The plan of the fairs");
    let inside = list(&office.ana, "/api/pages?in=fairs");
    assert_eq!((names(&inside), &inside["total"]), (vec!["fairs/plan".to_owned()], &json!(1)), "{inside}");
    let side = list(&office.ana, "/api/pages");
    let fairs = side["places"].as_array().unwrap().iter().find(|one| one["key"] == "fairs").unwrap();
    assert_eq!(fairs["below"], 1, "only what the side shows is counted: {side}");
    // Whoever is on the page of the work finds what lies in it, and an agent finds all of it.
    let moved = format!("fairs/{own}");
    let below = list(&office.ana, &format!("/api/pages?in={}", encoded(&json!(moved))));
    assert_eq!(names(&below), [format!("{moved}/cable")], "{below}");
    let all = list(&office.writer, "/v1/pages?in=fairs");
    let work = all["places"].as_array().unwrap().iter().find(|one| one["key"] == *moved).unwrap();
    assert_eq!((&work["task"], &work["below"]), (&job["task"], &json!(1)), "{all}");
}

/// Scenario: work-pages: What it asks first
#[test]
fn the_folder_says_what_to_ask_first() {
    let office = office();
    let ana = person(&office.server, &office.ana);
    let writer = Someone::logged_in(&office.server, &office.writer);
    ana.json(&["job", "begin", WORDS, "--done-when", "It fits on one page"]);
    let work = tempfile::tempdir().unwrap();
    let folder = work.path().join("job");
    writer.json(&["pull", "--into", folder.to_str().unwrap()]);
    let said = std::fs::read_to_string(folder.join("TASK.md")).unwrap();
    let at = |words: &str| said.find(words).unwrap_or_else(|| panic!("{words} is not in {said}"));
    assert!(at(WORDS) < at("- What must not happen") && at("- What must not happen") < at("## Each box"));
    assert!(said.contains("factkeep ask --questions"), "{said}");
    let missing = "What the result needs and stands nowhere, ask with them, and not in the note.";
    assert!(said.contains(missing) && said.contains("Ask at most five"), "{said}");
    ana.json(&["job", "begin", WORDS]);
    let claimed = office.server.tool(&office.admin, "claim", &json!({})).unwrap().to_string();
    assert!(claimed.contains("What the result needs and stands nowhere, ask with them"), "{claimed}");
}

/// Scenario: task-plans: A plan that nobody asked for
#[test]
fn an_agent_hears_where_it_stands_whether_a_plan_is_wanted() {
    let office = office();
    let job = act(&office.server, &office.ana, "job.begin", &json!({"text": WORDS})).is(200).json();
    let claimed = office.server.tool(&office.admin, "claim", &json!({})).unwrap();
    let how = claimed["hand_in"].as_str().unwrap();
    assert!(how.contains("look in the handbook whether a plan is wanted"), "{how}");
    assert!(how.contains("call `push`"), "it may also just do it: {how}");
    let give =
        json!({"held": claimed["held"], "do": "plan", "text": "I read all of them and write one page."});
    let told = office.server.tool(&office.admin, "hold", &give).unwrap();
    assert!(told["not_understood"].to_string().contains("page of this job"), "{told}");
    let job = office.job(&job["task"]);
    assert_eq!((&job["is"], &job["plan"]["may_start"]), (&json!("plan_waits"), &json!(true)));
}

/// Scenario: task-plans: Another one fits better
#[test]
fn an_agent_hands_a_job_over_mcp() {
    let office = office();
    act(&office.server, &office.ana, "job.begin", &json!({"text": WORDS})).is(200);
    let claimed = office.server.tool(&office.writer, "claim", &json!({})).unwrap();
    let give = json!({"held": claimed["held"], "do": "hand_over", "names": ["agents/admin"],
        "text": "It needs a plan. Nothing is written yet."});
    office.server.tool(&office.writer, "hold", &give).unwrap();
    let next = office.server.tool(&office.admin, "claim", &json!({})).unwrap();
    assert_eq!(next["held"]["task"], claimed["held"]["task"], "{next}");
    assert!(next["note"].as_str().unwrap().contains("needs a plan"), "{next}");
}

/// The page says itself that it is a plan, or the page of a job.
#[test]
fn a_page_says_which_job_it_belongs_to() {
    let office = office();
    let job = office.planned();
    let read = |who: &str, page: &Value| {
        let key = page["key"].as_str().unwrap().replace('/', "%2F");
        look(&office.server, who, &format!("page?key={key}")).is(200).json()["job"].clone()
    };
    let plan = read(&office.ana, &job["plan"]["page"]);
    assert_eq!(
        (&plan["task"], &plan["part"], &plan["is"]),
        (&job["task"], &json!("plan"), &json!("plan_waits"))
    );
    assert_eq!(plan["may_start"], json!(true));
    assert_eq!(read(&office.tom, &job["plan"]["page"])["may_start"], json!(false));
    assert_eq!(read(&office.ana, &job["page"])["part"], json!("task"));
    // The app opens a page by a route of its own. It hears the same there, and once.
    let opens = |page: &Value| {
        let path = format!("/api/page?key={}", page["key"].as_str().unwrap());
        office.server.with(&office.ana, "GET", &path, b"").is(200).json()
    };
    assert_eq!(opens(&job["plan"]["page"])["job"], plan);
    assert_eq!(opens(&job["page"])["job"]["part"], json!("task"));
    let other = json!({"artifacts": [{"key": "people/holidays", "artifact": {"_artifact": {
        "title": "Holidays", "body": {"markdown": "Thirty days"}}}}]});
    office.server.post(&office.ana, "/v1/team/push", &other).is(200);
    assert_eq!(opens(&json!({"key": "people/holidays"})).get("job"), None);
}

/// Scenario: work-pages: Ana still writes
#[test]
fn a_page_says_of_its_work_how_far_it_is() {
    let office = office();
    let ask = json!({"title": "A letter", "writing": true});
    let job = act(&office.server, &office.ana, "job.begin", &ask).is(200).json();
    let key = job["page"]["key"].as_str().unwrap();
    let open = |path: &str| office.server.with(&office.ana, "GET", path, b"").is(200).json()["work"].clone();
    let both = || {
        let app = open(&format!("/api/page?key={key}"));
        assert_eq!(
            app,
            open(&format!("/v1/page?key={}", key.replace('/', "%2F"))),
            "both routes say the same"
        );
        app
    };
    let work = both();
    assert_eq!((&work["writing"], &work["may_give"]), (&json!(true), &json!(true)), "{work}");
    assert_eq!((&work["task"]["key"], &work["order"]), (&job["task"], &Value::Null));
    let give = json!({"task": job["task"], "saw": job["page"]["version"]});
    act(&office.server, &office.ana, "task.give", &give).is(200);
    let work = both();
    assert_eq!((&work["writing"], &work["order"]["by"]), (&json!(false), &json!("people/ana")), "{work}");
}

/// Scenario: work-pages: Another space
#[test]
fn who_may_not_hand_over_a_page() {
    let office = office();
    let ask = json!({"title": "A letter", "text": "Write to the shops.", "writing": true});
    let job = act(&office.server, &office.ana, "job.begin", &ask).is(200).json();
    let give = json!({"task": job["task"], "saw": job["page"]["version"]});
    let path = format!("/v1/page?key={}", job["page"]["key"].as_str().unwrap().replace('/', "%2F"));
    let there = act(&office.server, &office.stranger, "task.give", &give).is(404);
    let never = json!({"task": "sys/tasks/2026-01-01-none/job", "saw": 1});
    let nowhere = act(&office.server, &office.stranger, "task.give", &never).is(404);
    assert_eq!(there.json()["code"], nowhere.json()["code"], "it says nothing about another space");
    office.server.with(&office.stranger, "GET", &path, b"").is(404);
    for who in [&office.reader, &office.writer] {
        act(&office.server, who, "task.give", &give).is(403);
    }
    let work = office.server.with(&office.ana, "GET", &path, b"").is(200).json()["work"].clone();
    assert_eq!(work["writing"], json!(true), "{work}");
    assert_eq!(office.server.tool(&office.writer, "claim", &json!({})).unwrap(), Value::Null);
}

/// Scenario: work-pages: What the agent reads
#[test]
fn an_agent_reads_the_page_over_mcp() {
    let office = office();
    let text = "Write to the shops.\n\n- [ ] It fits on one page\n";
    let ask = json!({"title": "A letter", "text": text, "writing": true});
    let job = act(&office.server, &office.ana, "job.begin", &ask).is(200).json();
    let give = json!({"task": job["task"], "saw": job["page"]["version"]});
    act(&office.server, &office.ana, "task.give", &give).is(200);
    let claimed = office.server.tool(&office.writer, "claim", &json!({})).unwrap();
    assert_eq!(claimed["title"], "A letter");
    assert!(claimed["goal"].as_str().unwrap().starts_with("Write to the shops."), "{claimed}");
    assert_eq!(claimed["order"]["by"], "people/ana");
    assert_eq!(claimed["boxes"], json!(["It fits on one page"]));
    let how = claimed["hand_in"].as_str().unwrap();
    assert!(how.contains("`seen`") && how.contains("`questions`"), "{how}");
    assert!(how.contains("one that did not, what must not happen"), "{how}");

    let questions = json!([{"text": "Who signs it?", "answers": ["Ana", "The shop"]}]);
    let asks = json!({"held": claimed["held"], "do": "ask", "questions": questions});
    office.server.tool(&office.writer, "hold", &asks).unwrap();
    let saw = office.job(&job["task"])["version"].clone();
    let answers = json!([{"question": "Who signs it?", "answer": "The shop"}]);
    let said = json!({"task": job["task"], "saw": saw, "answers": answers});
    act(&office.server, &office.ana, "task.answer", &said).is(200);

    let claimed = office.server.tool(&office.writer, "claim", &json!({})).unwrap();
    assert!(claimed["goal"].as_str().unwrap().contains("The shop"), "{claimed}");
    let seen = json!([{"box": "It fits on one page", "is": false, "saw": "Two pages"}]);
    let push = json!({"held": claimed["held"], "done": true, "note": "It is long", "seen": seen,
        "documents": [{"key": "letters/shops", "title": "Letter", "markdown": "Dear shops"}]});
    office.server.tool(&office.writer, "push", &push).unwrap();
}
