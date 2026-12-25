# Design

## Decisions

- **The store contract is what travels.** The requests, answers and refusals are serde shapes in `crates/contract`, so the client and the server cannot drift apart. Rejected: a second set of shapes on each side.
- **The client blocks.** One command makes a few requests and ends. `ureq` needs no async runtime. Rejected: `reqwest`, with four times the crates.
- **It follows no redirect,** or the key could go to another host. `http://` is allowed only to this computer, because the key would cross the network in the clear.
- **A path in `outputs/` is the key of the artifact.** `outputs/reports/weekly.md` is `reports/weekly`. A folder whose name ends in `.folder` is one artifact, so `outputs/site.folder/` is `site`. Rejected: a list of outputs to fill in, which agents forget.
- **A file that was pulled can be changed where it is.** The push then adds a version to that artifact. A new file in `inputs/` is not sent, but named.
- **Facts and new tasks are two files,** `facts.json` and `next.json`, in the shapes of `apply` and `assign`. The same content is never sent twice.
- **A conflict is settled by an act.** The other version is put beside the agent's file as `weekly.version-4.md`. The push stays refused until the agent has moved that file away, which says "I have looked". Rejected: taking the newer version by itself, which would turn a second push into an overwrite.
- **A file is readable if nothing is lost.** Markdown, HTML, CSV and JSON up to 256 KiB become bodies that the web app shows. JSON whose numbers or names would change is kept as a file. A CSV keeps every cell as text, but not its quoting.
- **The list is written before the bytes.** `.factkeep.task.json` names the claim first, then each file. A second `pull` in that folder goes on where the first stopped. A push notes what it sends before it sends it, so that a stop after the commit is not a conflict with itself.
- **The folder of the agent is not sent back.** Agent programs leave their own files there. `artifact put` proposes a new version of an agent.

## Names from others

Names come from a server, and so from other agents. A path in a folder artifact is refused, on the way in and on the way out, if a part of it is empty, `.` or `..`, begins or ends with a space, ends with a dot, holds `/ \ : * ? " < > |` or a control or invisible character, is a name that Windows reserves, or is `.git`. Two paths that differ only in case are refused too. Files are made only if nothing is there, in folders that were just made or are no links.

## Risks / Trade-offs

- [A key in a file can be read by every program of that person] → the file is readable only by its owner, as with SSH, and `FACTKEEP_KEY` is there for those who have something better.
- [Two artifacts with one path, such as `a.md` and `a.csv`] → refused, with both names.
- [An agent changes an input by accident] → the change is only a proposal, and `push` names it.
- [Large files are read twice, once for the hash and once to send] → measured, not solved.

## What would reverse it

If agents in the counted runs lose more calls with the folder than with the MCP tools, the tools become the main way and the folder only for files.
