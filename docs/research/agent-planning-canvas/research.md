# Agent–Human Canvas: research and recommendation

**1 January 2027 · Research brief for the owner · Pilot build started after the owner's decision**

> **Basis.** Product behaviour and product-file links use release `v0.4.0` (tag `v0.4.0`, 31 December 2026). The working branch `add-past-views` is not an ancestor of that release and lacks some v0.4 docs such as Views and Trusted HTML; product links therefore go to the v0.4.0 tag, while new research files are relative links. Before implementation, re-check the branch that will carry it.
>
> **Evidence labels.** `[validated]` = observed in this repository or the v0.4.0 tag. `[researched]` = a primary public source, linked in §11. `[assumption]` = a belief the MVP pilot must test. Nothing here was measured with users.

## 1. The answer

**Build the loop, not a Miro clone.** Factkeep should add a native **Canvas**: a shared visual surface where a person sketches anything and works beside an agent that can answer, group, find facts, comment, discuss and propose changes on the same objects. The agent is a **general collaborator**, not a plan generator and not a chat buddy: its **presence and activity** show what it is doing, and **comments/@mentions, task handoff and proposals** are how a person reaches it — with no chat panel now. **Canvas and Page are separate primitives:** a page is an ordinary Factkeep page with its own view, history, comments and links; a plan is one kind of page, not the destination of the canvas. The canvas goes to anything — a page (plan, summary, decision, brief, free page), tasks, comments, or simply thinking together — with execution status able to return to the canvas. The canvas is the *thinking surface of the fact ledger*, not a new design tool or chat app.

The recommendation has five parts:

1. **Product:** one canvas per work item; freeform sketch + notes + frames/presentation; **agent presence/activity** (live work and Stop where Factkeep runs the agent, pending proposals, tasks, recent activity) plus **anchored comments/@mentions** and task handoff for collaboration; **no in-app chat or conversation panel now**; proposals and comments as collaboration outputs; **New page** (a real page; plan is one page type/example) and tasks as optional outputs; no canvas-to-plan funnel, no second ticket tracker, no Miro feature race.
2. **Engine:** the new requirements make Canvas a typed, extensible collaborative document, not a drawing surface. Excalidraw is demoted to a sketch/embed option. Run a bake-off between **tldraw** (mature; paid licence) and **Tiptap Whiteboard** (closest to the existing Tiptap stack; paid alpha) for the production engine. For the MVP pilot, use **tldraw's 100-day trial licence for evaluation** after a two-day load and waiver spike in week 0, approved by the owner; that is not a production licence decision. If the core must stay MIT/Apache, the open options are **BlockSuite (MPL-2.0)** or a Factkeep-owned semantic canvas layer on permissive primitives; plan for slower delivery.
3. **Plugin API v2:** improve it by **extending what v0.4 already has instead of inventing a parallel UI stack**: v0.4 already ships agent-authored declarative **Views** and **Trusted HTML** frames. v2 adds (a) **read-only data surfaces** using the same view look vocabulary (and app-owned slots), rendered by Factkeep; (b) **acts** that create ordinary tasks instead of writing directly; (c) **target context** and typed **agent operations** for canvas reads, comments and proposals. No plugin HTML/JS/CSS is rendered by the app for v2; arbitrary client UI later extends the Trusted HTML frame model (trusted exact version, closed frame, bridge reads, then declared actions) rather than a new sandbox protocol. Canvas is the first consumer of the internal version of this API.
4. **MVP pilot:** an **eight-week build-and-use window** (five build weeks, one dry run, two pilot weeks) with two design-partner teams, plus a preparation week and a decision week. The gate is a productivity outcome with a collaborator test: the pilot uses an approved **plan page** as its chosen example output (two teams produce one from a sketch with linked tasks at least twice, faster than their baseline), while Scout is useful as a general collaborator through **comments/@mentions and task handoff** (people know what it is doing, can reach it without chat, and its proposals are worth accepting). Other page types and sessions that end on the canvas are recorded as valid outcomes; the canvas is not required to produce a plan. Details: [mvp-pilot.md](mvp-pilot.md).
5. **What is not in this direction:** a canvas-to-plan funnel; a plan overlay on the canvas; a plan-only product; an in-app chat/conversation panel, chat inbox or channels; a Canva-style design tool, a FigJam/Miro facilitation suite (timers, voting, template marketplace), a new workflow engine, a second tracker, a public/network plugin marketplace (the local v0.4 Marketplace stays), or arbitrary third-party UI code running in the app. **It also conflicts with the current accepted non-goals and needs an owner amendment: see §2.4.**

## 2. Why this direction

### 2.1 The gap

People think spatially: they point at a sticky, sketch a flow, group three options, cross one out. Existing Factkeep pages and comments are strong for written decisions but weak for the ten minutes *before* a plan exists. Today that thinking goes to a whiteboard or a sheet of paper, and the result is copied back into a page and tasks by hand. That costs time and loses the thread from a sketch to a task.

