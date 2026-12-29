//! What looks like a key in a text. It finds the usual ones and no more: a password in the middle of a sentence is not
//! noticed.

use std::collections::BTreeSet;

use factkeep_contract::{Recipe, StoreError, Write};

/// How keys of well known services begin, and how many letters follow at least.
const STARTS: &[(&str, usize)] = &[
    ("sk-ant-", 20),
    ("sk-proj-", 20),
    ("sk-svcacct-", 20),
    ("sk-or-", 20),
    ("sk_live_", 16),
    ("sk_test_", 16),
    ("rk_live_", 16),
    ("whsec_", 16),
    ("ghp_", 30),
    ("gho_", 30),
    ("ghu_", 30),
    ("ghs_", 30),
    ("ghr_", 30),
    ("github_pat_", 30),
    ("glpat-", 16),
    ("xoxb-", 16),
    ("xoxp-", 16),
    ("xoxa-", 16),
    ("xoxr-", 16),
    ("xoxs-", 16),
    ("xapp-", 16),
    ("AIza", 30),
    ("ya29.", 20),
    ("hf_", 30),
    ("npm_", 30),
    ("pypi-", 30),
    ("dop_v1_", 30),
    ("shpat_", 30),
    ("lin_api_", 30),
    ("ntn_", 30),
    ("AGE-SECRET-KEY-", 30),
    ("fk_", 30),
];

/// Words before a value that make it a password, as they are written in a key. The longest name of one is 40 letters.
const PASSWORDS: &[&str] = &[
    "password",
    "passwd",
    "passwort",
    "kennwort",
    "passphrase",
    "passcode",
    "pwd",
    "mat-khau",
    "contrasena",
];

/// Words before any other key. A name of a setting often stands after them, as in `secret: shop-door-lock`.
const KEYS: &[&str] = &[
    "secret",
    "token",
    "apikey",
    "api-key",
    "accesskey",
    "access-key",
    "secretkey",
    "secret-key",
    "privatekey",
    "private-key",
];

/// What stands in a guide where the reader puts their own.
const STAND_INS: &[&str] = &["your", "example", "xxxx", "****", "placeholder", "changeme", "…"];

/// How the block of a key begins, and what its first line says of a private one.
const BLOCK: &str = "-----BEGIN ";
const PRIVATE: &str = "PRIVATE KEY";
/// The first line of a key of PuTTY.
const PUTTY: &str = "PuTTY-User-Key-File";

/// Whether something in a text looks like a key or a password.
pub fn looks_like_a_key(text: &str) -> bool {
    (text.contains(BLOCK) && text.contains(PRIVATE))
        || text.contains(PUTTY)
        || STARTS.iter().any(|(start, length)| begins(text, start, |rest| run(rest, b"-_") >= *length))
        || begins(text, "sk-", |rest| run(rest, b"") >= 20)
        || ["AKIA", "ASIA"].iter().any(|start| begins(text, start, is_of_amazon))
        || begins(text, "eyJ", |rest| {
            let first = run(rest, b"-_");
            first >= 10 && rest[first..].starts_with(".eyJ")
        })
        || begins(text, "://", names_a_login)
        || is_of_telegram(text)
        || text.lines().any(has_a_label)
}

/// The first line of a new text with something that looks like a key and that the old text had not. A key that stays, or
/// moves, is none of them.
///
/// Most keys stand in one line. A block of a private key does not: if its body is another, it is another key, although its
/// first line is the same.
pub fn added_key(old: &str, new: &str) -> Option<usize> {
    if !looks_like_a_key(new) {
        return None;
    }
    let before: BTreeSet<&str> = keys(old).into_iter().map(|(_, key)| key).collect();
    keys(new).into_iter().find(|(_, key)| !before.contains(key)).map(|(line, _)| line)
}

/// The lines of a very long text that say whether a key is in it, so that nobody has to hold all of it.
#[derive(Debug, Default)]
pub struct KeyLines {
    kept: String,
    /// How many lines after the start of a block still count.
    left: usize,
}

impl KeyLines {
    /// Takes the next line.
    pub fn see(&mut self, line: &str) {
        if [BLOCK, PRIVATE, PUTTY].iter().any(|start| line.contains(start)) {
            self.left = LINES;
        }
        if self.left > 0 || looks_like_a_key(line) {
            self.left = self.left.saturating_sub(1);
            self.kept.push_str(line);
            self.kept.push('\n');
        }
    }

    /// What [`looks_like_a_key`] and [`added_key`] have to look at.
    pub fn text(&self) -> &str {
        &self.kept
    }
}

/// How many lines the block of a large key has at most.
const LINES: usize = 200;

/// Each line with a key, or the block that begins there, with its number.
fn keys(text: &str) -> Vec<(usize, &str)> {
    // [`looks_like_a_key`] finds these two also if they stand in two lines, and nothing else.
    let has_block = text.contains(BLOCK) && text.contains(PRIVATE);
    let mut found = Vec::new();
    let mut at = 0;
    for (number, line) in text.split_inclusive('\n').enumerate() {
        let rest = &text[at..];
        if has_block && (line.contains(BLOCK) || line.contains(PRIVATE)) || line.contains(PUTTY) {
            found.push((number + 1, block(rest)));
        } else if looks_like_a_key(line) {
            found.push((number + 1, line.trim_end()));
        }
        at += line.len();
    }
    found
}

