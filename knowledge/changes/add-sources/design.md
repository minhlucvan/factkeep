# Design

## Context

Built already, in `run-plugin-bundles`: bundles, a runner with a clean environment and limits, the two approvals, questions as tasks, and triggers. Decided and not built: the shapes of a connector and a processor in [[D-plugin-standard]].

Three things limit the design:

- **A stored version is never deleted.** So raw content cannot go into the store: a password in it would stay for good.
- **The server runs no code.** So connectors and readers run at the runner.
- **"Inbox" and "mark" have a meaning in the [Glossary](../../Glossary.md).** This change says "tray" and "bookmark".

## The way of an item

```mermaid
flowchart LR
  outside["Feed, sessions, Git, drive, API"] --> connector
  subgraph computer["Computer of the runner"]
    connector["Connector"] --> tray["Tray: items and bookmark"]
    tray --> reader["Reader: script or agent"]
    reader --> check["Check of quotes, scope and dates"]
  end
  tray -- "one entry for a round" --> store["Store"]
  check -- "proposed facts" --> store
  store --> mandate{"Does it pass the mandate?"}
  mandate -- yes --> accepted["Accepted"]
  mandate -- "no, or in doubt" --> person["A person decides"]
```

## What a person sees

An invented example. A source is a fact at `sys/sources/NAME`, as the rule of a folder is at `sys/folders/NAME`.

```toml
name = "tea-news"
connector = "shop/plugins/feeds/rss"
scope = "shop/market"
every = "15m"
private = false
settings = { address = "https://tea.example/feed.xml" }
env = []

[reader]
tool = "shop/plugins/feeds/read-news"
at_most_every = "1h"
per_day = 12

[mandate]
until = 2026-06-30
per_day = 100

[[mandate.check]]
rule = "moves-at-most"
percent = 20
```

**This file needs one yes.** Without `[mandate]`, each fact waits for a person.

| Command | What it does |
| --- | --- |
| `factkeep source look FILE` | One round that writes nothing |
| `factkeep source suggest FILE` | Hands the source in. A person approves it |
| `factkeep runner allow sys/sources/tea-news` | Lets this computer read it |
| `factkeep source list` | Each source: last round, items that wait, held back, failures, readings today |
| `factkeep source pause NAME`, `resume NAME` | Stops it, and goes on |

## A connector

`plugin.toml` gets `[connectors.NAME]` with `about`, `run`, `env`, `time_limit` and `sends_to`. The runner gives one JSON request and reads one JSON answer:

```json
{"protocol": 1, "connector": "rss", "folder": "/tmp/round", "bookmark": null,
 "settings": {"address": "https://tea.example/feed.xml"}}
```

```json
{"protocol": 1, "bookmark": "2026-05-04T08:00:00Z", "more": false, "gone": [],
 "items": [{"id": "news-41", "file": "news-41.md", "link": "https://tea.example/41",
            "public": "2026-05-04T08:00:00Z", "by": null}]}
```

- **The content is in files,** never in the JSON. Only the runner reads the bookmark back, and nobody else looks inside it.
- **`id` is the name of the item at its source.** The same `id` with other content is a changed item.
- **`by` is `person`, `agent` or nothing.** Only a connector that knows it says it.
- **`gone` names removed items.** An item that is only missing from an answer is not gone, because a feed shows only its newest.
- **Limits of one round:** 1,000 items and 100 MB. With `more`, the next round follows at once.

| Connector | One item is | Bookmark | `gone` |
| --- | --- | --- | --- |
| `rss` | an entry of an RSS or Atom feed | ids and dates that it saw | never |
| `claude-sessions` | a message | how far each file was read | never |
| `git` | a commit: message, author, names of files | the last commit of each branch | after a rewritten history |
| `rest` | one object of a list | a cursor or a date, as the settings say | never |
| `folder` | a text file | size, time and hash of each file | yes, but not if the whole folder is missing |

A drive needs no connector of its own: `rclone` fills a folder, and `folder` reads it. This is the advice of [[Q-connectors-are-folders]].

## One round

