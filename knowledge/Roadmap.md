# Roadmap

Each step is one change or a few, and each release has a gate it must pass.

## 0.1 Wiki command line

The first user is a large existing Markdown vault. See [[D-wiki-command-line-first]].

1. Store contract and stale facts. **Done.**
2. Past views: the three dates, and a view that cannot show later facts.
3. Markdown vault store: reads existing notes, and rewrites only the parts it manages.
4. Command line: `check` first, because it is useful on a vault that never adopts the rest. Then `init`, `add`, `set`, `find`, `due`, `explain`, `build`, `mv`, `link`.
5. SQLite store.
6. MCP server: `factkeep serve --mcp`, also with a fixed past date.

**Gate:** it does the first vault's daily work with no hand-written line changed, finds more stale facts than the two baselines, never shows a later fact in a past view, and cuts what an agent reads to catch up by ten times.

## Later

| Release | Adds |
| --- | --- |
| 0.2 App agents | Postgres, Redis, TypeScript SDK, accounts, resolvers |
| 0.3 Agent teams | Spaces, shares, watches, tasks, messages |
| 0.4 Review app | People review facts, documents and files |
| 0.5 Every store and SDK | Python SDK, own drivers in any SDK language |
| 0.6 Intake | Documents turned into facts, with quotes |
| 1.0 Stable | A contract that stops moving |
