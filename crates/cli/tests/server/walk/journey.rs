//! The folder, the server and the agents of the whole journey. The script in the browser is the person. It says what the
//! person tells an agent, and each part here is what that agent then does.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use factkeep_example::{AGENTS, Agent, false_keys};
use serde_json::{Value, json};

use super::stand_in::{Background, Window};
use crate::client::{Server, contains, everything};
use crate::commands::Someone;
use crate::spaces;

/// What comes in from the company. Its customers are private people.
const PARTS: [(&str, &str); 5] = [
    ("README.md", "readme"),
    ("how we work", "how-we-work"),
    ("notes", "notes"),
    ("trials", "trials"),
    ("varieties", "varieties"),
];
const FOLDER: &str = "larkmoor";
/// The one file that the person changes.
const CHANGED: &str = "varieties/Black Krim.md";
const WAITS: &str = "factkeep start next --wait";

pub struct Journey {
    temp: tempfile::TempDir,
    /// The computer of the person.
    someone: Someone,
    /// The link that `factkeep server new` printed, without the address in front.
    link: String,
    windows: BTreeMap<String, Window>,
    /// What each window waits for.
    waits: BTreeMap<String, Background>,
    /// Keeps the folder in step.
    sync: Option<Background>,
}

fn word<'a>(given: &'a Value, name: &str) -> &'a str {
    given[name].as_str().unwrap_or_else(|| panic!("the walk gave no `{name}`: {given}"))
}

impl Journey {
    pub fn begin() -> (Self, Server) {
        let temp = tempfile::tempdir().unwrap();
        factkeep_example::write(&temp.path().join("company")).unwrap();
        let (server, link) = spaces::begin(&temp.path().join("team"));
        let journey = Self {
            temp,
            someone: Someone::new(),
            link,
            windows: BTreeMap::new(),
            waits: BTreeMap::new(),
            sync: None,
        };
        (journey, server)
    }

    pub fn company(&self) -> PathBuf {
        self.temp.path().join("company")
    }

    /// Does one part, and gives back what the person sees of it.
    pub fn go(&mut self, part: &str, given: &Value) -> Value {
        match part {
            "link" => json!({"link": self.link}),
            "paste" => self.paste(word(given, "window"), word(given, "text")),
            "admin-looks" => self.admin_looks(),
            "folder-yes" => self.folder_yes(),
            "wakes" => self.wakes(word(given, "window"), given),
            "helps" => self.helps(),
            "save" => {
                fs::write(self.company().join(word(given, "path")), word(given, "text")).unwrap();
                json!({})
            }
            "file" => json!({"text": fs::read_to_string(self.company().join(word(given, "path"))).ok()}),
            "end" => self.end(),
            other => panic!("the journey has no part `{other}`"),
        }
    }

    /// A person pastes a text into a new window. The first time on a computer it comes back with a code.
    fn paste(&mut self, name: &str, text: &str) -> Value {
        let mut window = Window::new(&self.company(), name, text);
        if !text.contains("factkeep login ") {
            self.windows.insert(name.into(), window);
            return self.becomes(name);
        }
        let login = window.command("factkeep login ");
        let mut login = window.background(&login, &[], &self.someone);
        let shown = login.until("a code, or a login that is there already", |said| {
            (said.contains("Type this code") && said.ends_with('\n') || said.contains("already"))
                .then(|| said.to_owned())
        });
        self.waits.insert(name.into(), login);
        self.windows.insert(name.into(), window);
        if shown.contains("already") {
            return self.starts(name);
        }
        let after = |words: &str| {
            let rest = shown.split_once(words).unwrap_or_else(|| panic!("no `{words}` in {shown}")).1;
            rest.split_whitespace().next().unwrap().to_owned()
        };
        json!({"page": after("Open "), "code": after("Type this code: ")})
    }

    /// The login ended, so the window goes on by itself.
    fn starts(&mut self, name: &str) -> Value {
        let said = self.waits.remove(name).unwrap().ended();
        self.windows.get_mut(name).unwrap().hear(&said);
        self.becomes(name)
    }

