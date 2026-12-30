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
- **The address for bytes** holds for one key, one document, one size and ten minutes. It gives no right to read, and stands in no log. More [below](#the-address-that-takes-bytes-once).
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

## The address that takes bytes once

Over MCP, `push` takes one document with `file`, its name and size, in place of the text. It writes nothing and gives the path `/v1/bytes`, a secret and the time when it ends. The agent sends the file there from its shell. Over HTTP nothing is new: whoever has a key uses `PUT /v1/files/{sha}` and `push`.

**What it holds,** only in the memory of the server, by the SHA-256 of the secret: the key by its id, the space, the name and the running copy, the document with the version seen or that nothing stood there, the name of the file, its exact size, the title, the sources with their versions, the claim if there is one, and when it ends. Never `done`. So no backup and no past view can hold it, and a restart ends all of them.

**What happens when bytes come:**

1. It is taken out under one lock, so one of two wins. It is used up from here, also if the line breaks.
2. The key is asked for again, with its role of now and whether the agent is out. The same once more after the last byte.
3. The bytes go into the folder for unfinished files. It ends at the first byte too many, after 20 seconds without a byte, and when the ten minutes are over. They are over as soon as one of two clocks says so: the steady one can stand still while the computer sleeps, and the one on the wall can be set.
4. An address without a task ends if its agent holds one now, because the page would be lost for that task. A claim is followed to its number of now, because each push of its holder counts it up. Whoever gave it back and claimed it again holds a new one, and the file is refused.
5. The whole push is tried while the file has no name yet. If it is refused, the unfinished file goes.
6. The file gets its name, and the same push as at every other door writes it. The look for keys was in step 5, at the same bytes. A small text becomes a page, as with `artifact put`, and then no file is kept.

**What it says and does not say:**

- **The secret stands in the header, never in the path,** so it is in no log of a proxy and in no Referer.
- **No answer names a host.** The server does not know its own address, and a header that says one can be false. The agent puts the path behind the server that it talks to already.
- **The command has the fixed word `FILE`,** and the name of the file stands apart. It reads the header from its input, `curl -T FILE -H @-`, so the secret is not in the list of programs. A name with a path or with signs that nobody sees is refused.
- **A refusal here says the reason and quotes nothing,** not the page, a task, a lock or what looked like a password. Whoever has the address has no right to read.
- **Used, too late and never there** get the same answer.
- **The log names the space and the holder** of an address that was used or refused, never the secret or its hash. It names nobody if the address was gone, or if the sender left before the answer.

**The limits:**

- 8 open or in use for each key, and 32 for a person with all their agents and computers.
- Asking again for the same document ends the older address only for the same key and the same running copy, if that copy says which it is, and never one that takes bytes just now.
- 16 uploads at the same time on the whole server, and together at most four times the largest file. Who comes when it is full is told to try again, and their address is not used up.
- Half of both for one person with all agents and computers, or for an agent that belongs to nobody. It counts the name in its space, so more keys or addresses give no more. Decided by the lead on 30 December 2026.

**What stays open, and is accepted:**

- **A file without a version.** If somebody changes the page between 5 and 6, the push is refused and the file keeps its name in the folder. `PUT /v1/files` leaves the same after each refused push today. It is not removed, because another push may name the same bytes just then, and a backup counts on it that no named file goes. No document names it. Whoever has a key of this space and knows the SHA-256 of all its bytes can get it with `GET /v1/files/{sha}`, as every other file of the space. Nobody else can.
- **The secret stands in the answer of MCP,** so also in what the agent's own program keeps of its conversation. It works once and for ten minutes.
- **Two who work together can take all places,** and so can one person who is in two spaces of the same server, for up to ten minutes. No address is lost by that. The same name in two spaces can be two people, so it is not counted together.
- **An agent behind our wall cannot use it.** It reaches only its proxy, and that passes on only the model and `/mcp`. All else gets 403. This was read in the code and not tried. No wall was opened for it.

## Office files in a folder that is kept in step

Until now such a folder held them back, and the person who approved its rule was told so. A file must never leave a computer under a yes that said it stays. So the rule says it: `Folder` has `office`, and a person approves that rule. Decided by the lead on 29 December 2026.

- **It is written only when it is true.** So every rule of before stays readable for an older program.
- **An older program refuses a rule with it,** because `Folder` refuses words that it does not know. It stops keeping that folder in step and says why. So all programs come first.
- **What was found in a file is remembered** by its hash and the version of the program, beside the index on that computer. A round reads every file each time, and to look into Office files takes long.

**Rejected:** letting them in under the old rule. It needs no new word, and breaks what the person was told.

**Rejected:** a tool for each kind of file. An agent would pay for ten descriptions in each conversation, and choose the wrong one.

**What would reverse it:** in the trial of task 3.1 our way needs more than a quarter more calls or tokens than Claude artifacts for the same work. Then we look at the answers and the guide before the release.
