use std::collections::BTreeMap;

use factkeep_contract::{Key, Part, is_views, path_problem};

use super::{Held, looks_like_a_key};

const MOST_TEXT: usize = 2 * 1024 * 1024;
const MOST_PICTURE: usize = 20 * 1024 * 1024;

/// Letters with a mark, and the plain letters that stand for them in a key.
const PLAIN: &[(&str, &str)] = &[
    ("àáâãäåāăąảạằắẳẵặầấẩẫậǎ", "a"),
    ("æ", "ae"),
    ("çćĉċč", "c"),
    ("ďđð", "d"),
    ("èéêëēĕėęěẻẽẹềếểễệ", "e"),
    ("ĝğġģ", "g"),
    ("ĥħ", "h"),
    ("ìíîïĩīĭįıỉịǐ", "i"),
    ("ĵ", "j"),
    ("ķ", "k"),
    ("ĺļľŀł", "l"),
    ("ñńņň", "n"),
    ("òóôõöøōŏőỏọồốổỗộơờớởỡợǒ", "o"),
    ("œ", "oe"),
    ("ŕŗř", "r"),
    ("śŝşšș", "s"),
    ("ţťŧț", "t"),
    ("þ", "th"),
    ("ùúûüũūŭůűųủụưừứửữựǔ", "u"),
    ("ŵ", "w"),
    ("ýÿŷỳỷỹỵ", "y"),
    ("źżž", "z"),
];

/// Endings of files that hold keys, or that programs fill with them.
const KEY_ENDINGS: &[&str] = &[
    "pem", "key", "p8", "p12", "pfx", "jks", "keystore", "kdb", "kdbx", "ppk", "ovpn", "gpg", "pgp", "asc",
    "env", "tfstate", "tfvars", "keychain", "agekey", "wallet",
];
/// How the names of such files begin.
const KEY_STARTS: &[&str] = &[
    "id-rsa",
    "id-dsa",
    "id-ecdsa",
    "id-ed25519",
    "client-secret",
    "service-account",
    "serviceaccount",
    "mat-khau",
    "matkhau",
];
const KEY_NAMES: &[&str] = &[
    "auth.json",
    "authorized_keys",
    "htpasswd",
    "known_hosts",
    "kubeconfig",
    "netrc",
    "pgpass",
    "wallet.dat",
];
/// Words that make such a name, if the others beside them are only [`BESIDE`].
const SECRET: &[&str] = &[
    "apikey",
    "apikeys",
    "contrasena",
    "contrasenas",
    "credential",
    "credentials",
    "creds",
    "kennwort",
    "key",
    "keys",
    "logins",
    "passcode",
    "passcodes",
    "passphrase",
    "passphrases",
    "passwd",
    "password",
    "passwords",
    "passwort",
    "pwd",
    "secret",
    "secrets",
    "token",
    "tokens",
];
const BESIDE: &[&str] = &[
    "access",
    "account",
    "accounts",
    "admin",
    "all",
    "api",
    "app",
    "aws",
    "backup",
    "bank",
    "client",
    "company",
    "copy",
    "database",
    "db",
    "dev",
    "github",
    "google",
    "list",
    "my",
    "new",
    "old",
    "our",
    "private",
    "prod",
    "production",
    "server",
    "ssh",
    "staging",
    "team",
    "test",
    "the",
    "user",
    "users",
];

/// Files that an agent takes as orders, by the first word of their name.
const ORDERS: &[&str] = &[
    "agent",
    "agents",
    "claude",
    "codex",
    "copilot",
    "copilot-instructions",
    "crush",
    "cursor",
    "gemini",
    "heartbeat",
    "bootstrap",
    "jules",
    "memory",
    "qwen",
    "replit",
    "skill",
    "skills",
    "soul",
    "warp",
    "windsurf",
];
const ORDER_ENDINGS: &[&str] = &[".agent.md", ".chatmode.md", ".instructions.md", ".prompt.md"];
/// Folders whose files agents take as orders, wherever they stand.
const ORDER_FOLDERS: &[&str] = &["agents", "commands", "hooks", "prompts", "rules", "skills"];
/// The only endings of files that are written. None of them runs by itself.
const WRITTEN: &[&str] = &["md", "markdown", "txt", "csv", "tsv", "png", "jpg", "jpeg", "gif", "webp"];
/// Text that a program for packages or for building takes as orders.
const BUILT_FROM: &[&str] = &["requirements", "constraints", "cmakelists"];

