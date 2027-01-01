//! Reading a canvas as an outline, and listing the proposals that wait for it.

use factkeep_contract::{At, CanvasProposal, Key, Page, Store};
use factkeep_core::canvas_outline;

use crate::Error;
use crate::shapes::{
    CanvasOutlineElement, CanvasProposalShown, CanvasProposals, CanvasProposalsAsk, CanvasShown, ReadCanvas,
    Role, Who,
};
use crate::team::Team;

use super::proposals::canvas_of;

const PAGE: usize = 500;

impl<S: Store> Team<S> {
    /// Reads one version of a canvas as an outline. A closed canvas answers as one that is not there.
    pub async fn read_canvas(&self, who: &Who, ask: &ReadCanvas) -> Result<CanvasShown, Error> {
        self.may(who, Role::Read, "reading a canvas")?;
        let mut versions = self
            .store()
            .history(std::slice::from_ref(&ask.key), At::Latest)
            .await?
            .into_iter()
            .next()
            .unwrap_or_default();
        let record = match ask.version {
            Some(version) => versions.into_iter().find(|record| record.version == version),
            None => versions.pop(),
        }
        .ok_or_else(|| Error::NotFound(ask.key.clone()))?;
        let id = record.id.clone().ok_or_else(|| Error::NotFound(ask.key.clone()))?;
        if !self.reads_page(who, &id) {
            return Err(Error::NotFound(ask.key.clone()));
        }
        let (artifact, canvas) = canvas_of(&record, &ask.key)?;
        // A card can name a page or a plain fact; the nearest page above a fact says who may know of it.
        let may_read = |key: &Key| self.a_fact_for(who, key).is_ok();
        let limit = ask.limit.unwrap_or(50).clamp(1, 100);
        let outline = canvas_outline(&canvas, may_read, ask.after.as_deref(), limit);
        let newest = self
            .history(std::slice::from_ref(&ask.key))
            .await?
            .pop()
            .unwrap_or_default()
            .last()
            .map(|record| record.version);
        let pages = self.canvas_pages(who, &ask.key, newest).await;
        let tasks = self.tasks_on_canvas(who, &ask.key, &canvas);
        let elements = outline
            .elements
            .into_iter()
            .map(|one| CanvasOutlineElement {
                id: one.id,
                kind: one.kind.to_owned(),
                text: one.text,
                frame: one.frame,
                shape: one.shape,
                from: one.from,
                to: one.to,
                key: one.key,
                version: one.version,
                readable: one.readable,
            })
            .collect();
        Ok(CanvasShown {
            key: ask.key.clone(),
            version: record.version,
            title: Some(artifact.title),
            elements,
            total: outline.total,
            left: outline.left,
            next: outline.next,
            pages,
            tasks,
        })
    }

    /// Lists the proposals of a canvas, oldest first. A closed canvas answers as one that is not there.
    pub async fn canvas_proposals(
        &self,
        who: &Who,
        ask: &CanvasProposalsAsk,
    ) -> Result<CanvasProposals, Error> {
        self.may(who, Role::Read, "reading canvas proposals")?;
        let (_, id) = self.canvas_now(who, &ask.canvas).await?;
        let scope = Key::parse(&format!("{}/{}", CanvasProposal::SCOPE, id.as_str().to_lowercase()))
            .map_err(|problem| Error::Invalid(problem.to_string()))?;
        let mut keys = Vec::new();
        let mut after: Option<Key> = None;
        loop {
            let page = self.store().scan(Some(&scope), Page::next(after.clone(), PAGE), At::Latest).await?;
            let count = page.len();
            keys.extend(page.iter().cloned());
            if count < PAGE {
                break;
            }
            after = page.last().cloned();
        }
        let mut proposals = Vec::new();
        for record in self.store().get_many(&keys, At::Latest).await?.into_iter().flatten() {
            let Some(proposal) = CanvasProposal::read(&record.fact) else {
                continue;
            };
            proposals.push(CanvasProposalShown {
                key: record.now().clone(),
                version: record.version,
                proposal,
            });
        }
        Ok(CanvasProposals { canvas: ask.canvas.clone(), proposals })
    }
}
