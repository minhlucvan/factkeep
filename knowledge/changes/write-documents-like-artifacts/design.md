# Design

```text
read  reports/may                         version 3, Excel, sheets May and June, one chart
read  reports/may  part May!A1:C20        the cells
edit  reports/may  saw 3  May!B7 = 443    version 4: B7 was 440 and is 443. Waits for a yes
edit  shop/map     saw 2  file app.js  "zoom = 2" -> "zoom = 3"
put   shop/terms   terms.docx  rests on policies/shipping@4
```

- **`saw` is always there for a change.** If somebody was faster, nothing is written, and the answer says what changed since, so that the agent can go on in one more call.
- **An edit that does not fit says why and shows the nearest place,** as `artifact edit` does today.
- **The address for bytes** holds for one key, one document, one size and ten minutes. It gives no right to read, and stands in no log.
- **The same checks as for every other way in:** keys and passwords, kinds, rights, scopes, locks and mandates. In an Office file also the words in comments and charts are looked at for keys. A part that cannot be read is named.

## The doors, before they are built

| | Over HTTP | Command line | MCP |
| --- | --- | --- | --- |
| The card, or one part | `POST /v1/team/read` with `key`, `version`, `file`, `part` | `artifact read KEY [PART] [--file NAME]` | `read` gets `part` |
| Edits | `POST /v1/team/push`, whose `edits` take a cell, a slide and a file too | `artifact edit KEY`, with `--cell` and `--file` | `push` gets `edits` |
| A whole document | `POST /v1/team/push`, as today | `artifact put KEY PATH`, as today | `push` without a claim |

- **No new tool in MCP.** `read` and `push` are known, and the words of a third and a fourth tool have no room below 10,000 characters. This takes back the three calls named in the proposal. The trial of task 3.1 shows whether agents find it.
- **One route is new,** `read`. `push` stays the only way to write, so that rights, scopes, locks, mandates and drafts are checked in one place.
- **A refusal because somebody was faster** carries what `what_differs` says, for each page that moved. It is made only for whoever may read both versions, and only after the push was refused, because it can open two files.
- **What nobody can look into** (macros, a PDF, a file with a password): put in by a person, it is kept and carries a clear mark. Put in by an agent, it is kept too, waits for a yes as always, and the mark says why to look twice. Kept in step from a folder, it stays in the folder.
- **Office files are read on a thread that may wait,** and "busy" is an answer to try again in some seconds.

## Office files in a folder that is kept in step: open

Today such a folder holds them back, and the person who approved its rule was told so. If a new program let them in, files would leave that computer without a yes. Two ways:

1. **The rule says it.** `Folder` gets `office`, which is false if it is not there. Whoever wants the files hands in the rule again, and a person approves it. A program of an older version cannot read such a rule, because `Folder` refuses fields that it does not know. So all programs of a space must be new first.
2. **They come in under the old rule.** It needs no new field, and breaks what the person was told.

The plan is the first. Whichever it is, a file with a key, with macros or with a part that nobody can look into stays in the folder. A round reads every file each time, so what was found in an Office file is remembered by its hash and the version of the program. A page never writes an Office file back.

**Rejected:** a tool for each kind of file. An agent would pay for ten descriptions in each conversation, and choose the wrong one.

**What would reverse it:** in the trial of task 3.1 our way needs more than a quarter more calls or tokens than Claude artifacts for the same work. Then we look at the answers and the guide before the release.
