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

| Release | Adds | Proven by [journey](Journeys.md) |
| --- | --- | --- |
| 0.1.x Selectors | Plugins that rerank and filter what `find` returns: first a local model, then Jev as an option | 1, with and without one |
| 0.2 Works and review | Documents, tables, pages, data and files that rest on facts, and a web app where people review them | 3 |
| 0.3 Agent teams | Private and team spaces, shares, watches, tasks, messages | 4 |
| 0.4 Apps | Accounts, Postgres, Redis, S3, resolvers, TypeScript and Python SDKs | 7 |
| 0.5 Intake | Documents turned into facts with checked quotes, processors and plugins | 1, at size |
| 1.0 Stable | A contract that stops moving | all |

Release 0.1 is proven by journeys 1, 2, 5 and 6. The review app moved from fourth place to second, because the owner wants people to review what agents make early on.

Plugins follow [[D-plugins-are-programs]]. Selectors come first, right after 0.1, because they change only `find`. They ship only if the evaluation shows more right answers with one than without. Processors stay in 0.5, and resolvers in 0.4.

**The main direction:** [[D-sources-in-surfaces-out]] joins 0.2 and 0.5 into one loop, from any source to any document. The owner agreed on 25 December 2026. Its first slice is built next, and ships after 0.1 and the review app: a local folder in, two formulas, and one report out as Markdown, HTML and CSV. An S3 folder as a source is a connector, and is not the S3 store below.

The owner asked for the S3 store on 25 December 2026. It is an equal store under [[D-one-store-contract]], for S3 and services that speak its protocol. To settle in its design:

- **No lost update.** Each commit is one new object that is written only if its number is still free, so of two writers one wins and the other gets a conflict. A service without conditional writes is refused when the store is opened.
- **Speed.** Every read is a network request, so it needs an index object or a local copy. Measure before choosing.
- **Keys and rights.** Credentials come from the usual AWS settings of the person who runs it. They are never kept in a project file, a fact or an error message.
- **Tests.** The shared suite runs against a local server that speaks S3. A run against real S3 needs a bucket from the owner.