/// The letters of a name that a key can have, and whether other letters were lost.
fn plain(name: &str) -> (String, bool) {
    let mut text = String::with_capacity(name.len());
    let mut lost = false;
    // First large, then small: so `ß` becomes `ss`, and letters that some computers take for one become one.
    for c in name.chars().flat_map(char::to_uppercase).flat_map(char::to_lowercase) {
        match c {
            'a'..='z' | '0'..='9' | '.' | '_' => text.push(c),
            // The marks of a letter that is written in two parts.
            '\u{300}'..='\u{36f}' => {}
            _ => match PLAIN.iter().find(|(letters, _)| letters.contains(c)) {
                Some((_, letters)) => text.push_str(letters),
                None => {
                    lost |= c.is_alphanumeric();
                    if !text.ends_with('-') {
                        text.push('-');
                    }
                }
            },
        }
    }
    (text.trim_matches(|c| "-._".contains(c)).to_owned(), lost)
}

/// A path as a computer may read it that ignores case and marks. Two paths for one file are always the same here.
pub fn loose(path: &str) -> String {
    path.split('/').map(|name| plain(name).0).collect::<Vec<_>>().join("/")
}

/// As [`loose`], but a name in letters that a key cannot have keeps them. Else all such names would be one.
pub(crate) fn fold(path: &str) -> String {
    let fold = |name: &str| match plain(name) {
        (short, false) if !short.is_empty() => short,
        _ => name.to_lowercase(),
    };
    path.split('/').map(fold).collect::<Vec<_>>().join("/")
}

fn ending(name: &str) -> &str {
    name.rsplit_once('.').map_or("", |(_, ending)| ending)
}

/// Why a file with this path never leaves the folder, whatever is in it.
pub fn held_name(path: &str) -> Option<Held> {
    if path.split('/').any(|name| name.starts_with('.') && !matches!(name, "." | "..")) {
        return Some(Held::Hidden);
    }
    if let Some(problem) = path_problem([path]) {
        return Some(Held::BadName(problem));
    }
    is_key_file(path).then_some(Held::KeyFile)
}

/// Whether a file with this path is one for keys or logins by its name, whatever else is wrong with that name. Whoever
/// refuses only such files asks this, because [`held_name`] says the first reason of several.
pub fn is_key_file(path: &str) -> bool {
    path.split('/').any(is_for_keys)
}

fn is_for_keys(name: &str) -> bool {
    let is_hidden = name.starts_with('.');
    let name = plain(name).0;
    let stem = name.rsplit_once('.').map_or(&*name, |(stem, _)| stem);
    let same = name.replace('_', "-");
    let words = || stem.split(|c: char| !c.is_ascii_alphanumeric()).filter(|word| !word.is_empty());
    let beside = |word: &str| BESIDE.contains(&word) || word.bytes().all(|byte| byte.is_ascii_digit());
    KEY_NAMES.contains(&&*name)
        || KEY_ENDINGS.contains(&ending(&name))
        // `.env` is only an ending.
        || (is_hidden && KEY_ENDINGS.contains(&&*name))
        || KEY_STARTS.iter().any(|start| same.starts_with(start))
        || name.starts_with("env.")
        || (words().any(|word| SECRET.contains(&word))
            && words().all(|word| SECRET.contains(&word) || beside(word)))
}

/// Why these bytes never leave the folder. The reason names nothing of what they say.
pub fn held_content(path: &str, bytes: &[u8]) -> Option<Held> {
    if is_picture(path, bytes) {
        return (bytes.len() > MOST_PICTURE).then_some(Held::TooLarge);
    }
    let control = |byte: &u8| *byte < b' ' && !b"\t\n\r\x0c\x1b".contains(byte);
    let Some(text) = std::str::from_utf8(bytes).ok().filter(|text| !text.as_bytes().iter().any(control))
    else {
        return Some(Held::NoText);
    };
    if bytes.len() > MOST_TEXT {
        return Some(Held::TooLarge);
    }
    looks_like_a_key(text).then_some(Held::KeyInside)
}

