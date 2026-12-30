//! `factkeep space`: how a space is built, as files in a folder. What a folder says is handed in, and a person decides.

use std::io::Read;
use std::path::{Component, Path, PathBuf};

use clap::Subcommand;
use factkeep_app::{
    Address, AnyStore, Difference, KindDiffers, SpaceCheck, SpaceNow, SpaceText, both_sides, space_file,
    visible,
};
use factkeep_contract::{Clock, Dependency, HandInEnd, Key};
use factkeep_team::shapes::{
    BackHandIn, DecideHandIn, HandInShown, HandInSpace, WillBe, WillSay, WithdrawHandIn,
};
use factkeep_team::{SpaceTried, TryAs, TrySpace, try_space};
use pollster::block_on;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::Said;
use crate::locate::locate;
use crate::problem::Problem;
use crate::settings::write_private;
use crate::team::Desktop;

/// How the folder was got. The dot keeps it out of what is handed in.
const STATE: &str = ".factkeep/space.json";
const FORM: u64 = 1;
/// The most bytes of one file.
const LARGEST: u64 = 1024 * 1024;
/// The most files of one folder.
const MOST: usize = 5_000;

#[derive(Debug, Subcommand)]
pub enum SpaceCommand {
    /// Write the kinds, views and mandates of a space into a folder, or bring that folder up to date
    #[command(after_help = "\
Example: factkeep space get nursery
What you changed there stays. If the space changed the same lines, both stand in the file between marks.")]
    Get {
        /// The folder. The first time it must be new or empty
        #[arg(default_value = ".")]
        folder: PathBuf,
    },
    /// Say what a folder would change in the space, and what is wrong with it. It changes nothing
    #[command(after_help = "Example: factkeep space check nursery")]
    Check {
        /// The folder that `space get` wrote
        #[arg(default_value = ".")]
        folder: PathBuf,
    },
    /// Try a folder on a copy in memory, and say what its rules would do. The space stays as it is
    #[command(after_help = "\
Example: factkeep space try nursery --set varieties/krim:stock=40
In the copy a person said yes, and then these values change. No task is made, and nobody hears of it.")]
    Try {
        /// The folder that `space get` wrote
        #[arg(default_value = ".")]
        folder: PathBuf,
        /// A value that changes in the copy, as PAGE:PROPERTY=VALUE. A page that is not there is new
        #[arg(long, value_name = "CHANGE", value_parser = change)]
        set: Vec<TryAs>,
        /// So many days go by in the copy, for rules that wait
        #[arg(long, default_value_t = 0)]
        days: u32,
    },
    #[command(flatten)]
    Hand(HandCommand),
}

/// Reads a change such as `varieties/krim:stock=40`.
fn change(text: &str) -> Result<TryAs, String> {
    let parts = text.split_once(':').and_then(|(page, rest)| Some((page, rest.split_once('=')?)));
    let Some((page, (word, value))) = parts.filter(|(_, (word, _))| !word.trim().is_empty()) else {
        return Err("write it as PAGE:PROPERTY=VALUE, such as `varieties/krim:stock=40`".into());
    };
    let page = Key::parse(page).map_err(|error| error.to_string())?;
    Ok(TryAs { page, word: word.trim().into(), value: value.into() })
}

