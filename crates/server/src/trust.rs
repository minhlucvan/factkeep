//! What a person sees of what guides agents here: the policies, those that wait for a yes, and what always needs a
//! person. The rules come from the code that applies them, so none is claimed that nothing holds.

use factkeep_contract::{Artifact, Asks, At, Body, Key, Record, Review, Timestamp, Version};
use factkeep_review::{FixedRule, NeedsPerson, RuleAbout, Stands, days, fields, fixed_rules, for_whom};
use factkeep_team::shapes::Role;
use schemars::JsonSchema;
use serde::Serialize;

use crate::Server;
use crate::app::approvers;
use crate::caller::Caller;
use crate::holds::{Yes, yes};
use crate::index::Line;
use crate::listing::{PageLook, known, looks};
use crate::refused::Refused;

/// Only what stands below this place, at the top of a space, is a policy.
const POLICIES: &str = "policies/";
/// The page of the place itself, which is none.
const PLACE: &str = "policies";
/// How many pages of that place are looked at.
const MOST: usize = 200;

/// The policies of a space, and what always needs a person.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Trust {
    /// What a person approved below `policies`, by key.
    policies: Vec<Policy>,
    /// What waits there for a yes, by key. Empty for someone who may not give one.
    waiting: Vec<OpenPolicy>,
    /// How many more pages there are in `policies`, which this answer does not name: those that a person refused, those
    /// that wait for the yes of someone else, the page `policies` itself, and what goes beyond 200.
    more: usize,
    /// What always needs a person, by kind. The program holds these, and no space changes them.
    rules: Vec<RuleLine>,
    /// The people who may approve here.
    approvers: Vec<Key>,
}

/// An approved policy, with the words and the properties that it had when a person approved it.
#[derive(JsonSchema, Serialize)]
struct Policy {
    key: Key,
    /// The version that a person approved.
    version: Version,
    title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    look: Option<PageLook>,
    /// For whom it is, in its own words. Empty if it is for everyone.
    only_for: Vec<String>,
    /// Whether it holds on this day, in UTC.
    stands: When,
    /// Its first day, such as `2026-06-01`.
    #[serde(skip_serializing_if = "Option::is_none")]
    from: Option<String>,
    /// Its last day. It still holds then.
    #[serde(skip_serializing_if = "Option::is_none")]
    until: Option<String>,
    /// The properties `from` and `until` that are no day, so that nobody can say more.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    unclear: Vec<&'static str>,
    /// Who approved it.
    #[serde(skip_serializing_if = "Option::is_none")]
    approved_by: Option<String>,
    approved_at: Timestamp,
    /// Whether a newer version waits for a yes. Until then, this one holds.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    newer_waits: bool,
}

/// Whether a policy holds on this day.
#[derive(Clone, Copy, JsonSchema, Serialize)]
#[serde(rename_all = "snake_case")]
enum When {
    /// It does, as far as anyone can tell.
    Now,
    /// Its first day is still to come.
    Later,
    /// Its last day is over.
    Ended,
}

/// A version below `policies` that nobody decided on.
#[derive(JsonSchema, Serialize)]
struct OpenPolicy {
    key: Key,
    /// What a yes would be to.
    version: Version,
    title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    look: Option<PageLook>,
    /// Who wrote it.
    #[serde(skip_serializing_if = "Option::is_none")]
    by: Option<String>,
    at: Timestamp,
    /// Whether an approved version holds until then. If not, this would be a new policy.
    is_newer: bool,
    /// Whether a yes to this version moves the policy to the trash.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    trashed: bool,
}

/// Something that always needs a person.
#[derive(JsonSchema, Serialize)]
struct RuleLine {
    /// Which kind of rule it is.
    about: Kind,
    /// What only a person does. It goes on a sentence, and a refusal says it in the same words.
    words: &'static str,
    /// Which person, in words that go on a sentence.
    needs: &'static str,
}

/// Which kind of rule it is.
#[derive(Clone, Copy, JsonSchema, Serialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    /// The rules that people and agents work by.
    Rules,
    /// What an agent is and may do.
    Agents,
    /// What gives rights.
    Rights,
    /// What a person decided.
    Decided,
    /// Work that waits for a person.
    Waits,
}