/// Whether the ending and the first bytes both say that it is a picture.
fn is_picture(path: &str, bytes: &[u8]) -> bool {
    let start: &[u8] = match &*ending(path).to_lowercase() {
        "png" => b"\x89PNG\r\n\x1a\n",
        "jpg" | "jpeg" => b"\xff\xd8\xff",
        "gif" => b"GIF8",
        "webp" => return bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP"),
        _ => return false,
    };
    bytes.starts_with(start)
}

/// Whether an agent may take the file at this path as an order. A change to it is only suggested.
pub fn gives_orders(path: &str) -> bool {
    let path = loose(path);
    let mut names: Vec<&str> = path.split('/').collect();
    let name = names.pop().unwrap_or_default();
    names.iter().any(|folder| ORDER_FOLDERS.contains(folder))
        || ORDERS.contains(&name.split('.').next().unwrap_or_default())
        || ORDER_ENDINGS.iter().any(|ending| name.ends_with(ending))
}

/// Whether a file at this path may be written from a page: it stays in the folder, and nothing takes it as an order
/// or runs it.
pub fn goes_back(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or_default().to_lowercase();
    held_name(path).is_none()
        && !gives_orders(path)
        && WRITTEN.contains(&ending(&name))
        && !BUILT_FROM.iter().any(|start| name.starts_with(start))
}

/// The files that a file with orders takes in, as in `See @docs/how.md`. Each is [`loose`], and they are orders too.
pub fn imports(from: &str, text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (at, _) in text.match_indices('@') {
        if text[..at].chars().next_back().is_some_and(char::is_alphanumeric) {
            continue;
        }
        let mut path = String::new();
        let mut rest = text[at + 1..].chars().peekable();
        while let Some(c) = rest.next() {
            match c {
                '\\' if rest.peek() == Some(&' ') => path.extend(rest.next()),
                c if c.is_whitespace() || "`\"'<>|".contains(c) => break,
                c => path.push(c),
            }
        }
        let path = path.trim_end_matches(|c: char| ".,;:!?)]}*_".contains(c));
        found.extend(from_there(from, path).map(|path| loose(&path)));
    }
    found
}

/// A path beside the file `from`, from the top of the folder. `None` if it leads outside.
fn from_there(from: &str, path: &str) -> Option<String> {
    if path.is_empty() || path.starts_with(['/', '~']) {
        return None;
    }
    let mut names: Vec<&str> = from.split('/').collect();
    names.pop();
    for name in path.split('/') {
        match name {
            "" | "." => {}
            ".." => drop(names.pop()?),
            name => names.push(name),
        }
    }
    (!names.is_empty()).then(|| names.join("/"))
}

/// The key for the page of a file. With `again` it is one that no other file gets, for when the first is taken.
pub fn page_key(part: &Part, path: &str, again: bool) -> Key {
    let Some(below) = below(&part.path, path) else { return part.to.clone() };
    let mut names = Vec::new();
    for (at, name) in below.split('/').enumerate() {
        let is_last = at == below.matches('/').count();
        let markdown =
            |ending: &str| ending.eq_ignore_ascii_case("md") || ending.eq_ignore_ascii_case("markdown");
        let stem = name.rsplit_once('.').filter(|(_, ending)| is_last && markdown(ending));
        let (mut short, lost) = plain(stem.map_or(name, |(stem, _)| stem));
        if short.len() > 100 {
            short.truncate(100);
        }
        if lost || short.is_empty() || short.len() == 100 {
            short = format!("{}{}", if short.is_empty() { "page" } else { &short }, mark(name));
        }
        names.push(short);
    }
    let mut short = names.join("/");
    if short.len() > 300 {
        short = format!("long{}", mark(path));
    }
    // It has only letters that a key can have. If the scope is so long that nothing fits, the store says so.
    let key =
        |end: &str| Key::parse(&format!("{}/{short}{end}", part.to)).unwrap_or_else(|_| part.to.clone());
    let first = key("");
    // The place of the views of a collection is taken for every file.
    if again || is_views(&first) { key(&mark(path)) } else { first }
}

