# Design

## Context

Three facts about today shape this:

- **An approval is a decision of a person about one exact version.** Many promises rest on that, also which version of an agent works.
- **The status is what the author said.** It is not raised when someone approves.
- **The server runs no code,** and an agent cannot write a decision by any way in.

So this change adds a second, weaker thing beside the approval, and leaves the approval alone.

| | Who decides | Shown as |
| --- | --- | --- |
| Approved | A person, about this version | "Approved by Ana" |
| **Accepted** | A mandate that a person approved, by its checks | "Accepted under `tea-prices`, given by Ana" |
| Waits | Nobody yet | "Waits, because the price moved by 125 percent" |

## The way of a change

```mermaid
flowchart TD
  change["A change by an agent or a source"] --> covered{"Does a mandate cover it?"}
  covered -- no --> person["A person decides"]
  covered -- yes --> rules["Built-in rules, and other sources"]
  rules -- yes --> script["Scripts, if named"]
  script -- yes --> judge["Another agent, if named"]
  judge -- yes --> accepted["Accepted, and it counts"]
  rules -- "no or in doubt" --> person
  script -- "no or in doubt" --> person
  judge -- "no or in doubt" --> person
  accepted --> look["Sample, trace, correct, take back"]
  look -- "too many corrections" --> pause["The mandate pauses"]
```

## A mandate

An invented example, a fact at `sys/mandates/tea-prices`:

```toml
name = "tea-prices"
covers = { scope = "shop/market", from = ["sys/sources/tea-news"] }
until = 2026-06-30
per_day = 100
corrections = { allowed = 2, of_last = 50 }
sample = 5

[[check]]
rule = "moves-at-most"
percent = 20

[[check]]
rule = "agrees-with"
scope = "shop/supplier"
percent = 2
first = "shop/supplier"

[[check]]
tool = "shop/plugins/feeds/unit-is-right"

[[check]]
judge = "agents/checker"
instructions = "Say yes only if the quote names this price for this tea."
```

**Pass-through is a mandate without a `[[check]]`.** The checks of the store and of a source still hold: the shape, the quote, the scope and the search for passwords.

| Command | What it does |
| --- | --- |
| `factkeep mandate suggest FILE` | Hands it in. A person approves it |
| `factkeep mandate try FILE` | Says what it would have done in the last 30 days |
| `factkeep mandate list` | Each one: accepted, stopped, corrected, and its last day |
| `factkeep mandate pause NAME` or `--all` | Stops it at once |
| `factkeep mandate undo NAME --since 2026-05-04` | Shows what would be taken back, and does it with `--yes` |
| `factkeep explain KEY` | The whole way of one fact |

## Built-in rules to begin with

| Rule | Says no if |
| --- | --- |
| `moves-at-most` | a number moved by more than so many percent, or its unit changed. It is measured from the last value that counts, and from the last one that counts without such a check in any mandate, so that small steps do not add up |
| `one-of` | the value is not in a list |
| `agrees-with` | the fact with the same last name in another scope differs by more than the tolerance |
| `said-by` | the quote is not from a person, or not from a source that is named |
| `new-only` | the change replaces something. It lets only new facts pass |

A rule that cannot be worked out, such as a percent of a word, is a doubt.

**A check by a script needs a runner that is on.** The plan [run-scripts-in-a-box](../run-scripts-in-a-box/proposal.md) would let small checks run without one. This change does not wait for it.

## Decisions

- **Accepted is a third thing.** Rejected: letting a mandate write approvals. Lists would be shorter with no new word, but nobody could tell later what a person really saw. Reversed never by us alone: the owner would have to change what an approval is.
- **The ledger writes the acceptance.** It counts the answers of scripts and judges, and compares the names itself. Rejected: letting the runner write it, because the login of a runner is that of an agent.
- **An acceptance is stored, and rests on the version, the mandate and the facts it was compared with.** Rejected: working it out on each read. A later version of the mandate would then change what was accepted before.
- **When the mandate gets a new version, or ends, what it accepted stays accepted.** Else each new version of a mandate would make thousands of facts wait again.
- **A doubt goes to a person, never to a second judge.** Rejected: a vote of several agents. They often share a mistake, and it costs more each time. Reversed if the trial shows that two different models find clearly more mistakes than one.
- **The last day is needed,** at most a year away. A rule that nobody remembers is no control. "Today" says it two weeks before.
- **A person's own word is safe by default.** `over_people = true` lets a mandate go past it, and stands in the text that the person approves.
- **Taking back adds versions.** This keeps rule 2 of the repository, and makes everything above stale by the rule we have.

## Risks

- [A wrong rule accepts much before anyone looks] → the limit for a day, the sample, the pause after corrections, the try on the past, and `undo`.
- [Nobody looks at the sample, so nothing is ever corrected, and a bad mandate looks good] → "Today" says how many of the sample were looked at. If none were in 30 days, the mandate says that it is not watched. It does not stop for that.
- [A judge is fooled by the text it judges] → it cannot write anything, its answer is one of three words with a reason, and the built-in rules run before it. This lowers the risk and does not remove it.
- [Two agents of one person are the same model under two names] → names are all that the server can compare. The page shows the model that each one says it is.
- [Accepted facts feed other accepted facts, and a mistake travels] → each rests on exact versions, so taking back the first one makes all above it stale.
- [Without a server a name is not proved] → a mandate works there too, and each acceptance says that the name is not proved, as with approvals today.

## For the owner

1. **Is the list of what always needs a person right?** Code, rights, sources, mandates, and the instructions of agents. The plan keeps these, because an agent that could change them could give itself more.
2. **Are these limits right to begin with?** 100 a day, 2 corrections in 50, a sample of 5 in 100, an offer after 20. They are guesses.
3. **May a mandate go past what a person wrote or approved, if it says so?** The plan says yes.