Agents have the opposite shape: good at reading, summarising and drafting, poor at participating in a shared visual space unless someone hands them the right context and actions. A canvas gives an agent a **place to look and a place to act** — viewport, selection, IDs, screenshot, comments, proposals — and lets the person see where the agent is working. tldraw reports the same lesson from its spatial harness: agents on a canvas behave differently from chat, and multiple agents become easier to manage when their state is visible in space ([tldraw, September 2026](https://tldraw.dev/blog/harnessing-the-agents)).

This is no longer an empty category. Mural launched an MCP server in November 2026 that brings existing agents onto canvases and sends accepted action items to Jira, Linear and GitHub ([Mural, 17 November 2026](https://www.mural.co/press-releases/mural-launches-multiple-new-ai-capabilities)). tldraw ships an agent starter kit and a spatial harness. AFFiNE already combines docs, whiteboards and databases. **“An agent on a canvas” is table stakes; Factkeep's difference must be the complete loop through its ledger:**

- every proposed change and every page created from the canvas can be traced to a canvas version and to the facts/pages it rests on;
- agents propose and people approve (the first canvas slice is a person's yes; a later change may let a mandate permit a specific change);
- the output is not a dead image: it becomes a real page (a plan is one example) and/or tasks (and, where supported, a playbook/run), and execution status comes back;
- data stays in the user's store, the code is open/self-hostable to the extent the owner chooses, and any agent can join over MCP.

The product-owner's draft positioning research already warns against competing head-on with Notion/AFFiNE/Miro on feature breadth and recommends owning the fact-ledger/agent-team intersection (a positioning memo and competitor notes, untracked in the local space). This canvas should prove that positioning, not dilute it.

### 2.2 Jobs the pilot must make easier

| Job | Today | With the Canvas |
| --- | --- | --- |
| Turn a vague idea into something a team can discuss | Notes, or a separate whiteboard | Sketch + notes + frames on a shared surface, presentable in the app |
| Ask an agent about the work, see what it is doing, get general help without a chat panel | Paste context into chat, or ask in a page comment; the agent works elsewhere | Scout is present on the canvas; the Activity drawer shows what it is doing; comments/@mentions on elements/regions or a task handoff take asks like "group these", "what's missing?", "find related facts"; longer work becomes a task; no in-app chat |
| Turn what is on the canvas into a page | Manual rewrite into a page; context is lost | **New page** creates a real page (plan, summary, decision, brief, free page) that rests on the canvas version; deterministic export still works without AI; plan is one page type |
| Turn a page into work | Manual task creation; links by hand | Task proposals linked to the page/canvas; external tracker via a connector; process/playbook start remains CLI/MCP until an app flow exists |
| Keep a page true while work moves | The page is a snapshot; nobody knows what changed | Task/run status shown on the canvas; a newer canvas version marks the dependent page stale |
| Present the idea | Screenshot or another tool | Frames + a present mode; provenance stays available outside the presentation |

### 2.3 What “productivity” means here

Productivity is not “many canvas tools”. For this project it means fewer handoffs: **less copy-paste, fewer places a decision lives, faster time to an approved page with owners and tasks, and less rework when the work changes**. The pilot measures this with a plan page as one chosen example; other page types remain valid. See [mvp-pilot.md](mvp-pilot.md#6-measures). A larger canvas feature set that leaves the handoff manual does not count as progress.

### 2.4 The conflict with accepted non-goals

**This direction needs an explicit owner amendment, not just a plan.** The accepted Vision says Factkeep is “not a hosted service, a chat app, a notes editor, a general scheduler, a vector database, a replacement for Git, or a tool that calls a model by itself” ([Vision, v0.4.0](https://github.com/minhlucvan/factkeep/blob/v0.4.0/knowledge/Vision.md)). The accepted Foundation lists “a visual designer, a word processor or a dashboard” under **What we should not build** ([Foundation, v0.4.0](https://github.com/minhlucvan/factkeep/blob/v0.4.0/knowledge/Foundation.md)). A freeform sketch canvas with frames and presentation is a visual editor; calling it “not a notes editor” does not make that go away.

The amendment should be narrow and testable: a **Canvas over the ledger**, for thinking and collaboration that can become pages/tasks/process — not a general design tool, not Canva templates/assets, not a notes editor replacement, not a chat, and not a canvas-to-plan funnel. It should also record that pages and tasks remain the durable outputs and the canvas is a surface, not a second kind of truth. Only the owner changes Vision/Foundation; the existing change process requires a decision note and a spec, not a silent expansion.

## 3. What Factkeep already has (v0.4.0)

| Piece | State in v0.4.0 | What it means for the canvas |
| --- | --- | --- |
| Fact ledger and versions | Built; commits add versions, never overwrite ([D-commits-add-versions, v0.4.0](https://github.com/minhlucvan/factkeep/blob/v0.4.0/knowledge/decisions/D-commits-add-versions.md)) | A canvas is versioned like any other fact; no new store or table is needed |
| Artifacts, pages, files | Markdown/HTML/table/JSON/file/folder bodies; page files can be uploaded in the app (v0.4.0). Pages have title, properties, text/blocks, page parts, Views, comments, history, links and permissions; pages are rendered by page views | A **plan is an ordinary page** rendered by a Plan page view; extend current page views/parts/Views if the layout needs it. Canvas can be a new artifact body; images/files already have a path |
| Comments and threads | Page- or word-anchored; `@agent` answers in place; “Make it work for someone” turns an answer into a task (v0.4.0) | Extend anchors to canvas elements/regions; do not invent a chat |
| Tasks and plan-first | Task inputs pin fact/artifact versions; “Hand over, plan first” makes an agent write a plan page that waits for approval (v0.4.0) | The page/task loop should reuse this flow, not build a parallel one |
| Playbooks / runs | Runs exist through CLI/MCP; the app in v0.4 shows only the yes to a playbook and the tasks of a run, not a playbook page or a start button ([limits, v0.4.0](https://github.com/minhlucvan/factkeep/blob/v0.4.0/docs/limits.md)) | Page/task handoff is the pilot's output; plan is one page type. Starting a process from the canvas/page is new work (CLI/MCP first, app UI later), not something the pilot can assume. |
| Agents, runner, MCP, CLI | External agents over MCP/CLI; built-in agents via runner; ACP behind a wall | Canvas agent actions should be MCP/CLI tools plus task inputs; no new agent runtime |
| Spaces, roles, approvals | A space is the wall; roles read/work/approve/manage; no walls inside a store in v0.4.0 ([limits, v0.4.0](https://github.com/minhlucvan/factkeep/blob/v0.4.0/docs/limits.md)) | A canvas inherits its space's visibility; per-canvas privacy outside a space needs a separate decision |
| Views and Trusted HTML | Views: agent-authored `view.toml` pages with declarative looks (number, table, board, cards, list, calendar, bars, line, progress, text, HTML), per-viewer rights, approved versions, personal copies; placed on pages/top of kinds. Trusted HTML: an `html` look may run its exact trusted version in a separate closed frame; scripts read only named rows through `factkeep.read/on`; `may_reach`; trust is per exact version/person; **actions are not yet** ([Views, v0.4.0](https://github.com/minhlucvan/factkeep/blob/v0.4.0/docs/views.md), [Trusted HTML, v0.4.0](https://github.com/minhlucvan/factkeep/blob/v0.4.0/docs/trusted-html.md)) | The app already has a data-view vocabulary and a disciplined UI-code frame. Plugin v2 should extend these, not duplicate them. A read-only HTML view cannot edit a canvas; the canvas pilot is native. |
| Local Marketplace | v0.4 has a local Marketplace page with built-in agents/plugins and a folder upload; it fetches nothing from the internet and runs nothing before a person's yes ([limits, v0.4.0](https://github.com/minhlucvan/factkeep/blob/v0.4.0/docs/limits.md)) | Reuse it for plugin bundles and approvals. “No marketplace” in this bundle means no public/network plugin marketplace, not removal of the local one. |
| Plugin protocol | Six kinds return files/proposals/scores/report; bundles can show only `AppPart::Agents` and hold no code ([bundle.rs](https://github.com/minhlucvan/factkeep/blob/v0.4.0/crates/contract/src/bundle.rs), [plugin standard](https://github.com/minhlucvan/factkeep/blob/v0.4.0/knowledge/decisions/D-plugin-standard.md)) | Strong data plugins; no way for a plugin bundle to supply a contextual surface, acts or targets. Views/Trusted HTML are agent-authored, not plugin-bundle surfaces. |
| Canvas / whiteboard | None. The graph view is a read-only Canvas 2D drawing ([board.ts, v0.4.0](https://github.com/minhlucvan/factkeep/blob/v0.4.0/web/app/drawing/board.ts)); a `.canvas` file comes in as text, not as a drawing ([folder.md, v0.4.0](https://github.com/minhlucvan/factkeep/blob/v0.4.0/docs/folder.md)) | No hidden engine to reuse; this is a new native surface |
| Strict UI guards | CSP `default-src 'none'; script-src 'self'; style-src 'self'; connect-src 'self'; img-src 'self' blob:` plus Trusted Types `'none'` ([api.rs, v0.4.0](https://github.com/minhlucvan/factkeep/blob/v0.4.0/crates/review/src/api.rs)); app dependencies MIT/Apache/BSD/ISC only ([web.rs, v0.4.0](https://github.com/minhlucvan/factkeep/blob/v0.4.0/xtask/src/web.rs)); loads under 200 KB first / 160 KB later ([app.rs, v0.4.0](https://github.com/minhlucvan/factkeep/blob/v0.4.0/xtask/src/app.rs)) | Any engine or plugin UI must pass these; a full editor is larger than the current lazy-part budget. The v0.4 allowlist also admits BSD-2-Clause. |

**Gaps that matter most:** no canvas document or UI; no element-anchored thread model in the app; no structured canvas actions for agents; no visual selection-to-task input; no page-from-canvas path; no surface/act/target API for plugin bundles; no realtime collaboration layer for canvas objects; no image reading by MCP-only agents (v0.4.0 limits). Views and Trusted HTML are strong primitives to reuse for plugin surfaces and later UI plugins, but neither is a canvas editor. The engine question is real, but it is not the only work.

## 4. The collaboration loop

```
      SKETCH                    CO-WORK                         NEW PAGE / TASKS             CONTINUE
  person draws,            ask Scout anything            plan page + tasks         agents/people do
  writes, groups,   --->   (question, group, facts, --->  (agent-drafted or  --->  the work; status
  frames, presents         propose, sketch, plan)        deterministic)            returns to the
                           comment/@mention as it works;                           canvas; page
                           accept/reject changes                                   stales if the
                                                                                   canvas changes
```

**The agent is a collaborator, not a plan generator and not a chat buddy.** Its presence and activity make it legible; anchored comments, @mentions and task handoff are how a person reaches it. Plan pages and tasks are outputs the agent or the person can choose to make, not the reason the agent exists. A chat panel with a composer is explicitly **not** part of this concept now; a panel that opens with a required selection and one "Draft plan" button would also fail the owner's brief.

### 4.1 Agent presence, comments and activity — no chat frame

**No in-app chat now.** On a canvas, people do not need a chat frame: they point, comment, sketch, edit and wave. The agent joins in the same way — presence, anchored comments/@mentions, proposed changes and tasks. There is no composer, no conversation panel, no message list, no chat inbox or channels. The **Activity drawer** is a compact status-and-control inspector, not a messaging surface, and the canvas stays the primary place. The future may add a conversation surface if named users ask; it is not a pilot dependency. The in-flight universal conversation box (`talk-to-agents-anywhere`) is not part of this canvas and not a prerequisite; if “no chat now” covers it too, that is a separate owner decision to pause it.

**Presence and status.** Scout is visible on the canvas at the place it is working, and in a small topbar chip/drawer header: name, "agent on this canvas", and a plain status (Ready, Working, Waiting for you, Needs review). The drawer can collapse without losing presence. Multiple agents would each have their own presence and location; one agent is enough for the pilot. A source label can say that the agent runs from Claude/your runner or from a first-party runner.

**Now / activity.** While working, the Activity drawer shows a live, human description (not only a spinner or raw tool calls) and compact steps: "Reading 6 selected elements", "Checking 2 linked pages", "Grouping 4 notes into 2 themes", "Proposing 2 notes". A **Stop** button interrupts the work. When done, the steps become a short recent-activity list and a "waiting for you" summary. Activity must be honest: if the agent is waiting on the person, is offline, or cannot read a sketch, say so.

**Harness and external agents.** Live work and Stop belong to an agent that runs on a harness. Factkeep shows them only for such an agent; an external Claude/Codex agent over MCP/CLI shows its comments, tasks and proposals, and the canvas says that Factkeep does not run it. The pilot must not claim a Stop it cannot prove.

**Comments and @mentions are the conversation.** To ask Scout anything, comment on a sticky, region or frame and @Scout (or another agent): "group these by theme", "what's missing?", "find related facts", "explain this", "propose a change", "make a plan page". Scout replies in the same anchored thread, can ask a clarifying question, and the thread can be resolved. This is like Miro/Figma comments — durable, attached to the work, and the only "conversation" in the pilot. A selection offers **Comment** and **Give work**; no element selection is needed to comment on the canvas. The agent's reply is a comment/answer, not a chat message; the thread is the record.

**Ask versus give work.** A short question or feedback lives in an anchored comment thread. Longer work is handed off as an ordinary **task** with the canvas key@version, selection IDs, linked facts and a rendered snapshot. The agent claims/works through the existing task machinery or an external agent (Claude, Codex, Cursor, a runner) over MCP/CLI; its result comes back as a comment, proposal or page. Factkeep does not host the agent's chat or model; comments and tasks are the interface, so an agent can work from Claude or any harness the person already uses.

**Activity, not messages.** The Activity drawer lists: Now + Stop; pending proposals with Accept/Reject; open tasks (for example "T3 in progress"); recent activity entries ("Scout commented on Support call…", "Scout proposed 2 notes", "Scout created page v1"). It has no composer, no message bubbles and no conversation history. Presence/activity may be derived from real task steps, comments and agent calls; it must not be fake decoration. Comments and tasks are the durable collaboration record; the drawer is an inspector over them.

**Proposals and outputs.** Agent changes appear on the canvas as proposed objects, distinct from accepted content, with accept/reject. Not every interaction ends in a proposal: answers, questions, grouping suggestions, summaries and anchored comments are first-class collaboration outputs. Pages and tasks are **outputs/actions** ("New page", "New task"); a plan is one page type. Page review, approval and "Create tasks" live on the page. A subtle topbar "New page" action keeps them reachable.

**Human control.** The person can stop work, accept/reject changes, comment again, edit anything, or hand over a task. Nothing the agent does is silent; pages/tasks follow the proposal/approval rules. Presence and activity make the agent legible without pretending it is a person.

This is a design requirement for the pilot, not later polish: a plan wizard with a fixed "Ask about selection → Draft plan" flow, and a chat panel/composer, are both explicitly rejected for now.

### 4.2 Sketch anything

The canvas needs freeform ink and shapes as well as text and notes; a card-only canvas would not meet the owner's brief. MVP objects: text, sticky note, shape, connector, freehand ink, frame, and page/fact/task cards. Images can use the existing file path but may wait; rich embeds, tables and custom widgets wait longer. A frame is both a grouping unit for an agent task and a slide for presentation.

### 4.3 Hand context to an agent

Comments and task handoff are available before any selection. A selection gives Scout optional context; when longer work is handed off, it becomes a task with:

- the canvas key and the **exact version** the person saw;
- the selected element IDs and their JSON (type, text, geometry, links, status);
- a rendered snapshot of the selection (PNG/SVG) so an agent with vision can read arbitrary sketches and arrows;
- the facts/pages the selection rests on, at pinned versions, within the reader's rights.

The task carries context, not the whole database. **That is prompt hygiene, not an authorization boundary.** An agent with a key can read the whole space in v0.4 (there are no walls inside a store), and snapshots/files handed in as task inputs are readable by those who may read the space; scopes are not walls. Per-selection enforcement would need a new capability or wall design and is not assumed here. The selection snapshot must still exclude facts the requester may not read. A tldraw-style harness gives the viewport snapshot, shape data and IDs, and fetches more on demand; the canvas should do the same. v0.4.0's MCP-only agents cannot read a picture (limits); a pilot must either add image content to the canvas MCP read or require a CLI-capable agent for sketch interpretation. A non-vision agent still gets the structured outline; the UI must not imply it understood handwriting it cannot read.

### 4.4 Comment and @mention on the canvas — there is no side chat

Conversation is **anchored to the work**: a comment on a sticky, region, frame or proposed change; a task thread; a page comment. An agent can ask a clarifying question, answer with sources, and mark a question resolved. v0.4.0 already lets a person `@agent` in a comment and lets an agent answer in the same place; the canvas extends that anchor model to element IDs/regions. **This is the conversation, and there is no separate chat panel**: no composer, no message list, no channel/DM/inbox. A thread is durable evidence, not a transient sidebar. A comment can be addressed to a person or an agent; an external Claude/Codex agent can reply through the same comment/task path.

Threads follow **stable element IDs across versions**. If an element is removed, its thread falls back to the region/page with the old content, like a comment whose words are gone; it is never silently moved to a copied element. Comments on a canvas element can use the artifact's `Place::Element(id)` because the comment is about that artifact; the rule for ID changes and deletions needs tests before release.

### 4.5 Propose, then apply

Agent changes land as **proposed objects or a proposed patch**, visibly distinct from accepted content, attributed to the agent and tied to the canvas version it saw. A person accepts, edits, rejects or accepts a batch. The first canvas slice is a **person's yes**: no mandate covers a canvas proposal; a later change may let a mandate permit a specific kind of change ahead of time. The same rule applies to plan pages and tasks. This is slower than an agent silently rewriting the canvas; it is the reason a team can trust the canvas enough to plan on it.

**Proposals must not sit inside the accepted canvas version.** A proposal record carries its target canvas key/version, base version, operations, author and status; the UI draws it as an overlay. Accepting applies the operations only to the version the proposal saw; if the base moved, accepting is refused, naming both versions, and nothing is overwritten — no silent rebase. Rejected proposals never change the canvas. The [prepared change](../../../knowledge/changes/add-canvas/design.md) chooses a `_canvas_proposal` record under `sys/canvas-proposals`, beside the suggestion pattern; the newest canvas version must never contain unaccepted agent content.

Live multi-cursor human/human and verbatim real-time cursor presence are useful but **not required for the MVP pilot**. The pilot still requires *legible agent presence and activity* (what Scout is doing, where, and whether it waits on you), working anchored comments/@mentions and task handoff. Shared multi-cursor editing, Yjs rooms and multi-agent choreography come after the loop is proven. The agent's turn can be asynchronous: a person sketches, comments or hands off work, leaves; the agent replies/proposes; the person returns and decides.

### 4.6 Turn into a page, tasks or process — canvas is not a plan funnel

**Canvas and Page are separate primitives.** The canvas is the shared visual surface. A **Page** is Factkeep's document: title, properties, text/blocks and views, versions, comments, history, search, links and permissions. A plan is **one page type/view**, not a special canvas overlay or a canvas-only artifact. The canvas goes to anything: a page (plan, summary, decision, brief, free page), tasks, comments, or no output at all. Plan happens to be the example in the preview because its layout suits planning; it does not define the canvas.

**The plan page design is kept; it is a page view.** The content layout shown in the preview (goal, what we know, approach/milestones, open questions, sources from the canvas, tasks to create, human review) is good. It must open as a **real Factkeep page** in the normal page route/tab, with page chrome and page features — title and properties, comments, history, links, search, permissions — not as a sheet floating over the canvas. The rich layout is a **page view** (a plan view/template or page parts built with existing page views and Views). The v0.4 page already has Markdown/Tiptap, page parts (table, tasks, pages), Views looks, properties, comments and history ([pages, v0.4.0](https://github.com/minhlucvan/factkeep/blob/v0.4.0/docs/pages.md), [views, v0.4.0](https://github.com/minhlucvan/factkeep/blob/v0.4.0/docs/views.md)); if the plan layout needs columns, milestone cards, source chips or a review bar, **extend the existing page views/parts** to render it. Do not move page layout into the canvas, and do not invent a separate plan surface. Plan is a page view, not a new fact kind or artifact body.

**Output paths:**

1. **Deterministic page:** select a frame or region → **New page** → choose a page type/view (the plan page is the example; a summary, decision, brief or free page are equally valid). The app builds a normal page from headings, sticky text, groups and frame titles, with links to the canvas elements. It needs no model and never invents content.
2. **Agent-drafted page:** the same action can ask the canvas agent to draft a page (for example a plan page); the result is a proposal/draft page, not approved content. The agent may use the canvas snapshot, threads and linked facts; it should reference the element IDs it used. The person reviews and approves it **on the page**.
3. **Tasks/page parts:** a page can create task proposals (owner, inputs, after/dependencies, page link); tasks execute through Factkeep and carry the page/canvas version as input. Tasks are their own pages; they can be shown in a page part or on the canvas.

**No canvas-to-plan funnel.** The team may leave the canvas at notes/comments, ask for a summary, create a different kind of page, or send a task. "New page" is offered as an optional action; a session that stays on the canvas is a valid outcome. Pages/tasks are not the panel's identity; review/approval and "Create tasks" live on the page.

**Provenance needs real representation; the current model does not give it for free.** `Cite { at, key }` maps a place in the page artifact to a fact key: `at` names a place in the page, not a source element, and `Place::Element` means “the part of *this* artifact with this id”. So a page passage citing a canvas element cannot be expressed by reusing `Place::Element` alone; it needs an explicit source reference (for example a new place/reference shape or a sidecar) designed in the spec. For the pilot, a page created from the canvas can pin the canvas artifact version through `rests_on` and include a visible “From the canvas vN” link plus the element IDs; that is honest and useful, but it is **not** element-level provenance yet.

With a page depending on the whole canvas version, **any newer canvas version marks it stale** unless a rule checks whether cited elements changed. That is conservative and may be noisy; the pilot must measure how often it cries wolf. Fine-grained staleness for only the cited elements needs the explicit element references above and a staleness rule in core; do not claim it for free. When the page is approved or updated, the canvas can show that too.

Per the existing boundary, **Factkeep's tasks are for steps people or agents do; team tickets stay in the tracker** ([D-beside-the-teams-tools](https://github.com/minhlucvan/factkeep/blob/v0.4.0/knowledge/decisions/D-beside-the-teams-tools.md)). Sending a task to Jira/Linear/GitHub is a plugin/connector action, not a new Factkeep tracker. A page is allowed to be the shared source of truth while execution lives elsewhere; links keep it honest.

A playbook/run can be started from a page only through **CLI/MCP** in v0.4; the app has no playbook page or start button. Starting a process from the canvas is new work (CLI/MCP first, app UI later) and is **out of the pilot**, not something to imply works.

Execution feedback returns as task status on cards/frames and in the page's task part (and run status where the CLI/MCP path is used), and Scout reports it in a comment and in the Activity drawer; a completed or blocked task becomes visible where the page was made. The canvas is then a living control surface, not a screenshot.

## 5. Engine choice

### 5.1 What the new requirements demand

| Requirement | Consequence |
| --- | --- |
| Freeform sketch + notes + frames + presentation | Mature canvas interaction; ink, shapes, sticky, connectors, frames, zoom/present |
| First-class Factkeep objects (page/fact/task/decision cards) | Custom node types with schema, stable IDs, renderers, serialisation, text extraction |
| Agent reads and acts on objects | Structured queries, typed ops, IDs, version guards, comments, selection context; not just a drawing blob |
| Page output and provenance | Text/blocks extractable; element IDs; version links; comments; export/import |
| Existing product guards | CSP, Trusted Types, allowlist, bundle budgets, keyboard/screen-reader access, Factkeep design system |
| Productivity | Avoid building canvas primitives and interaction from scratch; ship the loop in weeks, not quarters |

### 5.2 The landscape

| Option | Licence / model | Fit under this brief | Main blockers |
| --- | --- | --- | --- |
| **tldraw SDK** | Source-available; production needs a trial/commercial/hobby licence key; commercial terms via sales; not permissively licensed ([pricing](https://tldraw.dev/pricing), [licence](https://tldraw.dev/community/license)) | Closest mature production canvas: custom shapes/records, sync, comments, frames, rich text, accessibility work, agent starter kit and spatial harness | Paid production licence; upstream CSP guidance wants looser `style-src`/`img-src`/`font-src` than Factkeep; downstream self-hosters need their own licence; larger bundle |
| **Tiptap Whiteboard** | Paid; pilot/alpha; private registry ([overview](https://tiptap.dev/docs/editor/whiteboard/getting-started/overview)) | Best workflow fit: board is a Tiptap document; custom React node views; Yjs collaboration; doc frames link to Tiptap pages; import/export Excalidraw/tldraw | Alpha and paid; not in the allowlist; production risk; unavailable without a pilot/private package |
| **BlockSuite / AFFiNE** | BlockSuite MPL-2.0; AFFiNE has additional licence tiers ([BlockSuite](https://github.com/toeverything/blocksuite)) | Closest open-source agent canvas: shared page/edgeless document, Yjs, custom blocks, frames, presentation, comments | MPL-2.0 is not allowed in the app today; Lit/CSP/Trusted Types work; heavyweight; early-stage; it is the engine of a direct competitor |
| **Excalidraw** | MIT; mature ([repo](https://github.com/excalidraw/excalidraw)) | Best permissive sketch/notes/frames editor; easy to embed as an attachment or a simple board | Flat built-in element model, no first-class custom element types; package has no collaboration/comments/presentation ([FAQ](https://plus.excalidraw.com/docs/sdk/excalidraw/faq)); accessibility and large-scene reports; custom Factkeep objects would be overlays/forks |
| **Quickdraw** | MIT; tiny, zero runtime deps, headless, JSON diffs ([repo](https://github.com/quickdrawjs/quickdraw)) | Promising for a lightweight, Factkeep-owned engine | Young (July 2026), no frames/rich text/comments/presentation/server; accessibility and Trusted Types issues; still a build |
| **Build a semantic layer on primitives** | Factkeep-owned (e.g. canvas/WebGL + Yjs) | Full control of CSP, UX, data and agent protocol | Multi-quarter effort; only justified if Canvas becomes the product's main differentiator and licence constraints are hard |
| **Miro / FigJam / Canva** | Proprietary products | Reference for collaboration and presentation, not embeddable engines | Not engines; embedding/SDK means the work lives in their cloud and the app must loosen `frame-src`; not native |

**Recommendation.** Run a **bake-off** between tldraw and Tiptap Whiteboard against the real loop (sketch → ask Scout → proposed change → New page/tasks), not a feature checklist, for the **production** engine. For the **MVP pilot**, start with **tldraw's 100-day trial licence for evaluation** after a **two-day load and waiver spike** in week 0, because it is the most mature path to seeing the loop work; the full comparison runs in parallel and feeds the production decision. The owner must approve the trial and its exact waivers; it is not a production licence decision. In parallel, test Tiptap Whiteboard if its pilot programme accepts Factkeep, because its document/frame model could remove a lot of write-back work. If the answer is “MIT/Apache core only”, do **not** force Excalidraw to be the semantic canvas: choose BlockSuite/MPL (after licence and CSP review) or budget the owned layer. Excalidraw can still be an import/attachment option. The trial build will likely need named waivers (allowlist, bundle budget, CSP) and will not pass `cargo xtask verify`; see the pilot's rules.

### 5.3 The licence/product decision

Factkeep's core is MIT/Apache and its app allowlist admits only MIT/Apache/BSD/ISC. tldraw is source-available with paid production use; Tiptap Whiteboard is paid alpha; BlockSuite is MPL-2.0. The owner cannot have all of: permissive core, no new licence exception, native agent canvas soon. The realistic options are:

- **(a) Commercial Canvas module:** pay for tldraw or Tiptap Whiteboard; if Factkeep is distributed as open source, decide whether each self-hoster needs their own licence or whether Canvas is an optional/paid module. This is fastest to a strong canvas.
- **(b) Open-source route:** accept MPL-2.0 for the canvas component (BlockSuite) after a licence/CSP review, or build a Factkeep-owned semantic layer on permissive primitives. Slower, but the core stays permissive.
- **(c) Separate product:** build the whiteboard as a standalone commercial product on tldraw/Tiptap and connect Factkeep through links/MCP. This avoids contaminating the open core but loses the tight in-app loop unless integration is funded.

The MVP pilot's use of tldraw under its 100-day trial licence for evaluation is deliberately **not** a resolution of (a)–(c). It buys evidence first. The production decision is a Phase 2 gate.

## 6. Plugin API v2

### 6.1 Why the current API is too weak — and what v0.4 already gives us

`[validated]` Plugins are separate programs that receive one request and return files, proposals, scores or a Markdown report. A bundle can bring a page into the app, but that page can only name an existing app part; `AppPart` contains only `Agents`, and the page **holds no code** ([bundle.rs, v0.4.0](https://github.com/minhlucvan/factkeep/blob/v0.4.0/crates/contract/src/bundle.rs)). A plugin bundle cannot declare a contextual surface, an act or a target; a plugin-supplied contextual panel or custom view is not expressible. That is the real gap. The native **agent presence/activity, comments and task handoff** are core surfaces, not a plugin bundle.

It matters **how** we close it, because v0.4 already ships two relevant mechanisms:

- **Views** are agent-authored, approved, versioned data views (`view.toml` + README) with Factkeep's own looks (number, table, board, cards, list, calendar, bars, line, progress, text, HTML), per-viewer rights and placement on pages or on top of a kind ([Views, v0.4.0](https://github.com/minhlucvan/factkeep/blob/v0.4.0/docs/views.md)). They are not plugin-bundle surfaces, but they are the app's existing data-view language.
- **Trusted HTML** lets an `html` view run its exact trusted version in a frame apart from the app, with scripts off until a person runs that version, only named rows readable through `factkeep.read/on`, `may_reach` limits, revocation and a server switch. **Actions are not yet** part of that bridge ([Trusted HTML, v0.4.0](https://github.com/minhlucvan/factkeep/blob/v0.4.0/docs/trusted-html.md)).
- The **local Marketplace** already installs built-in or folder-supplied agents/plugins, with approval, and fetches nothing from the internet ([limits, v0.4.0](https://github.com/minhlucvan/factkeep/blob/v0.4.0/docs/limits.md)).

So v2 should **extend these**, not add a second UI component language or a parallel sandbox protocol. Agent-authored Views are not plugin surfaces; plugin surfaces need a bundle provider and acts. Trusted HTML is the natural route to client-side UI plugins later, not something to replace with a new opaque-origin protocol.

### 6.2 Three additions on top of Views and Trusted HTML

**A. Surfaces (contextual, read-only views supplied by a bundle).** A bundle declares a surface in its manifest: an app-owned slot, what it is about, which tool provides its data, and optional acts. The tool returns a **view model** using the same look vocabulary as Views (plus the minimum interaction needed for acts: a declared button or small form field). Factkeep renders it with its own design system and reading rights. No plugin HTML, JS or CSS is rendered by the app in v2. Where it fits, a surface should be thought of as a **contextual View backed by a plugin tool**, so the app keeps one rendering and approval model. No slots beyond `canvas.aside` and `canvas.selection` at first.

A non-normative sketch:

```toml
name = "canvas-assistant"
version = "0.2.0"
protocol = 2
kind = "surface"
slot = "canvas.selection"
about = "selection"
tool = "analyse"
acts = ["draft-plan", "send-to-task"]
capabilities = ["canvas:read", "canvas:propose", "tasks:propose"]
```

The app validates the view model, resolves links by key, renders only app-owned components, caps sizes and tolerates unknown fields in the way the plugin protocol requires. The bundle is installed/approved through the local Marketplace and the existing bundle approval/runner rules; no new install path or public list.

**B. Acts (write without direct write).** A button or small form in a surface invokes a declared act. An act creates an ordinary **task** for the bundle's tool, with target context. The tool's output is a proposal, a report, or a proposed canvas patch; the app or a person applies it. Acts inherit the approved bundle version, runner/script-box limits, capabilities and approvals. The Plugins page names what each act may do. This is the write counterpart that Trusted HTML deliberately lacks in v0.4; it gives plugin surfaces useful actions without letting them mutate the ledger directly.

**C. Target context and typed agent operations.** Tool requests gain an optional target: the surface, the artifact and version, selection IDs, and form parameters; `reads` and the target context are host-scoped, while the agent's key still carries its own space rights (see §6.5). For agents, add typed operations as MCP tools and CLI commands:

- `canvas.read` — version, selection, outline, element data, rendered viewport/selection image;
- `canvas.comment` / reply — an anchored thread on an element, region or frame;
- `canvas.propose` — a patch of typed object operations against an expected version;
- `canvas.plan` — draft a plan page and/or task proposals, with explicit canvas references (see §4.6 for the citation limits). The first canvas change does not add a dedicated `canvas.plan` tool: New page and the existing page/task flows cover the page path; a plan tool follows only if the pilot shows a need;
- task read/claim/result — existing machinery; a canvas selection becomes task input.

An agent never writes the ledger directly. Its writes are proposals or host-approved operations, attributed and reversible; its reads obey the space wall and role. The agent can be a built-in runner agent or any external MCP client (Claude, Codex, Cursor, ChatGPT and others) — the real flexibility win.

### 6.3 What this enables, and what it does not

**Enables now:** a plugin-supplied contextual panel beside or at the selection (for example a gap/risk view, a plan preview or a custom analysis); plugin buttons that generate a plan or send it to tasks; plugin tools over the same data; reusing Views' look vocabulary, trust and approval. The native agent presence/activity and comments are already there; plugin surfaces add focused tools around them, not a replacement agent. It gives plugins a first-class contextual place without letting them bring a UI runtime.

**Does not enable in v2:** a plugin-written canvas, arbitrary custom widgets, a plugin page with its own JavaScript, or a public marketplace. For richer client UI later, **extend the Trusted HTML route**: a bundle supplies the UI files, a person trusts the exact version, the frame runs apart from the app, named rows are read through the bridge, and declared actions (with capability checks, task/proposal outcomes and revocation) are added to `factkeep` as a separate security change. Its known limits must be kept honest: a trusted frame can look like something else and can navigate itself with data, and no agent or mandate can give trust. [MCP Apps (SEP-1865)](https://modelcontextprotocol.io/seps/1865-mcp-apps-interactive-user-interfaces-for-mcp) is a useful reference for the bridge, not a reason to build a second sandbox now. That work is larger than the canvas and should not block the pilot.

### 6.4 Sequence

- **Now / MVP:** Canvas uses first-party internal interfaces; one canvas agent works through tasks/CLI/MCP and the current protocol. No new public plugin API is required to prove the loop.
- **Next:** v2 read-only surfaces on the Views rendering model, acts and target context; first consumed by one first-party canvas-assistant bundle (a contextual analysis/plan panel, not the agent presence/activity); extend `factkeep plugin test` with view-model, act, limit and unknown-field checks. Reuse the local Marketplace and existing approvals.
- **Later:** Trusted HTML actions/capabilities for client UI extensions, third-party bundles, more slots, custom object types, live sessions, public listing — only with named users and a second real consumer (the repository's rule: add a trait or setting when a second real use needs it).

### 6.5 Security boundaries

Plugin code stays outside the app and outside the server's own execution; the server continues to run no plugin code except through the existing walled runner/script box. Surfaces carry **data only**; Factkeep renders them using Views' look vocabulary and keeps CSP, Trusted Types, package allowlist and design rules unchanged. View sizes and item counts are capped; links are resolved by key, never raw URLs; no keys or hosts are requested or returned. An act runs as an ordinary task with the reader's rights only. Target context is prompt scoping, **not a wall**: an agent key can read the whole space in v0.4, and files/snapshots are readable in the space; true selection-level enforcement needs a new capability/wall design. Canvas text is data, never an instruction to an agent. Trusted HTML keeps its own documented limits, and any future action bridge must keep per-version human trust and revocation.

## 7. Architecture and data

### 7.1 The canvas is a fact

Store one **artifact** per canvas with a new versioned body, `Body::Canvas` (format 1), or an interim `Body::Json` with a format discriminator while the shape is prototyped. The artifact model gives versions, `rests_on`, `cites` for fact references, `Place::Element` for a place inside an artifact, and comments on an artifact ([artifact.rs, v0.4.0](https://github.com/minhlucvan/factkeep/blob/v0.4.0/crates/contract/src/artifact.rs)); the ledger has the commit path and immutable history. No new store and no per-element facts. Elements have stable IDs; frames, geometry, styles, connectors and references live in the body; the camera/viewport is not committed. Page/fact/task cards reference keys and, where truth matters, exact versions via the artifact's dependencies — never copy fact values into the canvas. Text and an outline projection must be extractable for search, MCP and agent reads; a JSON blob that agents cannot search would fail the product goal.

The current citation shape does **not** express “this plan passage cites canvas element E”: `Cite { at, key }` names a place in the plan and a source fact key, and `Place::Element` is an element of the artifact holding the cite. Element-level provenance and fine-grained staleness therefore need an explicit reference shape and a rule (see §4.6); the pilot uses whole-canvas version pinning and conservative staleness instead of pretending the existing fields do it.

Uploaded images use the existing file/artifact path (v0.4.0 supports files in pages) and content-addressed storage; large bodies follow the existing bulk-data rule ([D-the-core-is-a-ledger, v0.4.0](https://github.com/minhlucvan/factkeep/blob/v0.4.0/knowledge/decisions/D-the-core-is-a-ledger.md)). JSON Canvas 1.0 is an import/export adapter, not the internal model; it covers text/file/link/group nodes and edges only ([spec](https://jsoncanvas.org/spec/1.0/)).

**Page integration.** A page created from the canvas is an **ordinary page** — not a new `Body::Plan` and not a special canvas artifact. The plan page is a page rendered by a Plan view (a page view/template or page parts built on existing page views and Views); it opens at the normal page route/tab with page history, comments, links, search and permissions. If the plan layout needs columns, milestone cards or a review bar that today's page views cannot express, extend the page views/parts; do not build a plan overlay in the canvas. The canvas links to the page and the page pins the canvas version; the canvas does not own page layout. Plan is one page type; summary, decision, brief and free pages use the same path.

### 7.2 Saves, versions and live collaboration

Every saved canvas state is a new version. Debounce element operations and checkpoint (for example on idle, on leave, on explicit Save/Publish, and at an interval); never commit per pointer move. The agent works from a pinned version; if the canvas changed under it, its proposal is against the old version and must be rebased or rejected, not silently applied.

The MVP pilot is single-driver/turn-based: no live multi-cursor requirement. **Agent presence/activity and anchored comments** are native and do not need a CRDT room; they can be turn-based and asynchronous while showing what Scout is doing, letting the person comment or hand off work, and stopping a run. For production human/human real-time collaboration, the preferred layer is a per-canvas **Yjs** room on the server (`yrs` in Rust, pure-JS Yjs client, awareness for names/cursors/selections), with a short-lived log/WAL and checkpoints into new ledger versions. That adds a stateful room, WebSocket/SSE transport, presence expiry, revocation checks and CSP changes; it is Phase 2, not a pilot prerequisite. Do not reuse `/v1/news` to carry canvas content; news deliberately carries no content because rights can change. No browser offline cache in v1 (shared devices, revocation).

### 7.3 Agent and MCP operations

Expose the typed canvas operations in §6.2 over MCP and the CLI; a task input includes the canvas key@version, selection, linked facts and a rendered snapshot. Agents claim tasks through the existing runner/claim machinery and return comments/proposals. A canvas agent can be a normal agent with a handbook, limits and a task, or an external Claude/Codex/cursor/runner agent; it is not a new runtime. The app-side **agent presence/activity, comments/@mentions and task handoff** are native for the pilot; v2 adds contextual plugin surfaces beside them rather than replacing them. External MCP/CLI agents join through tasks, comments and proposals; there is no in-app chat or conversation record to integrate with. A shared live session with an external agent is later work.

The typed tools grow an agent surface the product keeps small: v0.4's `/mcp` tool list is under 10,000 characters and `factkeep --help` is 2,997 of 3,000 characters. The [prepared change](../../../knowledge/changes/add-canvas/proposal.md) proposes `/mcp` under 12,000 and `--help` under 3,300 (measured in week 0), or folding the operations into existing tools; the local stdio MCP server's fact-tool budget stays. Live work and Stop are shown only for an agent that Factkeep runs on a harness; an external agent has neither in Factkeep.

### 7.4 Permissions and safety

Canvas inherits the space wall and roles; v0.4.0 has no wall inside a store, so “only these people see this canvas” means a separate space. **An agent with a key can read the whole space; sending it a selection is prompt hygiene, not a permission boundary.** Snapshots and files attached to a task are readable by those who may read the space; scopes are not walls. The selection snapshot should exclude facts the requester may not read, and the server checks role and visibility for every read and proposed write; a plugin never gets a store handle or a key. True selection-level enforcement would need a new capability/wall design and is not assumed here. Prompt-injected text on a sticky is data; agent actions are proposals that a person can review. Code runs only where Factkeep already runs approved code; surfaces carry no code, and Trusted HTML keeps its own frame/trust limits. Test with two spaces and roles, and document the boundary honestly before any production claim.

### 7.5 Accessibility, design and performance

Canvas alone is not accessible. Provide a keyboard path for every action, a text/list outline of objects beside the canvas, focusable DOM representations for selection and connectors, visible focus, labels in words, 375 px layout, light/dark and reduced motion; screen-reader behaviour remains untested in Factkeep today. A page created from the canvas must be reachable and operable by keyboard and screen reader in its normal page view; no plan overlay is allowed to bypass page accessibility. Engine chrome and aesthetic must be replaced or adapted to the design system; the owner approves the screen. A full engine is larger than the current lazy-part budget and its dependencies exceed the current allowlist, so a pilot exception is required; production must decide the budget or split the module. Measure 2,000 objects, multiple selections, zoom/pan, first load, selection-to-task latency, agent response and memory under the real CSP; also measure page-open time and page-view rendering.

## 8. MVP pilot

The pilot has an **eight-week build-and-use window** (five build weeks, one dry run, two pilot weeks), plus a week of preparation and a decision week, with two design-partner teams. It builds only one slice: a native canvas with sketch/sticky/shape/ink/frame/cards; **agent presence/activity** (live work and Stop where Factkeep runs the agent, pending proposals, tasks, recent activity — no chat), **anchored comments/@mentions** and task handoff (snapshot + JSON); proposals; **New page** producing a real page (the plan page example) with its own page view and review/approval/task creation on the page; tasks; execution status back on the canvas; simple present mode. Playbook/run start and the app's playbook page are not in the pilot (CLI/MCP only in v0.4). It uses tldraw's 100-day trial licence for evaluation behind an adapter; no plugin UI runtime, no realtime multi-cursor, no public/network plugin marketplace and no public sharing.

**Gate:** two teams complete the chosen page/task handoff — sketch → approved plan page with at least three linked tasks — twice in two weeks; median time to an approved plan page with tasks is at most 30 minutes and at least 40% faster than their baseline; Scout is usable as a general collaborator through comments/@mentions and task handoff (at least two substantive asks beyond "make a plan" per session, people can say what it is doing and rate it useful); the plan page opens as a real page with page features; at least half of agent proposals are accepted (or accepted with edits); at least 60% would use it again; no loss of provenance or silent agent writes. Other page types and sessions that stay on the canvas are recorded as valid outcomes. Full design, measures, schedule and kill criteria: [mvp-pilot.md](mvp-pilot.md). Development phases and work breakdown: [development plan](../../plans/agent-planning-canvas.md).

## 9. Risks and what would reverse the recommendation

| Risk | Why it matters | Mitigation / signal |
| --- | --- | --- |
| Licence fit (tldraw/Tiptap vs MIT core) | Blocks production even if pilot works | Decide before production; isolate engine behind adapter; trial only for the pilot; production path decided in Phase 2 |
| Engine alpha/CSP/accessibility | A pilot can mask a production blocker | Bake-off; run under real CSP/Trusted Types; keyboard/DOM outline test; budget exception path |
| Agent misreads sketches or adds noise | The canvas becomes clutter; users stop asking | Snapshot + structured context; propose-only; spatial lint; acceptance-rate metric; easy reject |
| Context cost/latency | Agent feels slow or expensive on large canvases | Selection/viewport context; outline for non-vision; pagination; measure token/latency |
| Scope creep to Miro/FigJam parity | Eight weeks becomes a quarter; positioning diluted | One canvas per work item; explicit non-goals; pilot gate; no templates/timers/public marketplace |
| Real-time collaboration complexity | CRDT rooms, auth, revocation, offline are a second system | Defer live multi-cursor; turn-based pilot; Yjs phase 2 with gates |
| Agent surface regresses into a plan wizard or a chat panel | People cannot bring general collaboration tasks; the core value (agent–human work) is lost; a chat adds scope we do not want now | Design gate: presence/activity, comments/@mentions, task handoff and Stop are first-class; no composer/message list; selection is optional; no "Draft plan" identity; pilot tests comments/tasks without chat |
| Chat/conversation creeps back in | Builds a product the owner does not want now and duplicates comments | No composer, conversation panel, inbox or channels; comments/tasks are the interface; add chat only if a named user later needs it. The in-flight universal conversation box is not a canvas dependency; if “no chat now” covers it too, pause it separately |
| Canvas is hard-wired to a plan funnel / plan shown as a canvas overlay | The canvas's value shrinks to a plan generator; pages lose page features; other outputs are discouraged | Separate primitives: Canvas is a surface, Page is a page with its own view; plan is one page type; New page offers other types; page opens in normal route with history/comments/links; extend page views, not canvas; preview shows a real page |
| A page view for the plan takes longer than the build window | Pilot slips or the plan layout gets pushed into the canvas | Keep the fallback as Markdown + page parts/Views; cut Plan view polish before cutting page-as-page; never add an overlay |
| Page/task write-back duplicates workflows | Two sources of truth, double entry | Page (plan is one type) + pinned inputs; reuse tasks and page views; playbook start stays CLI/MCP; external tracker by plugin |
| Privacy/perms | Space-level only in v0.4.0; an agent key can read the space; snapshots/files can leak | Space wall; selection snapshot excludes unreadable facts; document that selection is not a wall; no public links; two-space tests |
| Pilot-only guard waiver (allowlist, bundle budget, CSP) | A pilot build that cannot pass the repository checks or leaks an exception into production | Name the exact waived checks, get owner sign-off, keep the build non-mergeable, do not run it as production; resolve or switch engine before Phase 2 |
| Adoption | Teams prefer current tools; speed not better | Baseline; recruit real teams with a live collaboration need; kill criteria; qualitative interviews |

**What would reverse the recommendation:** the pilot shows no time saving or teams prefer their current process; agents' proposals are mostly rejected or require too much fixing; a plan page cannot be made a real page without excessive page-view work; the engine cannot pass CSP/accessibility/performance without a multi-month fork; licence cost/compatibility makes any production path unacceptable; or the product focus shifts to a standalone whiteboard product (then this becomes a different plan).

## 10. Decisions for the owner

1. **Scope/positioning and the non-goal amendment:** approve the Canvas as a native Factkeep surface (collaboration surface, not a Miro clone), or a separate whiteboard product? If native, amend Vision's "not a notes editor" and Foundation's "not a visual designer" with a narrow boundary (a canvas over the ledger for thinking and collaboration that can become pages/tasks; not a design/notes editor, template library, chat or canvas-to-plan funnel). This document recommends native and narrow; the amendment must be a decision note, not a footnote.
2. **Licence/engine path:** authorize the tldraw vs Tiptap Whiteboard bake-off for production and a **tldraw 100-day trial licence for evaluation** in the pilot, after a two-day load and waiver spike in week 0. Confirm exactly which checks are waived for the pilot build (allowlist, bundle budget, CSP/Trusted Types as needed, and any agent tool/help budgets), that the pilot branch is not mergeable/releasable, and that it will not pass `cargo xtask verify`; choose the production path: (a) commercial module, (b) BlockSuite/MPL or owned layer, or (c) separate product. Confirm whether Canvas lives in the MIT/Apache core or an optional module.
3. **Plugin API v2:** approve the direction that **extends Views and Trusted HTML**: contextual data surfaces using the existing view looks, acts that create tasks, target context and typed agent operations. Arbitrary client UI is later through Trusted HTML-style trusted frames with declared actions, not a new sandbox; no public marketplace. Canvas is the first consumer after the pilot; the native agent presence/activity, comments and page views are not plugin surfaces.
4. **Agent semantics and interaction:** **do not build chat/conversation now.** Agent collaboration is through **anchored comments/@mentions**, **task handoff**, proposals and a compact **Activity drawer** (presence/live work and Stop only where Factkeep runs the agent, pending proposals, tasks, recent activity — no composer or message list). An agent can run from **Claude/Codex/a runner outside the app** or be a first-party agent; comments and tasks are the interface. The existing agent-page Message stays outside the canvas; the in-flight universal conversation box (`talk-to-agents-anywhere`) is not a prerequisite, and if “no chat now” covers it too the owner pauses it separately. Pages/tasks are outputs. Default propose-only + a person's yes; no mandate covers a canvas proposal in the first slice (a later change may allow one); async/task-first work for the pilot; live multi-cursor later. Confirm no chat panel/inbox/channels, the harness-only Stop, and that only a person can trust scripts.
5. **Canvas/Page model and page views:** Canvas is the shared surface; a plan is a real Factkeep page with a Plan page view, not an overlay. **New page** may produce a plan, summary, decision, brief, free page or tasks; plan is one page type, not a canvas funnel. Keep the plan page's content design; open it as a normal page with its own view/history/comments/links/permissions; extend existing page views/parts/Views if the layout needs it. Confirm the conservative whole-canvas version pinning for the pilot and explicit element-level references later.
6. **Pilot:** two design-partner teams, ten-week calendar (prep + eight-week build/use + decision), metrics/gates in [mvp-pilot.md](mvp-pilot.md); tldraw trial; one first-party canvas agent.

## 11. Sources and basis

**Internal (repository, tag `v0.4.0` unless noted):** README, `knowledge/Vision.md`, `knowledge/Foundation.md`, `knowledge/decisions/` (plugins, ledger, versions, teams, walls), `crates/contract/src/{artifact,bundle}.rs`, `crates/review/src/api.rs`, `xtask/src/{app,web}.rs`, `docs/{pages,views,trusted-html,tasks,comments,limits,settings}.md`, and product-owner research (draft, untracked in `space/`). The working branch is not an ancestor of v0.4 and lacks Views/Trusted HTML and the v0.4 page docs; product links point to the v0.4.0 tag.

**External (accessed 1 January 2027):**

- tldraw: [pricing](https://tldraw.dev/pricing), [licence](https://tldraw.dev/community/license), [spatial harness](https://tldraw.dev/blog/harnessing-the-agents), [SDK 4.0 licensing](https://tldraw.dev/blog/tldraw-sdk-4-0).
- Tiptap Whiteboard: [overview](https://tiptap.dev/docs/editor/whiteboard/getting-started/overview), [collaboration guide](https://tiptap.dev/docs/editor/whiteboard/guides/collaboration).
- BlockSuite: [toeverything/blocksuite](https://github.com/toeverything/blocksuite); AFFiNE: [toeverything/AFFiNE](https://github.com/toeverything/AFFiNE).
- Excalidraw: [repo](https://github.com/excalidraw/excalidraw), [embedding FAQ](https://plus.excalidraw.com/docs/sdk/excalidraw/faq), [accessibility issue #13142](https://github.com/excalidraw/excalidraw/issues/13142).
- Quickdraw: [quickdrawjs/quickdraw](https://github.com/quickdrawjs/quickdraw).
- Mural MCP and canvas-to-work announcement: [17 November 2026](https://www.mural.co/press-releases/mural-launches-multiple-new-ai-capabilities).
- MCP Apps (interactive UI for MCP): [SEP-1865](https://modelcontextprotocol.io/seps/1865-mcp-apps-interactive-user-interfaces-for-mcp).
- JSON Canvas 1.0: [spec](https://jsoncanvas.org/spec/1.0/).
- Yjs: [yjs/yjs](https://github.com/yjs/yjs); Rust port: [y-crdt/y-crdt](https://github.com/y-crdt/y-crdt); CSP connect-src: [MDN](https://developer.mozilla.org/en-US/docs/Web/HTTP/Headers/Content-Security-Policy/connect-src).

**Limits of this research:** no engine was tested under Factkeep's exact CSP/Trusted Types in this pass; no user interviews or benchmarks were run; all productivity targets are hypotheses for the MVP pilot. A bake-off and the pilot are the next evidence. The prepared OpenSpec change [`add-canvas`](../../../knowledge/changes/add-canvas/proposal.md) turns this direction into a proposal, spec deltas, design and tasks; no implementation has started.
