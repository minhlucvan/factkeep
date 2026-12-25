# Design

## Context

`crates/contract` says what a store does, and the shared suite tests it. This design covers what is special to a file that several programs use and that can be cut off at any moment.

## Goals / Non-Goals

**Goals:** nothing reported as committed is lost; no reader sees half a commit; ordinary use by several programs never shows a lock error.

**Non-Goals:** many commits a second; one handle answering several reads at once. Open a handle per thread for that.

## The file

| Part | Holds | Why |
| --- | --- | --- |
| `commits` | number, recorded date | A date finds its commit in one index step |
| `versions` | key, version, commit, the fact as JSON | A unique index on key and commit finds a fact as of any commit in one step |
| `first_versions` | an index of version 1 of each key | Listing walks keys and never their versions |
| Triggers | refuse update, delete, replace and out-of-order adds | History is protected from other tools too |
| `application_id`, `user_version` | the mark and the format number | Other files and newer formats are recognised |

The fact is stored as the contract's own JSON, so its shape has one home.

## Decisions

- **Write-ahead log.** Readers and the writer do not block each other, and a commit is one append. Rejected: the default rollback journal, where a reader can stop a writer. The price is two side files, `-wal` and `-shm`, while the store is open, and no network drives. Reverse it if people need network drives.
- **`synchronous = FULL`, and `fullfsync` on macOS.** A commit is on the disk before it is reported. Rejected: `NORMAL`, which is faster but can lose the newest commits in a power cut, after an agent was told they were saved. Without `fullfsync`, macOS may leave them in the drive's own cache. Reverse it if commit speed matters more than the last few commits; it would then be a setting.
- **Writes take the write lock first (`BEGIN IMMEDIATE`).** The expected versions are checked under the lock, so nothing can move between the check and the write. Rejected: starting as a reader, which fails with a lock error when two of them turn into writers.
- **Wait up to 30 seconds for the lock.** A commit takes milliseconds, so a longer wait means something is stuck. The error then says so.
- **One read, one transaction, one small query per key.** This gives one moment in time with no limit on the number of keys. Rejected: a long `IN` list, which meets SQLite's limit on variables; and a temporary table, which writes in order to read.
- **A scope is two ranges:** the key itself, and everything from `scope/` up to `scope0`, because `0` follows `/`. Rejected: `LIKE`, where `_` matches any letter.
- **The mark is checked before anything is written.** Turning on the write-ahead log changes the file, so it comes after. The format is checked again in every transaction, because a newer program may upgrade a file that is open.
- **The file is created by us, not by SQLite,** with owner-only rights. SQLite gives its side files the same rights. The rights of an existing file are left alone.
- **Every new fact is read back from its JSON before it is written.** `serde_json` writes any depth but reads only about 127 levels. Without this check, one deep fact would make its key unreadable for ever. Rejected: no depth limit when reading, which can overflow the stack.

## Risks / Trade-offs

- [Calls block the thread while the disk works] → the same is true of any file store. A busy async program should call it from a thread meant for blocking work.
- [Copying the file while it is open can miss the newest commits, which are in `-wal`] → close every handle first, or use SQLite's own backup. The documentation of `SqliteStore` says so.
- [Someone who can write to the file can remove the triggers] → they stop mistakes, not attackers.
- [The file is deleted or replaced while it is open] → SQLite keeps writing to the old one. Not detected.

## Open Questions

None.
