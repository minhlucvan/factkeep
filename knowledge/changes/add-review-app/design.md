# Design

## Context

`add-artifacts` gives the shapes and rules. The app reads a store, asks the core, and writes comments and decisions back. Everything it shows may have been written by a hostile or confused agent.

## Goals / Non-Goals

**Goals:** a person finds what changed and what is weak in under a minute; nothing stored can act; it opens at once and artifacts without the internet.

**Non-Goals:** many users, remote use, offline copies.

## Parts

```text
browser                         crates/review
  one page, one script   ---->  http.rs     one request, one answer, with limits
                                server.rs   who may ask, and what may be sent
  builds every element          view.rs     store + core -> what the page shows
  from text                     change.rs   what differs between two versions
                                act.rs      comment, settle, decide
                                seal.rs     signs and checks what the person did
                                files.rs    large files by hash
```

The page is plain HTML, CSS and JavaScript, built into the program. There is no build step and no framework: the page has two views, and a framework would bring hundreds of packages to review.

## Who may ask

The app listens on 127.0.0.1 only. Each start makes a new secret of 32 random bytes and prints one link, `http://127.0.0.1:<port>/#open=<secret>`. The part after `#` is never sent to a server. The page keeps the secret in this origin's storage, removes it from the address, and sends it as a header with every request for data. Any page can link to the app with a false secret, so the page tries a new one first and keeps it only if the app accepts it.

| Attack | What stops it |
| --- | --- |
| Another website sends a request | It cannot know the secret, and there is no cookie to ride on. `Origin` and `Sec-Fetch-Site` are checked as well |
| A website whose name is pointed at 127.0.0.1 | `Host` must be exactly the app's address. The secret belongs to the real origin |
| Another program on another port of this computer | Browsers share cookies between ports, but not storage. This is why there is no cookie |
| Someone on the network | The app is not reachable from it |
| An agent guesses the secret | 256 bits, compared in constant time |
| A local program sends broken, endless or silent requests | Headers have at most 16 KB, a body at most 100 KB, and a request 10 seconds to arrive. There are at most 64 connections. A new one takes the place of the oldest that has not shown the secret, whether it is silent or does not read its answer, and never of one that is being answered for the person. If all 64 are the person's, the new one is closed. In a flood, a request of the person that is still arriving can be cut off, and so can the first load of the page, which has no secret yet: 10 of 300 in one trial. The person loads the page again. A program that never stops can still slow the app down while it runs |
| A program had the app's port earlier and left a worker in the browser for that address | Use port 0: each start then gets a port that nobody could know. With a fixed port this attack is possible |

Rejected: a cookie. It is simpler, but a dev server that an agent runs on another port would receive it.

## What stored text can do

Nothing but be read.

- The server sends blocks of text, never HTML. The page builds elements from a fixed list and sets their text. A strict content security policy, with trusted types, blocks any script or markup that is not the app's own.
- **Pages made of HTML** open in a frame with an empty `sandbox`, and their response repeats that rule. They get no scripts, forms, pop-ups, storage or network, and cannot reach the app. The page's address is a ticket that works for that one version. The app's own policy stops the frame from moving to another website.
- A `link` tag in a page gets a name that means nothing. The policy stops what it loads, but not that a browser connects early.
- SVG images are shown as an image inside the same kind of frame, because SVG can hold scripts. Other images are shown only if they are PNG, JPEG, GIF or WebP.
- Web images in a document are not loaded: loading one tells its owner that the document was opened. Links show their address, and open only when pressed.
- Characters that reverse the reading direction or have no shape are made visible, and the key always stands beside the title.
- Rejected: scripts in the frame. They could change what is shown after the approval, and browsers do not block every way out of a frame that runs scripts.

## What a person approves is what they saw

An approval covers the whole fact, so the page must not hide a part of it.

- **The version number is not enough.** In a vault, `git commit --amend` changes a version under the same number. So the app names the exact record and the exact sources that it sent, by a digest. The page sends that name back with each decision and comment, and the app refuses if the store holds something else by then. It looks again on every try.
- The status, how the fact is known, when it is true, since when it is public and when to look again stand below the title.
- Changes outside the text are named above it: title, value, text, evidence, sources, status, form and dates. So are changes that look like nothing: `false` that became `"false"`, and a citation that moved to other words. A table says when its rows or columns have another order, and a chart when it is drawn in another way.
- The page says that nothing changed only when the two facts are equal. If they differ and it found nothing to name, or if they could not be compared, it says so.
- Markdown drops some words without a sign, such as the title of a link or a cell beyond the last column. The page lists the words of the source that it does not show. The parser says which part of the source each shown word came from, and everything else is looked at. So a word that is shown in one place cannot cover for a hidden one. It does not list the language of a code block.
- "Everything that is stored" shows the fact as it is in the store, and every cut names itself.
- **Known gap:** a page made of HTML can hide words with its own styles. The page does not find those. Changes to the source are shown, and the source is under "Everything that is stored".

## Forged approvals

| Someone who can | Can they forge an approval? |
| --- | --- |
| Write facts through the command line, MCP or an SDK | No. The app shows the record as "not confirmed" and ignores it |
| Give the person's name as the writer, or commit to a vault with Git under that name | No. A name is a claim. It is shown with "Says it is by", apart from decisions, and the app never reads it to decide anything |
| Edit the store's files, but not read the seal key | No. They also cannot change an artifact, or a fact it rests on directly, after it was approved: the seal covers their content |
| Copy an old, real approval | No. The seal covers the store, the artifact, its version, and the position of the decision in its history |
| Run programs as the same person, with no sandbox | **Yes.** They can read the key file, read the app's memory, or press the button in a browser |

