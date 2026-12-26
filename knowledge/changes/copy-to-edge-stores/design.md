# Design

## Two roles, one contract

| | Ledger | Edge |
| --- | --- | --- |
| Where | On the server | Any store: a vault in Git, SQLite, later S3 and Postgres |
| How many | One for a workspace | As many as wanted, each with one scope |
| Who writes | Agents and people, with their keys | Only the command that copies |
| Decides about claims, rights and approval | Yes | No |

An edge is no new kind of store. [[D-one-store-contract]] stays as it is, and every edge can be read with the commands of today. This follows [[D-the-core-is-a-ledger]]: an adapter keeps no facts of its own.

## The command

```sh
factkeep edge --from https://facts.example.com --scope shop --to vault://shop-facts --push
```

It copies until the edge has everything, and ends. `--watch` goes on. It is a program beside the server, so an edge that hangs or fails cannot slow the ledger.

## How a copy keeps the history

1. Read the progress of the edge: the last commit of the ledger that it has.
2. Ask the ledger what `changed` after it. That names the facts. Ask for the `history` of these facts and of the decisions about them, up to the same commit.
3. Write each commit of the ledger as one commit of the edge, the oldest first, with the versions the edge should have as `expected`.

- **Dates.** A store takes its time from the clock it is opened with. The command gives it the date of the ledger's commit. So a past view by date is the same in both, with one exception: Git keeps whole seconds, and a vault rounds up. There a fact can appear up to a second late, and never early. Several commits of one second then share a date, and keep their order.
- **Numbers.** Every version is written, so version 3 is version 3 in both, and sources point to the right one. Numbers of commits differ, because the edge has only one scope.
- **Progress.** It is a fact at the reserved key `sys/edge`, written in the same commit as the copy. It names the ledger, the workspace, the scope, the commit and its exact date. So a stop in the middle leaves no gap and no double, and one edge cannot be filled from two ledgers.

To prove in task 1.1, before anything else: a vault accepts the dates and versions of a ledger with ten thousand commits, and how long that takes. If a vault cannot keep them, the design changes before the build goes on.

## Git

- **A branch of its own.** The command writes only to a branch that is checked out in a folder of its own. People work on other branches.
- **Someone commits to that branch.** Every change in Git counts as a version, so the numbers would no longer agree, and undoing it adds one more. The command stops, names the commit, and says to put it on another branch and begin a new edge. It never resets or forces anything.
- **Push** uses the person's own Git login, sends only this branch, and only forward.

## What a reader must know

- **A copy can be behind.** `sys/edge` says up to which commit and date it goes, and `factkeep check` at the edge shows it.
- **Approval is a decision beside the note.** `factkeep` shows it at the edge. Someone who only opens the Markdown sees the status that the writer gave.
- **Sources outside the scope are missing.** The edge names them with their version and says that they are not here. It does not say that they are wrong.
- **The rights of the server end at the edge.** Whoever can open the repository, database or bucket reads all of it, with every old version. What was pushed cannot be called back. The command says so before the first copy.

## Looked at instead

- **The server on top of Git, S3 or Postgres.** Every claim and lock would wait for that store. One ledger on one disk is simple, and its speed is measured.
- **Stores of equal rank that merge.** Two places could then give the same task or approve different versions, and nobody could say which one is right.
- **Only the newest versions.** Smaller, but numbers and past views would be wrong. The files of [[D-files-are-a-surface]] already serve who wants only what is true now.
- **The server fills the edges itself.** It would then need the keys to every bucket and repository.

## What would reverse it

- A vault or a bucket cannot keep the dates and numbers of a ledger.
- Teams only ever want the newest facts as files. Then surfaces are enough.
