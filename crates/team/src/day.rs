//! What a person looks at first: what needs their yes, what agents ask, and what is new.
//!
//! All of it is worked out from the index, so it reads nothing from the store and holds no messages.

use std::collections::{BTreeMap, BTreeSet};

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use factkeep_contract::{Artifact, Body, Bytes, CommitId, Key, Store, Timestamp};

use crate::Error;
use crate::asking::is_agent;
use crate::files::Hash;
use crate::shapes::{News, Role, SeenBy, Today, Who};
use crate::team::{Team, role};

/// How many things that need a yes, and how many questions, one answer shows.
const SHOWN: usize = 50;
/// How much news one answer shows.
const NEWS: usize = 100;

impl<S: Store> Team<S> {
    /// What this person has to look at, after what they have seen. Needs `read`, and a person.
    pub async fn today(&self, who: &Who, seen: &SeenBy) -> Result<Today, Error> {
        self.may(who, Role::Read, "looking at the day")?;
        if is_agent(who) {
            return Err(Error::Invalid(format!(
                "`{}` is no person, and the day is one of a person: an agent looks at its inbox",
                who.name
            )));
        }
        self.refresh().await?;
        self.look_up_decisions().await?;
        self.look_up_folders().await?;
        self.look_up_own(who.name.as_str()).await?;
        let (now, index) = (self.now(), self.index());
        let mut yes = if role(who) >= Role::Approve { index.needs_a_person() } else { BTreeMap::new() };
        let apart: BTreeSet<Key> = yes.keys().cloned().collect();
        yes.retain(|_, one| !index.is_all_their_own(one, who.name.as_str()));
        let mut news = index.news(who.name.as_str(), seen, &apart);
        news.sort_by_key(|one| std::cmp::Reverse(when(one)));
        let mut yes: Vec<_> = std::mem::take(&mut yes).into_values().collect();
        yes.sort_by(|one, other| (one.at, &one.what).cmp(&(other.at, &other.what)));
        let (mut questions, mut questions_total) = (Vec::new(), 0);
        for key in index.questions(now) {
            questions_total += 1;
            if questions.len() < SHOWN {
                questions.extend(index.line(key, now).map(|shown| shown.line));
            }
        }
        let (yes_total, news_total) = (yes.len(), news.len());
        yes.truncate(SHOWN);
        news.truncate(NEWS);
        Ok(Today { yes, yes_total, questions, questions_total, news, news_total, upto: index.upto })
    }

    /// Whether anything goes on only after a person approved this, as Today counts it. Needs `read`.
    pub async fn needs_a_yes(&self, who: &Who, key: &Key) -> Result<bool, Error> {
        self.may(who, Role::Read, "looking at a page")?;
        self.refresh().await?;
        self.look_up_decisions().await?;
        Ok(self.index().needs_a_yes(key))
    }
}

fn when(news: &News) -> Timestamp {
    match news {
        News::Page { at, .. } | News::Folder { at, .. } | News::Answer { at, .. } => *at,
    }
}

impl SeenBy {
    /// Up to where this person has seen a page. After a backup the store can be behind what they saw, and then nothing
    /// counts as seen, or they would miss what comes next.
    pub(crate) fn of(&self, page: &Key, newest: CommitId) -> CommitId {
        let all = [Some(self.upto), self.pages.get(page).copied()].into_iter().flatten();
        all.filter(|upto| *upto <= newest).max().unwrap_or_default()
    }
}

/// The folder outside whose file this version holds, byte for byte. Anyone can write the same bytes again, so it came
/// from there only if who keeps the folder wrote it.
pub(crate) fn came_from(artifact: &Artifact) -> Option<Key> {
    let file = artifact.from_file.as_ref()?;
    let is_same = match &artifact.body {
        Body::Markdown(text) | Body::Html(text) => Hash::of(text.as_bytes()).to_string() == file.sha256,
        Body::File(held) => match &held.bytes {
            Bytes::Outside { sha256, .. } => *sha256 == file.sha256,
            Bytes::Base64(text) => {
                BASE64_STANDARD.decode(text).is_ok_and(|bytes| Hash::of(&bytes).to_string() == file.sha256)
            }
        },
        _ => false,
    };
    is_same.then(|| file.folder.clone())
}