    /// The window becomes the agent. Each but admin then waits for work.
    fn becomes(&mut self, name: &str) -> Value {
        let window = self.windows.get_mut(name).unwrap();
        let start = window.command("factkeep start ");
        let order = window.run(&start, &[], &self.someone);
        assert!(order.starts_with("# Order: be "), "{order}");
        window.turn_to(&order);
        if name != "admin" {
            self.waits.insert(name.into(), window.background(WAITS, &[], &self.someone));
        }
        json!({"order": order})
    }

    /// admin looks at the folder, suggests what comes in, and writes a handbook for each agent that it finds.
    fn admin_looks(&mut self) -> Value {
        self.starts("admin");
        let (company, someone) = (self.company(), &self.someone);
        let admin = self.windows.get_mut("admin").unwrap();
        admin.write(".gitignore", "*\n");
        let here = admin.run("factkeep find --scope agents", &[], someone);
        assert_eq!(here.matches("agents/").count(), 1, "admin is alone: {here}");
        let look = admin.run("factkeep folder look .", &[], someone);
        for (path, _) in PARTS {
            assert!(look.contains(&format!("`{path}`")), "{look}");
        }
        let parts = PARTS.map(|(path, key)| format!("--part '{path}={key}'")).join(" ");
        let suggest = admin.command("factkeep folder suggest ");
        let own = [("NAME", FOLDER), ("--part 'PATH=KEY'", &*parts)];
        let rule = page(&admin.run(&suggest, &own, someone));

        let put = admin.command("factkeep artifact put ");
        let mut pages = BTreeMap::new();
        for agent in AGENTS {
            let orders = fs::read_to_string(company.join(agent.orders)).unwrap();
            admin.write(&format!("agents/{}/AGENTS.md", agent.name), &handbook(agent, &orders));
            admin.write(&format!("agents/{}/agent.toml", agent.name), seat(agent));
            pages.insert(agent.name, page(&admin.run(&put, &[("NAME", agent.name)], someone)));
        }
        json!({"rule": rule, "agents": pages, "text": admin.line("Run `factkeep start agent NAME`")})
    }

    /// The person told admin that they said yes to the folder.
    fn folder_yes(&mut self) -> Value {
        let admin = self.windows.get_mut("admin").unwrap();
        let found = admin.run("factkeep find --scope sys/folders", &[], &self.someone);
        let name = found.split_once("sys/folders/").unwrap().1.split_whitespace().next().unwrap().to_owned();
        let sync = admin.command("factkeep folder sync ");
        let mut sync = admin.background(&sync, &[("NAME", &name)], &self.someone);
        sync.until("the folder is sent", |said| said.contains("in step").then_some(()));
        let said = sync.said();
        self.sync = Some(sync);
        self.waits.insert("admin".into(), admin.background(WAITS, &[], &self.someone));
        json!({"said": said})
    }

    /// Work wakes a window. It does one task as `TASK.md` says, and waits again. What it writes is given here, because
    /// no model is there to find the words.
    fn wakes(&mut self, name: &str, given: &Value) -> Value {
        let order = self.waits.remove(name).unwrap().ended();
        let window = self.windows.get_mut(name).unwrap();
        window.hear(&order);
        let as_ = word(given, "as");
        window.write(".gitignore", "*\n");
        let pull = window.command("factkeep pull --into ");
        window.run(&pull, &[("NAME", as_)], &self.someone);
        let task = window.enter(as_);
        // The goal names where the result belongs.
        let goal = task.split("\nEvery result goes below").next().unwrap();
        let place = goal.split('`').skip(1).step_by(2).find(|word| word.ends_with(".md")).unwrap();
        window.write(&format!("{as_}/outputs/{place}"), word(given, "text"));
        let done = window.command("factkeep push --done --note ");
        let own = [("What is still open", word(given, "note"))];
        let said = window.run(&done, &own, &self.someone);
        window.leave();
        self.waits.insert(name.into(), window.background(WAITS, &[], &self.someone));
        json!({"task": task, "said": said})
    }

