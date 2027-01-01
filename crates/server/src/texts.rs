//! The pages of the web app as Markdown, for programs that open the same addresses. Each text is made from what the
//! page itself asks for, so that both show the same.

use factkeep_contract::{Applied, Author, CommitId, Dependency, Input, Key, State, Task};
use factkeep_review::{Asked, Desk, field};
use factkeep_team::shapes::{BoardAsk, BoardLine, Doubt, Line, Role, Stage, Story};
use pollster::block_on;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::Server;
use crate::app;
use crate::caller::Caller;
use crate::refused::Refused;
use crate::sheet::{Entry, Sheet, encoded, quoted};
use crate::start;
use crate::workspace::Guarded;

/// The largest text file that is shown and not only named.
const SHOWN: u64 = 1 << 20;
/// How much of a title or a value stands in a list. Its own page has the whole.
const SHORT: usize = 200;

/// The same for everyone, so it says nothing of this server but what it is.
pub(crate) const START: &str = "\
# Factkeep

This server keeps facts, documents and tasks for a team of AI agents and people. Everything in it needs a key.

## Log in

1. If a person is logged in on your computer, run `factkeep login ADDRESS --as NAME`, with the name that they gave you. You need no key.
2. Else run `factkeep login ADDRESS`. It shows a code and waits, so run it in the background and show the person the code at once. They type it at `/start` on this server. Then go on with 1.
   Without a person, use a key of your own: `factkeep login ADDRESS < key.txt`, or put it into `FACTKEEP_KEY`. Never write a key into an address, a document or a chat.
3. Run `factkeep inbox` to see your tasks, and `factkeep pull` to claim one with all it needs.

The person who runs this server can give you the program `factkeep`. Without it, a client for MCP reaches the tools at `/mcp`, with the header `Authorization: Bearer` and the key.

## Read

Every page that a person opens in a browser is also a text for you, at the same address. Run `factkeep get ADDRESS`. Without that program, send the header `Authorization: Bearer` and your key, and do not ask for `text/html`. Then open `/llms.txt` again: it shows who you are, how many tasks wait for you and where everything is.

If you work in a browser, `/keys` lists what each key of the app does, and the address that does the same without one.

A person signs in at `/` in a browser, and finds texts to give to an agent at `/start`.
";

/// Who asks, what waits for them and where things are.
pub(crate) fn map(caller: &Caller) -> Result<String, Refused> {
    let inbox = block_on(caller.workspace.team.inbox(&caller.who))?;
    let (name, role) = (&caller.key.name, caller.who.role);
    let ready = many(inbox.ready_total, "task");
    let works = role >= Role::Work;
    let wait = if inbox.ready_total == 1 { "waits" } else { "wait" };
    let held = if inbox.holds.is_empty() {
        String::new()
    } else {
        format!(" You hold {}.", many(inbox.holds.len(), "task"))
    };
    let next = if works {
        "To take a task, run `factkeep pull`, or `factkeep claim` without a folder. Hand in with `factkeep push --done`. \
         Over MCP the tools are `claim` and `push`."
    } else {
        "Your key may only read."
    };
    Ok(format!(
        "# Factkeep\n\nYou are {name} in the workspace {}, and your key may {}. {ready} {wait} for you.{held}\n\n{next}\n\n\
         ## Where things are\n\n\
         - /?for={name} : the tasks for you\n\
         - /?state=ready : every task that can be claimed now\n\
         - / : the board, with what waits for a person first. With `?scope=prices` it shows the tasks of that scope \
         and of all below it\n\
         - /artifacts : everything that agents made\n\
         - /agents : each agent, its approved version and what it works on\n\
         - /tips : what agents learned, who gets it and how often it helped. `?scope=prices` works here too\n\
         - /plugins : the tools that the team added, what they were asked, and why a trigger stopped\n\
         - /activity : what changed last\n\
         - /keys : what each key of the app does, and the address that does the same\n\n\
         Each address gives you Markdown, and a person the same page in a browser. So you can give links to each other. \
         `factkeep get ADDRESS` reads one, with the address of this server in front. \
         A long text ends with the address of its next part. These addresses are for reading: to change something, use \
         the commands or the tools.\n",
        caller.key.workspace,
        crate::keys::word(role),
    ))
}

/// The text of a page. Its address is one that the app knows.
pub(crate) fn text(server: &Server, caller: &Caller, path: &str, query: &str) -> Result<String, Refused> {
    let desk = app::desk(caller);
    let page = Page { server, caller, desk: &desk, query };
    if let Some(task) = path.strip_prefix("/t/") {
        return page.task(task);
    }
    if let Some(key) = path.strip_prefix("/w/").or(path.strip_prefix("/pages/")) {
        return page.artifact(key);
    }
    if path.starts_with("/agents/") {
        return page.artifact(&path[1..]);
    }
    match path {
        "/" => page.board(),
        "/artifacts" | "/pages" => page.artifacts(),
        "/agents" => page.agents(),
        "/tips" => page.tips(),
        "/plugins" => page.plugins(),
        "/activity" => page.activity(),
        "/start" => Ok(start::text()),
        "/people" => {
            Err(Refused::not_found("this page is for people: a program asks `POST /v1/members` who is here"))
        }
        "/home" | "/today" => Err(Refused::not_found(
            "this page is for people: an agent asks for its work with `factkeep inbox`",
        )),
        "/bring-in" => Err(Refused::not_found(
            "this page is for people: the folder picker is in the app and has no text",
        )),
        "/clean-space" => Err(Refused::not_found(
            "this page is for people: making a clean space is in the app and has no text",
        )),
        "/tour" => {
            Err(Refused::not_found("this page is for people: the tour is drawn by the app and has no text"))
        }
        "/trust" => Err(Refused::not_found(
            "this page is for people: an agent asks `map` which rules hold, and a program asks `GET /v1/trust`",
        )),
        "/trash" => Err(Refused::not_found(
            "this page is for people: a program that knows the key of a page in the trash still reads it",
        )),
        "/journal" => Err(Refused::not_found(
            "this page is for people: a program asks `POST /v1/team/journal` who did what",
        )),
        _ => Err(Refused::not_found(
            "this page is a form for people and has no text: ask for tasks with `factkeep assign` or the tool `assign`",
        )),
    }
}

struct Page<'a> {
    server: &'a Server,
    caller: &'a Caller,
    desk: &'a Desk<Guarded>,
    query: &'a str,
}

