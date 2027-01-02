//! The folder of a server: its workspaces, its keys, and the lock that keeps a second server out.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{ErrorKind, Seek, Write};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use factkeep_app::Error;
use factkeep_contract::{Clock, Key};
use factkeep_store_sqlite::SqliteStore;
use factkeep_team::shapes::Role;

use crate::keys::{KeyLine, Keys, random};
use crate::seed;
use crate::window;
use crate::workspace::Workspace;

const KEYS: &str = "keys.db";
const LOCK: &str = "server.lock";
const WORKSPACES: &str = "workspaces";
pub(crate) const FACTS: &str = "facts.db";
pub(crate) const FILES: &str = "files";

/// Everything one server keeps.
pub struct Folder {
    path: PathBuf,
    clock: Clock,
    keys: Arc<Keys>,
}

/// While this lives, no other server can use the folder. It ends with the program, however that ends.
pub(crate) struct Lock(File);

impl Lock {
    /// Writes down which program holds it and where that listens, so that the desktop app finds a server that runs
    /// already. It is true only as long as the lock is held, and after a server from before 0.4 it may be an older one.
    /// Only the owner of the folder can read it, also if somebody opened the folder to others.
    pub(crate) fn tell(&mut self, address: SocketAddr) -> std::io::Result<()> {
        #[cfg(unix)]
        self.0.set_permissions(std::os::unix::fs::PermissionsExt::from_mode(0o600))?;
        self.0.set_len(0)?;
        self.0.rewind()?;
        writeln!(self.0, "{} {address}", std::process::id())
    }
}

impl Folder {
    /// Makes the folder of a new server. Only you can read it.
    pub fn init(path: &Path, clock: Clock) -> Result<Self, Error> {
        let used = match fs::read_dir(path) {
            Ok(mut entries) => entries.next().is_some(),
            Err(error) if error.kind() == ErrorKind::NotFound => false,
            Err(error) => return Err(unusable(path, &error)),
        };
        if used {
            return Err(Error::Address(format!("{} is not empty: name a new folder", path.display())));
        }
        make_private(path)?;
        make_private(&path.join(WORKSPACES))?;
        let keys = Arc::new(Keys::open(&path.join(KEYS), clock.clone())?);
        Ok(Self { path: path.into(), clock, keys })
    }

    /// The folder of a server that has no space yet: a new one, or one where nobody has used the link.
    pub fn without_space(path: &Path, clock: Clock) -> Result<Self, Error> {
        if !path.join(KEYS).is_file() {
            return Self::init(path, clock);
        }
        let folder = Self::open(path, clock)?;
        if folder.workspaces()?.is_empty() {
            return Ok(folder);
        }
        let place = path.display();
        Err(Error::Invalid(format!(
            "{place} has a space already: start it with `factkeep server run {place}`. If nobody has a key, see \
             `factkeep server key list --dir {place}` and make one with `factkeep server key add`"
        )))
    }

    /// Opens the folder of a server.
    pub fn open(path: &Path, clock: Clock) -> Result<Self, Error> {
        if !path.join(KEYS).is_file() || !path.join(WORKSPACES).is_dir() {
            return Err(Error::Address(format!(
                "{} is not the folder of a server: name one with --dir, or make one with `factkeep server init`",
                path.display()
            )));
        }
        let keys = Arc::new(Keys::open(&path.join(KEYS), clock.clone())?);
        Ok(Self { path: path.into(), clock, keys })
    }

    /// The keys to this server.
    pub fn keys(&self) -> &Arc<Keys> {
        &self.keys
    }

