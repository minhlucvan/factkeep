//! The folder's own settings, in `factkeep.toml`.

use std::collections::BTreeMap;

use factkeep_contract::{Kind, Status, Timestamp};
use serde::Deserialize;

use crate::note::start_of_day;

pub const FILE: &str = "factkeep.toml";

/// Fields that keep their names in every folder.
const FIXED: &[&str] = &["key", "kind", "status", "type", "valid_from", "valid_until"];

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    utc_offset: Option<String>,
    follow_renames_from: Option<String>,
    /// The folder's words for our statuses.
    pub status: BTreeMap<String, Status>,
    /// Kinds, by the note's `type`, `kind` or status.
    pub kind: BTreeMap<String, Kind>,
    /// Which front matter field holds what.
    pub fields: Fields,
    /// How far this place is ahead of UTC.
    #[serde(skip)]
    pub minutes_ahead: i32,
    /// From this moment on, a note that someone renames by hand is still the same fact.
    #[serde(skip)]
    pub follows_from: Option<Timestamp>,
}

#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Fields {
    pub value: String,
    pub evidence: String,
    pub due: String,
    pub public: String,
    pub rests_on: String,
}

impl Default for Fields {
    fn default() -> Self {
        Self {
            value: "value".into(),
            evidence: "evidence".into(),
            due: "due".into(),
            public: "public".into(),
            rests_on: "rests_on".into(),
        }
    }
}

impl Config {
    pub fn parse(text: &[u8]) -> Result<Self, String> {
        let text = std::str::from_utf8(text).map_err(|_| "it is not UTF-8 text: save it as UTF-8")?;
        let mut config: Self = toml::from_str(text).map_err(|error| error.to_string().trim().to_owned())?;
        if let Some(offset) = &config.utc_offset {
            config.minutes_ahead = minutes(offset)
                .ok_or_else(|| format!("utc_offset `{offset}` is not an offset: write it as \"+07:00\""))?;
        }
        if let Some(from) = &config.follow_renames_from {
            let day = start_of_day(from, config.minutes_ahead);
            config.follows_from = Some(day.or_else(|| from.parse().ok()).ok_or_else(|| {
                format!("follow_renames_from `{from}` is not a date: write it as \"2026-12-27\"")
            })?);
        }
        let Fields { value, evidence, due, public, rests_on } = &config.fields;
        let mut names = vec![value, evidence, due, public, rests_on];
        names.sort();
        for name in &names {
            if FIXED.contains(&name.as_str())
                || name.trim().is_empty()
                || name.contains([':', '\n', '#', '"'])
            {
                return Err(format!("[fields] cannot use `{name}`: choose another field name"));
            }
        }
        if let Some(pair) = names.windows(2).find(|pair| pair[0] == pair[1]) {
            return Err(format!("[fields] uses `{}` twice: give each its own field", pair[0]));
        }
        Ok(config)
    }

    /// How far this place is ahead of UTC, if the folder says so.
    pub fn offset(&self) -> Option<i32> {
        self.utc_offset.is_some().then_some(self.minutes_ahead)
    }

    pub fn status(&self, word: &str) -> Option<Status> {
        self.status.get(word).copied().or_else(|| ours(word))
    }

    pub fn kind(&self, word: &str) -> Option<Kind> {
        self.kind.get(word).copied().or_else(|| ours(word))
    }

    /// The word to write for a status: the folder's own, if exactly one means this.
    pub fn word(&self, status: Status) -> String {
        let mut own = self.status.iter().filter(|(_, meaning)| **meaning == status);
        match (own.next(), own.next()) {
            (Some((word, _)), None) => word.clone(),
            _ => word(status),
        }
    }
}

/// Reads one of our own words.
fn ours<T: for<'a> Deserialize<'a>>(word: &str) -> Option<T> {
    serde_json::from_value(word.into()).ok()
}

/// Our own word for a status or a kind.
pub fn word(meaning: impl serde::Serialize) -> String {
    serde_json::to_value(meaning).ok().and_then(|word| word.as_str().map(str::to_owned)).unwrap_or_default()
}

fn minutes(offset: &str) -> Option<i32> {
    let (sign, rest) = match offset.split_at_checked(1)? {
        ("+", rest) => (1, rest),
        ("-", rest) => (-1, rest),
        _ => return None,
    };
    let (hours, minutes) = rest.split_once(':')?;
    let digits = |text: &str| text.len() == 2 && text.bytes().all(|byte| byte.is_ascii_digit());
    if !digits(hours) || !digits(minutes) {
        return None;
    }
    let (hours, minutes): (i32, i32) = (hours.parse().ok()?, minutes.parse().ok()?);
    (hours <= 14 && minutes < 60).then_some(sign * (hours * 60 + minutes))
}