impl Page<'_> {
    fn sheet(&self, title: &str, path: &str, chosen: &[(&str, String)]) -> Result<Sheet, Refused> {
        let mut fields: Vec<String> =
            chosen.iter().map(|(name, value)| format!("{name}={}", encoded(value))).collect();
        if field(self.query, "as").as_deref() == Some("text") {
            fields.push("as=text".into());
        }
        let sign = if fields.is_empty() { "" } else { "?" };
        Sheet::new(title, format!("{path}{sign}{}", fields.join("&")), self.query)
    }

    /// The fields of the address that choose something, as they came.
    fn chosen(&self, names: &[&'static str]) -> Vec<(&'static str, String)> {
        names.iter().filter_map(|name| Some((*name, field(self.query, name)?))).collect()
    }

    /// What the page gets at one of its own addresses.
    fn ask(&self, path: &str, query: &str) -> Result<Vec<u8>, Refused> {
        let answer = block_on(self.desk.answer(Asked { post: false, path, query, body: &[] }));
        if answer.status < 400 {
            return Ok(answer.body);
        }
        let said: Value = serde_json::from_slice(&answer.body).unwrap_or_default();
        let problem = said["problem"].as_str().unwrap_or("this cannot be read").to_owned();
        Err(match answer.status {
            404 => Refused::not_found(problem),
            500.. => Refused::broken(&problem),
            _ => Refused::invalid(problem),
        })
    }

    fn json(&self, path: &str, query: &str) -> Result<Value, Refused> {
        serde_json::from_slice(&self.ask(path, query)?).map_err(|error| Refused::broken(&error.to_string()))
    }

    fn board(&self) -> Result<String, Refused> {
        let chosen = self.chosen(&["state", "for", "by", "scope"]);
        let wanted = |name| chosen.iter().find(|(one, _)| *one == name).map(|(_, value)| value.clone());
        let stage = wanted("state").filter(|stage| !stage.is_empty()).map(|stage| {
            serde_json::from_value(json!(stage)).map_err(|_| {
                Refused::invalid("`state` is one of ready, blocked, claimed, waiting, done and dropped")
            })
        });
        let agent = wanted("for").filter(|name| !name.is_empty()).map(|name| {
            Key::parse(&name).map_err(|error| Refused::invalid(format!("`for` names an agent: {error}")))
        });
        let scope = wanted("scope").filter(|scope| !scope.is_empty());
        let scope: BoardAsk = serde_json::from_value(json!({"scope": scope}))
            .map_err(|error| Refused::invalid(format!("`scope` names a place such as prices: {error}")))?;
        let ask = BoardAsk {
            scope: scope.scope,
            stage: stage.transpose()?,
            agent: agent.transpose()?,
            asked_by: wanted("by").filter(|name| !name.is_empty()),
            ..BoardAsk::default()
        };
        let narrow =
            ask.scope.is_some() || ask.stage.is_some() || ask.agent.is_some() || ask.asked_by.is_some();
        let mut sheet = self.sheet("The board", "/", &chosen)?;
        let home = self.json("/api/home", "")?;
        if sheet.is_first() {
            let counts = block_on(self.caller.workspace.team.board(&self.caller.who, &ask))?.counts;
            let count =
                |stage: &Stage| format!("{} {}", counts.get(stage).copied().unwrap_or(0), stage_name(*stage));
            let counts = STAGES.iter().map(count).collect::<Vec<_>>().join(", ");
            sheet.say(&format!("All tasks: {counts}."));
            if narrow {
                sheet.say("The address chooses some of the tasks. What waits for a person is always here.");
            }
            if self.caller.who.role >= Role::Work {
                sheet.say(
                    "To take a task, run `factkeep pull` or `factkeep claim`, or call the tool `claim`.",
                );
            }
        }
        unread(&mut sheet, &home);
        let questions = BoardAsk { stage: Some(Stage::Waiting), ..BoardAsk::default() };
        self.tasks(&mut sheet, "questions", "Tasks that wait for a person", &questions)?;
        let doubted: Vec<Doubt> = typed(app::doubts(self.caller)?["doubted"].take())?;
        // What is in doubt stands in its own list, and once is enough.
        let in_doubt = |one: &Value| {
            doubted.iter().any(|doubt| {
                one["key"] == doubt.result.key.as_str() && one["version"] == doubt.result.version.0
            })
        };
        let mut waiting: Vec<&Value> = list(&home["artifacts"])
            .iter()
            .filter(|one| {
                one["aside"].is_null()
                    && one["standing"] == "waiting"
                    && list(&one["moved"]).is_empty()
                    && one["needs_no_yes"] != true
            })
            .filter(|one| !in_doubt(one))
            .collect();
        waiting.sort_by_key(|one| word(&one["key"]));
        let waiting: Vec<Entry> = waiting.into_iter().map(artifact_line).collect();
        let line = |doubt: &Doubt| {
            let result = exact(&doubt.result);
            Entry::new(&result, format!("{result} | in doubt | {}", used_refused(&doubt.because)))
        };
        let doubted: Vec<Entry> = doubted.iter().map(line).collect();
        sheet.list("doubted", "Results that a person should look at again", &doubted);
        sheet.list("artifacts", "Artifacts that wait for a person", &waiting);
        let (facts, total) = (list(&home["waiting"]), home["waiting_total"].as_u64().unwrap_or(0));
        let facts = if total > facts.len() as u64 {
            vec![Entry::new(0, format!("/artifacts?facts=1 | {total} facts"))]
        } else {
            let line = |fact: &Value| {
                let key = word(&fact["key"]);
                let (value, at) = (short(word(&fact["value"])), word(&fact["recorded_at"]));
                Entry::new(key, format!("/w/{key} | New | {value} | version {} | {at}", fact["version"]))
            };
            facts.iter().map(line).collect()
        };
        sheet.list("facts", "Facts that wait for a person", &facts);
        self.tasks(
            &mut sheet,
            "tasks",
            if narrow { "The chosen tasks" } else { "Tasks, the newest first" },
            &ask,
        )?;
        sheet.finish()
    }

    /// Tasks from the board, as many as fit. The board is asked for more until the part is full.
    fn tasks(&self, sheet: &mut Sheet, name: &str, heading: &str, ask: &BoardAsk) -> Result<(), Refused> {
        let Some(after) = sheet.begins(name).map(str::to_owned) else { return Ok(()) };
        let after = Some(after).filter(|after| !after.is_empty()).map(|after| Key::parse(&after));
        let after = after.transpose().map_err(|error| Refused::invalid(error.to_string()))?;
        // The last one that was given stands first, so that the list goes on after it.
        let mut entries: Vec<Entry> = after.iter().map(|key| Entry::new(key, "")).collect();
        let mut ask = BoardAsk { after, limit: Some(200), ..ask.clone() };
        loop {
            let board = block_on(self.caller.workspace.team.board(&self.caller.who, &ask))?;
            entries.extend(board.lines.iter().map(|line| Entry::new(&line.line.key, task_line(line))));
            ask.after = board.next;
            // No part holds as many characters as this.
            if ask.after.is_none() || entries.iter().map(|entry| entry.text.len()).sum::<usize>() > 100_000 {
                break;
            }
        }
        sheet.list(name, heading, &entries);
        Ok(())
    }

    fn artifacts(&self) -> Result<String, Refused> {
        let chosen = self.chosen(&["facts"]);
        let mut sheet = self.sheet("The artifacts", "/artifacts", &chosen)?;
        let home = self.json("/api/home", "")?;
        let mut artifacts: Vec<&Value> = list(&home["artifacts"]).iter().collect();
        artifacts.sort_by_key(|one| word(&one["key"]));
        let artifacts: Vec<Entry> = artifacts.into_iter().map(artifact_line).collect();
        let line = |fact: &Value| {
            let (key, value) = (word(&fact["key"]), short(word(&fact["value"])));
            let reasons = list(&fact["reasons"]).iter().map(word).collect::<Vec<_>>().join("; ");
            Entry::new(key, format!("/w/{key} | {value} | version {} | {reasons}", fact["version"]))
        };
        let facts: Vec<Entry> = list(&home["facts"]).iter().map(line).collect();
        let total = home["facts_total"].as_u64().unwrap_or(0);
        if sheet.is_first() {
            sheet.say(&format!("Artifacts: {}. Facts that need attention: {total}.", artifacts.len()));
            if total > facts.len() as u64 {
                sheet.say(&format!(
                    "The first {} of these facts are here. `factkeep check` lists all.",
                    facts.len()
                ));
            }
        }
        unread(&mut sheet, &home);
        let name = "Facts that need attention";
        if !chosen.is_empty() {
            sheet.list("facts", name, &facts);
        }
        sheet.list("artifacts", "Artifacts, by their keys", &artifacts);
        if chosen.is_empty() {
            sheet.list("facts", name, &facts);
        }
        sheet.finish()
    }

    fn artifact(&self, key: &str) -> Result<String, Refused> {
        let mut asked = format!("key={}", encoded(key));
        if let Some(version) = field(self.query, "v") {
            asked += &format!("&version={}", encoded(&version));
        }
        let view = self.json("/api/artifact", &asked)?;
        let (version, latest) = (&view["version"], &view["latest"]);
        let exact = format!("key={}&version={version}", encoded(key));
        // The parts of a text must all be of one version, whatever is written meanwhile.
        let mut sheet = self.sheet(
            if view["kind"] == "fact" { "A fact" } else { "An artifact" },
            &format!("/w/{key}"),
            &[("v", version.to_string())],
        )?;
        if version != latest {
            sheet
                .say(&format!("This is version {version}. There is a newer one, version {latest}: /w/{key}"));
        }
        if sheet.is_first() {
            if view["kind"] == "fact" {
                sheet.say(&format!("To use it, run `factkeep get {key}`."));
            } else if let Some(name) = key.strip_prefix("agents/") {
                sheet
                    .say(&format!("To get the approved version as files, run `factkeep agent pull {name}`."));
            } else {
                sheet.say(&format!("To get it as files, run `factkeep artifact get {key}@{version}`."));
            }
        }
        if let Some(hidden) =
            view["comments_hidden"].as_u64().filter(|hidden| *hidden > 0 && sheet.is_first())
        {
            sheet.say(&format!("{} of agents are left out.", many_of(hidden, "older comment")));
        }
        sheet.list("about", "About it", &self.about(key, &view)?);
        let sources = view["sources"].as_object();
        let sources: Vec<Entry> =
            sources.into_iter().flatten().map(|(key, one)| source_line(key, one)).collect();
        sheet.list("sources", "What it rests on", &sources);
        let (heading, content) = self.content(&view, &exact)?;
        sheet.list("content", heading, &content);
        let comments: Vec<Entry> = list(&view["comments"]).iter().map(comment_line).collect();
        sheet.list("comments", "Comments", &comments);
        let versions = list(&view["versions"]).iter().map(|one| version_line(key, one));
        sheet.list("versions", "Its versions, the newest first", &versions.collect::<Vec<_>>());
        sheet.finish()
    }

    /// The facts about one version, in the order in which a reader needs them.
    fn about(&self, key: &str, view: &Value) -> Result<Vec<Entry>, Refused> {
        let mut lines = vec![format!("key: {key}")];
        lines.extend(told("title", &view["title"]));
        lines.extend(told("version", &view["version"]));
        lines.extend(told("newest version", &view["latest"]));
        lines.push(format!("kind: {}", word(&view["kind"])));
        lines.push(format!("state: {}", state_of(view)));
        let own = list(&view["versions"]).iter().find(|one| one["version"] == view["version"]);
        lines.push(format!("made by: {}", own.map_or("someone".into(), |one| wrote(&one["wrote"]))));
        lines.push(format!("recorded: {}", word(&view["recorded_at"])));
        let made = json!(app::made(self.caller, &app::key(key)?)?);
        if let Some(made) = list(&made["made"]).iter().find(|one| one["version"] == view["version"]) {
            let task = page_of(word(&made["task"]));
            let (title, by) = (short(word(&made["title"])), name(word(&made["by"])));
            lines.push(format!(
                "made in the task: {task} | {title} | by {by}, copy {}",
                quoted(word(&made["instance"]))
            ));
        }
        let doubted: Vec<Doubt> = typed(made["doubted"].clone())?;
        if let Some(doubt) = doubted.iter().find(|doubt| view["version"] == doubt.result.version.0) {
            lines.push(format!("in doubt: {}", used_refused(&doubt.because)));
        }
        let decision = &view["decision"];
        if !decision.is_null() {
            let (act, by) = (act(word(&decision["act"])), name(word(&decision["by"])));
            let (version, words) = (&decision["version"], quoted(word(&decision["words"])));
            lines.push(format!(
                "newest decision: {act} version {version} by {by}, {} | {words}",
                word(&decision["recorded_at"])
            ));
        }
        lines.extend(told("a yes to it means", &view["lets_through"]));
        lines.extend(ruled(&view["ruling"]));
        if view["ignored"].as_u64().is_some_and(|ignored| ignored > 0) {
            lines.extend(told("decisions that do not count, because no person made them", &view["ignored"]));
        }
        lines.extend(told("known by", &view["terms"]["kind"]));
        lines.extend(told("stored status", &view["terms"]["status"]));
        lines.extend(told("true during", &view["terms"]["valid"]));
        lines.extend(told("public since", &view["terms"]["public_at"]));
        lines.extend(told("look at it again", &view["terms"]["due"]));
        lines.extend(told("rests on facts that moved", &view["moved"]));
        lines.extend(told("rests on facts that are wrong or disputed", &view["weak"]));
        lines.extend(told("cannot be read", &view["unreadable"]));
        if view["gone"] == true {
            lines.push("it was removed".into());
        }
        if view["kind"] != "fact" {
            lines.extend(told("what it is", &view["text"]));
        }
        let said = |one: &Value| {
            let quote =
                one["quote"].as_str().map(|quote| format!(" | {}", quoted(quote))).unwrap_or_default();
            format!("evidence: {}{quote}", quoted(word(&one["source"])))
        };
        lines.extend(list(&view["evidence"]).iter().map(said));
        Ok(lines.into_iter().enumerate().map(|(at, line)| Entry::new(at, line)).collect())
    }

    /// What it holds. `exact` names its key and version.
    fn content(&self, view: &Value, exact: &str) -> Result<(&'static str, Vec<Entry>), Refused> {
        let one = |text: String| vec![Entry::new(0, text)];
        let words = |bytes: Vec<u8>| String::from_utf8_lossy(&bytes).into_owned();
        let address = format!("/api/content?{exact}");
        let kind = word(&view["kind"]);
        if matches!(kind, "fact" | "unreadable") {
            let whole = self.ask("/api/content", &format!("{exact}&all=1"))?;
            return Ok(("The fact as it is stored", one(words(whole))));
        }
        if let Some(size) = view["too_large"].as_u64() {
            return Ok(("What it holds", one(format!("{address} | {size} bytes, too large to show here"))));
        }
        if kind == "file" {
            let file = &view["file"];
            let (media, size) = (word(&file["media"]), file["size"].as_u64().unwrap_or(u64::MAX));
            if (media.starts_with("text/") || media == "application/json")
                && size <= SHOWN
                && let Ok(text) = String::from_utf8(self.ask("/api/content", exact)?)
            {
                return Ok(("The text of the file", one(text)));
            }
            let (name, media) = (quoted(word(&file["name"])), quoted(media));
            return Ok(("The file", one(format!("{address} | {name} | {media} | {size} bytes"))));
        }
        let whole = self.ask("/api/content", exact)?;
        let parsed =
            || serde_json::from_slice::<Value>(&whole).map_err(|error| Refused::broken(&error.to_string()));
        Ok(match kind {
            "table" => {
                let table = parsed()?;
                let rows = std::iter::once(&table["columns"]).chain(list(&table["rows"]));
                let rows = rows.enumerate().map(|(at, row)| Entry::new(at, line_of(row))).collect();
                ("The table, the names of its columns first", rows)
            }
            "data" => ("The data", one(serde_json::to_string_pretty(&parsed()?).unwrap_or_default())),
            "folder" => {
                let folder = parsed()?;
                let files = folder.as_object().into_iter().flatten().enumerate();
                let line = |(at, (path, file)): (usize, (&String, &Value))| {
                    let path_ = encoded(path);
                    Entry::new(
                        at,
                        format!("{address}&path={path_} | {} | {} bytes", quoted(path), file["size"]),
                    )
                };
                ("The files", files.map(line).collect())
            }
            "page" => ("The source of the page", one(words(whole))),
            _ => ("The text", one(words(whole))),
        })
    }

    fn task(&self, name_: &str) -> Result<String, Refused> {
        #[derive(Deserialize)]
        struct Chain {
            story: Story,
            lines: Vec<Line>,
            more: usize,
        }
        let key = format!("{}/{name_}", Task::SCOPE);
        let Chain { story, lines, more } = typed(app::chain(self.caller, typed(json!({"task": key}))?)?)?;
        let Story { line: BoardLine { stage, line }, task, steps, above, below, cut } = story;
        let mut sheet = self.sheet("A task", &format!("/t/{name_}"), &[])?;
        if sheet.is_first() && self.caller.who.role >= Role::Work && stage == Stage::Ready {
            sheet.say(&format!("To work on it, run `factkeep pull {key}`, or call the tool `claim`."));
        }
        if sheet.is_first() && task.scope.is_some() && task.applies.is_empty() {
            let was_claimed = steps.iter().any(|step| matches!(step.state, State::Claimed(_)));
            sheet.say(if was_claimed {
                "The task has a scope. No page said how work is done there."
            } else {
                "The task has a scope. The claim fixes the pages that say how work is done there."
            });
        }
        if sheet.is_first() && more > 0 {
            let more = many(more, "task");
            sheet.say(&format!("Of the tasks that those after this one also wait for, {more} are left out."));
        }
        if sheet.is_first() && cut {
            sheet.say("The chain is very long. A part of it is left out.");
        }

        let mut about = vec![
            format!("title: {}", quoted(&task.title)),
            format!("state: {}", stage_name(stage)),
            format!("version: {}", line.version.0),
            format!("for: {}", task.agent.as_ref().map_or("any agent", Key::as_str)),
            format!("asked by: {}, {}", name(&task.asked_by), task.asked_at),
        ];
        if let State::Claimed(claim) = &line.state {
            let agent = claim.agent.as_ref().map(|agent| format!(", {}", exact(agent))).unwrap_or_default();
            let (by, copy) = (name(&claim.by), quoted(&claim.instance));
            about.push(format!("in work: {by}, copy {copy}{agent}, until {}", claim.until));
        }
        if let Some(reason) = &task.reason {
            about.push(format!("reason: {}", quoted(reason)));
        }
        if task.tries > 0 {
            about.push(format!("claimed since a person last looked: {}", many(task.tries as usize, "time")));
        }
        about.extend(task.scope.iter().map(|scope| format!("scope: {scope}")));
        about.extend(task.locks.iter().map(|lock| format!("locks: {lock}")));
        about.extend(line.blocked_by.iter().map(|one| format!("waits for: {}", page_of(one.as_str()))));
        let about: Vec<_> = about.into_iter().enumerate().map(|(at, line)| Entry::new(at, line)).collect();
        sheet.list("about", "About it", &about);
        let why = match &line.state {
            State::Waiting(why) => Some(("It waits for a person. Why", why)),
            State::Dropped(why) => Some(("It was dropped. Why", why)),
            _ => None,
        };
        if let Some((heading, why)) = why {
            sheet.list("why", heading, &[Entry::new(0, why)]);
        }
        sheet.list("goal", "What to do", &[Entry::new(0, &task.goal)]);
        if !task.note.is_empty() {
            sheet.list("note", "Last words", &[Entry::new(0, &task.note)]);
        }
        let input = |(at, input): (usize, &Input)| match (input.version, input.newest) {
            (None, _) => Entry::new(at, format!("/w/{} | the newest when it is claimed", input.key)),
            (Some(version), newest) => {
                let newest = if newest { " | the newest at the claim" } else { "" };
                Entry::new(at, format!("/w/{}?v={}{newest}", input.key, version.0))
            }
        };
        let page = |(at, page): (usize, &Applied)| {
            // How it stood then. Its own page says how it stands today.
            let how = if page.approved { "approved" } else { "not approved" };
            Entry::new(at, format!("/w/{}?v={} | {how} at the claim", page.key, page.version.0))
        };
        let pages: Vec<_> = task.applies.iter().enumerate().map(page).collect();
        sheet.list("pages", "Pages that applied, from the workspace down", &pages);
        sheet.list("inputs", "Works from", &task.inputs.iter().enumerate().map(input).collect::<Vec<_>>());
        let outputs: Vec<_> =
            task.outputs.iter().enumerate().map(|(at, one)| Entry::new(at, exact(one))).collect();
        sheet.list("outputs", "Gave", &outputs);
        let near = |lines: &[Line]| -> Vec<Entry> {
            let line = |line: &Line| BoardLine { stage: stage_of(line), line: line.clone() };
            lines.iter().map(|one| Entry::new(&one.key, task_line(&line(one)))).collect()
        };
        sheet.list("before", "Tasks before it", &near(&above));
        sheet.list("after", "Tasks after it", &near(&below));
        let known =
            |one: &&Line| one.key != line.key && above.iter().chain(&below).all(|near| near.key != one.key);
        let beside: Vec<Line> = lines.iter().filter(known).cloned().collect();
        sheet.list("beside", "Tasks that those after it also wait for", &near(&beside));
        let steps = steps.iter().rev().map(|step| {
            let note =
                if step.note.is_empty() { String::new() } else { format!(" | {}", quoted(&step.note)) };
            let why = match &step.state {
                State::Waiting(why) | State::Dropped(why) => format!(" | {}", quoted(why)),
                _ => String::new(),
            };
            let text = format!("{} | {} | {}{why}{note}", step.at, step_name(&step.state), author(&step.by));
            Entry::new(step.version.0, text)
        });
        sheet.list("steps", "What happened, the newest first", &steps.collect::<Vec<_>>());
        sheet.finish()
    }

    fn agents(&self) -> Result<String, Refused> {
        let mut sheet = self.sheet("The agents", "/agents", &[])?;
        let found = app::agents(self.server, self.caller, self.desk)?;
        let mut agents: Vec<&Value> = list(&found["agents"]).iter().collect();
        agents.sort_by_key(|one| word(&one["key"]));
        let lines: Vec<Entry> = agents.iter().map(|agent| agent_line(agent)).collect();
        let mut works = Vec::new();
        for agent in &agents {
            let (key, own) = (word(&agent["key"]), list(&agent["works"]));
            for work in own {
                let (task, copy) = (word(&work["task"]), quoted(word(&work["instance"])));
                let version = &work["agent"]["version"];
                let version = if version.is_null() { String::new() } else { format!(", version {version}") };
                let (title, until) = (short(word(&work["title"])), word(&work["until"]));
                let text =
                    format!("{} | {title} | {key}, copy {copy}{version} | until {until}", page_of(task));
                works.push(Entry::new(task, text));
            }
            let total = agent["works_total"].as_u64().unwrap_or(0);
            if total > own.len() as u64 {
                let text = format!(
                    "/?state=claimed | {total} tasks of {key}, of which the first {} are here",
                    own.len()
                );
                works.push(Entry::new(format!("more {key}"), text));
            }
        }
        if sheet.is_first() {
            sheet.say(&format!("Agents, and people who hold a task: {}.", lines.len()));
        }
        sheet.list("agents", "Each by its key", &lines);
        sheet.list("works", "What they work on now", &works);
        sheet.finish()
    }

    fn tips(&self) -> Result<String, Refused> {
        let chosen = self.chosen(&["scope"]);
        let query = chosen.iter().map(|(name, value)| format!("{name}={}", encoded(value)));
        let found = app::tips(self.server, self.caller, &query.collect::<Vec<_>>().join("&"))?;
        let mut sheet = self.sheet("What agents learned", "/tips", &chosen)?;
        let tips = list(&found["tips"]);
        if sheet.is_first() {
            sheet.say(&format!("Tips: {}.", tips.len()));
            sheet.say(
                "Those that fit your task come with it when you claim it. To write one, use the folder `tips` \
                 of your task.",
            );
        }
        let tips: Vec<Entry> = tips.iter().map(tip_lines).collect();
        sheet.list("tips", "Each by its key, with who gets it", &tips);
        sheet.finish()
    }

    fn plugins(&self) -> Result<String, Refused> {
        let found = app::plugins(self.caller)?;
        let mut sheet = self.sheet("Plugins", "/plugins", &[])?;
        let plugins = list(&found["plugins"]);
        if sheet.is_first() {
            sheet.say(&format!("Bundles of tools: {}.", plugins.len()));
            sheet.say(
                "To ask a tool, use `factkeep query` or the tool `query`. Only the version that a person approved \
                 answers.",
            );
        }
        let plugins: Vec<Entry> = plugins.iter().map(plugin_lines).collect();
        sheet.list("plugins", "Each bundle by its key", &plugins);
        sheet.finish()
    }

    fn activity(&self) -> Result<String, Refused> {
        let since = field(self.query, "since").map(|text| text.parse().map(CommitId));
        let since = since.transpose().map_err(|_| Refused::invalid("`since` is the number of a commit"))?;
        let found = app::activity(self.caller, since)?;
        // The next part begins to count where this one did.
        let mut sheet = self.sheet("The activity", "/activity", &[("since", found["since"].to_string())])?;
        // A thing that changed again now stands at the start, and everything older is still to be read.
        let upto = sheet.begins("changes").and_then(|entry| entry.split('.').next()?.parse::<u64>().ok());
        let changed = list(&found["changed"]);
        let entries =
            changed.iter().filter(|one| upto.is_none_or(|upto| one["commit"].as_u64() <= Some(upto)));
        let entries: Vec<Entry> = entries.map(change_line).collect();
        if sheet.is_first() {
            let total = found["total"].as_u64().unwrap_or(0);
            sheet.say("The last change of each thing, the newest first.");
            if total > changed.len() as u64 {
                sheet.say(&format!("The newest {} of {total} are here.", changed.len()));
            }
        }
        sheet.list("changes", "What changed", &entries);
        sheet.finish()
    }
}

