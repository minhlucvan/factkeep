# Design

## Context

See [proposal.md](proposal.md) for the motivation and [the capability specs](specs/canvas/spec.md) for the behavior. This document chooses how the behavior is built.

The product basis is release `v0.4.0`. At the time of writing the `add-past-views` branch is 549 commits behind it and lacks some v0.4 docs and code: Views, Trusted HTML, page threads, page parts and kinds, and the runner's live work. The spec files under `knowledge/specs` match `v0.4.0`, but the docs and the app do not. The implementation must start from `v0.4.0` or a rebase, not from this branch as it stands.

v0.4 already has most of the machinery the canvas reuses: artifacts with versions, `rests_on` and `cites`; `Review` comments and threads with `Place`; tasks with claims, inputs and drafts, and the plan-first flow; pages with parts, kinds and Views; comments, approvals and staleness; the runner's live work and Stop; `/mcp` and the command line. The canvas adds the document, the native surface, the bridge to pages and tasks, and the bridge to agents. It adds no store, no agent runtime, no comment model and no chat.

Two constraints shape everything below. First, `Cite` names a place in the citing artifact and a fact key, and `Place::Element` is an element of that same artifact; a page passage cannot cite a canvas element through them. Second, an agent key can read the whole space and task snapshots are readable by space members; a selection or snapshot is prompt context, not a permission wall.

## Goals / Non-Goals

**Goals.** One engine-neutral production behavior for the pilot slice; the canvas as an ordinary versioned artifact; comments, proposals and task handoff that work without chat; a real page as the output, with the Plan page as one page view; honest provenance; no silent agent write; reuse of the existing task, comment, live-work and page machinery; and a clean path from the non-mergeable pilot to production.

**Non-Goals.** No realtime CRDT room, no per-canvas wall, no element-level citation or fine-grained staleness, no mandates over canvas proposals, no canvas proposals in Today or review, no dedicated `canvas.plan` tool, no new page kind/body/overlay, no chat or universal conversation box, no plugin API v2, no new agent runtime, no migration of existing data, and no merge of the pilot branch.

## Base and prerequisites

Start from `v0.4.0` or a branch rebased on it. Before applying this change, archive or sync the in-flight changes that own the machinery the canvas extends: `talk-in-one-thread` (`page-threads`), `run-dsh-agents` (`agent-messages`, `agent-sessions`, live work and Stop), `make-pages-people-can-use` and `put-parts-in-a-page` (pages and parts), `make-kinds-of-pages`, and Views/Trusted HTML. If `page-threads` is in the specs when this change is applied, its anchors are the home for the canvas comment requirements and `canvas-threads` folds into it as a modification; if page parts, page kinds and Views are in the specs, the Plan page view and the page pin fold into those capabilities. Do not build a second thread, page-part or live-work layer.

`talk-to-agents-anywhere` is not a prerequisite. Its universal conversation box is not part of this change and must not be pulled into the canvas. If the owner's "no chat now" also pauses that change, that is a separate decision.

## Decisions

### 1. The canvas is a new artifact body, not a plugin or a store

A canvas is a `Body::Canvas` artifact, format 1, with stable element IDs, frames and references. A canvas is a fact; its versions come from the existing commit path, and its cards refer to pages, facts and tasks by key and, where truth matters, by version. Elements are not facts, and the camera is not stored. `crates/contract` holds the shape; `crates/core` holds the outline, checks and patch rules; `crates/app` holds the checkpoint and expected-version path. No new store.

Rejected: one fact per element or a separate canvas database (two truths, more writes, no ledger history); a plugin/Trusted HTML canvas (the app would host plugin UI and lose the stable agent schema); an interim `Body::Json` in production (a shape that the contract, outline and search cannot guard). The pilot may prototype with JSON if that helps, but its code is not this change. Would reverse: a second real consumer that needs an object store or a plugin-defined canvas; or the artifact model cannot carry the required versions and references.

### 2. The engine sits behind an adapter; the pilot is a trial

The app talks to a `CanvasEngine` seam; Factkeep owns element IDs, frames and references. The pilot uses tldraw's 100-day trial behind that seam. Its package, bundle and CSP/Trusted Types exceptions are named by the owner, in writing, before build; the pilot branch is not mergeable and is not production. The production engine and licence are a later decision. Rejected: hard-wiring tldraw into the canvas model; Excalidraw as the semantic layer; a plugin UI runtime. Would reverse: the chosen engine cannot meet CSP, accessibility and performance within the timebox; the owner chooses an open-source engine or an owned semantic layer.

### 3. Comments, proposals and pages use the existing records