    /// Where this server's folder is. It is never taken from a request.
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) fn clock(&self) -> &Clock {
        &self.clock
    }

    /// The names of the workspaces, in order.
    pub fn workspaces(&self) -> Result<Vec<String>, Error> {
        let path = self.path.join(WORKSPACES);
        let entries = fs::read_dir(&path).map_err(|error| unusable(&path, &error))?;
        let names = entries.flatten().filter_map(|entry| entry.file_name().into_string().ok());
        let mut names: Vec<String> = names.filter(|name| check_name(name).is_ok()).collect();
        names.sort();
        Ok(names)
    }

    /// Makes an empty workspace.
    pub fn add_workspace(&self, name: &str) -> Result<(), Error> {
        check_name(name)?;
        let path = self.workspace(name);
        if path.exists() {
            return Err(Error::Invalid(format!(
                "there is a workspace `{name}` already: choose another name"
            )));
        }
        make_private(&path.join(FILES))?;
        SqliteStore::open(&path.join(FACTS), self.clock.clone())?;
        crate::access::create_settings(&path, self.clock.clone())?;
        sync(&path)?;
        sync(&self.path.join(WORKSPACES))
    }

    /// Makes a workspace that people know by its title, with the key of the one who looks after it. Its address is 64
    /// random bits, so it says nothing about the title or about other spaces.
    pub(crate) fn add_space(
        &self,
        title: &str,
        person: &Key,
        from: Option<&KeyLine>,
    ) -> Result<Option<(KeyLine, String)>, Error> {
        let address = random()?[..16].to_owned();
        self.add_workspace(&address)?;
        let path = self.workspace(&address);
        let filled = Workspace::open(&path, "", &self.clock, &self.keys)
            .and_then(|space| seed::fill(&path, &space, person));
        let made = filled.and_then(|()| self.keys.add_space(&address, title, person, from));
        if !matches!(made, Ok(Some(_))) {
            // It was made a moment ago, nobody has a key to it, and its name is in no answer.
            let _ = fs::remove_dir_all(self.workspace(&address));
        }
        made
    }

    /// What to know before a key for this name is given to somebody, if the name had one before.
    pub fn had_one(&self, workspace: &str, name: &Key) -> Result<Option<String>, Error> {
        if name.as_str().starts_with("agents/") || !self.keys.had_one(workspace, name)? {
            return Ok(None);
        }
        Ok(Some(format!(
            "`{name}` had a key here before. Whoever gets this one also gets the Today, the favourites and the tasks of \
             that name: give it to the same person only, and choose another name for somebody else"
        )))
    }

    /// Makes a key to a workspace. The text beside the line is the key itself, which nobody can see again.
    pub fn add_key(
        &self,
        workspace: &str,
        name: &Key,
        role: Role,
        days: Option<u32>,
    ) -> Result<(KeyLine, String), Error> {
        let known = self.workspaces()?;
        if !known.iter().any(|known| known == workspace) {
            let known = if known.is_empty() { "none yet".into() } else { known.join(", ") };
            return Err(Error::Invalid(format!(
                "there is no workspace `{workspace}` (there are: {known}): make it with \
                 `factkeep server workspace add`"
            )));
        }
        self.keys.add(workspace, name, role, days)
    }

    /// A code that signs a window on this computer in once, as the person who made the first space here. It works for
    /// [`window::LASTS_SECONDS`].
    pub fn window(&self) -> Result<String, Error> {
        if self.keys.first_person()?.is_empty() {
            return Err(Error::Invalid(
                "nobody made a space here in a browser, or their key ended: make the first one with \
                 `factkeep server new`"
                    .into(),
            ));
        }
        window::make(&self.path, (self.clock)())
    }

    /// The own keys for a window that brings this code. The code is good once.
    pub(crate) fn window_opens(&self, code: &str) -> Result<Vec<KeyLine>, Error> {
        if window::spend(&self.path, code, (self.clock)())? {
            self.keys.first_person()
        } else {
            Ok(Vec::new())
        }
    }

    /// Where a workspace is. The name must come from a key or from [`Self::workspaces`], never from a request.
    pub(crate) fn workspace(&self, name: &str) -> PathBuf {
        self.path.join(WORKSPACES).join(name)
    }

    /// Keeps every other server out for as long as the result lives.
    pub(crate) fn lock(&self) -> Result<Lock, Error> {
        let path = self.path.join(LOCK);
        let file = OpenOptions::new().create(true).truncate(false).write(true).open(&path);
        let file = file.map_err(|error| unusable(&path, &error))?;
        match file.try_lock() {
            Ok(()) => Ok(Lock(file)),
            Err(TryLockError::WouldBlock) => Err(Error::Invalid(format!(
                "a server runs on {} already: use that one, or stop it first",
                self.path.display()
            ))),
            Err(TryLockError::Error(error)) => Err(unusable(&path, &error)),
        }
    }

    /// Copies everything to a new folder that a server can run on, also while a server runs on this one.
    pub fn backup(&self, to: &Path) -> Result<(), Error> {
        if to.exists() {
            return Err(Error::Address(format!("{} is there already: name a new folder", to.display())));
        }
        let mut unfinished = to.as_os_str().to_owned();
        unfinished.push(".unfinished");
        let unfinished = PathBuf::from(unfinished);
        if unfinished.exists() {
            return Err(Error::Address(format!(
                "{} is left from a backup that stopped: delete it, then try again",
                unfinished.display()
            )));
        }
        // Keys first: a workspace is there before a key to it is.
        make_private(&unfinished.join(WORKSPACES))?;
        copy_database(&self.path.join(KEYS), &unfinished.join(KEYS))?;
        // The vault of the server, sealed: the master key is never in this folder, so a backup holds no key to it.
        let vault = self.path.join(crate::access::db::VAULT_FILE);
        if vault.is_file() {
            copy_database(&vault, &unfinished.join(crate::access::db::VAULT_FILE))?;
        }
        for name in self.workspaces()? {
            let (from, to) = (self.workspace(&name), unfinished.join(WORKSPACES).join(&name));
            make_private(&to.join(FILES))?;
            // Facts first: a file is there before a fact names it, and none is ever changed or removed.
            copy_database(&from.join(FACTS), &to.join(FACTS))?;
            let settings = from.join(crate::access::db::SETTINGS_FILE);
            if settings.is_file() {
                copy_database(&settings, &to.join(crate::access::db::SETTINGS_FILE))?;
            }
            copy_files(&from.join(FILES), &to.join(FILES))?;
            // The mark that the starter pages were put into the space travels with it, so a restored space is not
            // filled a second time.
            let started = from.join(seed::STARTED);
            if started.is_file() {
                fs::copy(&started, to.join(seed::STARTED)).map_err(|error| unusable(&started, &error))?;
            }
            sync(&to)?;
        }
        sync(&unfinished.join(WORKSPACES))?;
        sync(&unfinished)?;
        fs::rename(&unfinished, to).map_err(|error| unusable(to, &error))?;
        let above = to.parent().filter(|above| !above.as_os_str().is_empty()).unwrap_or(Path::new("."));
        sync(above)
    }
}

