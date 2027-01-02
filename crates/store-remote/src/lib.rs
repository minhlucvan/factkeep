//! Facts on a server, as a store like the others.
//!
//! [`RemoteStore`] is the store. [`Client`] asks a server anything. [`Forward`] passes on the
//! calls of someone who has no key. Only these two send a key.

mod client;
mod forward;
mod lenient;

use factkeep_contract::wire::{Commit, Get, Histories, Keys, MOST_KEYS, Records, Refusal, Scan, Since};
use factkeep_contract::{
    At, Changed, CommitId, Committed, FactId, Key, Page, Record, Store, StoreError, Write,
};

pub use client::Client;
pub use forward::{Forward, ForwardOptions, Lost, May, Passed, is_public};

/// The facts of the workspace that a key opens.
#[derive(Clone, Debug)]
pub struct RemoteStore {
    client: Client,
}

impl RemoteStore {
    /// The store behind this client. It asks nothing yet.
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    /// The client, for what is no store.
    pub fn client(&self) -> &Client {
        &self.client
    }

    /// A question in several parts needs one moment for all of them, or the parts would not fit together.
    fn one_moment(&self, at: At) -> Result<At, StoreError> {
        if at != At::Latest {
            return Ok(at);
        }
        Ok(At::Commit(self.changed_part(CommitId(0), 1)?.last))
    }

    fn changed_part(&self, after: CommitId, limit: usize) -> Result<Changed, StoreError> {
        self.client.ask("/v1/store/changed", &Since { after, limit }).map_err(store_error)
    }

    /// Asks for keys in parts. Each part must have an answer for each key.
    fn in_parts<T>(
        &self,
        keys: &[Key],
        at: At,
        ask: impl Fn(&Get) -> Result<Vec<T>, Box<Refusal>>,
    ) -> Result<Vec<T>, StoreError> {
        let mut at = if keys.len() > MOST_KEYS { self.one_moment(at)? } else { at };
        let mut all = Vec::with_capacity(keys.len());
        // Without keys it still asks once, because the point in the past may be unknown.
        let mut parts: Vec<&[Key]> = keys.chunks(MOST_KEYS).chain(keys.is_empty().then_some(keys)).collect();
        parts.reverse();
        while let Some(part) = parts.pop() {
            let found = match ask(&Get { keys: part.to_vec(), at }) {
                // Nothing is collected yet if the moment was not fixed before, so all parts are from one.
                Err(refusal) if refusal.code == "too_large" && part.len() > 1 => {
                    at = self.one_moment(at)?;
                    let (first, second) = part.split_at(part.len() / 2);
                    parts.extend([second, first]);
                    continue;
                }
                found => found.map_err(store_error)?,
            };
            if found.len() != part.len() {
                return Err(StoreError::Backend(format!(
                    "{} gave {} answers for {} keys: is it a Factkeep server of this version?",
                    self.client.address(),
                    found.len(),
                    part.len()
                )));
            }
            all.extend(found);
        }
        Ok(all)
    }
}

/// The error a local store would have given, as far as the server said it.
fn store_error(refusal: Box<Refusal>) -> StoreError {
    match refusal.store {
        Some(error) => error,
        None if matches!(&*refusal.code, "no_key" | "forbidden" | "out") => {
            StoreError::NotAllowed(refusal.message)
        }
        None => StoreError::Backend(refusal.message),
    }
}

impl Store for RemoteStore {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        self.in_parts(keys, at, |get| Ok(self.client.ask::<_, Records>("/v1/store/get", get)?.records))
    }

    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        self.in_parts(keys, at, |get| {
            Ok(self.client.ask::<_, Histories>("/v1/store/history", get)?.histories)
        })
    }

    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        let at = if page.limit > MOST_KEYS { self.one_moment(at)? } else { at };
        let Page { mut after, limit, which } = page;
        let mut all = Vec::new();
        loop {
            let part = (limit - all.len()).min(MOST_KEYS);
            let page = Page { after, limit: part, which };
            let ask = Scan { scope: scope.cloned(), page, at };
            let Keys { keys } = self.client.ask("/v1/store/scan", &ask).map_err(store_error)?;
            let last = keys.last().cloned();
            all.extend(keys);
            // A server may give fewer than asked, so only an empty part is the end.
            if last.is_none() || all.len() >= limit {
                return Ok(all);
            }
            after = last;
        }
    }

    async fn apply(&self, commit: Commit) -> Result<Committed, StoreError> {
        // These need no server, and a value that is too deep could not even be sent.
        commit.writes.iter().try_for_each(Write::check)?;
        commit.by.check()?;
        let is_new = |write: &Write| write.from.is_some() || write.anew || write.made.is_some();
        let has_new = commit.writes.iter().any(is_new) || commit.check_only_writes().is_err();
        self.client.tell("/v1/store/commit", &commit).map_err(|refusal| {
            // A server from before moves refuses the whole request, so nothing was written there.
            if has_new && refusal.store.is_none() && refusal.message.contains("unknown field") {
                return StoreError::Backend(format!(
                    "the server at {} is older than this program and knows neither moves nor how a fact was made, so \
                     it wrote nothing: update it first",
                    self.client.address()
                ));
            }
            store_error(refusal)
        })
    }

    async fn changed(&self, after: CommitId, limit: usize) -> Result<Changed, StoreError> {
        let mut all = self.changed_part(after, limit.min(MOST_KEYS))?;
        while all.records.len() < limit {
            let more = self.changed_part(all.upto, (limit - all.records.len()).min(MOST_KEYS))?;
            if more.upto == all.upto {
                break;
            }
            // Only the newest version of a fact counts, and it may have changed or moved since the last part.
            let anew = |key: &Key| {
                more.records.iter().any(|new| new.key == *key)
                    || more.unreadable.iter().any(|new| new.key == *key)
            };
            let has_moved =
                |id: &Option<FactId>| id.is_some() && more.records.iter().any(|new| new.id == *id);
            all.records.retain(|old| !anew(&old.key) && !has_moved(&old.id));
            all.unreadable.retain(|old| !anew(&old.key));
            all.records.extend(more.records);
            all.unreadable.extend(more.unreadable);
            all.upto = more.upto;
        }
        Ok(all)
    }
}
