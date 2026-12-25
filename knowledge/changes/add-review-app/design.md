# Design

## Context

`add-works` gives the shapes and rules. The app reads a store, asks the core, and writes comments and decisions back. Everything it shows may have been written by a hostile or confused agent.

## Goals / Non-Goals

**Goals:** a person finds what changed and what is weak in under a minute; nothing stored can act; it opens at once and works without the internet.

**Non-Goals:** many users, remote use, offline copies.

## Parts

```text
browser                         crates/review
  one page, one script   ---->  server.rs   who may ask, and what may be sent
  builds every element          view.rs     store + core -> what the page shows
  from text                     change.rs   what differs between two versions
                                act.rs      comment, settle, decide
                                seal.rs     signs and checks what the person did
                                files.rs    large files by hash
```

The page is plain HTML, CSS and JavaScript, built into the program. There is no build step and no framework: the page has two views, and a framework would bring hundreds of packages to review.

## Who may ask

The app listens on 127.0.0.1 only. Each start makes a new secret of 32 random bytes and prints one link, `http://127.0.0.1:<port>/#open=<secret>`. The part after `#` is never sent to a server. The page keeps the secret in this origin's storage, removes it from the address, and sends it as a header with every request for data.

| Attack | What stops it |
| --- | --- |
| Another website sends a request | It cannot know the secret, and there is no cookie to ride on. `Origin` and `Sec-Fetch-Site` are checked as well |
| A website whose name is pointed at 127.0.0.1 | `Host` must be exactly the app's address. The secret belongs to the real origin |
| Another program on another port of this computer | Browsers share cookies between ports, but not storage. This is why there is no cookie |
| Someone on the network | The app is not reachable from it |
| An agent guesses the secret | 256 bits, compared in constant time |

Rejected: a cookie. It is simpler, but a dev server that an agent runs on another port would receive it.

## What stored text can do

Nothing but be read.

- The server sends blocks of text, never HTML. The page builds elements from a fixed list and sets their text. A strict content security policy, with trusted types, blocks any script or markup that is not the app's own.
- **Pages made of HTML** open in a frame with an empty `sandbox`, and their response repeats that rule. They get no scripts, forms, pop-ups, storage or network, and cannot reach the app. The page's address is a ticket that works for that one version. The app's own policy stops the frame from moving to another website.
- SVG images are shown as pages, because SVG can hold scripts. Other images are shown only if they are PNG, JPEG, GIF or WebP.
- Web images in a document are not loaded: loading one tells its owner that the document was opened. Links show their address, and open only when pressed.
- Hidden characters that reverse the reading direction are made visible, and the key always stands beside the title.
- Rejected: scripts in the frame. They could change what is shown after the approval, and browsers do not block every way out of a frame that runs scripts.

## Forged approvals

| Someone who can | Can they forge an approval? |
| --- | --- |
| Write facts through the command line, MCP or an SDK | No. The app shows the record as "not confirmed" and ignores it |
| Edit the store's files, but not read the seal key | No. They also cannot change a work after it was approved: the seal covers its content |
| Copy an old, real approval | No. The seal covers the work, its version, and the position of the decision in its history |
| Run programs as the same person, with no sandbox | **Yes.** They can read the key file, read the app's memory, or press the button in a browser |

The last row cannot be closed by a program on one computer where the agent and the person are the same user. A seal proves "someone who could read this key", and not "a human". To make it mean more, run agents as another user or in a sandbox that cannot read the key file. A passkey that needs a finger is the next step, and it still needs a safe place for the public key.

How it works: a key of 32 random bytes in a file that only its owner can read, outside the store and the repository. The app adds an HMAC-SHA256 over the review's key, its version, its content, and the key, version and content of the work. The app counts the newest decision whose seal is right. If later ones exist, it says how many were ignored.

If the key file is lost, or the store is opened on another computer, old approvals show as not confirmed. The records remain. Someone who can write to the store can also delete records from its files; keeping the store in Git shows that.

## What the person sees

1. **Home.** Works that wait for you, works that agents must fix, works that no longer hold, and approved works. Below them, facts that need attention.
2. **A work.** The text at reading width, and beside it the state, the decision and the comments. On a phone the second part is below, with the decision always in reach.
3. **A place.** Press a cited number, or any cell or passage: its source, value, version, dates, evidence and whether it still holds, and a box for a comment.
4. **Changes.** On a new version the app marks what changed since the last version the person decided on, or else since the version before.

Approving names the exact version on the button. If a newer version arrives meanwhile, the store refuses the decision and the page says so. A work that rests on moved facts cannot be approved; it can be refused or commented on.

The page asks every few seconds whether there is something new and then offers it. It never swaps text under the reader.

## Large works

Rows and paragraphs are drawn in parts as the reader scrolls. A work above 8 MB is not drawn: its size and a download are offered. Comparing two versions stops after a second and then shows whole paragraphs as changed.

## Starting it

The command line calls this for `factkeep review`:

```rust
let app = factkeep_review::start(store /* Arc<impl Store> */, Options { port, by, seal_key, files })?;
println!("{}", app.link());
app.wait();
```

| Option | Suggested value |
| --- | --- |
| `port` | 4517, so that the address of a work stays the same. 0 takes any free port |
| `by` | The person's name, shown beside their comments |
| `seal_key` | A file in the user's own settings folder. Never inside the store or the repository |
| `files` | The folder of large files, if there is one |

The command line should also: open the link only when a person is at a terminal, never offer the app or its link through MCP, and refuse agents' writes below `reviews/*/decision` with a message that names the app. These stop mistakes, not attacks.

## Decisions

- **Blocks of text instead of HTML from the server.** Rejected: sending cleaned HTML. A cleaner is a list of known tricks; text has none.
- **A blocking server with a few threads.** One person uses it. Rejected: an async server, which brings some fifty crates.
- **The seal key is a file.** Rejected for now: the system's key store, because each system differs and an agent with the same rights can ask it too.
- What would reverse these: a hosted app for several people. That needs sign-in, and a different server.

## Outside crates

| Crate | Licence | Why |
| --- | --- | --- |
| `tiny_http` | MIT or Apache-2.0 | HTTP parsing is easy to get wrong. It has four small dependencies and no async runtime |
| `similar` | Apache-2.0 | Compares two versions, with a time limit |
| `hmac`, `sha2` | MIT or Apache-2.0 | The seal, and the hash of large files |
| `getrandom` | MIT or Apache-2.0 | Random bytes from the system |
| `base64` | MIT or Apache-2.0 | Small files are kept as text in a value |
| `pollster` | Apache-2.0 or MIT | Calls the async store. Already used here |

`serde`, `serde_json` and `thiserror` are already used here too.

## Risks / Trade-offs

- [`tiny_http` changes rarely] → it is used for a small part of HTTP, on one computer, behind our own checks. The server is one file and can be replaced.
- [A page asks the person to do something, such as "press approve"] → the frame has a visible border and label, and the buttons are outside it.
- [The secret stays in the browser's storage] → it stops working when the app stops.
- [Reading every fact for the home page] → fine for thousands. Measure before making it cleverer.