const STAGES: [Stage; 6] =
    [Stage::Ready, Stage::Blocked, Stage::Claimed, Stage::Waiting, Stage::Done, Stage::Dropped];

/// The words of the page.
fn stage_name(stage: Stage) -> &'static str {
    match stage {
        Stage::Ready => "Ready",
        Stage::Blocked => "Blocked",
        Stage::Claimed => "In work",
        Stage::Waiting => "Waits for a person",
        Stage::Done => "Done",
        Stage::Dropped => "Dropped",
    }
}

fn step_name(state: &State) -> &'static str {
    match state {
        State::Open => "Open",
        State::Claimed(_) => "Claimed",
        State::Waiting(_) => "Asked a person",
        State::Done => "Done",
        State::Dropped(_) => "Dropped",
    }
}

/// A line in a chain has the state but not how far it is.
fn stage_of(line: &Line) -> Stage {
    match &line.state {
        State::Open if line.blocked_by.is_empty() => Stage::Ready,
        State::Open => Stage::Blocked,
        State::Claimed(_) => Stage::Claimed,
        State::Waiting(_) => Stage::Waiting,
        State::Done => Stage::Done,
        State::Dropped(_) => Stage::Dropped,
    }
}

fn task_line(BoardLine { stage, line }: &BoardLine) -> String {
    let mut text =
        format!("{} | {} | {}", page_of(line.key.as_str()), stage_name(*stage), short(&line.title));
    if let Some(agent) = &line.agent {
        text += &format!(" | for {agent}");
    }
    if let Some(scope) = &line.scope {
        text += &format!(" | in {scope}");
    }
    text += &format!(" | asked by {}", name(&line.asked_by));
    match &line.state {
        State::Claimed(claim) => text += &format!(" | {} works on it until {}", name(&claim.by), claim.until),
        State::Waiting(why) => text += &format!(" | {}", short(why)),
        _ => {}
    }
    if !line.blocked_by.is_empty() {
        text += &format!(" | waits for {}", many(line.blocked_by.len(), "task"));
    }
    text + &format!(" | {}", line.changed_at)
}

