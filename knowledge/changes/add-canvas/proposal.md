# A canvas where people and agents think together

**1 January 2027 · Owner-approved · Pilot build in progress; production tasks start after the pilot gate**

## Why

A team's thinking often begins as a sketch, a whiteboard and a pile of notes, and then has to be written again as a page and a task. The copies drift, the sources are lost, and the agent that could help is in another window. The owner asked for a native canvas where people sketch anything and work beside an agent, with **no chat frame**: the agent may run from Claude, Codex or a runner, or it may comment and take tasks. Comments, presence and proposals are the canvas's conversation. **Plan is a page**, not what the canvas is for. The pilot in [the plan](../../../docs/plans/agent-planning-canvas.md) is the next evidence; the canvas is not yet proven.

## What Changes

- **A canvas is a fact.** A new versioned artifact with stable element IDs, frames and cards that name pages, facts and tasks. Saves are checkpoints and make versions; its text and outline can be read by agents and search. It follows the space's rights and keeps no second store.
- **A native canvas surface.** Text, sticky notes, shapes, connectors, ink, frames and cards; select, move, group, pan and zoom; present frames; a keyboard path and a text outline. It runs under the app's CSP, Trusted Types and appearance rules, with the engine behind an adapter. The pilot may use tldraw's 100-day trial under owner-signed waivers; the production engine and licence are decided later.
- **Comments and tasks, not chat.** Anchored threads with @mentions live on elements, frames and regions; an agent answers in the thread. A person can hand a selection, a frame or the canvas to an ordinary task with a snapshot and linked facts at pinned versions. Agent changes wait as proposals outside the accepted canvas and are accepted or rejected by a person. The canvas shows live work and Stop only where Factkeep runs the agent and can see or stop it; an external agent works through MCP and the CLI and nothing is faked. There is no composer, message list, inbox, channel or DM on the canvas.
- **New page is a real page.** New page opens an ordinary Factkeep page at its normal address and tab, with its page features. The plan page is one example: its liked content is a page view or template over page content, not a new fact kind, body or canvas overlay. A page names the canvas version and element IDs it came from, becomes stale conservatively when the canvas moves, and carries review, approval, Create tasks and task status. Other page types, tasks and a session that stays on the canvas are valid; there is no canvas-to-plan funnel.
- **Agents reach a canvas with typed tools.** `/mcp` and the command line offer read, comment and propose operations against a version the agent saw; no operation decides. These grow the documented agent surface: this change proposes `/mcp` under 12,000 characters (from 10,000) and `factkeep --help` under 3,300 (from 3,000). The owner may instead fold the operations into existing tools and keep the limits.
- **The pilot is separate.** This change is the production promise; its tasks start after a pilot go. The pilot build is an experiment under its own [rules](../../../docs/plans/agent-planning-canvas.md#42-pilot-only-engineering-rules): non-mergeable, under owner-signed waivers, and it will not pass `cargo xtask verify`. It cannot archive this change or write specs.

## The rules that must change

[Vision](../../Vision.md) now says a **canvas over the ledger** is for thinking and collaboration that can become pages and tasks, and [Foundation](../../Foundation.md) carries the same narrow exception. The owner amended both on 1 January 2027. The boundary is not a general design tool, not a notes-editor replacement, not a chat, and not a canvas-to-plan funnel. See [the decision](../../decisions/D-a-canvas-over-the-ledger.md) and [research §2.4](../../../docs/research/agent-planning-canvas/research.md#24-the-conflict-with-accepted-non-goals).

No rule change is needed for the no-chat boundary: Vision already says there is no chat in front, and Foundation puts a chat for agents out of what we build. The existing agent-page message is not the canvas. The planned universal conversation box (`talk-to-agents-anywhere`) is paused by the owner on 1 January 2027 and is not built for now.

## The owner decides

**Recorded, 1 January 2027.** The owner confirmed the five decisions below and asked to make the canvas experienceable as soon as possible. They are recorded in [D-a-canvas-over-the-ledger](../../decisions/D-a-canvas-over-the-ledger.md). The first experience slice is a native React/SVG surface in the pilot worktree under the existing CSP and Trusted Types, so it exercises no tldraw waiver; tldraw's trial stays approved for a parallel spike. Provenance stays as proposed until the pilot decides.

| Decision | What this proposal recommends | Before |
| --- | --- | --- |
| Scope and non-goals | **Approved.** A native canvas; the narrow Vision/Foundation amendment is written in Vision and Foundation. | Implementation |
| Licence and guards | **Approved.** The tldraw 100-day trial and pilot-only waivers (allowlist, bundle budget, CSP/Trusted Types and tool/help budgets); the pilot is non-mergeable and will not pass `cargo xtask verify`. The first slice is native and exercises no waiver; the production engine and licence stay for later. | Pilot |
| Agent tool budgets | **Approved.** Dedicated read, comment and propose operations, with `/mcp` under 12,000 characters and `--help` under 3,300, measured in the week-0 spike; if they do not fit, fold them into existing tools. | Implementation |
| Proposals | **Approved.** Only a person with the role to work accepts or rejects; no mandate covers a canvas proposal; a moved base is refused, not rebased; pending proposals are shown on the canvas and not in Today or review. | Implementation |
| No chat | **Approved.** No chat, composer or conversation on the canvas. The existing agent-page message stays outside the canvas. The universal conversation box (`talk-to-agents-anywhere`) is paused on 1 January 2027. | Implementation |
| Provenance | A page pins the whole canvas version and lists element IDs; no element-level citation or fine-grained staleness is claimed in this change. The pilot measures how often the whole-version stale signal cries wolf. | Implementation |
| Pilot and this change | The pilot tests the direction under the [pilot rules](../../../docs/plans/agent-planning-canvas.md#42-pilot-only-engineering-rules). This change is the production promise and is applied only after the pilot gate says go. | Pilot go |

The pilot's teams, calendar, measures, consent and budget are in [the pilot proposal](../../../docs/research/agent-planning-canvas/mvp-pilot.md) and [the plan](../../../docs/plans/agent-planning-canvas.md). Plugin API v2 is not decided here and follows after the pilot.

## Capabilities

### New Capabilities

- `canvas`: the versioned canvas artifact, its stable elements and frames, saves, outline and rights
- `web-canvas`: the app's canvas surface, present mode, keyboard path and the app's guards
- `canvas-threads`: anchored comment threads on canvas elements, frames and regions, with people and agents
- `canvas-agent`: honest presence and Stop, task handoff, typed agent tools and the no-chat rule
- `canvas-proposals`: proposed changes that wait outside the accepted canvas, and a person's accept, reject or rebase
- `canvas-handoff`: New page as an ordinary page, the Plan page view, the canvas pin, tasks and status back on the canvas

### Modified Capabilities

- `mcp-over-http`: `/mcp` offers the canvas tools to a key, a read-only key is offered no canvas write, and the tool character budget rises from 10,000 to 12,000
- `command-line`: `factkeep --help` names the canvas commands and its one-page budget rises from 3,000 to 3,300 characters

The existing artifact, task, comment, live-work, approval and staleness machinery is reused. There is no change to `artifacts`, `agent-tasks`, `agent-messages`, `agent-sessions`, `staleness`, `review-app` or `team-app`. The existing page-thread, page-parts and page-kind capabilities are not yet in `knowledge/specs`; `design.md` says how these deltas fold into them once they are archived.

## Impact

- **Owner of the change:** `crates/contract` for the canvas shape and element identity; `crates/core` for the outline, patches and stale reading; `crates/app` for checkpoints and the version guard; `crates/team` for threads, handoff and proposals; `crates/server`, `crates/mcp` and `crates/cli` for the tools and commands; `crates/review` for serving the app; `web/app` for the canvas and the Plan page view; `xtask` for the budgets and guards.
- **No new Rust crate and no new import rule.** The shapes go in `crates/contract`, the pure rules in `crates/core`. The canvas engine is a web dependency behind an adapter; its package and budget exception is the owner's pilot decision above, not a Rust import rule.
- **No new store, no new runtime and no conversation record.** A canvas is an artifact; proposals live outside its accepted versions; comments and tasks stay in the places they already have. Agent tools and CLI commands grow the documented budgets.
- **Guards are release gates.** The tests mark each scenario with `/// Scenario: <capability>: <name>`, and production runs `cargo xtask verify`. The pilot branch's waivers are not a precedent. The engine must pass CSP, Trusted Types, keyboard and performance checks before production.
- **Basis and prerequisites.** Product behavior is checked against release `v0.4.0`. The working branch is behind it and lacks some v0.4 docs and features (Views, Trusted HTML, page threads, live work); before applying this change, start from `v0.4.0` or a rebase and archive or sync the related in-flight changes. The deltas then fold into the capabilities that exist; do not build a second thread, page-part or live-work layer.

## Not in this change

- Any chat or conversation UI: composer, message list, chat inbox, channels, DMs, or the planned universal conversation box. Existing agent-page messages are not changed.
- Plugin API v2, Trusted HTML actions, plugin surfaces or acts, and any public marketplace. `extend-plugin-api` follows after the pilot as a separate change.
- Live multi-cursor editing, Yjs/CRDT rooms, offline, mobile, public links, guests, per-canvas privacy or a selection-level wall.
- Playbook or run start from the canvas or app, external tracker connectors, a second tracker, templates, timers, voting, rich text, embeds, custom node types or multi-agent choreography.
- Element-level citation, fine-grained staleness, mandates over canvas proposals, canvas proposals in Today or review, a dedicated `canvas.plan` agent tool, or changes to the existing task plan-first flow.
- The production engine and licence decision, the pilot build itself, and any merge of the pilot branch.
