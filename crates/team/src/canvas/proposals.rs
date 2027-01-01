//! Canvas proposals: an agent proposes, a person accepts or rejects, and an accepted change can be undone.

use factkeep_contract::{
    Artifact, At, Body, Canvas, CanvasProposal, CanvasProposalAct, CanvasProposalDecision,
    CanvasProposalStatus, Dependency, Evidence, Expected, FactId, Key, Page, Record, Status, Store, Version,
    Write,
};
use factkeep_core::apply_proposal;

use crate::Error;
use crate::asking::is_agent;
use crate::shapes::{CanvasProposalDone, DecideCanvasProposal, ProposeCanvas, Role, UndoCanvasProposal, Who};
use crate::team::{ROUNDS, Team};

/// How many proposal keys are scanned in one answer.
const PAGE: usize = 500;

fn moved(key: &Key, saw: Version, now: Version) -> Error {
    Error::Conflict(vec![crate::Moved { key: key.clone(), saw: Some(saw), now: Some(now) }])
}

pub(crate) fn canvas_of(record: &Record, key: &Key) -> Result<(Artifact, Canvas), Error> {
    let artifact = Artifact::read(&record.fact)
        .ok_or_else(|| Error::NotFound(key.clone()))?
        .map_err(|problem| Error::Invalid(format!("`{key}` cannot be read: {problem}")))?;
    let canvas = match &artifact.body {
        Body::Canvas(canvas) => canvas.clone(),
        _ => return Err(Error::Invalid(format!("`{key}` is no canvas: only a canvas can be proposed"))),
    };
    Ok((artifact, canvas))
}

fn proposal_of(record: &Record, key: &Key) -> Result<CanvasProposal, Error> {
    CanvasProposal::read(&record.fact)
        .ok_or_else(|| Error::Invalid(format!("`{key}` is no whole canvas proposal or was already decided")))
}

impl<S: Store> Team<S> {
    /// Where the canvas stands now, that this person may read, and its id.
    pub(crate) async fn canvas_now(&self, who: &Who, key: &Key) -> Result<(Record, FactId), Error> {
        let mut versions = self
            .store()
            .history(std::slice::from_ref(key), At::Latest)
            .await?
            .into_iter()
            .next()
            .unwrap_or_default();
        let newest = versions.pop().ok_or_else(|| Error::NotFound(key.clone()))?;
        let id = newest.id.clone().ok_or_else(|| Error::NotFound(key.clone()))?;
        if !self.reads_page(who, &id) {
            return Err(Error::NotFound(key.clone()));
        }
        if newest.now() != key {
            return Err(
                factkeep_contract::StoreError::Moved { from: key.clone(), to: newest.now().clone() }.into()
            );
        }
        Ok((newest, id))
    }

    async fn proposal_record(&self, key: &Key) -> Result<Record, Error> {
        self.store()
            .history(std::slice::from_ref(key), At::Latest)
            .await?
            .into_iter()
            .next()
            .and_then(|mut versions| versions.pop())
            .ok_or_else(|| Error::NotFound(key.clone()))
    }

    /// The next number that no proposal of this agent for this canvas has.
    async fn next_proposal_number(&self, canvas: &FactId, author: &Key) -> Result<usize, Error> {
        let scope =
            Key::parse(&format!("{}/{}/{}", CanvasProposal::SCOPE, canvas.as_str().to_lowercase(), author))
                .map_err(|problem| Error::Invalid(problem.to_string()))?;
        let mut after: Option<Key> = None;
        let mut most = 0;
        loop {
            let keys = self.store().scan(Some(&scope), Page::next(after.clone(), PAGE), At::Latest).await?;
            let count = keys.len();
            for key in &keys {
                if let Some((_, _, number)) = CanvasProposal::of(key) {
                    most = most.max(number);
                }
            }
            if count < PAGE {
                return Ok(most + 1);
            }
            after = keys.last().cloned();
        }
    }