/// What needs to know who does it.
#[derive(Debug, Subcommand)]
pub enum HandCommand {
    /// Hand in what a folder would change, as one change that waits for a person
    #[command(after_help = "\
Example: factkeep space hand-in 'Orders, with a rule' nursery
Nothing of it counts before a person says yes. Then all of it does.")]
    HandIn {
        /// What it is for, in one line
        title: String,
        /// The folder that `space get` wrote
        #[arg(default_value = ".")]
        folder: PathBuf,
    },
    /// What was handed in and waits for a person
    List,
    /// One of them: all that a yes would change
    #[command(after_help = "Example: factkeep space show sys/hand-ins/5f0c2a917be34d18")]
    Show {
        /// Its key, as `space list` says it
        #[arg(value_parser = Key::parse)]
        hand_in: Key,
    },
    /// As a person: say yes to all of it
    #[command(
        after_help = "Example: factkeep space yes sys/hand-ins/5f0c2a917be34d18 --shown 1f3a5b7c9d0e2f4a"
    )]
    Yes {
        /// Its key
        #[arg(value_parser = Key::parse)]
        hand_in: Key,
        /// The word that `space show` gave, which says what you read
        #[arg(long)]
        shown: Option<String>,
    },
    /// As a person: say no, and what should be different
    No {
        /// Its key
        #[arg(value_parser = Key::parse)]
        hand_in: Key,
        /// What should be different, in a sentence
        why: String,
    },
    /// Take back what you handed in
    Withdraw {
        /// Its key
        #[arg(value_parser = Key::parse)]
        hand_in: Key,
    },
    /// As a person: take back an approved change as a whole. Without --yes it only says what would go and which pages use it
    #[command(after_help = "Example: factkeep space back sys/hand-ins/5f0c2a917be34d18")]
    Back {
        /// Its key
        #[arg(value_parser = Key::parse)]
        hand_in: Key,
        /// Take it back now. Without it nothing is written
        #[arg(long)]
        yes: bool,
    },
}

/// What a folder remembers of the space that it came from.
#[derive(Deserialize, Serialize)]
struct Got {
    form: u64,
    space: String,
    files: SpaceText,
}

fn wrong(message: impl Into<String>) -> Problem {
    Problem::new("folder", message)
}

fn disk(path: &Path, error: &std::io::Error) -> Problem {
    Problem::new("disk", format!("{}: {error}", visible(&path.display().to_string())))
}

impl Got {
    fn read(root: &Path, space: &str) -> Result<Option<Self>, Problem> {
        let path = root.join(STATE);
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(disk(&path, &error)),
        };
        let help = "get the space into a new folder, and copy your changes there";
        let got: Self =
            serde_json::from_str(&text).map_err(|_| wrong(format!("`{STATE}` cannot be read: {help}")))?;
        if got.form != FORM {
            return Err(wrong(format!("another version of Factkeep wrote `{STATE}`: update it, or {help}")));
        }
        if got.space != space {
            return Err(wrong(format!(
                "this folder came from {}, and not from {}: name that one with --store, or use another folder",
                visible(&got.space),
                visible(space)
            )));
        }
        Ok(Some(got))
    }
}

/// Reads every file of the folder. What begins with a dot is none of it.
fn read_all(root: &Path) -> Result<SpaceText, Problem> {
    let mut files = SpaceText::new();
    let mut open = vec![(root.to_owned(), String::new())];
    while let Some((folder, above)) = open.pop() {
        let entries = std::fs::read_dir(&folder).map_err(|error| disk(&folder, &error))?;
        for entry in entries {
            let entry = entry.map_err(|error| disk(&folder, &error))?;
            let at = entry.path();
            let name = entry.file_name();
            if name.to_string_lossy().starts_with('.') {
                continue;
            }
            let Some(name) = name.to_str() else {
                let at = visible(&at.display().to_string());
                return Err(wrong(format!("{at} has a name that is no text: give it another one")));
            };
            let path = format!("{above}{name}");
            let kind = entry.file_type().map_err(|error| disk(&at, &error))?;
            if kind.is_dir() {
                open.push((at, format!("{path}/")));
                continue;
            }
            let shown = visible(&path);
            if !kind.is_file() {
                return Err(wrong(format!("`{shown}` is a link and no file: put the file itself there")));
            }
            let mut bytes = Vec::new();
            let file = std::fs::File::open(&at).map_err(|error| disk(&at, &error))?;
            file.take(LARGEST + 1).read_to_end(&mut bytes).map_err(|error| disk(&at, &error))?;
            if bytes.len() as u64 > LARGEST {
                return Err(wrong(format!("`{shown}` is larger than a file of a space can be: take it out")));
            }
            let text = String::from_utf8(bytes).map_err(|_| {
                wrong(format!("`{shown}` is no text: put it on a page in the app, and take it out here"))
            })?;
            files.insert(path, text);
            if files.len() > MOST {
                return Err(wrong(format!("the folder has more than {MOST} files: this is no space")));
            }
        }
    }
    Ok(files)
}

