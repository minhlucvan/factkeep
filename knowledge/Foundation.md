# Foundation

**Proposed on 25 December 2026. The owner has chosen the name and nothing else on this page yet.** Each part is a decision note with the status `proposed`, or a question.

**In short:** everything we store is a fact, the links between facts are the pipeline, plain files are what we give to readers, and other people build outside the core. That is small enough for one owner, and open enough for many contributors.

```mermaid
flowchart LR
  files["Folders and documents"] -->|track, extract| ledger
  agents["Agents and people"] <-->|propose, claim, approve| ledger
  ledger["The ledger: facts that rest on exact versions"] -->|project| surfaces["Plain files, reports, review app"]
  plugins["Plugins"] -.->|files, proposals, scores| ledger
  ledger --- stores["Any store"]
```

| Question | Answer | Note |
| --- | --- | --- |
| What are the concepts? | Six: fact, rests on, store, schema, projection, plugin | [[D-everything-is-a-fact]] |
| What kinds of information are there? | People's values, our own marked values, and words. JSON Schema describes the first | [[D-schemas-are-json-schema]] |
| How does a source become a report? | By following the links. `refresh` repeats rules, and people and agents judge | [[D-links-are-the-pipeline]] |
| How do readers get it? | As plain files. A projection takes facts and a shape, and each file says what not to trust. A report with a template is one kind | [[D-files-are-a-surface]] |
| How do others extend it? | Programs with three shapes of answer, and one shared test | [[D-plugin-standard]] |
| How do agents work together? | Proposals, comments, and tasks that one agent claims | [[D-agents-share-the-ledger]] |
| Which standard do we join? | The Open Knowledge Format, for notes | [[D-speak-open-knowledge-format]] |
| How is it run? | A small core, and most contributions outside it | [[D-small-core-many-outside]] |

## What we should not build

- **A scheduler or a pipeline language.** Cron, CI and Airflow exist.
- **A chat or a message bus for agents.** A2A and MCP carry talk.
- **A plugin shop.** A list in the README is enough until there are twenty.
- **An ontology, or a schema language of our own.**
- **A search database.** An index is a surface that can be thrown away.
- **Connectors that `rclone` already covers.**
- **A visual designer, a word processor or a dashboard.**
- **Accounts, more databases and SDKs before a real user needs one.**

## What would prove each idea

| Idea | Smallest proof | If it fails |
| --- | --- | --- |
| The whole project | Three people outside use the loop for two weeks, and keep it | Shrink to `check` for vaults, or help another project |
| Links are the pipeline | One changed cell, one command, a correct report | Leave the two ends to other tools |
| Files are a surface | Agents that read our files give fewer outdated answers after a source has changed than agents that keep files by hand | Keep them as a convenience, and claim nothing |
| Schemas | A wrong unit is refused, and old facts are listed | Keep formulas and `check` only |
| Plugins | A stranger writes one in an hour | Make the example better, not the protocol bigger |
| Tasks | Two agents, one claim, one killed agent | Use the issue tracker people have |

## Questions for the owner

1. [[Q-smaller-roadmap]]
2. [[Q-first-plugin-kind]]
3. [[Q-connectors-are-folders]]
4. [[Q-licence-before-contributors]]

## Drafts

If the owner agrees, these replace the pages of the same name, and the folder `drafts` goes: [Vision](drafts/Vision%20draft.md), [Glossary](drafts/Glossary%20draft.md), [Architecture](drafts/Architecture%20draft.md) and [Roadmap](drafts/Roadmap%20draft.md).
