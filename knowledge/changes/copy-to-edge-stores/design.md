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

### A copy that is killed

A vault writes notes, and then lets Git commit them. A program that was killed between the two left notes without a commit, and the next copy would have refused them as somebody's edit. So the vault now writes down in `factkeep-writing.json`, in the folder of Git, what it is about to write. The next program that uses the vault reads it. If the commit is not there, it takes the notes back, but only those that still are what was written.

A killed program can leave a Git behind that still commits. So Git gets the lock of the vault, and the next program waits until that Git is gone too.

### What the first copy needs

**A place without any commit.** A vault never gives a commit an earlier date than the one before. One commit from today, even of a README, would give all facts of last month the date of today.

**A folder that is the top of its repository.** In a folder inside a repository, a push would send the commits of other people too.

## SQLite

The copy is the same code, because it uses only the calls that every store has. Three things differ:

- **To open a database makes its file.** So before the yes, and before the first look at the server is done, the command compares with an empty store in memory. Only then it makes the file.
- **Dates are exact,** because SQLite keeps milliseconds.
- **`--push` is refused,** because there is no branch. Whoever wants to share the facts makes a copy in Git.

SQLite writes the facts and the progress in one transaction, so a killed program leaves all of a commit or nothing.

## What the command checks each time

Before it writes, it looks whether each commit at the edge wrote its own version of `sys/edge`, whether there is a later one, whether a note was edited or deleted, and whether the last copied commit is still the same on the server. The last one finds a server that was set up again from an old backup. It does not compare older commits each time: someone who rewrites the history of the branch is found only if the numbers or the last commit no longer agree.

A push names the exact commit that was checked, so a commit that someone adds in between is not sent.

## What a reader must know

- **A copy can be behind.** `sys/edge` says up to which commit and date it goes, and `factkeep check` at the edge shows it.
- **Approval is a decision beside the note.** `factkeep` shows it at the edge. Someone who only opens the Markdown sees the status that the writer gave.
- **Sources outside the scope are missing.** The edge names them with their version and says that they are not here. It does not say that they are wrong, and does not call a fact stale because of them. A view by public date leaves such a fact out.
- **The rights of the server end at the edge.** Whoever can open the repository, database or bucket reads all of it, with every old version. What was pushed cannot be called back. The command says so before the first copy.

## Looked at instead

- **The server on top of Git, S3 or Postgres.** Every claim and lock would wait for that store. One ledger on one disk is simple, and its speed is measured.
- **Stores of equal rank that merge.** Two places could then give the same task or approve different versions, and nobody could say which one is right.
- **Only the newest versions.** Smaller, but numbers and past views would be wrong. The files of [[D-files-are-a-surface]] already serve who wants only what is true now.
- **The server fills the edges itself.** It would then need the keys to every bucket and repository.

## What would reverse it

- A vault or a bucket cannot keep the dates and numbers of a ledger.
- Teams only ever want the newest facts as files. Then surfaces are enough.