    /// Someone asks an agent without a window. admin is woken, starts a helper, and gives it only the words of the order.
    fn helps(&mut self) -> Value {
        let order = self.waits.remove("admin").unwrap().ended();
        let words = order.lines().find(|line| line.starts_with("- Run `factkeep start agent ")).unwrap();
        let mut helper = Window::new(&self.company(), "admin", words);
        let start = helper.command("factkeep start agent ");
        let told = helper.run(&start, &[], &self.someone);
        helper.is_named();
        let next = helper.run("factkeep start next", &[], &self.someone);
        assert!(!next.contains("--wait"), "a helper does not wait: {next}");
        let pull = helper.command("factkeep pull --into ");
        helper.run(&pull, &[("NAME", "answer")], &self.someone);
        let task = helper.enter("answer");
        // It answers from the page that it was given.
        let page = task.split('`').find(|word| word.starts_with("inputs/")).unwrap().to_owned();
        let page = fs::read_to_string(self.company().join("factkeep-work/answer").join(page)).unwrap();
        let stock = page.lines().find_map(|line| line.strip_prefix("stock_g: ")).unwrap();
        helper.write("answer/scratch/answer.md", &format!("We have {stock} grams.\n"));
        let reply = helper.command("factkeep reply ");
        helper.run(&reply, &[], &self.someone);
        // `TASK.md` ended the task, and the order says that nothing more is to be done with it.
        assert!(helper.is_told("leave out steps 3 and 4"), "{told}{next}");

        let admin = self.windows.get_mut("admin").unwrap();
        self.waits.insert("admin".into(), admin.background(WAITS, &[], &self.someone));
        json!({"order": order, "task": task})
    }

    /// What must be true after the day.
    fn end(&mut self) -> Value {
        assert!(self.sync.as_mut().unwrap().goes_on(), "{}", self.sync.as_ref().unwrap().said());
        for (name, waits) in &mut self.waits {
            assert!(waits.goes_on(), "{name} waits no more: {}", waits.said());
        }
        let kept = everything(&self.temp.path().join("team"));
        // Whatever came in can be found in this way.
        assert!(kept.iter().any(|(_, bytes)| contains(bytes, "Splits after heavy rain")));
        for secret in false_keys() {
            assert!(!kept.iter().any(|(_, bytes)| contains(bytes, &secret)), "a key left the folder");
        }
        let private = fs::read_dir(self.company().join("customers")).unwrap().flatten();
        for file in private {
            let text = fs::read(file.path()).unwrap();
            let text = String::from_utf8(text).unwrap();
            let longest = text.lines().max_by_key(|line| line.len()).unwrap();
            assert!(!kept.iter().any(|(_, bytes)| contains(bytes, longest)), "{:?} left", file.path());
        }
        // Of what was there, only the page that the person changed is another one. So no order for an agent is.
        for file in factkeep_example::files().iter().filter(|file| file.path != CHANGED) {
            assert!(
                fs::read(self.company().join(&file.path)).unwrap() == file.content,
                "{} changed",
                file.path
            );
        }
        json!({})
    }
}

/// The page that a command names for the person.
fn page(said: &str) -> String {
    let line = said.lines().find(|line| line.contains("A person reads it, and says yes or no, at "));
    let line = line.unwrap_or_else(|| panic!("it gives no page: {said}"));
    line.rsplit_once(" at ").unwrap().1.to_owned()
}

/// A handbook with the five headings of the order, from what stands in the folder.
fn handbook(agent: &Agent, orders: &str) -> String {
    let quoted: String = orders.lines().map(|line| format!("> {line}\n")).collect();
    format!(
        "# {}\n\n## Role\n\nIt {}.\n\n## How I work\n\nAs `{}` says:\n\n{quoted}\n## What I decide alone\n\n\
         Open question.\n\n## What I ask first\n\nOpen question.\n\n## What I never do\n\nI send nothing.\n",
        agent.name, agent.job, agent.orders
    )
}

fn seat(agent: &Agent) -> &'static str {
    if agent.needs_window {
        "place = \"writes\"\nwindow = true\n"
    } else {
        "place = \"sees\"\nwindow = false\n"
    }
}