    /// Proposes changes to a canvas, outside its accepted versions. Needs `work`. The author comes from the key.
    pub async fn propose_canvas(&self, who: &Who, ask: &ProposeCanvas) -> Result<CanvasProposalDone, Error> {
        self.may_work(who, "proposing a canvas change").await?;
        for _ in 0..ROUNDS {
            self.refresh().await?;
            let (newest, id) = self.canvas_now(who, &ask.key).await?;
            let _ = canvas_of(&newest, &ask.key)?;
            if newest.version != ask.saw {
                return Err(moved(&ask.key, ask.saw, newest.version));
            }
            let one = CanvasProposal {
                canvas: ask.key.clone(),
                base: ask.saw,
                operations: ask.operations.clone(),
                author: who.name.clone(),
                status: CanvasProposalStatus::Pending,
                decision: None,
            };
            if let Some(problem) = one.problem() {
                return Err(Error::Invalid(problem));
            }
            let number = self.next_proposal_number(&id, &who.name).await?;
            let at = CanvasProposal::key(&id, &who.name, number);
            let fact = one.fact(Dependency::new(ask.key.clone(), ask.saw));
            let expected = vec![
                Expected { key: ask.key.clone(), version: Some(ask.saw) },
                Expected { key: at.clone(), version: None },
            ];
            if let Some(done) = self.commit(who, vec![Write::new(at.clone(), fact)], expected).await? {
                return Ok(CanvasProposalDone {
                    proposal: Dependency::new(at, done.versions[0]),
                    canvas: None,
                });
            }
        }
        Err(Error::Busy)
    }

    /// A person accepts or rejects a canvas proposal. Only a person who may work decides.
    pub async fn decide_canvas_proposal(
        &self,
        who: &Who,
        ask: &DecideCanvasProposal,
    ) -> Result<CanvasProposalDone, Error> {
        if is_agent(who) {
            return Err(Error::OnlyPeople {
                agent: who.name.clone(),
                what: "accepting or rejecting a canvas proposal",
            });
        }
        self.may(who, Role::Work, "accepting or rejecting a canvas proposal")?;
        for _ in 0..ROUNDS {
            self.refresh().await?;
            let record = self.proposal_record(&ask.proposal).await?;
            if record.version != ask.saw {
                return Err(moved(&ask.proposal, ask.saw, record.version));
            }
            let mut one = proposal_of(&record, &ask.proposal)?;
            if one.status != CanvasProposalStatus::Pending {
                return Err(Error::Invalid(format!(
                    "`{}` is already {}: only a pending proposal can be decided",
                    ask.proposal,
                    match one.status {
                        CanvasProposalStatus::Accepted => "accepted",
                        CanvasProposalStatus::Rejected => "rejected",
                        CanvasProposalStatus::Pending => "pending",
                    }
                )));
            }
            if let Some(problem) = one.problem() {
                return Err(Error::Invalid(problem));
            }
            let (canvas_record, id) = self.canvas_now(who, &one.canvas).await?;
            let (artifact, canvas) = canvas_of(&canvas_record, &one.canvas)?;
            let Some((at_id, _, _)) = CanvasProposal::of(&record.key) else {
                return Err(Error::Invalid(format!("`{}` is no place for a canvas proposal", record.key)));
            };
            if at_id != id {
                return Err(Error::Invalid(format!(
                    "`{}` is about a canvas that is no longer at `{}`",
                    ask.proposal, one.canvas
                )));
            }
            match ask.act {
                CanvasProposalAct::Accept => {
                    let next =
                        apply_proposal(&canvas, canvas_record.version, &one).map_err(
                            |problem| match problem {
                                factkeep_core::ProposalProblem::Moved { base, now } => {
                                    moved(&one.canvas, base, now)
                                }
                                other => Error::Invalid(other.to_string()),
                            },
                        )?;
                    let mut next_artifact = artifact;
                    next_artifact.body = Body::Canvas(next);
                    let mut fact = canvas_record.fact.clone();
                    fact.value = next_artifact.to_value();
                    fact.status = Status::Supported;
                    fact.evidence.push(Evidence {
                        source: ask.proposal.to_string(),
                        quote: Some(format!("accepted from {} by {}", one.author, who.name)),
                    });
                    let canvas_write = Write::new(one.canvas.clone(), fact);
                    one.status = CanvasProposalStatus::Accepted;
                    one.decision =
                        Some(CanvasProposalDecision { act: ask.act, by: who.name.clone(), at: self.now() });
                    let proposal_write = Write::new(
                        ask.proposal.clone(),
                        one.fact(Dependency::new(one.canvas.clone(), one.base)),
                    );
                    let expected = vec![
                        Expected { key: one.canvas.clone(), version: Some(canvas_record.version) },
                        Expected { key: ask.proposal.clone(), version: Some(record.version) },
                    ];
                    if let Some(done) = self.commit(who, vec![canvas_write, proposal_write], expected).await?
                    {
                        return Ok(CanvasProposalDone {
                            proposal: Dependency::new(ask.proposal.clone(), done.versions[1]),
                            canvas: Some(Dependency::new(one.canvas, done.versions[0])),
                        });
                    }
                }
                CanvasProposalAct::Reject => {
                    one.status = CanvasProposalStatus::Rejected;
                    one.decision =
                        Some(CanvasProposalDecision { act: ask.act, by: who.name.clone(), at: self.now() });
                    let proposal_write = Write::new(
                        ask.proposal.clone(),
                        one.fact(Dependency::new(one.canvas.clone(), one.base)),
                    );
                    let expected =
                        vec![Expected { key: ask.proposal.clone(), version: Some(record.version) }];
                    if let Some(done) = self.commit(who, vec![proposal_write], expected).await? {
                        return Ok(CanvasProposalDone {
                            proposal: Dependency::new(ask.proposal.clone(), done.versions[0]),
                            canvas: None,
                        });
                    }
                }
            }
        }
        Err(Error::Busy)
    }