/// A name becomes a folder, so it can hold nothing that leads elsewhere.
fn check_name(name: &str) -> Result<(), Error> {
    let fits = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    if (1..=60).contains(&name.len()) && name.chars().all(fits) && !name.starts_with('-') {
        return Ok(());
    }
    Err(Error::Invalid(format!(
        "`{name}` is not the name of a workspace: use 1 to 60 of a-z, 0-9 and `-`, such as acme-research"
    )))
}

/// Whether a folder holds files that are complete.
fn is_shelf(name: &str) -> bool {
    name.len() == 2 && name.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// A copy of one moment, while others go on writing.
fn copy_database(from: &Path, to: &Path) -> Result<(), Error> {
    let failed = |error: rusqlite::Error| {
        Error::Address(format!("{} cannot be copied: {error}: try again", from.display()))
    };
    let target = to.to_str().ok_or_else(|| Error::Address("name a folder without odd characters".into()))?;
    let source = rusqlite::Connection::open_with_flags(from, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE);
    let source = source.map_err(failed)?;
    source.busy_timeout(std::time::Duration::from_secs(30)).map_err(failed)?;
    source.execute("VACUUM INTO ?1", [target]).map_err(failed)?;
    sync(to)
}

fn copy_files(from: &Path, to: &Path) -> Result<(), Error> {
    for shelf in fs::read_dir(from).map_err(|error| unusable(from, &error))?.flatten() {
        // Files on their way have no shelf yet, and nothing names them.
        if !shelf.file_name().to_str().is_some_and(is_shelf) {
            continue;
        }
        let target = to.join(shelf.file_name());
        is_plain(&shelf, std::fs::FileType::is_dir)?;
        make_private(&target)?;
        for file in fs::read_dir(shelf.path()).map_err(|error| unusable(&shelf.path(), &error))?.flatten() {
            is_plain(&file, std::fs::FileType::is_file)?;
            let copy = target.join(file.file_name());
            fs::copy(file.path(), &copy).map_err(|error| unusable(&copy, &error))?;
            sync(&copy)?;
        }
        sync(&target)?;
    }
    sync(to)
}

/// A link could lead to anything on this computer, so a backup stops there.
fn is_plain(found: &fs::DirEntry, wanted: fn(&fs::FileType) -> bool) -> Result<(), Error> {
    let kind = found.file_type().map_err(|error| unusable(&found.path(), &error))?;
    if wanted(&kind) {
        return Ok(());
    }
    Err(Error::Address(format!(
        "{} is a link or something else that the server did not put there: find out who did, remove it, then try again",
        found.path().display()
    )))
}

/// Asks the disk to keep a file, or the names in a folder, through a power cut.
///
/// Windows has no way to ask it for a folder, and for a file it wants one that is open to write.
fn sync(path: &Path) -> Result<(), Error> {
    if cfg!(windows) && path.is_dir() {
        return Ok(());
    }
    let file = OpenOptions::new().read(true).write(cfg!(windows)).open(path);
    file.and_then(|file| file.sync_all()).map_err(|error| unusable(path, &error))
}

/// Makes a folder, and those above it that are missing, for its owner only.
pub(crate) fn make_private(path: &Path) -> Result<(), Error> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(path).map_err(|error| unusable(path, &error))?;
    // A folder that was there before keeps its rights, as the place of a container does.
    #[cfg(unix)]
    fs::set_permissions(path, std::os::unix::fs::PermissionsExt::from_mode(0o700))
        .map_err(|error| unusable(path, &error))?;
    Ok(())
}

pub(crate) fn unusable(path: &Path, error: &std::io::Error) -> Error {
    Error::Address(format!("{} cannot be used: {error}", path.display()))
}
