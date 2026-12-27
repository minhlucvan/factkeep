use std::collections::BTreeMap;

use crate::{At, Changed, CommitId, Key, Page, Record, Store, StoreError, Unreadable};

/// Every fact, and those that cannot be read.
type Everything = (BTreeMap<Key, Record>, Vec<Unreadable>);

const PAGE: usize = 1_000;
const READINGS: usize = 10;

/// Finds what changed with the calls that every store has. It reads every fact, so it suits small stores.
///
/// Versions only grow. So if two readings in a row are equal, the store held all of it at the moment between them,
/// and no older change can appear later.
pub(crate) async fn from_the_other_calls<S: Store + ?Sized>(
    store: &S,
    after: CommitId,
    limit: usize,
) -> Result<Changed, StoreError> {
    let mut before = everything(store).await?;
    for _ in 1..READINGS {
        let now = everything(store).await?;
        if now == before {
            let (records, unreadable) = now;
            return Ok(Changed { unreadable, ..part(records.into_values(), after, limit) });
        }
        before = now;
    }
    Err(StoreError::Backend("the store kept changing while it was read: try again".into()))
}

fn part(all: impl Iterator<Item = Record>, after: CommitId, limit: usize) -> Changed {
    let mut records: Vec<Record> = all.filter(|record| record.touched() > after).collect();
    let last = records.iter().map(|record| record.touched()).max().unwrap_or(after);
    records.sort_by(|a, b| (a.touched(), &a.key).cmp(&(b.touched(), &b.key)));
    if let Some(end) = limit.checked_sub(1).and_then(|end| records.get(end)).map(|record| record.touched()) {
        records.retain(|record| record.touched() <= end);
    }
    let upto = records.last().map_or(after, |record| record.touched());
    Changed { entries: Vec::new(), records, unreadable: Vec::new(), upto, last }
}

async fn everything<S: Store + ?Sized>(store: &S) -> Result<Everything, StoreError> {
    let mut all = BTreeMap::new();
    let mut unreadable = Vec::new();
    let mut last: Option<Key> = None;
    loop {
        let mut keys = store.scan(None, Page::next(last.clone(), PAGE), At::Latest).await?;
        let Some(end) = keys.last() else { return Ok((all, unreadable)) };
        last = Some(end.clone());
        let found = loop {
            match store.get_many(&keys, At::Latest).await {
                Err(StoreError::Unreadable(bad)) if !bad.is_empty() => {
                    keys.retain(|key| !bad.iter().any(|bad| bad.key == *key));
                    unreadable.extend(bad);
                }
                found => break found?,
            }
        };
        all.extend(found.into_iter().flatten().map(|record| (record.key.clone(), record)));
    }
}
