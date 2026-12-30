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
- **A refusal because somebody was faster** carries what `what_differs` says, for each page that moved. It is made only for whoever may read both versions, and only after the push was refused, because it can open two files. It stands in the words of the refusal, so that every door shows it, and names at most three pages.
- **What nobody can look into** (macros, a PDF, a file with a password): put in by a person, it is kept and carries a clear mark. Put in by an agent, it is kept too, waits for a yes as always, and the mark says why to look twice. Kept in step from a folder, it stays in the folder.
- **Office files are read on a thread that may wait,** and "busy" is an answer to try again in some seconds.

## Who is asked what a document rests on

Only MCP asks it, for a new document without a task. The command line and HTTP do not, so whoever puts a file in by hand goes on as today. The owner decided on 30 December 2026 that the command line need not ask.

**The cost:** an agent that uses the command line or HTTP can leave the sources out too, and nobody is told that they are missing. Such a document is not found when one of its sources changes.

## Office files in a folder that is kept in step

Until now such a folder held them back, and the person who approved its rule was told so. A file must never leave a computer under a yes that said it stays. So the rule says it: `Folder` has `office`, and a person approves that rule. Decided by the lead on 29 December 2026.

- **It is written only when it is true.** So every rule of before stays readable for an older program.
- **An older program refuses a rule with it,** because `Folder` refuses words that it does not know. It stops keeping that folder in step and says why. So all programs come first.
- **What was found in a file is remembered** by its hash and the version of the program, beside the index on that computer. A round reads every file each time, and to look into Office files takes long.

**Rejected:** letting them in under the old rule. It needs no new word, and breaks what the person was told.

**Rejected:** a tool for each kind of file. An agent would pay for ten descriptions in each conversation, and choose the wrong one.

**What would reverse it:** in the trial of task 3.1 our way needs more than a quarter more calls or tokens than Claude artifacts for the same work. Then we look at the answers and the guide before the release.
