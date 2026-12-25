# Design

## Context

This store writes into people's own notes and repositories. Where a feature and safety pull apart, safety wins.

## Goals / Non-Goals

**Goals:** existing notes work without changes; no write can harm other work; 3,300 notes and 500 commits feel instant. **Non-Goals:** merging, pushing, watching files, and general YAML.

## Decisions

- **Git runs as a program.** No shell, fixed arguments, NUL between names, one `git log` and one `git cat-file --batch` per load. Rejected: a Git library, which skips the person's hooks, filters and signing. Reverse it if starting Git becomes the slowest part.
- **A commit is `git commit --only`.** Git then holds its own lock, runs the hooks and leaves other staged work alone. New files are first marked with `git add --intent-to-add`; on failure that mark is removed. Rejected: a private index, because a crash after the commit would leave the person's index ready to undo it. The settings we pass to Git for reading are not passed to a commit, since hooks would inherit them.
- **Commits are counted on the first-parent line, limited to the folder.** Rejected: every commit, because a side branch's numbers would shift when merged. Rewriting history by hand changes the numbers. The recorded date is the committer date, never earlier than the one before, and our own is rounded up to a whole second.
- **A version is a change of the fact, not of the file.** Editing a tag adds none. This follows "the same fact adds no version". Links keep the versions they had, so a tag edit or a formatter never makes a stale fact look fresh.
- **A linked source that is not a fact has version 0.** Nothing ever has version 0, so the fact counts as stale and is left out of public views. Rejected: dropping the link, which would hide the gap.
- **An unreadable fact is an error, not an absence.** `scan` lists it and reading it names the file and the fix. Rejected: leaving it out, because nobody would notice. In `history`, commits during which a key was unreadable add no version.
- **Uncommitted edits block writes that touch or rest on them.** Version 4 on disk can change and still be version 4, so nothing may be built on it yet.
- **An edit keeps the date it was first seen**, for as long as the store is open and the edit is the same. Callers read twice to see that nothing moved, and a date that followed the clock would look like a change.
- **The lock is a file in the Git folder.** Readers of the latest view share it, so they never see half a commit. Hooks inherit a variable that lets them read without it, or a hook that reads would wait for ever.
- **Git filters are refused.** After writing, and before the commit, the store compares what Git would record with what it wrote. Rejected: storing bytes past the filter, which could put a secret in history.
- **Windows line endings that Git made are kept.** If a note on disk differs from Git's copy only by them, the store changes Git's copy and writes the same with Windows line endings. An edit that is not committed is read as it is on disk, so its text shows them until the commit.
- **Reading never opens a connection.** A copy made with `git clone --filter` lacks old notes, and Git would fetch them. The store turns that off and says to clone in full.
- **No commit without a branch, or during a merge or rebase.** The fact could vanish at the next checkout.
- **A small reader for front matter.** It understands one-line values, lists and lists of small maps, and leaves every other line alone byte for byte. Rejected: a YAML library, which would rewrite people's files. Numbers are read by the standard library, because `serde_json` by default can be off in the last digit.
- **Hidden files and folders are not notes.** Editors keep their own files there.

## Risks / Trade-offs

- [A person commits a source in the milliseconds between our check and our commit] → the new fact names the older version, so it shows as stale. Nothing is lost.
- [A hook changes a note while it is being committed] → the store cannot undo a commit, so it reports what happened and the commit's name.
- [The program is killed between writing and committing] → the note shows as an uncommitted edit, and the store refuses to write to it until a person decides. If Git had already started, it finishes the commit by itself.
- [One bad note makes a call that reads every fact fail] → the message names the file and the fix, and `problems` lists all of them at once.
- [Changing the settings changes how old commits are read] → version numbers can shift. The documents must say so.