**Comments** are ordinary `Review` threads at `sys/reviews/<canvas>/cN`. An anchor is `Place::Element` for an element or frame, or no place for the whole canvas; a region is a frame that groups its elements. A thread follows the element ID; a removed element falls back with the old content and never moves to a copy. No new comment store, no new anchor shape for a marquee region in this change. Rejected: a chat message store; a second comment system; a new multi-element `Place` now. Would reverse: the pilot needs comments on an arbitrary marquee region that is not a frame; then design a region anchor.

**Proposals** are a new reserved record, `_canvas_proposal`, at `sys/canvas-proposals/<canvas-id>/<agent>/<n>`, following the suggestion pattern: the canvas, the base version, the typed operations, the author and the decision are on the record, and it rests on the canvas version it saw. It is outside the canvas key, so the newest accepted canvas never holds unaccepted content. Only the canvas tool writes it; a plain write or push of a canvas by an agent is refused. A person with the role to work accepts or rejects; the accept is a sealed person's decision and writes one new canvas version in the same commit, together with the proposal's decision; the canvas version's recipe names the proposal and the agent. A stale base is refused, not silently rebased. Reject writes no canvas version. Undo is a person's further act that writes a new canvas version with the content before the accepted one; the accepted version and the undo version both stay. No mandate applies in this change; pending proposals are read on the canvas, not listed in Today or review. Rejected: proposed elements inside the canvas with a status; the page `_suggestion` record (words only); artifact drafts (whole pages); auto-apply by a mandate; silent rebase. Would reverse: the pilot shows the no-rebase rule causes proposals to be rejected for staleness and the owner accepts an explicit rebase or a mandate rule; or a second consumer needs proposals in the task/review queue.

**Pages** are ordinary artifacts. A page made from a canvas rests on the canvas version (`rests_on`) and lists the element IDs it used in its source part; it does not use `Place::Element` to claim that a passage cites a canvas element. A newer canvas version marks it stale by the existing artifact staleness; an update is a new page version. The Plan page is an app page view or template over ordinary page content, not a new fact kind, body or overlay; it uses page text, parts and Views, with Markdown plus page parts as the fallback. Approval is the existing artifact review; Create tasks is a page action after approval, using the ordinary task flow. A task card on the canvas holds a task key and reads the task's state; it does not copy the state into the canvas. Rejected: a `Body::Plan`; a new page kind; a canvas overlay; reusing the task plan-first job page as the page model; a new staleness engine. Would reverse: page views/parts cannot express the plan layout even after extension; then extend the page model, not the canvas.

### 4. The agent reaches the canvas by comments, tasks and three tools

`/mcp` and the CLI get `canvas_read`, `canvas_comment` and `canvas_propose` (the product text may call them read, comment and propose). A read returns the version, outline, selected IDs and a snapshot reference; a comment is an anchored thread; a propose is a typed operation list against the version the agent saw. A moved base is refused with both versions named. An agent never accepts, rejects or approves. A read-only key is offered no canvas write. `/mcp` grows to three more tools and the proposal sets its total under 12,000 characters (from 10,000); `factkeep --help` names the new commands and the proposal sets its one-page budget under 3,300 characters (from 3,000). The exact sizes are measured in the week-0 spike. The local stdio MCP server keeps its fact-tool budget under 5,000 characters; canvas work is on `/mcp` and the CLI. Rejected: folding the operations into `read`/`hold`/`push` (less clear for agents); MCP only (no command line for an agent with a shell); a plugin or bundle tool (plugin API v2 is not built); a silent budget increase. Would reverse: the owner prefers the present budgets, in which case the operations fold into existing tools or ship on `/mcp` only; or the measured tools exceed the proposed limits, in which case the owner re-decides before build.

The snapshot is rendered in the browser from the selection and stored as an ordinary file that the task carries as an input. `canvas_read` gives its key and version, not image pixels. An agent that has a shell or a runner reads the file; an agent with only `/mcp` gets the structured outline and must not be described as having read a sketch it cannot see. Carrying image content over `/mcp` is not in this change. Rejected: a server-side rasteriser and a new image service. Would reverse: the owner wants an MCP-only vision agent; then extend the MCP image path in a separate change.

### 5. The Activity drawer is an inspector, not a conversation

The drawer is a read model over existing live work, pending proposals, open tasks and recent entries from comments, tasks and proposals. It has no message store and no write endpoint beyond Stop. For an agent on a harness, it shows the live work its page shows and reuses the existing Stop; for any other agent it shows comments, tasks and proposals and says that Factkeep does not run it. Stop is confirmed only after the runner confirms. The agent-page message and the planned universal box stay outside the canvas. Rejected: a canvas chat panel, a canvas inbox, or repurposing the agent-page message as a canvas thread. Would reverse: the owner explicitly asks for a conversation surface after the pilot; that needs its own design, retention and security pass.