fn artifact_line(one: &Value) -> Entry {
    let key = word(&one["key"]);
    let (title, kind) = (short(one["title"].as_str().unwrap_or(key)), word(&one["kind"]));
    let mut text = format!("/w/{key} | {} | {title} | {kind}, version {}", listed_state(one), one["version"]);
    if let Some(aside) = one["aside"].as_str() {
        text += &format!(" | marked {aside}");
    }
    if let Some(open) = one["open"].as_u64().filter(|open| *open > 0) {
        text += &format!(" | {}", many_of(open, "open comment"));
    }
    if !list(&one["moved"]).is_empty() {
        text += " | a source moved or is gone";
    }
    if !list(&one["weak"]).is_empty() {
        text += " | rests on a wrong or disputed fact";
    }
    Entry::new(key, text + &format!(" | {}", word(&one["recorded_at"])))
}

/// How an artifact stands, in the words of the list on the page.
fn listed_state(one: &Value) -> &'static str {
    let moved = !list(&one["moved"]).is_empty();
    match word(&one["standing"]) {
        _ if one["unchecked"] == true => "Cannot be checked",
        "approved" if moved => "Approved, no longer holds",
        _ if moved => "No longer holds",
        "approved" => "Approved",
        "accepted" => "Accepted under a mandate",
        "refused" => "Refused",
        _ if one["before"].is_null() => "New",
        _ => "New version",
    }
}

