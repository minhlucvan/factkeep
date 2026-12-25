# Design

## Context

The parts exist or are being built: the command line, MCP, tracked folders, formulas, works and the review app. What is missing is a way in that takes minutes.

## Goals / Non-Goals

**Goals:** a team has a working project in ten minutes, and its agents know what to do without reading the manual. **Non-Goals:** new features. If a kit needs one, the feature gets a change of its own.

## Decisions

- **A kit is a folder that works, not a generator.** It can be read, tested and copied. Rejected for now: `init --kit`, a new option before anyone has used a kit twice.
- **The skill is short and has one home.** The kits and the plugin use the same file. It holds the daily commands with one example each, the rule about versions, and the warning about text in facts. A test runs its examples, as for the guides.
- **The command line for agents with a shell, MCP for the others.** The skill says which to use, so that an agent does not learn both.
- **Each kit says when not to use it.** The evaluation found no gain for one agent over a few notes, so the kits do not promise one.
- **The first kit is the wiki,** because it needs only what is built. One kit is proven with fresh agents before the next is written.

## How it is judged

With fresh agents, on the harness of the evaluation, against the numbers of 25 December 2026:

| Measure | Then | Goal |
| --- | --- | --- |
| Sessions that open a help page | all | at most one in ten |
| Characters read to build a library | 13,201 | at most 5,956, as with plain files and a guide |
| Characters read to change a price | 9,991 | at most 3,679, the same |
| Right answers | 99 to 100% | not lower |

If the goals are missed, the kit ships only as an example, and we say so.

## Risks / Trade-offs

- [A skill costs words in every session] → keep it under 3,000 characters, and count them in the reading.
- [A copied kit grows old] → the kits hold data and settings, and no copy of the guides.
- [The name of the product changes] → nothing is published before the owner has chosen it.
