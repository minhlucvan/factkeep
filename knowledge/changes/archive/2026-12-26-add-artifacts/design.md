# Design

## Context

Four store calls exist, over facts whose value is JSON. Every store returns a value exactly as written. The stale rule and the review list already work on any fact. Other makers build on the contract today, so additions must not break them.

## Goals / Non-Goals

**Goals:** works in every store with no new call; one stale rule; a place that is found again or honestly lost; the same answer for the app and for agents.

**Non-Goals:** speed for artifacts of many megabytes, merging two people's edits, rich text that Markdown cannot say.

## Shapes

`crates/contract` is their home once built. This is how they sit in a fact.

| Artifact | Value | Best for |
| --- | --- | --- |
| Document | Markdown text | Reports and notes, with tables and charts inside |
| Page | HTML text | Layouts Markdown cannot do. It is shown without scripts |
| Table | Column names and rows | Table and CSV data |
| Data | Any JSON | Settings, results, nested data |
| File | Name, media type and bytes | Images and everything else |
| Folder | For each path a SHA-256 and a size | An agent's definition, a site, a small program |

```json
{"_artifact": {"title": "Spend in Q3", "body": {"markdown": "..."},
          "cites": [{"at": {"cell": {"row": "Search", "column": "Spend"}}, "key": "spend/search"}]}}
```

- The mark is the single name `_artifact` at the top of the value. A misspelled field is refused, because an agent must learn that its citation was not kept.
- A citation names only the key. The version is in `rests_on`, its one home, so the two can never disagree.
- A review is marked the same way, with `_review`. Its words are the fact's `text`.

## Where bytes live

Text, tables, JSON and small files are inside the value, so they travel with the fact through every store. A large file keeps only its SHA-256 and size in the fact. Its bytes live in a folder that the person names when starting the app, under the hash as the file name. The record never holds a path, so a record cannot point at another file. Whoever reads the bytes compares the hash first.

Use the folder above about 1 MB. This is advice and not a limit in the contract: each version of a value is stored whole.

## Places

| Place | Used in | Found again when |
| --- | --- | --- |
| Passage: exact words and a little of the text on each side | Documents | exactly one passage has these words and both sides; or the words are at least 24 characters long and occur once |
| Cell: row name, column name and the heading above | Documents, tables, data | exactly one cell has this row and column. The heading only settles a tie |
| Element: an `id` | Pages | that `id` occurs once |

The row name is the first cell of a row. Data is treated as a table of two columns, the path of each value and the value, so it needs no fourth kind of place.

After a change:

- **Found:** the comment moves with it. A cell may have a new value, and then the app shows both.
- **Lost:** the comment stays in the list with its old words and the version it was about.

In a trial, 58% of quoted sentences survived edits exactly, and 91% of table cells were found again by name. So numbers in tables are the best place to cite, and nearly half of the comments on sentences will be lost after an edit. That is why a lost comment must stay visible.

## Reviews are facts

| Act | Key | Status | Leaves the review list when |
| --- | --- | --- | --- |
| Comment | `sys/reviews/<artifact>/c1`, `c2` and so on | proposed | a person settles it: superseded |
| Approve | `sys/reviews/<artifact>/decision` | supported | it is not listed until it goes stale |
| Refuse | `sys/reviews/<artifact>/decision` | disputed | a new decision replaces it |

Each rests on the exact version it is about. The rest follows from rules that exist: a new version of the artifact makes the decision stale, a moved source makes the artifact and then the decision stale, and the review list names open comments, refusals and lapsed approvals without knowing what they are. An agent finds its next task with `review`.

An approval does not change the artifact's own status, because that would add a version and lapse the approval at once. So `review` learns one thing: a proposal is not waiting when its decision approves that version.

## Forged approvals

Stored text is untrusted, and an agent that can write facts can write one that looks like an approval. `add-review-app` seals each act of the person with a secret key. The core does not know the key. It takes a function that says whether a record is trusted, and `standing` counts only trusted decisions. The review list does not check seals: it only says what to look at, and an agent that wanted to hide its own proposal could mark it supported anyway. **Never use the review list to decide whether something was approved.**

## Decisions

- **It is called an artifact.** It was a work until 26 December 2026. The owner uses the word artifact, and "work" is confusing beside agents that work on tasks. Nothing was released, so there is no old name to read.
- **A folder is one artifact, and its files are always outside.** So one version, one approval and one conflict cover all of it. Rejected: one fact for each file, because then an agent could run with half of a new version. The path is the name in a JSON object, so it cannot occur twice.
- **A path must fit every computer.** It is refused when read, on Linux too, because a folder made there is pulled on Windows and macOS. Rejected: changing the name while pulling, because then a push could not tell whose name is right.

- **An artifact is a fact.** Rejected: a second kind of record, which needs new store calls, a second stale rule and a second history in every store. Reverse it if large values make the stores slow, and then move the body into parts.
- **Decisions rest on the artifact.** Rejected: a list of versions with states, which would be a second way to say stale.
- **One decision key for each artifact.** Its history is the list of decisions. Rejected: one key for each decision, because old ones would stay in the review list for ever.
- **A lost place is never guessed.** Rejected: nearest match. A comment about one number shown beside another is worse than a comment shown as lost.
- **Markdown is read in the core**, with `pulldown-cmark`. Places must be found the same way by the app, the command line and every language. Rejected: a second, smaller reader that would disagree on odd tables. See [[D-markdown-in-the-core]].
- **A chart takes its numbers from the table above it.** Rejected: numbers inside the chart, a second copy that can go wrong. A chart is a code block named `chart` with a type, a label column and a value column.
- **The core says what a page leaves out and what would grow.** `left_out` lists the words of a document that its blocks do not show, and `weight` estimates how large a body gets when it is read. Apps ask both before they show an artifact that a stranger wrote.
- **HTML in Markdown is text.** Rejected: cleaning it. Nothing stored becomes markup, so there is no filter to get around.

## Outside crates

| Crate | Licence | Used by | Why |
| --- | --- | --- | --- |
| `pulldown-cmark`, no default features | MIT | core | Reads Markdown and its tables to the CommonMark rules. Already planned in [[D-rust-core]] |

## Risks / Trade-offs

- [An agent cites a number and types another] → the app shows the source's value beside the number. A check that compares them is worth adding when we have seen how agents write numbers.
- [Two rows have the same name] → the cell cannot be cited or commented on alone, and `problems` says so.
- [Every version of a long document is stored whole] → accepted. Measure with real use.
- [A comment number is taken by two writers at once] → the store refuses the second, which tries the next number.