/// Where a file stands. Its path came from a store or from the state, so it is looked at once more.
fn place(root: &Path, path: &str) -> Result<PathBuf, Problem> {
    let inside = Path::new(path);
    let is_plain = inside.components().all(|part| matches!(part, Component::Normal(_)));
    if !is_plain || path.split('/').any(|part| part.starts_with('.')) {
        return Err(wrong(format!("`{}` cannot be a file of a space", visible(path))));
    }
    Ok(root.join(inside))
}

/// A vault reads each note below it, so files of a space inside it would become pages.
fn not_in_the_vault(root: &Path, address: &Address) -> Result<(), Problem> {
    let Address::Vault(vault) = address else { return Ok(()) };
    let real = |path: &Path| {
        let known = path.ancestors().find_map(|above| Some((above, above.canonicalize().ok()?)));
        known.map_or_else(
            || path.to_owned(),
            |(above, real)| path.strip_prefix(above).map_or_else(|_| real.clone(), |rest| real.join(rest)),
        )
    };
    if real(root).starts_with(real(vault)) {
        return Err(wrong("this folder is in the vault, where each file is a page: use a folder beside it"));
    }
    Ok(())
}

pub fn space(
    command: &SpaceCommand,
    store: &AnyStore,
    address: &Address,
    here: &Path,
    clock: &Clock,
) -> Result<Said, Problem> {
    let name = address.to_string();
    // Everybody in a space reads every kind. A server that closes some leaves them out itself.
    let folder = crate::team::files_of(address);
    let read = || {
        let folder = folder.clone();
        block_on(SpaceNow::read_with_files(
            store,
            move |sha256| match &folder {
                Some(folder) => factkeep_team::files::Files::seen(folder).small(sha256),
                None => Err("the files of this space are not here".into()),
            },
            |_| false,
        ))
        .map_err(Problem::from)
    };
    match command {
        SpaceCommand::Get { folder } => {
            let root = here.join(folder);
            not_in_the_vault(&root, address)?;
            get(&root, &name, &read()?)
        }
        SpaceCommand::Check { folder } => {
            let root = here.join(folder);
            let (got, files) = both(&root, &name)?;
            Ok(checked(&read()?.check(&got, &files)))
        }
        SpaceCommand::Try { folder, set, days } => {
            let (got, files) = both(&here.join(folder), &name)?;
            let check = read()?.check(&got, &files);
            if !check.wrong.is_empty() {
                return Ok(checked(&check));
            }
            let ask = TrySpace { got, here: files, set: set.clone(), days: *days };
            let done = block_on(try_space(store, AnyStore::in_memory, clock(), &ask));
            Ok(tried(&check, &done.map_err(|error| crate::team::office::refused(&error))?))
        }
        SpaceCommand::Hand(_) => Err(wrong("this needs to know who you are: run it as `factkeep space`")),
    }
}

/// The files as they were got, and as they are now.
fn both(root: &Path, name: &str) -> Result<(SpaceText, SpaceText), Problem> {
    let Some(got) = Got::read(root, name)? else {
        return Err(wrong("nobody got a space into this folder: run `factkeep space get FOLDER` first"));
    };
    Ok((got.files, read_all(root)?))
}

