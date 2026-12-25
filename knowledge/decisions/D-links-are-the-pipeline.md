---
id: D-links-are-the-pipeline
type: decision
date: 2026-12-25
status: active
title: The links between facts are the pipeline
---

# The links between facts are the pipeline

## Decision

The owner accepted this on 25 December 2026.

There is no pipeline file, no pipeline language and no scheduler. What rests on what already says what must be done again, and in which order. `refresh` does every step that needs no judgement, and lists the rest. Cron, CI or an agent starts it.

| Step | Who | State | What the ledger holds | How to repeat it |
| --- | --- | --- | --- | --- |
| Track a file | rule | being built | path, hash and size | The same bytes add nothing |
| Take a cell or words | rule | being built | the address, and the exact text | The same text adds nothing |
| Read a document | agent, later a processor | by hand today | a proposal with quotes | Only when the document has changed |
| Fit the schema | rule | planned | nothing. It is worked out | Any time |
| Calculate | formula | being built | the formula, and the versions used | Same versions, same result |
| Judge, find an insight | agent or person | built | a proposal, and what it rests on | Never by itself. It is listed as stale |
| Write facts as files | projection | planned for 0.1 | nothing. The files name the commit they come from | Same versions, same bytes |
| Fill in a report | template | planned next | the artifact, and every version in it | Same versions, same report |
| Turn it into PDF or another format | plugin | planned | the hash of the file, and the artifact it came from | Any time |
| Approve or refuse | person | being built | a decision about one version | A new version needs a new one |

## Rules for every step

- **Read, then one commit.** The commit names the versions that were read. If one moved, nothing is written, and the step starts again.
- **Stopping half way leaves nothing behind,** because a commit is all or nothing.
- **Twice is the same as once.** A write that repeats the latest version adds none. Every store already shows this in the shared suite.
- **Machines may repeat rules and formulas. They may not repeat judgement.** A model can answer differently each time, so its step runs again only when someone asks.
- **The author says which program did it,** as `name/version`, such as `invoice-lines/0.2.0`. `Author.agent` holds it, so no new field is needed.
- **A circle is refused.**

## Looked at instead

[OpenLineage](https://openlineage.io/docs/) describes jobs and runs for tools that move data. We could send it events later. It does not say which version of a value a sentence rests on, which is what we need. Airflow, Dagster and dbt run steps and do that well. They can start `refresh`.

## Smallest proof

The first slice of [[D-sources-in-surfaces-out]]: one changed cell, one command, a correct report, and a second run that changes nothing. Then a person stops it half way, and runs it again.

## What would reverse it

Users keep writing the same script around `refresh`. Then look at what the script does before adding anything.
