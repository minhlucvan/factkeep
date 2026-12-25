# Design

## Context

`render-reports` fills one template with a few facts. Here there is no template: many facts take one regular shape. Both write files that follow from stored versions.

## Goals / Non-Goals

**Goals:** a reader who knows nothing of Factkeep gets the right value and sees when not to trust it. **Non-Goals:** a template language, and a second place to edit facts.

## Decisions

- **A surface is named in the project file,** as `[[surface]]` with a `path` and, if it is not everything, a `scope`. The path says the shape: `.csv`, `.json`, `.md` for one page, and a folder for one page for each part of the keys. So it is reviewed like other settings, and works for every store. Another ending is refused with the list. Two formats can one day have the same ending, so the name `shape` is kept free for a setting that says which. Rejected: a fact that describes it, because a store should not decide which files on a computer are written.
- **What is stale is said in the file,** in words and beside the value. Leaving stale facts out would hide them, and a file without the mark would be worse than no file.
- **Time alone changes no file.** A file shows the date to look again, and not "is due", because that would become wrong while nobody writes. The same versions always give the same bytes.
- **One index for the whole project,** `.factkeep.files.json` beside the project file. For each surface it names the newest commit that its files show, and for each file a hash. Rejected: one index per surface, which puts a second file beside every table and forgets the files of a surface that was removed.
- **The commit in the index is the newest one that can be seen in the files,** counting what the facts rest on. So a write elsewhere changes nothing. Whether a surface is behind is not judged by that number: `check` makes the files in memory and compares. That also holds when the history of a vault is rewritten.
- **A file is ours if its bytes have the hash in the index,** or are what we would write now, or if it is empty. Rejected: making old versions again, because a newer Factkeep may write them differently, and then every file would look edited. An index that someone changed can never make us overwrite a file that does not match it. Before writing, the index gets the coming hash of a file beside its old one, so a run that is stopped does not make our files look edited. If the index cannot be read, for example after a merge with a conflict, every hash that still stands in it counts. If it is gone, only files that are right already are taken over.
- **One lock for all files of a project,** `.factkeep.lock`. The facts are read after it is taken, so the last writer always shows every fact.
- **The mark stands before the value,** as in `price/a: **STALE because of price/b:** 300`, so that a long value or a cut line cannot hide it. `status` means the same everywhere in Factkeep: what was stored. So a `supported` fact can be stale.
- **JSON is the shape of the MCP tool `get`,** so that we promise no third format: `{"facts": [...]}` with one flat object on each line. Left out are who wrote it and when, because that is no help to a reader, and the reason `due`, because it depends on the day. The date itself is there. As in `get`, `attention` holds only what `status` does not say. So a value can be used if `status` is `supported` and there is no `attention`.
- **CSV begins with** `key`, `value`, `unit`, `status`, `attention`, `version`, `source`, `rests_on`, `valid_from`, `valid_until`, `due`, `text`. A new column comes after the last, so that a sheet that counts columns goes on working. `attention` says every reason in words, also that a fact is proposed or wrong, so an empty cell means that nothing speaks against the value.
- **Special characters are not escaped but shown as code.** A word that Markdown would act on stands between backticks. So an agent that copies an address or a name copies it exactly.
- **Files are written after the commit,** each under another name first. If that fails, the facts are stored, the command says so, and the next run writes the files.
- **Read only at first.** An edit by hand is kept and named, as for reports. Taking it back as a proposal comes later, because it must find out what the person meant.
- **Output stays inside the project,** never through a symbolic link, and never as Markdown into the vault, where our own pages would be read as notes. CSV and JSON may stand there: a vault reads only Markdown, and commits only the notes it wrote. Without this, a vault that is the whole project could have no tables.
- **Facts below `sys/` are shown only by a surface whose scope is there.** They are about Factkeep and not about the work, so nobody should meet them by surprise. The key alone decides, not how a value looks.
- **The index has a `format` number.** A higher one than we know stops everything before a file is touched, because misreading it could cost an edit. The files themselves have no number: they can only grow, by new names in JSON and new columns at the end of CSV.
- **A surface is not stored and not approved.** It follows the facts and has no version of its own. A report from a template is a work, so it is both. They may share the code that makes text safe and writes files, and nothing that decides what was approved.
- **A surface shows a whole scope to everyone who can open the folder.** So it is made from one store only, and a store holds one account. See [[D-accounts-stay-separate]].
- **Text from facts stays data:** escaped in Markdown, and never a formula in CSV.

## How it is judged

The checker adds an arm to its second evaluation before it is run: agents that read files made by Factkeep, with the short guide of `guided` and no word about Factkeep. Against `guided`:

- as many right answers, and no more read;
- fewer outdated answers after a source has changed, in the cases with many sessions and many writers.

If the second is not shown, we say that the files are a convenience and nothing more.

## Risks / Trade-offs

- [A person edits a note in the vault without Factkeep, and the files are behind] → the index names the commit, and `check` says that a surface is behind.
- [Making thousands of files after each write is slow] → all are made in memory, which is simple and cannot miss one, and only those that differ are written. With 3,000 facts and three surfaces, `check` takes 0.43 seconds at most, and the gate is two.
- [Clones that share the made files but not the index] → files that differ look like someone else's, and are named. The guide says to commit both or neither, and to let Git not mix the lines of made files.
- [An agent edits a made file and thinks that the fact is changed] → the first line says that the file is made and how to change the fact.
