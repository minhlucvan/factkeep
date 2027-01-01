//! The Activity drawer of a canvas: pending proposals, open tasks, the agents among them and recent entries.
//!
//! It is a read model. It has no message list and no write of its own; Stop is the existing message to a harness agent.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{At, CanvasProposalStatus, Key, Place, Record, Store};

use crate::Error;
use crate::asking::is_agent;
use crate::shapes::{
    ActivityAgent, BoardLine, CanvasActivity, CanvasActivityAsk, CanvasEntry, CanvasEntryKind,
    CanvasProposalShown, CanvasProposalsAsk, Role, ThreadsAsk, Who,
};
use crate::team::Team;

use super::proposals::canvas_of;

/// How many recent entries the drawer shows.
const ENTRIES: usize = 50;

impl<S: Store> Team<S> {
    /// Reads what the Activity drawer of a canvas shows: pending proposals, open tasks, the agents among them and
    /// recent entries. It writes nothing and has no message list.
    pub async fn canvas_activity(&self, who: &Who, ask: &CanvasActivityAsk) -> Result<CanvasActivity, Error> {
        self.may(who, Role::Read, "reading the activity of a canvas")?;
        self.refresh().await?;
        let (record, _) = self.canvas_now(who, &ask.canvas).await?;
        let (artifact, _) = canvas_of(&record, &ask.canvas)?;
        let (version, title) = (record.version, artifact.title);

        let listed = self.canvas_proposals(who, &CanvasProposalsAsk { canvas: ask.canvas.clone() }).await?;
        let proposals: Vec<CanvasProposalShown> = listed
            .proposals
            .iter()
            .filter(|one| one.proposal.status == CanvasProposalStatus::Pending)
            .cloned()
            .collect();

        let proposal_keys: Vec<Key> = listed.proposals.iter().map(|one| one.key.clone()).collect();
        let proposal_records: BTreeMap<Key, Record> = self
            .store()
            .get_many(&proposal_keys, At::Latest)
            .await?
            .into_iter()
            .flatten()
            .map(|record| (record.now().clone(), record))
            .collect();

        let now = self.now();
        let task_lines: Vec<BoardLine> = {
            let index = self.index();
            index
                .open_tasks_of(&ask.canvas)
                .filter(|(_, entry)| self.sees(who, &index, entry))
                .filter_map(|(key, _)| index.line(key, now))
                .collect()
        };
        let task_keys: Vec<Key> = task_lines.iter().map(|line| line.line.key.clone()).collect();
        let task_records: BTreeMap<Key, Record> = self
            .store()
            .get_many(&task_keys, At::Latest)
            .await?
            .into_iter()
            .flatten()
            .map(|record| (record.now().clone(), record))
            .collect();

        let mut entries = Vec::new();
        let mut names: BTreeSet<Key> = BTreeSet::new();

        // Comments, open and resolved, as ordinary threads. There is no message list here.
        for resolved in [false, true] {
            let threads = self.threads(who, &ThreadsAsk { page: ask.canvas.clone(), resolved }).await?;
            for thread in threads.threads {
                let element = match &thread.at {
                    Some(Place::Element(id)) => Some(id.clone()),
                    _ => None,
                };
                for asked in &thread.asked {
                    names.insert(asked.agent.clone());
                }
                for said in thread.said {
                    if let Some(agent) = agent_of(&said.by) {
                        names.insert(agent);
                    }
                    entries.push(CanvasEntry {
                        kind: CanvasEntryKind::Comment,
                        key: said.key,
                        version: said.version,
                        at: said.at,
                        by: said.by,
                        text: Some(said.text),
                        element: element.clone(),
                        thread: Some(thread.thread.clone()),
                    });
                }
            }
        }

        // Proposals, as they were made and as a person decided them.
        for one in &listed.proposals {
            names.insert(one.proposal.author.clone());
            let record = proposal_records.get(&one.key);
            let by = record
                .map(author)
                .filter(|name| !name.is_empty())
                .unwrap_or_else(|| one.proposal.author.to_string());
            entries.push(CanvasEntry {
                kind: CanvasEntryKind::Proposal,
                key: one.key.clone(),
                version: one.version,
                at: record.map(|record| record.recorded_at).unwrap_or(now),
                by,
                text: Some(status_words(one.proposal.status).to_owned()),
                element: None,
                thread: None,
            });
        }

        // Open tasks that name this canvas, and the agents among them.
        for line in &task_lines {
            let task = &line.line;
            if let Some(agent) = &task.agent {
                names.insert(agent.clone());
            }
            if let Some(held) = &task.held_by
                && let Some(agent) = agent_of(held)
            {
                names.insert(agent);
            }
            if let Some(agent) = agent_of(&task.asked_by) {
                names.insert(agent);
            }
            let Some(record) = task_records.get(&task.key) else { continue };
            entries.push(CanvasEntry {
                kind: CanvasEntryKind::Task,
                key: task.key.clone(),
                version: task.version,
                at: record.recorded_at,
                by: author(record),
                text: Some(task.title.clone()),
                element: None,
                thread: None,
            });
        }

        entries.sort_by_key(|one| Reverse(one.at));
        let more = entries.len() > ENTRIES;
        entries.truncate(ENTRIES);

        // Only a harness that runs an agent says whether it runs and whether it was told to stop.
        let mut agents = Vec::new();
        for agent in names {
            let own = !is_agent(who) || who.name == agent;
            let harness =
                if own { self.handbook(&agent).await.unwrap_or_default().harness().is_some() } else { false };
            let halted = if own { self.index().halted(&agent) } else { None };
            agents.push(ActivityAgent { agent, harness, halted, work: None });
        }

        Ok(CanvasActivity {
            canvas: ask.canvas.clone(),
            version,
            title,
            proposals,
            tasks: task_lines,
            agents,
            entries,
            more,
        })
    }
}

fn agent_of(name: &str) -> Option<Key> {
    name.starts_with("agents/").then(|| Key::parse(name).ok()).flatten()
}

fn author(record: &Record) -> String {
    record.by.agent.clone().or_else(|| record.by.person.clone()).unwrap_or_default()
}

fn status_words(status: CanvasProposalStatus) -> &'static str {
    match status {
        CanvasProposalStatus::Pending => "pending",
        CanvasProposalStatus::Accepted => "accepted",
        CanvasProposalStatus::Rejected => "rejected",
    }
}
