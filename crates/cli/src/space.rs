//! `factkeep space`: how a space is built, as files in a folder. Nothing here writes to the store.

use std::io::Read;
use std::path::{Component, Path, PathBuf};

use clap::Subcommand;
use factkeep_app::{
    Address, AnyStore, Difference, KindDiffers, SpaceCheck, SpaceNow, SpaceText, both_sides, space_file,
    visible,
};
use pollster::block_on;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::Said;
use crate::problem::Problem;
use crate::settings::write_private;

/// How the folder was got. The dot keeps it out of what is handed in.
const STATE: &str = ".factkeep/space.json";
const FORM: u64 = 1;
/// The most bytes of one file.
const LARGEST: u64 = 1024 * 1024;
/// The most files of one folder.
const MOST: usize = 5_000;

#[derive(Debug, Subcommand)]
pub enum SpaceCommand {
    /// Write the kinds of a space with their rules into a folder, or bring that folder up to date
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
) -> Result<Said, Problem> {
    let name = address.to_string();
    // Everybody in a space reads every kind. A server that closes some leaves them out itself.
    let read = || block_on(SpaceNow::read(store, |_| false)).map_err(Problem::from);
    match command {
        SpaceCommand::Get { folder } => {
            let root = here.join(folder);
            not_in_the_vault(&root, address)?;
            get(&root, &name, &read()?)
        }
        SpaceCommand::Check { folder } => {
            let root = here.join(folder);
            let Some(got) = Got::read(&root, &name)? else {
                let why = "nobody got a space into this folder: run `factkeep space get FOLDER` first";
                return Err(wrong(why));
            };
            let files = read_all(&root)?;
            Ok(checked(&read()?.check(&got.files, &files)))
        }
    }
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
    let mut text = format!("{} of the space, {} written\n", files(many), files(written.len()));
    text += &lines("Gone in the space, and here too", &gone);
    text += &lines(
        "Changed on both sides in the same place. Look at them, then run `factkeep space check`",
        &both,
    );
    let json = json!({"written": written, "gone": gone, "both": both});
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