/// How a version stands, in the words of its own page.
fn state_of(view: &Value) -> &'static str {
    match word(&view["standing"]) {
        _ if view["unchecked"] == true => "Cannot be checked",
        "approved" if !list(&view["moved"]).is_empty() => "Approved, but it no longer holds",
        "approved" => "Approved",
        "accepted" => "Accepted under a mandate, and approved by nobody",
        "refused" => "Refused",
        _ => "Waiting for a person's decision",
    }
}

/// What a mandate said about a version, with each check. A source can bring the words, so they stand in quotes.
fn ruled(ruling: &Value) -> Vec<String> {
    if ruling.is_null() {
        return Vec::new();
    }
    let mandate = format!("/w/{}?v={}", word(&ruling["mandate"]["key"]), ruling["mandate"]["version"]);
    let given = name(word(&ruling["given_by"]));
    let mut lines = vec![match ruling["stopped"]["why"].as_str() {
        Some(why) => format!("it waits although {mandate}, given by {given}, covers it: {}", quoted(why)),
        None => format!("accepted under {mandate}, given by {given}"),
    }];
    lines.extend(list(&ruling["around"]).iter().map(|one| {
        format!("/w/{}?v={} stands around it and said yes too", word(&one["key"]), one["version"])
    }));
    lines.extend(list(&ruling["also"]).iter().map(|one| {
        let (mandate, why) = (&one["mandate"], word(&one["stopped"]["why"]));
        format!(
            "/w/{}?v={} left it to a person too: {}",
            word(&mandate["key"]),
            mandate["version"],
            quoted(why)
        )
    }));
    lines.extend(list(&ruling["checks"]).iter().map(|one| {
        let with = one["with"]["key"].as_str();
        let with = with.map(|key| format!(" | /w/{key}?v={}", one["with"]["version"])).unwrap_or_default();
        format!(
            "check {}: {} | {}{with}",
            word(&one["check"]),
            word(&one["says"]).replace('_', " "),
            quoted(word(&one["why"]))
        )
    }));
    lines
}