/// The path for a page that began in the space. `None` if it is not below the part.
pub fn page_path(part: &Part, key: &Key, markdown: bool) -> Option<String> {
    let below = key.as_str().strip_prefix(part.to.as_str())?.strip_prefix('/')?;
    let above = if part.path == "." { String::new() } else { format!("{}/", part.path) };
    Some(format!("{above}{below}{}", if markdown { ".md" } else { "" }))
}

/// Whether a page at this key can be the page of this file. Anyone who may write a page can write any path into it, so
/// the path counts only if the file would get this key.
pub fn is_page_of(part: &Part, key: &Key, path: &str) -> bool {
    let is_inside = path == part.path || below(&part.path, path).is_some();
    is_inside && [false, true].iter().any(|again| page_key(part, path, *again) == *key)
}

/// Whether a file lies where its page stands: in the same folder of the part. The page can have another name of its own.
pub fn stands_with(part: &Part, key: &Key, path: &str) -> bool {
    let above = |key: &Key| key.as_str().rsplit_once('/').map(|(above, _)| above.to_owned());
    is_page_of(part, key, path) || above(&page_key(part, path, false)) == above(key)
}

/// Where a file goes, with its name, when its page moved to this key. `others` are files whose folders are there already:
/// the name of a folder can have letters that no key has. `None` if no file in the part would stand with the page.
pub fn moved_path<'a>(
    part: &Part,
    key: &Key,
    path: &str,
    others: impl Iterator<Item = &'a str>,
) -> Option<String> {
    let name = path.rsplit('/').next()?;
    let below_part = key.as_str().strip_prefix(part.to.as_str())?.strip_prefix('/')?;
    let folders = below_part.rsplit_once('/').map_or("", |(folders, _)| folders);
    let mut known: BTreeMap<String, &str> = BTreeMap::new();
    for other in others.filter(|other| below(&part.path, other).is_some()) {
        let place = page_key(part, other, false);
        let Some(place) = place.as_str().strip_prefix(part.to.as_str()) else { continue };
        let (mut place, mut folder) = (place, other);
        // The folder of the file, and each one above it.
        while let (Some((above, _)), Some((outer, _))) = (place.rsplit_once('/'), folder.rsplit_once('/')) {
            if above.is_empty() {
                break;
            }
            known.entry(above[1..].to_owned()).or_insert(outer);
            (place, folder) = (above, outer);
        }
    }
    let mut to = if part.path == "." { String::new() } else { part.path.clone() };
    let mut place = String::new();
    for folder in folders.split('/').filter(|folder| !folder.is_empty()) {
        place = if place.is_empty() { folder.to_owned() } else { format!("{place}/{folder}") };
        to = match known.get(&place) {
            Some(there) => (*there).to_owned(),
            None if to.is_empty() => folder.to_owned(),
            None => format!("{to}/{folder}"),
        };
    }
    let to = if to.is_empty() { name.to_owned() } else { format!("{to}/{name}") };
    (below(&part.path, path).is_some() && stands_with(part, key, &to)).then_some(to)
}

/// Of paths that some computers take for the same one, all but the first, each with that first one.
pub fn twins<'a>(paths: impl IntoIterator<Item = &'a str>) -> BTreeMap<String, String> {
    let mut first: BTreeMap<String, &str> = BTreeMap::new();
    let mut found = BTreeMap::new();
    for path in paths {
        let folded = path.chars().flat_map(char::to_uppercase).flat_map(char::to_lowercase).collect();
        let first = *first.entry(folded).or_insert(path);
        if first != path {
            found.insert(path.to_owned(), first.to_owned());
        }
    }
    found
}

/// What of a path stands below another one. `None` if it is that one, or somewhere else.
pub(super) fn below<'a>(above: &str, path: &'a str) -> Option<&'a str> {
    if above == "." { Some(path) } else { path.strip_prefix(above)?.strip_prefix('/') }
}

/// A short mark of a text, to tell two apart (FNV-1a). It protects nothing.
fn mark(text: &str) -> String {
    let add = |hash: u64, byte: u8| (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
    format!("-{:010x}", text.bytes().fold(0xcbf2_9ce4_8422_2325, add) & 0xff_ffff_ffff)
}
