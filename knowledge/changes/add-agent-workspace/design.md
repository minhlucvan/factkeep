# Design

## Decisions

- **The store contract is what travels.** The requests, answers and refusals are serde shapes in `crates/contract`, so the client and the server cannot drift apart. Rejected: a second set of shapes on each side.
- **The client blocks.** One command makes a few requests and ends. `ureq` needs no async runtime. Rejected: `reqwest`, with four times the crates.
- **`rustls` with `aws-lc-rs`, and the certificates of the system.** It agrees on keys that a later quantum computer cannot open, and a company can use its own certificates. It brings the licences ISC and BSD-3-Clause into `deny.toml`. A container without certificates fails until it has them. Rejected: `ring`, which has no such keys, and certificates built into the program, which go out of date.
- **A key belongs to an address that the person named.** The address in a project file or in the folder of a task can come from someone else. There, only a login for exactly that address counts, and never `FACTKEEP_KEY`.
- **It follows no redirect,** or the key could go to another host. `http://` is allowed only to this computer, because the key would cross the network in the clear.
- **A path in `outputs/` is the key of the artifact.** `outputs/reports/weekly.md` is `reports/weekly`. A folder whose name ends in `.folder` is one artifact, so `outputs/site.folder/` is `site`. Rejected: a list of outputs to fill in, which agents forget.
- **A file that was pulled can be changed where it is.** The push then adds a version to that artifact. A new file in `inputs/` is not sent, but named.
- **Facts and new tasks are two files,** `facts.json` and `next.json`, in the shapes of `apply` and `assign`. The same content is never sent twice.
- **A conflict is settled by an act.** The other version is put beside the agent's file as `weekly.version-4.md`. The push stays refused until the agent has moved that file away, which says "I have looked". Rejected: taking the newer version by itself, which would turn a second push into an overwrite.
- **A file is readable if nothing is lost.** Markdown, HTML, CSV and JSON up to 256 KiB become bodies that the web app shows. JSON whose numbers or names would change is kept as a file. A CSV keeps every cell as text, but neither its quoting nor the types that the table had before.
- **The list is written before the bytes.** `.factkeep.task.json` names the claim first, then each file. A second `pull` in that folder goes on where the first stopped. A push notes what it sends before it sends it, so that a stop after the commit is not a conflict with itself.
- **The folder of a task knows its store and its running copy.** So the program of the agent, which has a session of its own, goes on with the claim of the loop. Rejected: only an environment variable, which every program on the way would have to pass on.
- **Without a server there is a name but no proof.** `FACTKEEP_AGENT` works and `FACTKEEP_PERSON` answers. Large files are beside the store.
- **The path rule has its home in the contract,** because the server, the client and the review app all need it.
- **A file in the wrong place stops the push.** In the first real run, an agent wrote `reports/may.md` as its goal said, and the task ended with nothing. Only `scratch/`, names at the top with a dot, and changes to files that came in `agent/` are passed over. Rejected: a warning, which a loop does not read, and sending the file from where it lies, which would also send notes and logs.
- **A task without a result needs a note.** The client checks this and not the engine, so an agent over MCP is not stopped by it.
- **The inbox of a person has `person`:** questions, artifacts and facts that wait. It comes from the index of the engine and costs no other request. `inbox --wait` still ends only for a task that can be claimed, or a loop would spin while a question is open.
- **`approve` and `refuse` are commands of their own.** An approval is a decision about one version, and the engine counts nothing else. Rejected: `set --status supported`. It makes a new version, so everything built on the old one looked stale, and it approves nothing.
- **The moment of a large question is the `last` of the first answer.** Rejected: following the changes until there are no more, which never ends while others write.
- **Every answer looks at the decisions.** Without that, `check` went on saying "someone must accept or refuse it" after an approval. In a past view, a decision counts from its own date. A refused version is its own reason, `refused`, with the newest open words of that person about the version. Rejected: only the words of the same commit. Who refuses a second time changes nothing in the decision, so the better words were lost. Two agents who followed the page asked for this: after a refusal, `check` said that someone must decide. A store without reviews pays one short look for it.
- **The loop always gives the task back.** A program that finished its task makes this a refusal, which is ignored. So the loop never has to guess how a program ended.
- **The folder of the agent is not sent back.** Agent programs leave their own files there. `artifact put` proposes a new version of an agent.

## Names from others

Names come from a server, and so from other agents. A path in a folder artifact is refused, on the way in and on the way out, if a part of it is empty, `.` or `..`, begins or ends with a space, ends with a dot, holds `/ \ : * ? " < > |` or a control or invisible character, is a name that Windows reserves, or is `.git`. Two paths that differ only in case are refused too. Files are made only if nothing is there, in folders that were just made or are no links.

## Risks / Trade-offs

- [A key in a file can be read by every program of that person] → the file is readable only by its owner, as with SSH, and `FACTKEEP_KEY` is there for those who have something better.
- [Two artifacts with one path, such as `a.md` and `a.csv`] → refused, with both names.
- [An agent changes an input by accident] → the change is only a proposal, and `push` names it.
- [The right to run a file and empty folders get lost] → said in the limits. Nobody needs them for a document.
- [Large files are read twice, once for the hash and once to send] → measured, not solved.

## What would reverse it

If agents in the counted runs lose more calls with the folder than with the MCP tools, the tools become the main way and the folder only for files.