/// Hands in a folder, and reads and decides what was handed in.
pub fn hand(command: HandCommand, desktop: &Desktop) -> Result<Said, Problem> {
    let office = desktop.office_here()?;
    Ok(match command {
        HandCommand::HandIn { title, folder } => {
            let address = locate(desktop.typed.as_deref(), &desktop.here)?.address;
            let (got, here) = both(&desktop.here.join(folder), &address.to_string())?;
            let done = office.hand_in(&HandInSpace { title, got, here })?;
            let text = done.hand_in.as_ref().map_or_else(
                || "Nothing is different, so nothing was handed in\n".to_owned(),
                |Dependency { key, .. }| {
                    format!("{key}  handed in\nNothing counts yet. A person reads it with\n  factkeep space show {key}\n")
                },
            );
            Said::new(text, json!(done))
        }
        HandCommand::List => {
            let all = office.hand_ins()?;
            let mut text: String = all.hand_ins.iter().map(line).collect();
            text.extend(all.unreadable.iter().map(|bad| format!("{}  {}\n", bad.key, visible(&bad.problem))));
            if text.is_empty() {
                text = "Nothing waits\n".into();
            }
            Said { found_problems: !all.unreadable.is_empty(), ..Said::new(text, json!(all)) }
        }
        HandCommand::Show { hand_in } => {
            let one = office.one_hand_in(&hand_in)?;
            let mut json = json!(one);
            json["shown"] = json!(one.shown());
            Said::new(whole(&one), json)
        }
        HandCommand::Yes { hand_in, shown: None } => {
            let help = format!(
                "say what you read: run `factkeep space show {hand_in}`, which gives the word for `--shown`"
            );
            return Err(Problem::new("invalid", help));
        }
        HandCommand::Yes { hand_in, shown } => {
            let saw = office.one_hand_in(&hand_in)?.what.version;
            let ask = DecideHandIn { hand_in, saw, yes: true, shown, text: String::new() };
            Said::new("All of it counts now\n".into(), json!(office.decide_hand_in(&ask)?))
        }
        HandCommand::No { hand_in, why } => {
            let saw = office.one_hand_in(&hand_in)?.what.version;
            let ask = DecideHandIn { hand_in, saw, yes: false, shown: None, text: why };
            Said::new("Nothing changed in the space\n".into(), json!(office.decide_hand_in(&ask)?))
        }
        HandCommand::Withdraw { hand_in } => {
            let done = office.withdraw_hand_in(&WithdrawHandIn { hand_in })?;
            Said::new(format!("{}  taken back\n", done.key), json!(done))
        }
        HandCommand::Back { hand_in, yes } => {
            let done = office.take_back_hand_in(&BackHandIn { hand_in, yes })?;
            let mut text = if done.done {
                format!("{}  taken back as a whole\n", done.hand_in)
            } else {
                format!("{}  would be taken back as a whole\n", done.hand_in)
            };
            for one in &done.gone {
                text += &format!("It would go: {}\n", visible(one));
            }
            for one in &done.pages {
                text += &format!(
                    "{} ({}) has {} = {}\n",
                    one.page,
                    visible(&one.title),
                    visible(&one.property),
                    visible(&one.value)
                );
            }
            if !done.done {
                text +=
                    "Its pages keep their values. To take it back, run the same command again with --yes\n";
            }
            Said::new(text, json!(done))
        }
    })
}

fn line(one: &HandInShown) -> String {
    let title = one.title.as_deref().or(one.closed.as_deref()).unwrap_or("a change of the space");
    let by = one.by.as_ref().map(|by| format!("  by {by}")).unwrap_or_default();
    format!("{}  {}{by}\n", one.what.key, visible(title))
}

