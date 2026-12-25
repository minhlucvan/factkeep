use std::sync::Arc;

use crate::{
    At, Author, Changed, CommitId, Committed, Expected, Key, Page, Record, Store, StoreError, Write,
};

/// A shared store is a store, so that several parts of a program can use one.
impl<S: Store> Store for Arc<S> {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        (**self).get_many(keys, at).await
    }

    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        (**self).history(keys, at).await
    }

    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        (**self).scan(scope, page, at).await
    }

    async fn commit(
        &self,
        writes: Vec<Write>,
        expected: Vec<Expected>,
        by: Author,
    ) -> Result<Committed, StoreError> {
        (**self).commit(writes, expected, by).await
    }

    async fn changed(&self, after: CommitId, limit: usize) -> Result<Changed, StoreError> {
        (**self).changed(after, limit).await
    }
}