    /// A person undoes an accepted proposal, as a further canvas version. The accepted version stays in history.
    pub async fn undo_canvas_proposal(
        &self,
        who: &Who,
        ask: &UndoCanvasProposal,
    ) -> Result<CanvasProposalDone, Error> {
        if is_agent(who) {
            return Err(Error::OnlyPeople {
                agent: who.name.clone(),
                what: "undoing an accepted canvas proposal",
            });
        }
        self.may(who, Role::Work, "undoing an accepted canvas proposal")?;
        for _ in 0..ROUNDS {
            self.refresh().await?;
            let record = self.proposal_record(&ask.proposal).await?;
            if record.version != ask.saw {
                return Err(moved(&ask.proposal, ask.saw, record.version));
            }
            let one = proposal_of(&record, &ask.proposal)?;
            if one.status != CanvasProposalStatus::Accepted {
                return Err(Error::Invalid(format!(
                    "`{}` is not accepted, so there is nothing to undo",
                    ask.proposal
                )));
            }
            let (canvas_record, id) = self.canvas_now(who, &one.canvas).await?;
            let Some((at_id, _, _)) = CanvasProposal::of(&record.key) else {
                return Err(Error::Invalid(format!("`{}` is no place for a canvas proposal", record.key)));
            };
            if at_id != id {
                return Err(Error::Invalid(format!(
                    "`{}` is about a canvas that is no longer at `{}`",
                    ask.proposal, one.canvas
                )));
            }
            let accepted = Version(one.base.0 + 1);
            if ask.canvas_saw != canvas_record.version || canvas_record.version != accepted {
                return Err(moved(&one.canvas, accepted, canvas_record.version));
            }
            let (current_artifact, _) = canvas_of(&canvas_record, &one.canvas)?;
            let base_record = self
                .store()
                .history(std::slice::from_ref(&one.canvas), At::Latest)
                .await?
                .into_iter()
                .flatten()
                .find(|record| record.version == one.base)
                .ok_or_else(|| {
                    Error::Invalid(format!("version {} of `{}` is not there", one.base.0, one.canvas))
                })?;
            let (before_artifact, _) = canvas_of(&base_record, &one.canvas)?;
            let mut artifact = current_artifact;
            artifact.body = before_artifact.body;
            let mut fact = canvas_record.fact.clone();
            fact.value = artifact.to_value();
            fact.status = Status::Supported;
            fact.evidence.push(Evidence {
                source: ask.proposal.to_string(),
                quote: Some(format!("undone by {}; restored version {}", who.name, one.base.0)),
            });
            let write = Write::new(one.canvas.clone(), fact);
            let expected = vec![Expected { key: one.canvas.clone(), version: Some(canvas_record.version) }];
            if let Some(done) = self.commit(who, vec![write], expected).await? {
                return Ok(CanvasProposalDone {
                    proposal: Dependency::new(ask.proposal.clone(), record.version),
                    canvas: Some(Dependency::new(one.canvas, done.versions[0])),
                });
            }
        }
        Err(Error::Busy)
    }
}
