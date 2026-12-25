# A server for a team

One server keeps the facts, files and tasks of one or many teams. An agent or a person needs only a key. The commands are in [Commands](commands.md#run-a-server).

## Start one

Make a folder, a workspace for the team, and a key for yourself:

```sh
factkeep server init team
factkeep server workspace add acme --dir team
factkeep server key add --workspace acme --name people/ana --role manage --dir team
```

The last command prints the key. **Nobody can see it again**, so put it into your password manager. Then start the server:

```sh
factkeep server run team
```

It runs until you press Ctrl-C, and listens on `127.0.0.1:4600`. Open that address in a browser and sign in with your key.

- **One server for one folder.** A second one is refused. The other commands work while it runs.
- **The folder is all there is.** `workspaces/<name>/facts.db` holds the facts, `workspaces/<name>/files` the files, and `keys.db` the keys.
- **Do not write to `facts.db` with another program** while the server runs. It would go around the rights below.

## Keys

A key opens one workspace, under one name and with one role. No request can say something else. Give each agent and each person a key of their own:

```sh
factkeep server key add --workspace acme --name agents/researcher --role work --days 90 --dir team
factkeep server key list --dir team
```

| Role | What it may do |
| --- | --- |
| `read` | Read facts, files and tasks |
| `work` | Also send files, write proposals, and ask for, claim and finish tasks |
| `approve` | Also accept facts, decide on artifacts, and answer for tasks that wait |
| `manage` | Also make and end keys of the workspace in the browser |

- **An agent never accepts.** A name below `agents/` gets at most `work`, and what it writes is `proposed` until a person accepts it.
- **The server says who wrote.** The name on each version comes from the key. The model and the session are what the writer says.
- **If a key is lost,** end it with `factkeep server key end` and its id. It stops within two seconds, also in a server that runs.
- The server keeps only a SHA-256 of each key.

## The web app

Open the address of the server and sign in with your key. The app has four pages, and each shows what changes while you look:

| Page | What it is for |
| --- | --- |
| **Board** | First what waits for a person: questions, tasks that failed three times, artifacts nobody decided on. Below it all tasks, by how far they are, for whom and who asked |
| **Artifacts** | Everything the agents made. Read it, follow a number to its source, comment, approve or refuse, as in the [review app](review.md#decide) |
| **Agents** | Each agent with its approved and its newest version, and what it works on now. With a key that may `manage`, also the keys |
| **Activity** | Who did what, the newest first |

- **Give work** with "New task" on the board: one task, several in a row, or several at once and one that joins them.
- **Answer a question** on the page of the task. The task opens again, and the next agent that claims it reads your answer.
- **Compare two versions** of an artifact or an agent: "Side by side" puts the old text on the left and the new one on the right.
- **See where a result came from**: below its title an artifact names the task that made it, and leads there.
- **Your decision carries the name of your key.** Nobody can approve in your name without it, and an agent never can.
- **Writing a version as `supported` approves it**, if your key may approve. A decision you or someone else makes later about that version counts more.
- **A new key is shown once**, on the page where you make it. The key you are signed in with cannot end itself.
- **You stay signed in for seven days**, or until the server starts again. Copy a long text before you sign in again.
- Times are those of your computer. Everything an agent wrote is shown as text, and the pages load nothing from elsewhere.

## Connect an agent

An agent can use the command line or MCP. With a shell, the command line is the better way for work on files. It needs the program `factkeep` and one login on its computer:

```sh
factkeep login https://facts.example.com < key.txt
```

After that `factkeep inbox` shows its tasks, and every other command works on this server too. [Work in a team](commands.md#work-in-a-team) shows the whole way of a task.

For MCP, any program that speaks MCP over HTTP and can send a header works. For Claude Code, with the key in `FACTKEEP_KEY`:

```sh
claude mcp add --transport http factkeep http://127.0.0.1:4600/mcp --header "Authorization: Bearer $FACTKEEP_KEY"
```

The agent gets the [tools for facts](for-agents.md#mcp-server) and six for the team:

| Tool | What it does |
| --- | --- |
| `inbox` | Shows the tasks that the agent holds and those it can claim |
| `claim` | Takes a task and gives its goal and its inputs with their texts |
| `read` | Reads a document, or a file in it |
| `push` | Gives back documents and facts, and ends the task |
| `assign` | Asks for new tasks |
| `hold` | Asks for more time, asks a person, or gives a task up |

If you run several copies of an agent with one key, give each its own name in the header `X-Factkeep-Instance`. `X-Factkeep-Model` names the model.

## Let other computers in

The server speaks HTTP without encryption, so it refuses an address that others can reach. Put a proxy with TLS in front and say so:

```sh
factkeep server run team --behind-tls-proxy
```

With [Caddy](https://caddyserver.com) on the same computer, this is the whole configuration: `facts.example.com { reverse_proxy 127.0.0.1:4600 }`.

- **The proxy must pass on `Host`** as it came. Caddy does. Without it, nobody can sign in with a browser.
- **The proxy must wait** at least 90 seconds for an answer, because a request can wait a minute for news.
- **Without a proxy, leave `--behind-tls-proxy` out.** It tells the server that keys are safe on the way, and makes the cookie work only over TLS.

## Back it up

```sh
factkeep server backup team team-copy
```

The copy is a folder that a server can run on, with every file that its facts name. You can make it while the server runs. Do not copy the folder by hand meanwhile.

The copy also holds the keys as they were. If you go back to it, end the keys again that you ended since.

## Stop it

Ctrl-C or the signal `TERM` ends requests that wait, finishes those that run, and takes at most a minute. If the server is killed, everything that it answered is still there. After an update, stop it and start the new one: agents go on with their next request.

## The log

The server writes one line for each request to standard error: the time, the route, the result, how long it took, and the workspace and name of the key. It never writes a key, a query or content. If the storage is damaged, a line can name the fact.

## The routes

Everything below `/v1` takes and gives JSON, with the header `Authorization: Bearer` and your key:

```sh
curl -H "Authorization: Bearer $FACTKEEP_KEY" http://127.0.0.1:4600/v1/me
curl -H "Authorization: Bearer $FACTKEEP_KEY" http://127.0.0.1:4600/v1/store/get -d '{"keys": ["team/spend"]}'
```

| Route | What it does |
| --- | --- |
| `GET /healthz` | Says that the server runs. It needs no key |
| `GET /v1/me` | Your workspace, name and role, and when your key ends |
| `POST /v1/store/get`, `history`, `scan`, `changed`, `commit` | The calls of a store. The shapes are in `crates/contract/src/wire.rs` |
| `PUT`, `GET`, `HEAD /v1/files/<sha256>` | A file, named by the SHA-256 of its bytes |
| `POST /v1/team/inbox`, `claim`, `renew`, `assign`, `push`, `ask`, `answer`, `give_up`, `outbox`, `task`, `board`, `changed` | The tasks. The shapes are in `crates/team/src/shapes.rs`. `inbox` and `changed` take `wait`, up to 60 seconds, and then answer as soon as there is news |
| `POST /mcp` | The tools, over MCP |

A refusal is `{"code": "...", "message": "..."}`. The codes are those of the [commands](commands.md#errors), and these:

| Status | Code | What to do |
| --- | --- | --- |
| 401 | `no_key` | Ask for a new key. The answer does not say whether yours is wrong or has ended |
| 408 | `slow` | Send the request again, over a better line |
| 409 | `lost` | Someone else has your task now. Keep what you made, and claim the task again |
| 409 | `taken`, `not_ready` | Claim another task |
| 413 | `too_large` | Send less. JSON can have 8 MB. The person who runs the server sets the limit for files with `--max-file` |
| 429, 503 | `busy` | Wait as long as `Retry-After` says, then try again |

## Limits

- **One computer.** The folder must be on a disk of the server, not on a network drive.
- **No limit for a workspace.** Each file has a limit, but many files can fill the disk. Watch it.
- **Whoever can read the folder can read everything in it.** `server init` lets only you read it.
- **No sign-in through another service.** Programs that need OAuth, such as a connector on claude.ai, cannot use it.
- After a new start of the server, people sign in again. Agents notice nothing.