/// All that a person needs to decide, in the words of a page.
fn whole(one: &HandInShown) -> String {
    let mut text = line(one);
    for one in &one.differs {
        let how = match one.how {
            WillBe::New => "+",
            WillBe::Changed => "~",
            WillBe::Gone => "-",
        };
        text += &format!("{how} {}{}\n", if one.look { "! " } else { "" }, visible(&one.says));
        text.extend(one.more.iter().map(|more| format!("    {}\n", visible(more))));
    }
    for WillSay { what, before, now } in &one.texts {
        let part = |name: &str, all: &str| {
            let lines: String = all.lines().map(|line| format!("    {}\n", visible(line))).collect();
            format!("  {name}\n{lines}")
        };
        text += &format!("{}\n", visible(what));
        text += &before.as_deref().map(|before| part("now", before)).unwrap_or_default();
        text += &part("after a yes", now);
    }
    // The title already says it if this reader may not read that.
    if let Some(closed) = one.closed.as_ref().filter(|_| one.title.is_some()) {
        text += &format!("{}\n", visible(closed));
    }
    if let Some(ended) = &one.ended {
        let how = match ended.how {
            HandInEnd::Yes => "said yes",
            HandInEnd::No => "said no",
            HandInEnd::Withdrawn => "took it back",
            HandInEnd::Back => "took it back after the yes",
        };
        return text + &format!("{} {how}. {}\n", ended.by, visible(&ended.text));
    }
    if let Some(stuck) = &one.stuck {
        return text + &format!("Nobody can say yes to it now: {}\n", visible(stuck));
    }
    if one.closed.is_none() {
        text += &format!(
            "To say yes to exactly this\n  factkeep space yes {} --shown {}\n",
            one.what.key,
            one.shown()
        );
    }
    text
}

fn get(root: &Path, name: &str, now: &SpaceNow) -> Result<Said, Problem> {
    std::fs::create_dir_all(root).map_err(|error| disk(root, &error))?;
    let got = Got::read(root, name)?;
    if got.is_none() {
        let mut entries = std::fs::read_dir(root).map_err(|error| disk(root, &error))?;
        let is_other = |name: &std::ffi::OsStr| !name.to_string_lossy().starts_with('.');
        if entries.any(|entry| entry.is_ok_and(|entry| is_other(&entry.file_name()))) {
            let why = "this folder has other files, and nothing was written: name a new or an empty folder";
            return Err(wrong(why));
        }
    }
    let base = got.map(|got| got.files).unwrap_or_default();
    let mine = read_all(root)?;
    let mut joined = now.joined(&base, &mine);
    for (path, theirs) in &joined.both {
        if let Some(text) = joined.files.get_mut(path).filter(|_| !theirs.is_empty()) {
            *text = both_sides(text, theirs);
        }
    }
    let called = root.canonicalize().ok();
    let called = called.as_deref().and_then(Path::file_name).and_then(std::ffi::OsStr::to_str);
    let (first, text) = space_file(called.unwrap_or("space"));
    joined.files.entry(first).or_insert(text);

    let mut written = Vec::new();
    for (path, text) in joined.files.iter().filter(|(path, text)| mine.get(*path) != Some(*text)) {
        let at = place(root, path)?;
        write_private(&at, text.as_bytes()).map_err(|error| disk(&at, &error))?;
        written.push(path);
    }
    // Nobody changed these here, and they are gone in the space.
    let gone: Vec<&String> = mine.keys().filter(|path| !joined.files.contains_key(*path)).collect();
    for path in &gone {
        let at = place(root, path)?;
        std::fs::remove_file(&at).map_err(|error| disk(&at, &error))?;
    }
    // Last, so that a round that broke off begins again from the same state.
    let state = Got { form: FORM, space: name.into(), files: now.files(&base) };
    let many = state.files.len();
    let state = serde_json::to_vec_pretty(&state).map_err(|error| wrong(error.to_string()))?;
    let at = root.join(STATE);
    write_private(&at, &state).map_err(|error| disk(&at, &error))?;

    let both: Vec<&String> = joined.both.keys().collect();
    let faults = now.problems();
    let mut text = format!("{} of the space, {} written\n", files(many), files(written.len()));
    text += &lines("Gone in the space, and here too", &gone);
    text += &lines(
        "Changed on both sides in the same place. Look at them, then run `factkeep space check`",
        &both,
    );
    for one in &faults {
        let at = one.line.map(|line| format!(", line {line}")).unwrap_or_default();
        text += &format!("{}{at}: {}\n", visible(&one.file), visible(&one.why));
    }
    let json = json!({"written": written, "gone": gone, "both": both});
    let mut json = json;
    json["faults"] = json!(
        faults
            .iter()
            .map(|one| json!({"file": one.file, "line": one.line, "why": one.why}))
            .collect::<Vec<_>>()
    );
    Ok(Said { found_problems: !both.is_empty(), ..Said::new(text, json) })
}

