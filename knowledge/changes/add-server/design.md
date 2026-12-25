# Design

## Context

Everything a request can do is decided by its key. The danger is one forgotten check in one of about thirty ways in, so the checks must sit where no way in can miss them.

## Goals / Non-Goals

**Goals:** one program and one folder that a small team can run safely. **Non-Goals:** several servers over one folder, OAuth, TLS, quotas for each workspace, and running agents.

## Decisions

- **A guarded store.** Each request gets a store that holds the caller. Its `commit` checks the role and puts in the author. The routes, the MCP tools and the web app all write through it, so a new way in has the checks without asking for them. Rejected: a check in each route.
- **The key finds the workspace, and nothing else does.** No route, header or tool takes the name of a workspace.
- **A status that a role may not write is refused, not changed.** A store that writes something else than it was given would not be a store. The MCP tool, which is no store, writes `proposed` when an agent does not say a status.
- **Keys are in SQLite.** The command that ends a key is another program than the server, so both need a file that two programs can use at once. The server looks at each request, and every second while one waits. Rejected: a JSON file, which needs its own lock and its own care for a crash.
- **Files are written beside their place, checked, and then moved there.** So a name in `files/` always has the right bytes, also after the power goes.
- **Our own loop for connections, on `hyper`.** The one in `axum` has no time limit for a client that sends its headers slowly.
- **A wait costs no thread.** It sleeps until this server writes a commit, and looks again every 15 seconds for commits of other programs and claims that ended.
- **MCP without sessions.** Nothing is lost when the server starts again, and a key that was ended stops at once. The official SDK does this part.
- **A backup copies the store first, then the files.** Files are never changed or removed, and are there before a commit names them. So the copy has every file that its facts name.
- **One key may be a thousand programs.** Up to 2,000 of its requests may wait, since a wait costs no thread. Only 16 may work at once, and the others stand in line for up to 30 seconds. A refusal would only make the client come again.
- **A ready task wakes one program, not all.** Waking a thousand for one task made each of them read the inbox, and a run with 1,000 tasks was not over after 240 seconds. The server now offers a task to one waiting program. If nobody claims it within 20 seconds, it offers it again.
- **Each claim over MCP has a name of its own.** The server makes it and returns it in `held`, which the agent passes on whole. So programs with the same key and settings cannot take each other's claim, and nobody has to set anything up. Rejected: a session, which is lost when the server starts again.
- **When all places are taken, the oldest client without a good key must go.** So clients that never finish a header keep nobody out. A limit for each address would not help behind a proxy, where all come from one. Rejected: a shorter time limit alone, since whoever connects again keeps the places.
- **A link in the folder is not followed.** The server treats it as a missing file, and a backup stops there. The bytes are not hashed again for each answer: whoever gets them knows the hash.
- **The team checks plain commits too.** `Team::write` knows roles, files and locks, so there is one rule for all ways in. The server only adds that `sys/` is closed.
- **An answer has a limit of its own.** A short request can ask for very much. The server reads ten facts at a time and stops at 64 MB.
- **`sys/` is closed to plain commits, for every role.** Tasks, locks and reviews have rules that a plain commit does not know.
- **Files have one home,** `factkeep_team::files`. The command line uses the same code for a store without a server.
- **The server speaks plain HTTP,** and only to this computer. With `--behind-tls-proxy` it takes other addresses and marks its cookie as secure. TLS of our own means certificates, and proxies do that well.

## Risks / Trade-offs

- [One key can fill the disk] → each file has a limit, not a workspace. The guide says to watch the disk.
- [A person who can read the folder can read all facts] → so can anyone with the computer. `init` makes the folder readable for its owner only.
- [A signed-in session is lost when the server starts again] → the person signs in again.