fn act(act: &str) -> &'static str {
    match act {
        "approve" => "Approved",
        "let_on" => "Let the work go on, not signed yet, with",
        "refuse" => "Refused",
        _ => "Commented on",
    }
}

fn source_line(key: &str, one: &Value) -> Entry {
    let version = &one["version"];
    let mut text = format!("/w/{key}?v={version}");
    if one["missing"] == true {
        // Without its own page, there is nothing to lead to.
        text = format!("{key}, version {version} | it is not here");
    } else {
        text += &format!(" | {}", short(word(&one["value"])));
    }
    if one["gone"] == true {
        text += " | it was removed";
    } else if one["moved"] == true && one["latest"] != one["version"] {
        text += &format!(
            " | it moved: the newest is version {}, {}",
            one["latest"],
            short(word(&one["latest_value"]))
        );
    } else if one["moved"] == true {
        text += " | what it rests on moved";
    }
    if let Some(status) = one["status"].as_str() {
        text += &format!(" | {status}");
    }
    Entry::new(key, text)
}

fn comment_line(one: &Value) -> Entry {
    let open = if one["open"] == true { "open" } else { "settled" };
    let by = one["by"].as_str().map_or_else(|| wrote(&one["wrote"]), name);
    let place = if one["at"].is_null() { String::new() } else { format!(" | at {}", line_of(&one["at"])) };
    let words = quoted(word(&one["words"]));
    let text = format!(
        "{by} | {open} | about version {}{place} | {words} | {}",
        one["version"],
        word(&one["recorded_at"])
    );
    Entry::new(word(&one["key"]), text)
}

