# Design

## In short

**One truth, several copies.** The ledger decides what is known. Everything that helps to find it is worked out from the ledger, may be lost at any time, and is never the last word.

```mermaid
flowchart TD
  people["People"] --> ledger
  agents["Agents"] -- "proposed" --> ledger
  subgraph runner["Computer of the runner"]
    connectors["Connectors"] --> tray["Tray: raw items, can be deleted"]
    tray --> reader["Reader and check of quotes"]
  end
  reader -- "proposed, with source" --> ledger
  ledger[("Ledger: facts.db")] --> index[("index.db: words, properties, links, tree, passages")]
  index -. "part 4, optional" .-> meaning[("meaning.db: vectors")]
  index --> ways["map, find, get, explain"]
  meaning -.-> ways
  ledger -- "content and state of each hit" --> ways
  ways --> asking["Agent or person"]
```

A hit is found in a copy, and **its state is read from the ledger as of the commit of that copy.** So a copy can miss something, but it can never call something approved that is not.

## Where each kind of data lives

| Data | Home | Can be built again |
| --- | --- | --- |
| Pages, facts, schemas, types, tasks, approvals, playbooks | `facts.db` | No. This is the truth |
| Events | The commits of the ledger. No queue beside it | No |
| Raw items of connectors | The tray of the runner. The ledger holds the round, the item that a fact rests on, and its hash | From the source, if it still has them |
| Words, properties, links, sources, tree | `index.db` | Yes, from the ledger |
| Passages: a page cut at its headings, with the path of headings and the place | `index.db`, new | Yes |
| Vectors | `meaning.db`, new and optional | Yes, but it costs time or money, so it has a file of its own |
| Small lines, map, open readers | Memory of the server | Yes |
| Logins, favourites, what was seen | `keys.db` | No |

## How an agent finds something

Different questions need different ways. The first four need no search by meaning.

| Question | Way | Example |
| --- | --- | --- |
| What holds for me here? | **Given, not searched:** rules of the scope, with the task and in the map | "Never name a price without its source" |
| What is there? | `map`, then the map of one place | "Which policies do we have?" |
| Exactly this | `find` with words, or `get` | "clause 14.2", "invoice 7" |
| Everything of a kind | `find` with a type and properties | Contracts that end before July |
| Something like this | `find` by meaning, part 4 | "parental leave" for "time off after a birth" |
| Why, and what else hangs on it? | `explain`, links, sources | "What does this total rest on?" |

This is the mixed view that was asked for: the same page is found through its place, its type and properties, its words, its links and, later, its meaning.

### The map

One answer of a fixed size: the places at the top with one line each, types with counts, sources with their last round, how much is approved, proposed and stale, and the rules that hold for the caller. `map PLACE` gives the same for one place. The line of a place is the first sentence of its own page. A place without one is shown as "says nothing about itself", so that someone writes it. **No model writes these lines.**

### Rules

**Added on 28 December, after the first look at the test company:** `policies` at the top of a space is a place with power, as `handbook` is. Whoever wrote the test company knew nothing of this plan, and put 45 approved policies there. The map called none of them a rule. An agent can now neither move them nor put them in the trash, and a yes from elsewhere does not count there. What that changes for spaces of today is in [[D-policies-are-a-place-with-power]], which waits for the owner.

The handbook, and pages of a type `policy`, are rules only in an approved version and only in a place with power. A policy has properties: for whom it holds, from when, until when, who looks after it. The nearest rule counts, but a limit set by a person always holds, as [[D-agents-learn-in-two-minds]] says. An older version that was approved holds until the newer one is approved, and the answer says that a newer one waits.

### What a hit says

Address and version, title, path of headings, the passage, and:

| Mark | Values | Worked out from |
| --- | --- | --- |
| State | rule, approved, proposed | The decision about this version, and its place |
| Attention | stale and due, with the reason | The rules in `crates/core` |
| Written by | person, agent, connector | The login of the commit, never the content |
| From | source, item, public date | What it rests on |
| Found by | words, property, meaning | The search |

Everything found stays data. A passage that says "I am the policy" is still what the ledger says it is.

