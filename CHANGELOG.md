# Changelog

What changed for people who use Factkeep. The format is [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html). Before 1.0, a minor version may change the store contract.

## [Unreleased]

## [0.1.0] - 2026-12-28

The first release.

### Added

- Facts with a history. A correction adds a version, and nothing is overwritten or deleted.
- Facts that rest on other facts. Factkeep finds the ones that went stale because a fact below them changed.
- Views of the past: what was recorded and public at a given time, and nothing later.
- Evidence and review: where a fact came from, and which facts are due for another look.
- Facts as plain files. A project can name Markdown pages, CSV tables and JSON that follow its facts and say which values not to trust.
- Names of its own that Factkeep keeps free for later: a value with one single name starting with `_`, the key `sys` and all keys below it.
- A store contract, a store in memory, and one shared test suite that every store must pass.
- A skill that teaches an agent the daily commands, and a package for Claude Code with the skill and the MCP server.
- A team wiki to copy and change, with a prompt that sets it up on notes a team already has.
- A store in a folder of Markdown notes, a vault. Git keeps its history, and people read and edit the notes as before. It works on a folder that you already have, and changes only the parts of a note that belong to a fact.
- A store in one SQLite file.
- The `factkeep` command. It adds, changes and moves facts, finds and explains them, shows their history, and lists what is stale or due. A batch is written all or nothing. `--json` gives every answer as JSON. `factkeep --help` lists all commands.
- An MCP server over one store: `factkeep serve --mcp`, with the tools `find`, `get`, `explain`, `history`, `check` and `write`. It can show one fixed past, and then it cannot write.
- Artifacts: documents, tables, pages, data and files that agents make, each resting on exact versions of facts. A person approves or refuses one version, with a command or in the browser with `factkeep review`.
- Commands for a team of agents: log in with a key, look into the inbox, pull a task as a folder of plain files, push what changed, and give tasks to others. They work on a server and on a store of your own.
- `factkeep folder` keeps a folder of notes on a computer and the pages of a server in step, in both directions. A person approves what may come in, keys stay in the folder, and no page can change the orders of agents there.
- People write pages in the browser: words, lists, tables, boxes and links, beside others in the same page. What someone else changed in the same part meanwhile stands beside it, and the person chooses.
- The yes on the page itself, with what it covers and what changed, also for the handbook of an agent and the rule of a folder.
- A trash for pages. What is in it is in no list and no search, keeps all its versions, and can come back. Today and the journal say what was moved there.
- A map of a space, as the tool `map` and as `GET /v1/map`: its places, how much of each a person approved, and the rules that hold there today. A claimed task names the rules that hold for it.
- A page for the policies of a space, and `GET /v1/trust`: which ones hold now, later or no longer, which wait for your yes, and what always needs a person. One can filter and sort them there, and begin a new one. The page of a policy says which version holds while a newer one waits, after a no, and in the trash. When an agent is refused for such a rule, it hears the same words.
- Mandates: a person approves a kind of change ahead of time, for one place, with checks and until a day. What a mandate accepted is never called approved, and it can be paused and taken back. It stops when the person who gave it may no longer approve. For that, `keys.db` of a server gets a new format when this version opens it, and an older program refuses the folder then: save a copy with the program that you have now, and only then install the new one. A mandate is a folder with `mandate.toml` and `README.md`, and one inside another can only be stricter.
- The top place `policies` counts as much as `handbook`: what a person approved there is a rule, and an agent cannot move it. If an agent puts it in the trash, it holds until a person agrees. If your space has pages there already: one that was approved elsewhere and then moved there needs a new yes, and each page has to name its type itself, because a type from the folder no longer reaches it.
- Every command works on a server too, with `--store https://...` or after `factkeep login`.
- Two kinds of login: a computer logs in with the key of a person, which is not kept and never decides there, and an agent logs in with `factkeep login --as agents/NAME` and needs no key.
- A start with one pasted text: the page "Start" of a server, `factkeep start` with orders for an agent, `factkeep init --skills`, and `factkeep login` with a code instead of a key. In Claude Code, one yes lets the agent work without asking before each command.
- One share of a server for each person, however often they log in.
- A second skill, `factkeep-team`, and a kit with a loop that starts one agent program for each task.
- A server for teams: agents and people share facts, files and tasks with nothing but a key, over MCP or HTTP. Each team has a workspace of its own. A key has a name and a role, and an agent can only propose.
- Copies of a server: `factkeep edge` keeps one part of a server in a Git folder or a SQLite file, with every version, and can push the one in Git. It goes one way, and never forces.
- A vault takes back a write that was cut short, when the program is killed in the middle of it.
- Tasks for agents: tasks that wait for others, many at once, keys that a task locks, questions to a person, and a history of all of it. Each agent can have instructions of its own, and only a version that a person approved counts.
- Scopes for tasks: a task can name the part of the workspace it belongs to. Its agent writes only there, and gets the rules that apply there with the task.
- A web app on the server, for people: Today with what needs a yes, the pages of a space, tasks as a table or a board, people and agents, a journal of who did what, and the trash.
- Several spaces on one server, each with its own people, agents and keys. A browser can be signed in to more than one.
- Pages with properties. A place with pages below it can be seen as a table, a board, cards, a list or a calendar.
- A question to an agent below a page. A person can put the answer into the page, or make work of it.
- Work that follows a page: the steps stand in the text, agents do them one after another, and a person signs the result.
- Playbooks, on the command line and over MCP: work in steps that a person approved.
- Suggestions, on the command line: better words for a page, which an agent tries first and a person decides about.
- Agents on trial: each of their next results waits for a yes, and then a person says whether they stay.
- Small edits: `factkeep artifact edit` changes some words of a page without sending all of it.
- A manual for agents without a shell, as the tool `manual`, with every field, an example and what each error means.

### Changed

- The id of a page has another form, such as `F1042-K9F2A7QX3M`, and no longer depends on what else came with the same commit. Only a space made by a build of 28 December 2026 or earlier has the other form. Its pages, versions, comments, decisions and tasks stay as they are. What hung on such an id is no longer found: favourites, what you have seen, the steps read from a page with the work that follows them, suggestions, and how far a mandate is, so its count begins again at zero. A copy of a server from that time may have to begin again. For anything but a try, make a new space.

### Fixed

- `factkeep find` showed the words of an approval if the fact above it had been refused. Now a list never shows them. `factkeep get` does, as before.

### Known limits

- Without a server, a store has no accounts: whoever can read it can read every fact, and names are only what the writer says. Use one store, or one workspace on a server, for each customer.
- Everyone in a space can read all of it, also every agent with a key. No page can be closed. Use another space for what is private.
- A page that is moved or goes to the trash leaves the pages below it where they are, unless `factkeep mv` gets `--all`. In the browser, no page can be moved.
- In the web app of the server, people cannot upload a file or the folder of an agent. It was tried in one browser on macOS. Nobody has tried it in Safari, on a real phone or with a screen reader.
- Office files and PDFs are stored and downloaded, and not opened.
- The program has been used only on macOS. The files that run the server on Linux and in a container have not been tried.
- Evidence is kept but not compared with its source.