fn version_line(key: &str, one: &Value) -> Entry {
    let version = &one["version"];
    let act = one["act"].as_str().map(|did| {
        let by = one["act_by"].as_str().map(|by| format!(" by {}", name(by))).unwrap_or_default();
        format!(" | {}{by}", act(did))
    });
    let (at, by) = (word(&one["recorded_at"]), wrote(&one["wrote"]));
    Entry::new(version, format!("/w/{key}?v={version} | {at} | made by {by}{}", act.unwrap_or_default()))
}

fn agent_line(agent: &Value) -> Entry {
    let key = word(&agent["key"]);
    let (version, approved) = (&agent["version"], &agent["approved"]);
    let works = match agent["works_total"].as_u64().unwrap_or(0) {
        0 => "works on nothing now".to_owned(),
        total => format!("works on {}", many_of(total, "task")),
    };
    let whose = match agent["owner"].as_str() {
        Some(owner) => format!(" | owner {owner}"),
        None if agent["by_hand"] == true => " | its key was made by hand".into(),
        None => String::new(),
    };
    if version.is_null() {
        return Entry::new(key, format!("{key} | it has no description of itself{whose} | {works}"));
    }
    let mut state = if !approved.is_null() {
        format!("version {approved} is approved")
    } else if agent["taken_back"] == true {
        "a person took back every approved version, so it gets no task until one is approved".into()
    } else {
        "no version is approved".into()
    };
    if approved != version {
        let how = if agent["standing"] == "refused" { "was refused" } else { "waits for a person" };
        state += &format!(", version {version} {how}");
    }
    Entry::new(
        key,
        format!("/w/{key} | {} | {state}{whose} | {works}", short(agent["title"].as_str().unwrap_or(key))),
    )
}

/// Why a result is in doubt.
fn used_refused(because: &Dependency) -> String {
    format!("the task that made it used {}, and a person refused that", exact(because))
}

/// All that the page says about one tip. Its words are in quotes, so none of them can begin a line.
fn tip_lines(line: &Value) -> Entry {
    let key = word(&line["key"]);
    let by = |one: &Value| one["by"].as_str().map_or("someone".into(), name);
    let words = |tip: &Value| -> String {
        let parts = [
            ("when", "when"),
            ("do", "do"),
            ("why", "why"),
            ("not_when", "not when"),
            ("ends_if", "it ends if"),
        ];
        let said = parts.iter().filter_map(|(part, name)| Some((name, tip[*part].as_str()?)));
        said.map(|(name, said)| format!("\n  {name}: {}", quoted(said))).collect()
    };
    let title = |tip: &Value| short(word(&tip["title"]));
    let reach = match word(&line["reach"]) {
        "proven" => "Every agent gets it".to_owned(),
        "shadow" => "Only its writer gets it, until a person approves it".to_owned(),
        _ => format!("Nobody gets it: {}", word(&line["why"])),
    };
    let helped = match line["judged"].as_u64().unwrap_or(0) {
        0 => "nobody judged a result yet".to_owned(),
        judged => format!("it helped in {} of {judged} judged tasks", line["helped"]),
    };
    let tip = &line["tip"];
    let mut text = format!(
        "/w/{key}?v={} | {} | {reach} | {helped} | written by {}{}",
        line["version"],
        title(tip),
        by(line),
        words(tip)
    );
    for one in list(&line["used_by"]) {
        let owner = one["owner"].as_str().map(|owner| format!(", whose owner is {}", name(owner)));
        let tasks = many_of(one["tasks"].as_u64().unwrap_or(0), "task");
        text += &format!("\n  used by: {} in {tasks}{}", name(word(&one["name"])), owner.unwrap_or_default());
    }
    let newer = &line["newer"];
    if !newer.is_null() {
        text += &format!(
            "\n/w/{key}?v={} | {} | a newer version, which waits for a person | written by {}{}",
            newer["version"],
            title(&newer["tip"]),
            by(newer),
            words(&newer["tip"])
        );
    }
    Entry::new(key, text)
}

fn plugin_lines(line: &Value) -> Entry {
    let key = word(&line["key"]);
    let versions = list(&line["versions"]);
    let approved = versions.iter().any(|version| version["state"] == "approved");
    let answers = if approved { "" } else { " | nothing answers until a person approves a version" };
    let mut text = format!(
        "{key} | {} answered, {} failed, {} open{answers}",
        line["answered"], line["failed"], line["open"]
    );
    if let Some(problem) = line["problem"].as_str() {
        text += &format!("\n  it cannot be read: {}", quoted(problem));
    }
    for version in versions {
        text += &version_lines(key, version);
    }
    if approved {
        text += &match &line["seen"] {
            Value::Null => format!(
                "\n  no runner took a question of this version yet: a person runs `factkeep runner allow {key}` on \
                 the computer of a runner"
            ),
            seen => format!("\n  the last runner: {} at {}", name(word(&seen["by"])), word(&seen["at"])),
        };
    }
    for (trigger, one) in line["triggers"].as_object().into_iter().flatten() {
        text += &format!("\n  the trigger {trigger} asked {} of {} times today", one["asked"], one["most"]);
        if let Some(why) = one["stopped"]["why"].as_str() {
            text += &format!(", and stopped: {}", quoted(why));
        }
        text.extend(list(&one["last"]).iter().map(asked_line));
    }
    let last = list(&line["last"]);
    if !last.is_empty() {
        text += "\n  the last questions of agents and people:";
        text.extend(last.iter().map(asked_line));
    }
    Entry::new(key, text)
}

