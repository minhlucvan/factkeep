# Design

## Context

Everything on the page may have been written by a hostile agent, and the page runs with the rights of a person who may approve. The server already checks every write in one place, the guarded store.

## Decisions

- **One page for artifacts, two ways to serve it.** `crates/review` answers a request that has a path and a body, and knows nothing about HTTP connections. Its own small server and the team server both send these answers with the same headers. Rejected: a second viewer, because each safety rule would then exist twice.
- **On the server, the author proves a decision.** A key below `people/` is the only one that can approve, agents cannot write below `sys/`, the server puts the name on each commit, and a stored version never changes. So a decision counts if its author is a person. Rejected: the seal of the local app. It would need one more secret, and a backup without that secret would lose every approval.
- **The page is plain JavaScript in files of the server.** No framework and no build step. The content policy forbids every script that is not a file of the server, and the browser refuses to turn text into markup.
- **The page waits for changes** with the route that agents use, and only while it is visible. A browser opens six connections to a server, so hidden pages must not hold one each.
- **The board draws a page of tasks at a time.** The server has the index and counts. The browser never holds all tasks.
- **Rights are checked by the server.** The page hides what a key may not do, so that nobody presses in vain. That is a help and no protection.
- **The picture of a chain has at most 60 tasks.** A longer chain is a list.

## Risks / Trade-offs

- [A person with `approve` can write a decision with a command, without reading] → it is still their decision, under their name.
- [Who can read the server's folder can change its facts] → they could do so before. The guide says who may read it.
- [Two people decide at once] → the second is told and sees the new state.
