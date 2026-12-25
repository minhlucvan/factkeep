# Design

## Context

Everything a request can do is decided by its key. The danger is one forgotten check in one of about thirty ways in, so the checks must sit where no way in can miss them.

## Goals / Non-Goals

**Goals:** one program and one folder that a small team can run safely. **Non-Goals:** several servers over one folder, OAuth, TLS, quotas for each workspace, and running agents.

## Decisions

- **A guarded store.** Each request gets a store that holds the caller. Its `commit` checks the role and puts in the author. The routes, the MCP tools and the web app all write through it, so a new way in has the checks without asking for them. Rejected: a check in each route.
- **The key finds the workspace, and nothing else does.** No route, header or tool takes the name of a workspace.
- **A status that a role may not write is refused, not changed.** A store that writes something else than it was given would not be a store. The MCP tool, which is no store, writes `proposed` when an agent does not say a status.
- **Keys are in SQLite.** The command that ends a key is another program than the server, so both need a file that two programs can use at once. The server looks at each request, and every two seconds while one waits. Rejected: a JSON file, which needs its own lock and its own care for a crash.
- **Files are written beside their place, checked, and then moved there.** So a name in `files/` always has the right bytes, also after the power goes.
- **Our own loop for connections, on `hyper`.** The one in `axum` has no time limit for a client that sends its headers slowly.
- **A wait costs no thread.** It sleeps until this server writes a commit, and looks again every 15 seconds for commits of other programs and claims that ended.
- **MCP without sessions.** Nothing is lost when the server starts again, and a key that was ended stops at once. The official SDK does this part.
- **A backup copies the store first, then the files.** Files are never changed or removed, and are there before a commit names them. So the copy has every file that its facts name.
- **The server speaks plain HTTP,** and only to this computer. With `--behind-tls-proxy` it takes other addresses and marks its cookie as secure. TLS of our own means certificates, and proxies do that well.

## Risks / Trade-offs

- [One key can fill the disk] → each file has a limit, not a workspace. The guide says to watch the disk.
- [A person who can read the folder can read all facts] → so can anyone with the computer. `init` makes the folder readable for its owner only.
- [A signed-in session is lost when the server starts again] → the person signs in again.