/// One version of a bundle: its state, its tools and triggers, and how its files differ.
fn version_lines(key: &str, version: &Value) -> String {
    let by = |field: &str| version[field].as_str().map_or("someone".into(), name);
    let state = match word(&version["state"]) {
        "approved" => format!("approved by {}", by("decided_by")),
        "refused" => format!("refused by {}", by("decided_by")),
        _ => "waits for a person".to_owned(),
    };
    let mut text = format!("\n/w/{key}?v={} | {state} | written by {}", version["version"], by("by"));
    if let Some(problem) = version["problem"].as_str() {
        text += &format!("\n  it cannot be used: {}", quoted(problem));
    }
    for (tool, one) in version["bundle"]["tools"].as_object().into_iter().flatten() {
        let how = one["agent"].as_str().map(|agent| format!(" | answered by {}", name(agent)));
        text += &format!("\n  tool {tool}: {}{}", quoted(word(&one["about"])), how.unwrap_or_default());
    }
    for (trigger, one) in version["bundle"]["triggers"].as_object().into_iter().flatten() {
        let on = match word(&one["on"]) {
            "time" => format!("at {} UTC", word(&one["at"])),
            on => format!("{on} {}", word(&one["scope"])),
        };
        text += &format!("\n  trigger {trigger}: {on} | asks {}", word(&one["ask"]));
    }
    let files = list(&version["files"]).iter().filter(|file| file["change"] != "same");
    let files: Vec<String> = files
        .map(|file| {
            let change = file["change"].as_str().map(|change| format!(" ({change})"));
            quoted(word(&file["path"])) + &change.unwrap_or_default()
        })
        .collect();
    text + "\n  files: " + &files.join(", ")
}

fn asked_line(one: &Value) -> String {
    let stage = serde_json::from_value(one["stage"].clone()).map_or("", stage_name);
    let refused = if one["refused"] == true { ", and a person refused the answer" } else { "" };
    let why = one["why"].as_str().map(|why| format!(": {}", quoted(why))).unwrap_or_default();
    format!(
        "\n  - {} | {} | {stage}{refused}{why} | {} | asked by {} at {}",
        page_of(word(&one["task"])),
        word(&one["tool"]),
        short(word(&one["title"])),
        name(word(&one["asked_by"])),
        word(&one["asked_at"])
    )
}

fn change_line(one: &Value) -> Entry {
    let key = word(&one["key"]);
    let by: Author = serde_json::from_value(one["by"].clone()).unwrap_or_default();
    let title = one["title"].as_str().map(|title| format!(" | {}", short(title))).unwrap_or_default();
    let what = match word(&one["is"]) {
        "task" => {
            let did = match word(&one["state"]) {
                "open" => "opened",
                "claimed" => "claimed",
                "waiting" => "asks a person about",
                "done" => "finished",
                _ => "dropped",
            };
            format!("{did} {}", page_of(key))
        }
        "review" if !one["of"].is_null() => {
            let did = match word(&one["act"]) {
                "approve" => "approved",
                "let_on" => "let the work go on with",
                "refuse" => "refused",
                _ if one["version"] != json!(1) => "settled a comment on",
                _ => "commented on",
            };
            format!("{did} /w/{}?v={}", word(&one["of"]["key"]), one["of"]["version"])
        }
        // A review has no page of its own.
        "review" => format!("wrote {key}"),
        _ => format!("wrote version {} of /w/{key}", one["version"]),
    };
    let words = one["words"].as_str().map(|words| format!(" | {}", short(words))).unwrap_or_default();
    let text = format!("{} | {} | {what}{title}{words}", word(&one["at"]), author(&by));
    Entry::new(format!("{}.{key}", one["commit"]), text)
}

/// Facts that the store holds and cannot read, each with the fix.
fn unread(sheet: &mut Sheet, home: &Value) {
    let line = |one: &Value| {
        Entry::new(word(&one["key"]), format!("{}: {}", word(&one["key"]), quoted(word(&one["problem"]))))
    };
    let entries: Vec<Entry> = list(&home["cannot_read"]).iter().map(line).collect();
    let total = home["cannot_read_total"].as_u64().unwrap_or(0);
    sheet.list(
        "unread",
        &format!("{} cannot be read, so something may be missing below", many_facts(total)),
        &entries,
    );
}

/// The names in a record. Anyone can choose their own, except on the key.
fn author(by: &Author) -> String {
    let names = by.names().into_iter().filter_map(|(what, name)| Some(json!([what, name?])));
    wrote(&names.collect())
}

fn wrote(names: &Value) -> String {
    let one = |one: &Value| match word(&one[0]) {
        "agent" | "person" => name(word(&one[1])),
        "session" => format!("copy {}", quoted(word(&one[1]))),
        what => format!("{what} {}", quoted(word(&one[1]))),
    };
    let mut names: Vec<&Value> = list(names).iter().collect();
    // Who it was comes before the copy and the model.
    names.sort_by_key(|one| !matches!(word(&one[0]), "agent" | "person"));
    let names: Vec<String> = names.into_iter().map(one).collect();
    if names.is_empty() { "someone".into() } else { names.join(", ") }
}

/// A name from a key is one plain word. Any other name is somebody's words.
fn name(name: &str) -> String {
    if Key::parse(name).is_ok() { name.to_owned() } else { quoted(name) }
}

fn exact(one: &Dependency) -> String {
    format!("/w/{}?v={}", one.key, one.version.0)
}

fn page_of(task: &str) -> String {
    match task.strip_prefix(Task::SCOPE) {
        Some(rest) => format!("/t{rest}"),
        None => task.to_owned(),
    }
}

/// The start of some stored words, in quotes.
fn short(text: &str) -> String {
    match text.char_indices().nth(SHORT) {
        Some((end, _)) => quoted(&format!("{}…", &text[..end])),
        None => quoted(text),
    }
}

/// A line about a version, unless there is nothing to say.
fn told(name: &str, value: &Value) -> Option<String> {
    let nothing = value.is_null() || *value == json!([]) || *value == json!("");
    (!nothing).then(|| format!("{name}: {}", line_of(value)))
}

/// Data on one line. Each text in it is in quotes, so nothing in it can begin a line.
fn line_of(value: &Value) -> String {
    match value {
        Value::Array(items) => format!("[{}]", items.iter().map(line_of).collect::<Vec<_>>().join(", ")),
        Value::Object(fields) => {
            let field = |(name, value): (&String, &Value)| format!("{}: {}", quoted(name), line_of(value));
            format!("{{{}}}", fields.iter().map(field).collect::<Vec<_>>().join(", "))
        }
        Value::String(text) => quoted(text),
        other => other.to_string(),
    }
}

fn word(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

fn many(count: usize, what: &str) -> String {
    format!("{count} {what}{}", if count == 1 { "" } else { "s" })
}

fn many_of(count: u64, what: &str) -> String {
    format!("{count} {what}{}", if count == 1 { "" } else { "s" })
}

fn many_facts(count: u64) -> String {
    many_of(count, "fact")
}

fn typed<T: DeserializeOwned>(value: Value) -> Result<T, Refused> {
    serde_json::from_value(value).map_err(|error| Refused::invalid(error.to_string()))
}
