# Roadmap draft

Proposed on 25 December 2026. It replaces the part "Later" of the [Roadmap](../Roadmap.md) if the owner agrees with [[Q-smaller-roadmap]], [[Q-first-plugin-kind]] and [[Q-connectors-are-folders]]. Release 0.1 stays as it is, with the new name.

| Release | Adds | Gate |
| --- | --- | --- |
| 0.1 Vault command line | What is planned, the name, the reserved words, facts as plain files, the skill and the wiki kit | As in the roadmap |
| 0.2 From source to approved report | Tracked folders, formulas, refresh, report templates, works, the review app, and the kit for it | One changed cell makes a correct report. A person approves it and can follow each number to its cell |
| **Stop and look** | The second evaluation, and three outside users for two weeks | At least two of the three keep it, and we can say why. If not, make the project smaller |
| 0.3 Open to others | Schemas, one plugin kind (processor) with its test, the Open Knowledge Format: read by settings, written as a shape | A stranger writes a plugin in an hour |
| 0.4 Agent teams | Tasks, what changed since a commit, comments on both | Journey 4, with spaces that only keep things tidy |
| Then, in the order real users ask | Sign-in and roles with a server, Postgres, S3, SDKs, renderers, selectors | Each has one named user who waits for it |
| 1.0 Stable | A store contract and a plugin protocol that stop moving | Two stores and five plugins by others pass the suites for six months |

## What moves, and why

- **Works, review and the first slice become one release.** Alone, each is a half. Together they are the thing we did not find in other projects.
- **Selectors go from first to last.** There is nothing to win at the size we measured.
- **S3 as a store, Postgres and the SDKs wait.** The owner asked for them, and they stay on the list. The contract makes them possible later at the same cost.
- **Redis goes, unless the owner has a use in mind.** Our notes name none, and it is not made to keep history.
- **Private spaces and shares wait for the sign-in.** Before that they would promise what they cannot hold.

## What each release must not change

What a released version has written stays readable. See [[D-small-core-many-outside]].
