#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use factkeep_contract::{At, Author, CommitId, Expected, Key, Page, Store, StoreError, Version, Write};

/// Each store that can hold a fact it cannot read runs this over one with a fact `good` and a damaged fact `bad`,
/// which the damage did not remove.
///
/// Scenario: store: A changed fact cannot be read
pub async fn names_what_cannot_be_read(store: impl Store) {
    let changed = store.changed(CommitId(0), 10).await.unwrap();
    let keys: Vec<_> = changed.records.iter().map(|record| record.key.as_str()).collect();
    assert_eq!(keys, ["good"]);
    assert_eq!(changed.unreadable.len(), 1);
    assert_eq!(changed.unreadable[0].key, key("bad"));
    assert!(!changed.unreadable[0].problem.is_empty());
    let after = store.changed(changed.upto, 10).await.unwrap();
    assert_eq!((after.records, after.upto), (Vec::new(), changed.upto));
    for keys in [vec![key("good"), key("bad")], vec![key("bad")]] {
        let refused = store.get_many(&keys, At::Latest).await;
        assert!(
            matches!(&refused, Err(StoreError::Unreadable(all)) if all == &changed.unreadable),
            "{refused:?}"
        );
        let refused = store.history(&keys, At::Latest).await;
        assert!(
            matches!(&refused, Err(StoreError::Unreadable(all)) if all[0].key == key("bad")),
            "{refused:?}"
        );
    }
    assert!(store.get_many(&[key("good")], At::Latest).await.unwrap()[0].is_some());
}

/// Each store that can hold a key from before the limit runs this over one whose only fact has this key.
///
/// Scenario: store: A long part is there already
pub async fn keeps_a_long_part_readable(store: impl Store, name: &str) {
    let old = key(name);
    assert!(name.split('/').any(|part| part.len() > 240));
    let keys = store.scan(None, Page { after: None, limit: 10 }, At::Latest).await.unwrap();
    assert_eq!(keys, std::slice::from_ref(&old));
    let found = store.get_many(&keys, At::Latest).await.unwrap().remove(0).unwrap();
    assert_eq!(store.history(&keys, At::Latest).await.unwrap(), [vec![found.clone()]]);
    assert_eq!(store.changed(CommitId(0), 10).await.unwrap().records, std::slice::from_ref(&found));
    let mut fact = found.fact;
    fact.text = "Something new.".into();
    let expected = vec![Expected { key: old.clone(), version: Some(Version(1)) }];
    let refused = store.commit(vec![Write { key: old, fact }], expected, Author::default()).await;
    assert!(matches!(refused, Err(StoreError::LongPart { .. })), "{refused:?}");
}

fn key(text: &str) -> Key {
    Key::parse(text).unwrap()
}