### 6. Task handoff is a normal task with pinned inputs

Give work creates an ordinary task. Its inputs pin the canvas key@version, the selected IDs and their JSON, a snapshot file and the linked facts at their versions. A selection is optional; the whole canvas can be handed over. The snapshot leaves out facts the requester may not read. The task shows in the existing inbox and board; agents claim it as any task. An agent key can still read the whole space, and task snapshots and files are readable by space members; the handoff says so. Rejected: a new task type; embedding the whole canvas in a task; a selection-level wall or database handle for the agent. Would reverse: a real wall or per-canvas privacy is funded; or a new context protocol replaces task inputs.

### 7. Presence, realtime and the pilot are separate

The pilot is single-driver and turn-based. Saves are checkpoints; there is no CRDT room. The app can use existing reads or the existing news path for updates; content must not be moved through `/v1/news`. Rejected: a Yjs room or live multi-cursor now; offline cache. Would reverse: the pilot shows teams need simultaneous editing to get value; then design the room as a separate phase.

The pilot itself is an experiment under the plan's rules: non-mergeable, under owner-signed waivers, and it will not pass `cargo xtask verify`. This change is the production promise. Its tasks start after the pilot gate says go; after a go, reuse what passed and remove every waiver. The pilot cannot archive this change, write specs or fill `verification.md`. Rejected: merging the pilot or archiving from it. Would reverse: the owner accepts a permanent exception (not recommended) or the pilot stops (then no archive, and the specs remain a proposal only).

## Risks / Trade-offs

- **Base and sync:** the branch is far behind v0.4.0 and some owning capabilities exist only in changes → start from v0.4.0 or a rebase; archive/sync the prerequisites; re-home the deltas; prove the scenario markers against the resulting specs. Do not build the canvas on `add-past-views`.
- **Engine and guards:** tldraw may need package, budget and CSP exceptions → name the exact pilot waivers; the production engine must meet the app's budgets or the owner changes them; if no engine can, stop and re-decide. Never weaken a guard silently.
- **Agent tool budgets:** three new tools add context cost → measure in the week-0 spike; keep `/mcp` under 12,000 and the help page under 3,300; if the owner will not accept, fold into existing tools or ship on `/mcp` only. The stdio MCP server's six-tool budget stays.
- **Proposal friction:** refusing a stale base can reject proposals for unrelated canvas edits → the pilot measures staleness and rejection; an explicit rebase or mandate rule is a later, owner-approved change. The no-chat and no-rebase rules are deliberate.
- **Whole-version staleness:** any newer canvas version stales a page → measure the false alarms; element-level references and a finer rule are Phase 2. The page says what it actually knows.
- **External agents:** Factkeep cannot see or stop an agent that runs elsewhere → the drawer does not claim it; show comments, tasks and proposals; the pilot uses a harness or a CLI-capable agent where live work and images matter.
- **Plan page:** the liked layout is page-view work → use page text, parts and Views; extend them if needed; keep Markdown + parts as the fallback; cut plan polish before cutting page-as-page.
- **Selection is not a wall:** an agent key can read the whole space and task files are readable by members → exclude unreadable facts from snapshots; say so at handoff; test two spaces and roles; do not promise per-selection privacy.
- **Old readers and rollback:** an older reader treats a canvas body as unreadable → it must not overwrite it; a new server must not downgrade over data it cannot read; backups before a downgrade; no data migration.
- **Chat conflict:** the in-flight `talk-to-agents-anywhere` plan is not a dependency → keep it out of the canvas; if the owner pauses it, record that separately; the canvas tests fail if a composer or message list appears.
- **Scope creep:** parity features and plugin API v2 → the Not in this change list; freeze; the pilot gate and owner review decide any addition.

## Rollout and rollback

No existing data is migrated: a canvas is a new artifact body and proposals are new reserved records. Deploy the code after a pilot go and the owner's decisions. Rollback stops new canvas writes and the app's canvas view; the stored canvases, proposals, tasks and pages remain as facts, and an older reader shows a canvas as unreadable without overwriting it. Do not downgrade over canvases you need to read; keep a backup. The pilot branch is separate and must not be merged. No code, spec or decision is applied by writing this design.

## Open Questions

- The exact reserved key and field names of `_canvas_proposal`, and whether the acceptance recipe or a sidecar carries the proposal/agent/person names. This is a contract task and does not change the approach or the tasks.
- The exact way the app selects the Plan page view after v0.4's page views and parts are in the base (a built-in template beside a page, a page view, or a page part). The fallback is Markdown plus page parts; the behavior is fixed by the spec.
- Whether the agent's accepted-proposal provenance belongs in the fact's recipe or beside it; the history must name the proposal, agent and person either way.
