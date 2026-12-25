# Design

## Context

The parts exist or are being built: the command line, MCP, tracked folders, formulas, artifacts and the review app. What is missing is a way in that takes minutes.

## Goals / Non-Goals

**Goals:** a team has a working project in ten minutes, and its agents know what to do without reading the manual. **Non-Goals:** new features. If a kit needs one, the feature gets a change of its own.

## Decisions

- **A kit is a folder that works, not a generator.** It can be read, tested and copied. Rejected for now: `init --kit`, a new option before anyone has used a kit twice.
- **The skill is short and has one home.** The kits and the plugin use the same file. It holds the daily commands with one example each, the rule about versions, and the warning about text in facts. A test runs its examples, as for the guides.
- **The command line for agents with a shell, MCP for the others.** The skill says which to use, so that an agent does not learn both.
- **Each kit says when not to use it.** The evaluation found no gain for one agent over a few notes, so the kits do not promise one.
- **The first kit is the wiki,** because it needs only what is built. One kit is proven with fresh agents before the next is written.

- **Two kits and not three.** A pipeline without a report, or a report without its data, does not show the point: a file changes and the report is right again.
- **A kit is an example project, not a concept of the core.** It needs no type, no command and no catalogue.
- **"Package" for the part for Claude Code,** because a plugin is already a program that advises ours.

## How it is judged

Corrected on 25 December 2026, before anything was built, after the checker showed that the first goals could not be met and compared runs from different days. With fresh agents, new seeds, and all arms on one day: `guided`, the new build without the skill, and the new build with it. The guide and the skill both count as read.

| Measure | Goal for the arm with the skill |
| --- | --- |
| Sessions that open a help page | At most one in ten |
| Characters read in `build`, `change` and `same` | No more than `guided` |
| Tokens in the same tasks | Reported beside it, whatever they are |
| Right answers | At most 2 points below `guided`, with no more stale answers or leaks |
| Facts that an agent accepts by itself | None |

The wiki kit has a task of its own: an agent follows the setup prompt on notes it has never seen, no line that a person wrote changes, and a second agent then answers questions from it. The skill is frozen by commit before the counted runs, and its examples share nothing with the tasks.

If the goals are missed, we say so in the kit and in the release notes, and claim nothing.

## Risks / Trade-offs

- [A skill costs words in every session, most on small jobs] → at most 1,500 characters, better 1,000, and counted as read.
- [A copied kit grows old] → the kits hold data and settings, and no copy of the guides.
- [The name of the product changes] → nothing is published before the owner has chosen it.