fn files(many: usize) -> String {
    if many == 1 { "1 file".into() } else { format!("{many} files") }
}

fn lines(title: &str, all: &[&String]) -> String {
    let list: String = all.iter().map(|path| format!("  {}\n", visible(path))).collect();
    if list.is_empty() { list } else { format!("{title}:\n{list}") }
}

fn told(one: &Difference) -> Value {
    let how = match one.how {
        KindDiffers::New => "new",
        KindDiffers::Changed => "changed",
        KindDiffers::Gone => "gone",
    };
    json!({"how": how, "key": one.key, "says": one.says, "more": one.more, "look": one.look})
}

/// What a folder would do. It is what a person wants to know before they hand it in.
fn tried(check: &SpaceCheck, done: &SpaceTried) -> Said {
    let mut text = String::new();
    for one in &check.differs {
        text += &format!("{}{}\n", if one.look { "! " } else { "" }, visible(&one.says));
    }
    for one in &done.refused {
        text += &format!("{} would not change: {}\n", one.page, visible(&one.why));
    }
    for one in &done.would {
        let whom = match &one.agent {
            Some(name) => format!(" for {name}"),
            None if one.by_who_says_yes => " for whoever says yes".into(),
            None => String::new(),
        };
        let page = one.page.as_ref().map(|page| format!(", about {page}")).unwrap_or_default();
        text += &format!("It would make a task{whom}{page}: {}\n", visible(&one.title));
    }
    text.extend(done.stops.iter().map(|why| format!("A rule would stop: {}\n", visible(why))));
    text.extend(done.quiet.iter().map(|why| format!("A rule would do nothing: {}\n", visible(why))));
    if done.would.is_empty() {
        text += "No rule would do anything.\n";
    }
    if done.left_out > 0 {
        text += &format!("{} facts could not be read, so no rule saw them.\n", done.left_out);
    }
    text += "This was a copy, and nothing of it is in the space.\n";
    let mut json = json!(done);
    json["wrong"] = json!([]);
    json["differs"] = check.differs.iter().map(told).collect();
    Said { found_problems: !done.refused.is_empty(), ..Said::new(text, json) }
}

fn checked(check: &SpaceCheck) -> Said {
    let mut text = String::new();
    for one in &check.wrong {
        let line = one.line.map(|line| format!(", line {line}")).unwrap_or_default();
        text += &format!("{}{line}: {}\n", visible(&one.file), visible(&one.why));
    }
    for one in &check.differs {
        text += &format!("{}{}\n", if one.look { "! " } else { "" }, visible(&one.says));
        text.extend(one.more.iter().map(|more| format!("    {}\n", visible(more))));
    }
    if check.wrong.is_empty() && check.differs.is_empty() {
        text += "Nothing is different.\n";
    }
    let (left, came): (Vec<&String>, Vec<&String>) =
        (check.joined.left.iter().collect(), check.joined.came.iter().collect());
    text += &lines("Not in this folder, so they stay as they are", &left);
    text += &lines("Changed in the space since. `factkeep space get` brings it here", &came);
    text += "Nothing was changed.\n";
    let wrong = check.wrong.iter().map(|one| json!({"file": one.file, "line": one.line, "why": one.why}));
    let differs = check.differs.iter().map(told);
    let json = json!({
        "wrong": wrong.collect::<Vec<_>>(), "differs": differs.collect::<Vec<_>>(), "left": left, "came": came,
    });
    Said { found_problems: !check.wrong.is_empty(), ..Said::new(text, json) }
}