impl From<FixedRule> for RuleLine {
    fn from(FixedRule { about, words, needs }: FixedRule) -> Self {
        let about = match about {
            RuleAbout::Rules => Kind::Rules,
            RuleAbout::Agents => Kind::Agents,
            RuleAbout::Rights => Kind::Rights,
            RuleAbout::Decided => Kind::Decided,
            RuleAbout::Waits => Kind::Waits,
        };
        Self { about, words, needs: NeedsPerson::words(needs) }
    }
}

/// What the page shows, on this day.
pub(crate) fn trust(server: &Server, caller: &Caller, now: Timestamp) -> Result<Trust, Refused> {
    let known = known(caller)?;
    let is_policy = |(key, _): &(&Key, &Line)| key.as_str().starts_with(POLICIES);
    // Whoever puts a policy into the trash suggests that. Until a person says yes, it holds.
    let mut lines: Vec<(&Key, &Line)> = known.pages.iter().chain(&known.trash).filter(is_policy).collect();
    lines.sort_by_key(|(key, _)| *key);
    let place = known.pages.keys().filter(|key| key.as_str() == PLACE).count();
    let mut more = place + lines.len().saturating_sub(MOST);
    lines.truncate(MOST);
    let today = &now.to_string()[..10];
    let may_decide = !caller.key.is_agent() && caller.key.role >= Role::Approve;
    let looks = looks(caller, &lines.iter().map(|(key, _)| (*key).clone()).collect())?;
    let (mut policies, mut waiting) = (Vec::new(), Vec::new());
    for (key, line) in lines {
        // One after the other, because a page can have many long versions.
        let both = [key.clone(), Review::decision_key(key)];
        let mut histories = caller.store().read_history(&both, At::Commit(known.upto))?;
        let decisions = histories.pop().unwrap_or_default();
        let versions = histories.pop().unwrap_or_default();
        let (approved, is_refused) = yes(&versions, &decisions);
        let is_open = !is_refused && approved.as_ref().is_none_or(|yes| yes.version != line.version);
        let asks = versions.last().and_then(|newest| Artifact::asks(&newest.fact));
        let look = || looks.get(key).cloned();
        let policy = approved.and_then(|yes| policy(key, &versions, yes, today));
        // What is in the trash and never had a yes went without one.
        let is_there = policy.is_some() || !line.trashed || asks.is_some();
        let waits = may_decide && is_open && is_there;
        more += usize::from(is_there && !waits && policy.is_none());
        if waits {
            waiting.push(OpenPolicy {
                key: key.clone(),
                version: line.version,
                title: line.title.clone(),
                look: look(),
                by: line.by.agent.clone().or_else(|| line.by.person.clone()),
                at: line.at,
                is_newer: policy.is_some(),
                trashed: asks.map_or(line.trashed, |asks| asks == Asks::Trash),
            });
        }
        policies.extend(policy.map(|policy| Policy { look: look(), newer_waits: is_open, ..policy }));
    }
    let agents_need_a_yes = server.folder.keys().is_space(&caller.key.workspace)?;
    Ok(Trust {
        policies,
        waiting,
        more,
        rules: fixed_rules(agents_need_a_yes).into_iter().map(RuleLine::from).collect(),
        approvers: approvers(server, caller)?,
    })
}

/// The policy as it was when a person approved it. None if they approved that it goes to the trash.
fn policy(key: &Key, versions: &[Record], yes: Yes, today: &str) -> Option<Policy> {
    let record = versions.iter().find(|record| record.version == yes.version)?;
    let artifact = Artifact::read(&record.fact)?.ok().filter(|artifact| !artifact.trashed)?;
    let fields = match &artifact.body {
        Body::Markdown(text) => fields(text),
        _ => Vec::new(),
    };
    let days = days(&fields, today);
    Some(Policy {
        key: key.clone(),
        version: yes.version,
        title: artifact.title,
        look: None,
        only_for: for_whom(&fields),
        stands: match days.stands {
            Stands::Now => When::Now,
            Stands::Later => When::Later,
            Stands::Ended => When::Ended,
        },
        from: days.from,
        until: days.until,
        unclear: days.unclear,
        approved_by: yes.by,
        approved_at: yes.at,
        newer_waits: false,
    })
}