1. The runner starts the connector with an empty folder and the last bookmark.
2. It checks the answer, and holds back items with something that looks like a key. The rule is the one of a folder in step, in `crates/core`.
3. It moves the items into the tray, then writes the bookmark, then the entry in the store. The number of the round is in the tray, so an entry that was sent twice is the same entry.
4. For each item that is new again or gone, and that a fact rests on, it writes a new version of the entry of the item.

## A reader

A reader is a processor of the plugin standard: a script, or an agent program that `runner.toml` names. It gets the items as files, the instructions of the bundle in a file of their own, and the facts that this source already gave, so that it uses the same keys. It writes one JSON answer: a short report, and facts with the name of an item and a quote.

**Items with a fixed form need no agent.** A script reads them for less money, and [run-scripts-in-a-box](../run-scripts-in-a-box/proposal.md) would let it run in a safe box. This change does not wait for it.

The runner then checks each quote, the scope and the dates, and hands in the answer. Each reading is a task, so the board, its history and its limits hold here too.

## Decisions

- **The content stays in the tray.** Rejected: items as artifacts in the store. Search and history would come for free, but nothing could be deleted, and the sessions of a person would lie in the store of a team. Reversed if the design for legal deletion lets the store forget an item.
- **An entry for each round, and one for an item only when a fact rests on it.** Rejected: one for every item. A busy feed would fill the store with entries that nobody uses. Reversed if people ask which items were never used.
- **The reader hands in nothing by itself.** The agent tools of a bundle do, with a login of their own. Here an agent with a login could store a fact whose quote nobody checked, because only this computer has the item. Rejected: letting the server check, because it would need the content.
- **One wrong quote refuses the whole answer.** Rejected: keeping the good ones. Someone who makes up one quote is not to be trusted with the others, and the reader can try again. Reversed if real readers lose most of their work to small slips.
- **Rounds, not live streams.** Each round starts and ends, so a crash costs one round. Rejected: connectors that keep running. Reversed when someone needs an item within seconds.
- **Connectors are scripts in a kit.** Rejected: Rust in the core, because each service would bring its own dependency and its own changes. This follows [[D-small-core-many-outside]].
- **RSS and Claude sessions come first,** because they differ most: public and private, small and large, new entries and growing files. If one shape fits both, it will likely fit the rest.

## Risks

- [An item gives orders to the reader] → the reader has no login, its answer is checked, and a mandate cannot be widened by what it reads. It still has the rights of the user who runs it: a runner for foreign text belongs in a container or under a user of its own. The guide says so.
- [People get more than they can read] → a mandate lets through what passes its checks, and people see the exceptions. One reading an hour and a limit for each day hold too.
- [A wrong fact is accepted, because nobody looked] → the item and its quote stand behind it, and `factkeep mandate undo` takes back all that came since a day.
- [The check for passwords misses one] → it finds known forms only. The item stays on the computer, but an agent program sends what it reads to the company of its model. `sends_to` says so before a person approves.
- [A feed gives a false old date] → a person sees the public date beside the quote. No check can know the true one.
- [The tray is lost] → the next round fetches what the source still has. The same content gives the same hash, so no fact becomes stale by that.
- [The form of the session files changes] → the connector says so and stops. It guesses nothing.

## For the owner

1. **May the runner start a connector every few minutes?** The [Vision](../../Vision.md) says that we are no general scheduler. The plan says yes, for connectors only. The change of the Vision is yours: "It may also read the sources that a person approved, every few minutes."
2. **Does a private source work only in a space of one person?** The plan says yes. Sharing one sentence with a team then needs a next change, and a decision on the rule "A source keeps its readers" in [[D-sources-in-surfaces-out]].
3. **Are these limits right to begin with?** One reading an hour, 12 a day for each source, and items kept for 30 days. They are guesses.
4. **When is a reader good enough to work under a mandate?** The plan says: of 100 facts that the mandate would have accepted, you find at most 3 wrong when you look at them once. If there are more, each fact of that reader waits for a person.
5. **Should receiving from others, such as webhooks, wait for its own change?** The plan says yes.