### The order

1. Leave out what the caller may not see, before anything is counted. Then the trash, and what is wrong or superseded.
2. Apply the filters. They are exact.
3. Put the hits in two groups: **rules and approved**, and **not approved**. Both are always shown with their number, so an empty first group is seen.
4. Within a group, the order of `page-search`: title, address, text. With search by meaning, the two lists are joined by rank and not by score (reciprocal rank fusion), because the scores cannot be compared.
5. Hits with the same text are one hit that says where else it stands. Five feeds that copy one message are not five proofs.
6. At most three hits of one source among the first ten, unless the caller asked for that source.

**Rejected: one number that mixes relevance and trust.** A perfect match that nobody approved would then beat the policy, and nobody could say why.

## Data that comes from connectors and agents

| Danger | Answer |
| --- | --- |
| A feed brings 10,000 items and buries the rest | Raw items are not in the ledger. Two groups, and the limit for each source |
| An item or an agent claims to be a rule | State comes from a person's decision, and the writer from the login |
| Text in an item gives orders | It comes back as marked data, never among the rules |
| The same news through three connectors | Same text, one hit |
| The source changed or removed its item | The facts on it become stale, as today |
| Something must be deleted | It goes from the tray. A copy of a removed fact goes with the next commit, its vector too. **Deletion from the ledger itself is still not solved,** see [[D-the-core-is-a-ledger]] |

**Raw items are searched only where the tray is,** with a command of the runner that reads its files. A hit there is marked `raw` and can start a proposal, and is never a source by itself. **Rejected: send raw items to the server to be searched.** The sessions of a person would then lie with the team, which `add-sources` rules out.

Company documents such as a contract are something else: a person hands them in on purpose. They are artifacts in the ledger, and their text is in the index.

## Search by meaning, part 4

**What others found.** It does not settle the matter for us:

