# Roadmap

Each step is one change or a few, and each release has a gate it must pass.

## 0.1 Wiki command line

The first user is a large existing Markdown vault. See [[D-wiki-command-line-first]].

1. Store contract and stale facts. **Done.**
2. Past views, evidence and review. **Done.**
3. Markdown vault store: reads existing notes, and rewrites only the parts it manages.
4. Command line: `check` first, because it is useful on a vault that never adopts the rest. Then `init`, `add`, `set`, `find`, `due`, `explain`, `build`, `mv`, `link`.
5. SQLite store.
6. MCP server: `factkeep serve --mcp`, also with a fixed past date.

**Gate:** it does the first vault's daily work with no hand-written line changed, finds more stale facts than the two baselines, never shows a later fact in a past view, and cuts what an agent reads to catch up by ten times.

## Later

**Agent teams come first now.** The owner asked for them on 26 December 2026, with the server, the keys and the web app: [[D-agent-teams-on-one-server]]. The row 0.4 below and "sign-in and roles with a server" move there. The rest keeps the order the owner accepted on 25 December 2026: [[Q-smaller-roadmap]].

**How agents learn is being built now,** beside the first release, which does not wait for it. The owner accepted it on 26 December 2026: first scopes and each agent's own vault, then the shared mind. Each step has a test that can stop it: [[D-agents-learn-in-two-minds]].

The foundation it follows is in [Foundation](Foundation.md).

| Release | Adds | Gate |
| --- | --- | --- |
| 0.2 From source to approved report | Tracked folders, formulas, refresh, report templates, artifacts, the review app, and the kit for it | One changed cell makes a correct report. A person approves it and can follow each number to its cell |
| **Stop and look** | The second evaluation, and three outside users for two weeks | At least two of the three keep it, and we can say why. If not, make the project smaller |
| 0.3 Open to others | Schemas, one plugin kind with its test, the Open Knowledge Format: read by settings, written as a shape | A stranger writes a plugin in an hour |
| 0.4 Agent teams | Tasks, what changed since a commit, comments on both | [Journey](Journeys.md) 4, with spaces that only keep things tidy |
| Then, in the order real users ask | Sign-in and roles with a server, Postgres, S3, SDKs, renderers, selectors | Each has one named user who waits for it |
| 1.0 Stable | A store contract and a plugin protocol that stop moving | Two stores and five plugins by others pass the suites for six months |

Release 0.1 is proven by journeys 1, 2, 5 and 6.

- **Artifacts, review and the first loop are one release.** Alone, each is a half. The loop is in [[D-sources-in-surfaces-out]]: a local folder in, two formulas, and one report out as Markdown, HTML and CSV.
- **S3 as a store, Postgres and the SDKs wait for a user who needs them.** The owner asked for them, and they stay on the list.
- **Redis has no known use yet,** and is not made to keep history. It comes back when someone names one.
- **Which plugin kind is first is still open:** [[Q-first-plugin-kind]]. So is whether a connector only fills a folder: [[Q-connectors-are-folders]]. Neither is needed for 0.1.
- **What a released version has written stays readable.** See [[D-small-core-many-outside]].

**Files are a surface:** [[D-files-are-a-surface]]. The proposal is `knowledge/changes/add-file-surface`. It is part of 0.1, and needs neither the review app nor tracked folders.

**The way in for teams:** the owner asked on 25 December 2026 for a skill, MCP and ready starts for a team wiki, a data pipeline and reports. The proposal is `knowledge/changes/add-team-kits`. The skill, a package for Claude Code and the wiki kit are part of 0.1. A kit from data to report follows the features it shows.

**What the first evaluation says:** with a capable model and a few thousand linked notes, plain files with a short guide are as good, and cheaper. See `evals/counted/2026-12-25`. So the cost of learning the tool comes down before the second evaluation, which asks about many agents, many sessions and sources that change.

**The core:** [[D-the-core-is-a-ledger]] says what every adapter goes through, and which parts of a ledger are still missing.

**Who may do what:** the owner asked on 25 December 2026 for access and scopes by team, role, person and agent. To settle in its design, together with [[D-accounts-stay-separate]]:

- **Identity.** A person or an agent signs in, and an agent acts for a person or a team. The author that 0.1 stores is only what a writer said, and never gives a right.
- **Roles belong to a space.** For example: read, propose, write, approve, manage. An agent never gets more than whoever it acts for. An agent cannot approve its own work.
- **Where it is enforced.** Whoever can open the file or folder can read it all. So rights need a server between the agents and the store, and a local vault has only the rights of its files and of Git.
- **When.** After 0.4, when a real user needs it. Spaces that must hold against a wrong or hostile agent need the identity first, so 0.4 says that its spaces only keep things tidy.

The owner asked for the S3 store on 25 December 2026. It is an equal store under [[D-one-store-contract]], for S3 and services that speak its protocol. To settle in its design:

- **No lost update.** Each commit is one new object that is written only if its number is still free, so of two writers one wins and the other gets a conflict. A service without conditional writes is refused when the store is opened.
- **Speed.** Every read is a network request, so it needs an index object or a local copy. Measure before choosing.
- **Keys and rights.** Credentials come from the usual AWS settings of the person who runs it. They are never kept in a project file, a fact or an error message.
- **Tests.** The shared suite runs against a local server that speaks S3. A run against real S3 needs a bucket from the owner.
