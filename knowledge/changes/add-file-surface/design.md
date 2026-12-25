# Design

## Context

`render-reports` fills one template with a few facts. Here there is no template: many facts take one regular shape. Both write files that follow from stored versions.

## Goals / Non-Goals

**Goals:** a reader who knows nothing of Factkeep gets the right value and sees when not to trust it. **Non-Goals:** a template language, and a second place to edit facts.

## Decisions

- **A surface is named in the project file,** with a scope, a shape and a path. So it is reviewed like other settings, and works for every store. Rejected: a fact that describes it, because a store should not decide which files on a computer are written.
- **What is stale is said in the file,** in words and beside the value. Leaving stale facts out would hide them, and a file without the mark would be worse than no file.
- **Time alone changes no file.** A file shows the date to look again, and not "is due", because that would become wrong while nobody writes. The same versions always give the same bytes.
- **Each surface says up to which commit it goes.** One small index file per surface names the commit and lists the files, so that a change of one fact does not rewrite the others.
- **Files are written after the commit,** each under another name first. If that fails, the facts are stored, the command says so, and the next run writes the files.
- **Read only at first.** An edit by hand is kept and named, as for reports. Taking it back as a proposal comes later, because it must find out what the person meant.
- **Output stays inside the project,** never through a symbolic link, and never into the vault, where our own files would be read as notes.
- **A surface shows a whole scope to everyone who can open the folder.** So it is made from one store only, and a store holds one account. See [[D-accounts-stay-separate]].
- **Text from facts stays data:** escaped in Markdown, and never a formula in CSV.

## How it is judged

The checker adds an arm to its second evaluation before it is run: agents that read files made by Factkeep, with the short guide of `guided` and no word about Factkeep. Against `guided`:

- as many right answers, and no more read;
- fewer outdated answers after a source has changed, in the cases with many sessions and many writers.

If the second is not shown, we say that the files are a convenience and nothing more.

## Risks / Trade-offs

- [A person edits a note in the vault without Factkeep, and the files are behind] → the index names the commit, and `check` says that a surface is behind.
- [Making thousands of files after each write is slow] → only what the write can have changed is made again. To be measured with 3,000 facts.
- [An agent edits a made file and thinks that the fact is changed] → the first line says that the file is made and how to change the fact.
