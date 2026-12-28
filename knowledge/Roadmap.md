# Roadmap

Each step is one change or a few, and each release has a gate it must pass.

## 0.1 The first release

It began as a command line for a wiki: [[D-wiki-command-line-first]]. The owner then put teams of agents first, on 26 December 2026: [[D-agent-teams-on-one-server]]. So 0.1 holds much of what stood below it before. Nothing is released yet.

| Part | State on 27 December 2026 |
| --- | --- |
| Facts with sources, versions, past views and stale facts | Done |
| Stores: Markdown notes in Git, SQLite, a server | Done |
| The command line, MCP, files made from facts | Done |
| Artifacts and the review app | Done |
| A server with keys and roles, tasks, scopes, tips | Done |
| Spaces, folders in step, copies of a server, small edits | Built. A few checks are open |
| Tools of a team, playbooks | Commands and MCP are built. The pages for playbooks are not in 0.1 |
| Mandates, which approve a kind of change ahead of time | Built, and in 0.1 since the decision of 28 December. A mandate that approves by a script is not |
| The new web app, with an editor for pages | Being built: `changes/build-the-app-on-a-client` |
| One tree of pages and folders, with moves and rights | Next: [[D-a-page-keeps-its-identity]] says what it stands on |
| Types for properties | Being built: `changes/describe-properties` |
| One interface for the app and other programs, and a saved index | Being built: `changes/describe-one-interface` and `changes/save-the-index` |

A part that does not hold is left out, and the limits say so. No check is made weaker for a date.

**Not in 0.1:** a page for suggestions in the app (agents can hand them in, and the command line decides them), documents without a task, playbooks in the app, a runner as a service, editing Office files, scripts in a box, sources that are read by themselves, hiding pages inside a space, formulas, libraries for Python and TypeScript, S3.

**The gate that was set for the wiki:** it does the first vault's daily work with no hand-written line changed, finds more stale facts than the two baselines, never shows a later fact in a past view, and cuts what an agent reads to catch up by ten times.

**What the measurements say so far:** one agent did as well with plain files (`evals/counted/2026-12-25`), and teams of agents did better with a shared folder, twice (`evals/swarm`). By the rules of that test there is no third one until the product really changes.

## Later

The order is the one the owner accepted on 25 December 2026: [[Q-smaller-roadmap]]. What 0.1 already has is taken out of the table.

**How agents learn** goes on beside the releases. The owner accepted it on 26 December 2026: first scopes and each agent's own vault, then the shared mind. Each step has a test that can stop it: [[D-agents-learn-in-two-minds]].

The foundation it follows is in [Foundation](Foundation.md).

| Release | Adds | Gate |
| --- | --- | --- |
| 0.2 From source to approved report | Sources that are followed, formulas, refresh, report templates, and the kit for it | One changed cell makes a correct report. A person approves it and can follow each number to its cell |
| **Stop and look** | The second evaluation, and three outside users for two weeks | At least two of the three keep it, and we can say why. If not, make the project smaller |
| 0.3 Open to others | One plugin kind with its test, the Open Knowledge Format: read by settings, written as a shape | A stranger writes a plugin in an hour |
| Then, in the order real users ask | Postgres, S3, SDKs, renderers, selectors | Each has one named user who waits for it |
| 1.0 Stable | A store contract and a plugin protocol that stop moving | Two stores and five plugins by others pass the suites for six months |

Release 0.1 is proven by journeys 1, 2, 5 and 6. The gate that was set for agent teams is [Journey](Journeys.md) 4, with spaces that only keep things tidy.

- **The first loop is one release.** Artifacts and the review came earlier, with the teams. What is left is in [[D-sources-in-surfaces-out]]: a local folder in, two formulas, and one report out as Markdown, HTML and CSV.
- **S3 as a store, Postgres and the SDKs wait for a user who needs them.** The owner asked for them, and they stay on the list.
- **Redis has no known use yet,** and is not made to keep history. It comes back when someone names one.
- **Which plugin kind is first is still open:** [[Q-first-plugin-kind]]. So is whether a connector only fills a folder: [[Q-connectors-are-folders]]. Neither is needed for 0.1.
- **What a released version has written stays readable.** See [[D-small-core-many-outside]].

**Files are a surface:** [[D-files-are-a-surface]]. It is part of 0.1.

**The way in for teams:** the owner asked on 25 December 2026 for a skill, MCP and ready starts for a team wiki, a data pipeline and reports. The skills, a package for Claude Code, the wiki kit, a kit that starts agents and one with tools of a team are part of 0.1. A kit from data to report follows the features it shows.

**The core:** [[D-the-core-is-a-ledger]] says what every adapter goes through, and which parts of a ledger are still missing.

**Who may do what:** the owner asked on 25 December 2026 for access and scopes by team, role, person and agent. A server has it in part, under [[D-accounts-stay-separate]]:

- **Identity.** The key says who writes, and an agent logs in through a person. Without a server, the author is only what a writer said, and never gives a right.
- **Roles belong to a space:** read, work, approve, manage. An agent never gets more than work, and cannot approve its own work.
- **Rights on one page and all below it** come with the tree. They only add to the role. Hiding a page from someone in the space is not in 0.1.
- **Without a server there are no walls.** Whoever can open the file or folder can read it all.

The owner asked for the S3 store on 25 December 2026. It is an equal store under [[D-one-store-contract]], for S3 and services that speak its protocol. To settle in its design:

- **No lost update.** Each commit is one new object that is written only if its number is still free, so of two writers one wins and the other gets a conflict. A service without conditional writes is refused when the store is opened.
- **Speed.** Every read is a network request, so it needs an index object or a local copy. Measure before choosing.
- **Keys and rights.** Credentials come from the usual AWS settings of the person who runs it. They are never kept in a project file, a fact or an error message.
- **Tests.** The shared suite runs against a local server that speaks S3. A run against real S3 needs a bucket from the owner.