The last row cannot be closed by a program on one computer where the agent and the person are the same user. A seal proves "someone who could read this key", and not "a human". To make it mean more, run agents as another user or in a sandbox that cannot read the key file. A passkey that needs a finger is the next step, and it still needs a safe place for the public key.

How it works: a key of 32 random bytes in a file that only its owner can read, outside the store and the repository. The app refuses a key file that is a link, that belongs to another user, that others can read, or that lies in a folder where others can write. The app adds an HMAC-SHA256 over the name of the store, the review's key, its version, its content, and the key, version and content of the artifact. An approval also covers a digest of each fact that the artifact rests on directly. If one of those is changed in place, the approval no longer counts. A refusal and a comment do not cover them: otherwise an agent could end a refusal by changing a source. The app counts the newest decision whose seal is right. If later ones exist, it says how many were ignored.

A comment that an agent wrote is shown as "Not confirmed". Settling it writes a record of the person's own, without the agent's words. The person's own comments are always shown, however many the agents write.

If the key file is lost, or the store is opened on another computer, old approvals show as not confirmed. The records remain. Someone who can write to the store can also delete records from its files; keeping the store in Git shows that.

## What the person sees

1. **Home.** Artifacts that wait for you, artifacts that agents must fix, artifacts that no longer hold, and approved artifacts. Below them, facts that need attention.
2. **An artifact.** The text at reading width, and beside it the state, the decision and the comments. On a phone the second part is below, with the decision always in reach.
3. **A place.** Press a cited number, or any cell or passage: its source, value, version, dates, evidence and whether it still holds, and a box for a comment.
4. **Changes.** On a new version the app marks what changed since the last version the person decided on, or else since the version before.

Approving names the exact version on the button. If a newer version arrives meanwhile, the store refuses the decision and the page says so. An artifact that rests on moved facts cannot be approved; it can be refused or commented on.

The page asks every few seconds whether there is something new and then offers it. It never swaps text under the reader.

## What cannot be read

A person can edit a vault by hand, so one note can be broken while the rest is fine. The store then names every fact that it cannot read. The app reads the others, and shows those with the fix at the top of the first page and beside each artifact that rests on them. The words come from files, so they are shown as text like all the rest.

- An artifact with such a source cannot be approved, because nobody knows whether it holds. It can be refused or commented on.
- If the decision itself cannot be read, no new one is written: the app would not know what it replaces.
- A removed fact is different: its history can be read, but it is gone. The app says so.
- **Known gap:** a vault also finds mistakes in notes that are no facts, such as a status with a typing error. Those are not part of the store contract. `factkeep check` lists them, and here the fact is shown as gone.

## Large artifacts

Rows and paragraphs are drawn in parts as the reader scrolls. An artifact above 8 MB, or one that would grow above 32 MB when it is read, is not drawn: its size and a download are offered. A chart shows up to 2,000 rows, and a document up to 50 charts. Comparing two versions stops after a second and then shows whole paragraphs as changed.

## Starting it

`factkeep review` calls this, from `crates/cli/src/review.rs`:

```rust
let app = factkeep_review::start(store /* Arc<impl Store> */, Options { port, by, store, utc_offset, seal_key, files })?;
println!("{}", app.link());
app.wait();
```

| Option | What the command gives |
| --- | --- |
| `port` | 0, a free port. A fixed port would keep the address of an artifact the same, but see "Who may ask" |
| `by` | The person's name, shown beside their comments and written as the person on each of their commits. It must pass `Author::fits` |
| `store` | The real path of the store, after links are followed. No other store has it, and nothing must be kept. If the store moves, its approvals stop counting. Rejected: a name kept in the store, because an agent could copy it to another one |
| `utc_offset` | Minutes ahead of UTC: `store.utc_offset()?`, or else that of the project |
| `seal_key` | `factkeep/seal` in `$XDG_CONFIG_HOME` or `~/.config`, and in `%APPDATA%` on Windows |
| `files` | The folder of large files, if there is one |

The command refuses to start when its output is not a terminal, before it makes a key. Not built: MCP must never offer the app or its link, and writes below `sys/reviews/*/decision` could be refused with a message that names the app. These stop mistakes, not attacks: an agent can make a terminal of its own.

## Decisions

- **Blocks of text instead of HTML from the server.** Rejected: sending cleaned HTML. A cleaner is a list of known tricks; text has none.
- **Our own small HTTP reader.** The first build used `tiny_http`. Any local program could end it with one false length, or stop it by never reading an answer, and it has no limits to set. The page needs one request and one answer per connection, which is about 200 lines. Rejected: an async server, which brings some fifty crates.
- **The seal key is a file.** Rejected for now: the system's key store, because each system differs and an agent with the same rights can ask it too.
- What would reverse these: a hosted app for several people. That needs sign-in, and a different server.

## Outside crates

| Crate | Licence | Why |
| --- | --- | --- |
| `similar` | Apache-2.0 | Compares two versions, with a time limit |
| `hmac`, `sha2` | MIT or Apache-2.0 | The seal, and the hash of large files |
| `getrandom` | MIT or Apache-2.0 | Random bytes from the system |
| `base64` | MIT or Apache-2.0 | Small files are kept as text in a value |
| `pollster` | Apache-2.0 or MIT | Calls the async store. Already used here |

`serde`, `serde_json` and `thiserror` are already used here too.

## Risks / Trade-offs

- [HTTP is easy to read wrongly] → the reader refuses all that is unusual instead of guessing, nothing stands between it and the browser, and its tests send broken requests.
- [A page asks the person to do something, such as "press approve"] → the frame has a visible border and label, and the buttons are outside it.
- [The secret stays in the browser's storage] → it stops working when the app stops.
- [Reading every fact for the home page] → fine for thousands. Measure before making it cleverer.