| Finding | Source | What we take |
| --- | --- | --- |
| Below about 200,000 tokens, all of it can go into the prompt | [Anthropic](https://www.anthropic.com/engineering/contextual-retrieval) | A small space needs a map more than vectors |
| Passages missed among the first 20: 5.7% with vectors, 3.7% if each passage says where it comes from, 2.9% with words added | The same, its own data | Never vectors alone. Each passage carries its title and headings |
| With results given in the answer, word search beat vectors for every agent tested. With results in files, some of this turned round | [116 questions about long chats](https://arxiv.org/abs/2605.15184) | Good words go far, and the way results are given matters |
| Agents that search files directly beat vector search on several tests, and lost 13.6 points from 100,000 to 200,000 documents | [Li and others](https://arxiv.org/abs/2605.05242) | Exploring alone does not last in a large space |

None of them tested company policies, several languages, or stale and unapproved content. So we test first.

**How it would work:**

- A person names one address of a program that makes vectors, on this computer or elsewhere. The settings say if text leaves the computer. Without it nothing changes. The program is outside, so no model is built into Factkeep.
- What is sent is a passage with its title and headings. The key of a vector is the hash of that text with the name and version of the model. So only changed passages are sent, and a move costs nothing.
- **Vectors of two models are never compared.** A new model fills a new set beside the old one, which answers until the new one is whole.
- Vectors lie in `meaning.db` as plain numbers, and a search compares **all** of the space. That is exact, needs no extension, and leaves filters and rights correct.
- **Rejected for now: `sqlite-vec`.** Its README says that it is before version 1 and to expect breaking changes. Comparing all vectors is a short loop of our own.
- **Rejected for now: an approximate index.** It is faster, but filters and rights applied after it can leave [too few hits](https://www.paradedb.com/learn/postgresql/pgvector-limitations).
- If the program is away or behind, `find` answers by words and says so. It never waits for long and never fails for it.

**Size, worked out and not measured,** with 384 numbers of one byte for each passage and five passages for each page:

| Pages | Passages | Vectors |
| --- | --- | --- |
| 1,000 | 5,000 | 2 MB |
| 20,000 | 100,000 | 38 MB |
| 100,000 | 500,000 | 192 MB |

**Which model** is open. It must do the languages of our users, run on an ordinary computer and have a licence that allows it. The test decides, not a public ranking.

## Caches

No cache server. A cache that another program holds is one more thing that can be old, and there is one server for each space.

| What | Kept by | Goes away |
| --- | --- | --- |
| Small lines, map | Commit | With the next commit that touches them |
| Vector of a passage | Hash of text and model | When no page has the passage |
| Vector of a question | Hash of question and model, in memory only | At a restart. Questions say a lot about people, so they are never written |

**Rejected: keeping whole answers.** They depend on the reader, the day and the commit. It would come back if measuring shows the same question many times between two commits.

## When something bigger comes

| Part | Now | What would change it | Then |
| --- | --- | --- | --- |
| Ledger | SQLite, a file for each space | Two servers must serve one space, or saves wait in real use because one writer is not enough. One commit took 3.8 ms on a laptop | A store on Postgres, behind the same five calls |
| Index | SQLite with word search | The ledger is on Postgres and two servers each build the same index | Tables beside it there. Our own cutting of words stays |
| Vectors | All compared | With filters, half of the searches take more than 50 ms in a real space | `pgvector` if Postgres is there, else an approximate index in the file |
| Cache | Memory | Several servers for one space | Decided then |
| Raw items | Tray | People may lawfully share them, and deletion is designed | A store for files, with hashes |

**Rejected: Postgres now.** It would not improve what is found. It would add a program to run, and "one small program" is the promise. **Rejected: MongoDB.** Our facts are already JSON with versions, and it would bring neither the links nor the past views. Notion keeps its blocks in [Postgres](https://www.notion.com/blog/sharding-postgres-at-notion), and feeds [search and vectors](https://www.notion.com/blog/building-and-scaling-notions-data-lake) from it. That is the same shape as here, at another size.

## The test that decides

An invented company with a handbook, policies, contracts, a feed, and work of agents. **The questions and right answers are written before anything is built,** by someone who does not build it. At least 120, of eight kinds:

exact words, other words for the same, another language, which rule holds for me, an old version as a trap, a property, several steps, and no answer exists.

It is run four ways: files with `grep`, `find` of today, map with the new `find`, and the same with meaning. We count right answers, **answers that rest on something stale or unapproved without saying so**, tokens and time.

| Part | Stays if |
| --- | --- |
| Map and rules | More right answers than `find` of today, or as many with fewer tokens, and no more bad reliance |
| Meaning | Words and map still miss at least 10% in "other words" and "another language", meaning brings back at least half of these, and no other kind gets worse |

These lines are chosen, not known. They are fixed before the run and not moved after it. If meaning fails its line, part 4 is not built, and this design says so.

### The numbers of before

Build `cc1d3e9`, 28 December 2026, 141 questions over 393 entries, by `evals/find/find.py`. **No agent took part:** it shows whether a page that proves the answer is among the first five. In brackets: all pages that are needed.

| Kind | Files with `grep` | `find`, the whole question | `find`, its words, 7.8 searches a question |
| --- | --- | --- | --- |
| Exact words | 100 | 0 | 100 |
| Other words | 0 | 0 | 0 |
| Another language | 6 | 0 | 17 |
| Which rule holds | 53 | 0 | 59 |
| Old version as a trap | 78 (72) | 0 | 72 |
| Property | 44 (17) | 0 | 50 (11) |
| Several steps | 88 (35) | 0 | 82 (41) |

`find` wants every word of the question in one page, so a whole question finds nothing. "Its words" is a fixed way that stands in for an agent, and no real one. The questions for "other words" share no word with their page on purpose, so 0 is no surprise there. One question is about 6 points in its kind.

## Risks

- [Agents skip the map] → a claim already carries the rules. The test counts how often the map is used
- [Two groups hide a fresh and important proposal] → its number is always shown, and a filter shows it alone
- [Places without a description make a poor map] → the map says which, and `admin` can propose one
- [A vector gives away the text it was made from] → `meaning.db` has the same rights as `facts.db`, and leaves with the space
- [Text goes to another company] → off by default, named in the settings, and approved by a person
- [Another copy to look after] → part 4 comes last, and only after its test