/// A block from its first line to the one that ends it. One without an end has at most [`LINES`].
fn block(text: &str) -> &str {
    let mut end = 0;
    for line in text.split_inclusive('\n').take(LINES) {
        end += line.len();
        if line.contains("-----END ") {
            break;
        }
    }
    text[..end].trim_end()
}

/// Refuses a write whose recipe holds what looks like a key or a login. It names the field, and never repeats what stands
/// there. No store looks for this, so whoever takes a write in asks here first.
pub fn no_key_in_a_recipe(write: &Write) -> Result<(), StoreError> {
    let texts = write.made.iter().flat_map(Recipe::texts);
    match texts.into_iter().find(|(_, text)| looks_like_a_key(text)) {
        None => Ok(()),
        Some((field, _)) => Err(StoreError::WrongRecipe {
            key: write.key.clone(),
            problem: format!(
                "`{field}` holds what looks like a key or a login, and nothing was written: leave that out, and \
                 say only which source it was"
            ),
        }),
    }
}

/// Whether the text has this start of a word, and the rest of it is right.
fn begins(text: &str, start: &str, is_right: impl Fn(&str) -> bool) -> bool {
    text.match_indices(start).any(|(at, _)| {
        let before = text.as_bytes()[..at].last();
        (start == "://" || !before.is_some_and(u8::is_ascii_alphanumeric))
            && is_right(&text[at + start.len()..])
    })
}

/// How many letters, digits and these signs stand at the start. Nobody needs to know of more than 200.
fn run(text: &str, signs: &[u8]) -> usize {
    text.bytes().take(200).take_while(|byte| byte.is_ascii_alphanumeric() || signs.contains(byte)).count()
}

fn is_of_amazon(rest: &str) -> bool {
    rest.bytes().take_while(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit()).take(17).count() == 16
}

/// `name:password@` at the start of an address.
fn names_a_login(rest: &str) -> bool {
    let end = |c: char| c.is_whitespace() || "/?#\"'`<>()".contains(c);
    let start = rest.char_indices().take(300).find(|(_, c)| end(*c)).map_or(rest, |(at, _)| &rest[..at]);
    let short: String = start.chars().take(300).collect();
    let Some((login, _)) = short.rsplit_once('@') else { return false };
    login.split_once(':').is_some_and(|(_, password)| password.len() > 2 && !is_stand_in(password))
}

fn is_of_telegram(text: &str) -> bool {
    text.match_indices(':').any(|(at, _)| {
        let digits =
            text.as_bytes()[..at].iter().rev().take(12).take_while(|byte| byte.is_ascii_digit()).count();
        (8..=10).contains(&digits) && run(&text[at + 1..], b"-_") == 35
    })
}

/// A line such as `password: …`, `DB_PASSWORD=…` or `| Password | … |`.
fn has_a_label(line: &str) -> bool {
    let is_sign = |c: char| ":=|：".contains(c);
    line.char_indices().filter(|(_, c)| is_sign(*c)).any(|(at, sign)| {
        let after = &line[at + sign.len_utf8()..];
        // Of many signs in a row, only the last has the value after it. A cell of a table can be wide.
        let skipped = |c: &char| c.is_whitespace() || "\"'`*_>".contains(*c);
        let after = &after[after.chars().take(60).take_while(skipped).map(char::len_utf8).sum::<usize>()..];
        // Most signs have no such value after them, so the words before are looked at only then.
        let before = &line[..at];
        !after.starts_with(is_sign)
            && value(after).is_some_and(|value| {
                (is_a_password(&value) && (is_label(before, PASSWORDS) || is_label(before, KEYS)))
                    || (is_a_phrase(&value) && is_label(before, PASSWORDS))
            })
    })
}

fn is_label(before: &str, labels: &[&str]) -> bool {
    let skipped = |c: char| c.is_whitespace() || "\"'`*_]):=|".contains(c);
    let letters: Vec<char> = before.chars().rev().take(100).collect();
    let words = super::loose(letters.into_iter().rev().collect::<String>().trim_end_matches(skipped));
    let words = words.replace(['_', '.'], "-");
    // `dbPassword` counts too, and `tokens` does not end with a label.
    labels.iter().any(|label| words.ends_with(label))
}

/// What stands at the start of a text, if it is no code and no address.
fn value(text: &str) -> Option<String> {
    let end = |c: char| c.is_whitespace() || "\"'`,;|<>".contains(c);
    let mut value = String::new();
    for c in text.chars().take(200).take_while(|c| !end(*c)) {
        value.push(c);
        // A long text can have many of them.
        if "([{".contains(c) || value.ends_with("://") {
            return None;
        }
    }
    Some(value)
}

fn is_a_password(value: &str) -> bool {
    let has = |is: fn(&char) -> bool| value.chars().any(|c| is(&c));
    value.chars().count() >= 8
        && has(|c| c.is_alphabetic())
        && (has(char::is_ascii_digit) || has(|c| "!#%&^?+~$".contains(*c)))
        && !value.starts_with(['$', '%'])
        && !is_stand_in(value)
}

/// Three words or more, such as `correct-horse-battery`. With `_` or `.` between them it is mostly a name in code.
fn is_a_phrase(value: &str) -> bool {
    let is_word = |word: &str| !word.is_empty() && word.chars().all(char::is_alphabetic);
    value.chars().count() >= 12
        && value.split('-').count() >= 3
        && value.split('-').all(is_word)
        && !is_stand_in(value)
}

fn is_stand_in(value: &str) -> bool {
    let value = value.to_lowercase();
    value.starts_with(['<', '$', '{', '%']) || STAND_INS.iter().any(|word| value.contains(word))
}
