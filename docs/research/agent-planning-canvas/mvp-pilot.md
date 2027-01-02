# MVP pilot: from a sketch to an approved plan with tasks

**1 January 2027 · Owner-approved · Pilot build in progress**

> **Basis.** [Research brief](research.md). Product facts use release `v0.4.0` (tag `v0.4.0`); the working branch is not an ancestor and lacks some v0.4 docs such as Views and Trusted HTML. All targets below are hypotheses to test, not measured results. The concept mockup ([preview.html](preview.html)) is illustrative and is not pilot evidence.

> **Status, 1 January 2027.** The owner approved the pilot and the decisions in [D-a-canvas-over-the-ledger](../../../knowledge/decisions/D-a-canvas-over-the-ledger.md). The first experience slice is a native React/SVG canvas in the non-mergeable pilot worktree; it opens a canvas, edits and saves it with a version guard, draws connectors, reads older versions only, comments on the whole canvas or an element, and lets an agent add an anchored comment with the existing thread command. Agent presence/activity, anchored element comments, proposals, task handoff, New page/Plan view and the tldraw spike are the next work, not in this slice. See [the pilot slice status and evidence](pilot-slice.md).

## 1. One page

**Question.** Can Factkeep make a team's thinking-to-work handoff faster and more trustworthy by letting a person sketch anything on a canvas, work with a general collaborator agent on the same objects through anchored comments, @mentions, task handoff and proposals, and — when it helps — open a real page from the canvas (a plan page is one example) and turn that into linked tasks?

**What we build for the pilot.** One native canvas slice: freeform sketch, sticky notes, shapes, ink, frames and page/fact cards; **agent presence and a compact Activity drawer** (what Scout is doing with Now/Stop where Factkeep runs it on a harness; an external agent shows comments, tasks and proposals; pending proposals, open tasks, recent activity) with **no chat frame**; **anchored comments/@mentions** on elements and regions — the conversation lives in the thread — with selection as optional context; asks (answer, group, find facts, explain, propose, annotate) and longer work handed off as tasks with a snapshot + structured context; proposals that a person accepts/rejects; **New page** producing a real Factkeep page (the plan page is the chosen example) with its own page view, provenance and review on the page; tasks created from the page; task status returns to the canvas; frames can be presented. The agent may run from **Claude/Codex/a runner outside the app** or be a first-party agent; live work and Stop are shown only for an agent Factkeep runs on a harness, and an external MCP/CLI agent has neither here. The canvas is not a plan funnel: other page types and sessions that stay on the canvas are allowed.

**How we test it.** Two design-partner teams, each with a real collaboration/planning topic. Measure the same team's current process (baseline) against two sessions with the canvas. The pilot's primary comparison uses a **plan page** as its chosen page example; an observer records time, handoffs, page quality, output types (including sessions without a page), proposal acceptance and whether the page/tasks are used afterwards.

**When we stop.** Week 0 preparation; weeks 1–5 build; week 6 internal dry run; weeks 7–8 live pilot; week 9 decision. Total ten calendar weeks from a start decision, with an eight-week build/use window.

**Go if:** both teams complete the chosen page/task handoff — sketch → approved plan page with at least three linked tasks — twice in two weeks; median time to an approved plan page with tasks is at most 30 minutes and at least 40% faster than the same team's baseline; Scout is useful as a general collaborator (people can say what it is doing, can reach it through comments/@mentions or a task without chat, at least two substantive non-plan asks per session, rated ≥4/5); at least half of agent proposals are accepted (or accepted with edits); at least 60% would use it again; the plan page opens as a real page and provenance/approval guardrails hold. Other page types and sessions without a page are recorded as valid outcomes, not failures.

**Stop if:** teams do not finish the loop without manual copy-paste, time does not improve, agent proposals are mostly noise, work is lost or the engine cannot pass the pilot's security/CSP and basic accessibility checks without derailing the schedule.

## 2. What the pilot tests — and what it does not

### Hypotheses

| # | Hypothesis | Evidence that would support it |
| --- | --- | --- |
| H1 | A visual canvas shortens the path from a messy idea to a shared page and next steps (the pilot's chosen page is a plan page). | Median time to an approved plan page with tasks ≤30 min and ≥40% faster than baseline; fewer handoff steps; other page types recorded |
| H2 | Scout is a useful general collaborator on the canvas: it is legible (what is it doing?), reachable without chat (comments/@mentions, task handoff), and its proposals/questions are not noise. | ≥2 substantive non-plan asks per session (question, grouping, fact lookup, explain, annotate); users can say what Scout is doing ≥4/5; comments/task handoff useful ≥4/5; live work/Stop measured only where a harness agent is used; ≥50% of proposed canvas changes accepted/edited |
| H3 | A page opened from the canvas is a real page with provenance, so it is more trustworthy without adding friction. | The plan page opens in the normal page route/tab with page history/comments/links; it pins the canvas version and shows the element IDs used; conservative stale state works after a canvas change; no silent agent write; users say trust is equal or better |
| H4 | The page and tasks get used after the session, not just admired. | Teams continue with at least one created task within one week; the page is opened/edited or its tasks are worked on; would-use-again ≥60% |
| H5 | Canvas and Page stay separate primitives on existing machinery with one engine and a thin adapter. | Pages, page views/parts, tasks/task inputs/comments/files reused; no new plan-specific body/artifact type, overlay or workflow engine; engine swap does not change the canvas model |

### Not tested in this pilot

- A Miro/FigJam/Canva feature parity claim, template marketplace, timers, voting, private mode or a facilitation suite.
- Live multi-cursor human/human editing, CRDT/Yjs rooms, offline editing or mobile. One person drives at a time; a team may watch/present in the room or over a screen share.
- A public share link, guest access or per-canvas privacy beyond the space. A pilot team is one Factkeep space.
- Third-party plugin UI, a public plugin marketplace, arbitrary client-side plugin code or a generic widget system. The pilot uses a first-party canvas agent and internal interfaces; plugin API v2 follows. The local v0.4 Marketplace is not changed.
- Production licensing. The tldraw trial is an experiment; the production engine/licence decision is separate.
- Playbook/run start from the app or canvas. In v0.4 runs are CLI/MCP and the app shows only the yes and the tasks of a run; starting a process from the canvas is later work, not a pilot promise.
- Views/Trusted HTML as the canvas. The canvas is native; v0.4 HTML views are read-only for scripts and cannot edit a canvas.
- A plan overlay/modal on the canvas or a canvas-to-plan funnel. Plan is a page; other page types and sessions without a page are valid. A template gallery for many plan/page types is out of scope; the pilot builds one Plan page view example plus ordinary pages.
- Full rich text, tables, embeds, image workflows, custom node types. Images can be a stretch only if they cost less than a day; the pilot's core sketch is text/sticky/shape/connector/ink/frame/cards.
- Multiple agents working the same canvas. One canvas agent (Scout) is enough to test H2; multi-agent follows if the loop works.
- **An in-app chat or conversation UI** (composer, message list, chat sidebar, inbox, channels, DMs). Collaboration is anchored comments/@mentions, task handoff and proposals; agent presence and activity appear in the Activity drawer, not as messages. An external agent (Claude/Codex/runner) may talk to people wherever it runs, but Factkeep does not host that conversation.

## 3. Scenario and session script

### The invented dry-run scenario

Internal dry runs use an invented company, **Fernhill**, and an invented product: a small sensor that tells a boat owner when water comes into the bilge. Ana (product), Mai (operations) and an invented canvas agent, **Scout**, plan a three-marina pilot. All names and numbers in the demo are invented. This scenario also appears in the [concept preview](preview.html).

### A 45–60 minute pilot session

| Step | Who | What happens | Evidence captured |
| --- | --- | --- | --- |
| 1. Start | Team | Open the canvas for the topic; 1–2 min orientation; no setup lecture | Time zero; first stroke time |
| 2. Sketch | Team | Sketch/note for 8–12 min: stickies, rough flow, constraints, questions; mark a frame for the pilot | Number of elements; first external paste |
| 3. Comment / hand off | Driver + team | Comment on an element or region and @mention Scout (or use a selection shortcut → Comment / Give work); selection is optional. Ask anything: answer, group, find gaps, find facts, explain, propose. Scout replies in the thread and shows activity; work can be stopped. Longer work becomes a task with a snapshot + JSON | Time to first useful response; comment threads; activity visibility; whether a task was needed |
| 4. Co-work | Scout + team | Scout replies in threads, groups, flags gaps, comments and proposes notes/edits; the team replies in the thread, accepts/edits/rejects; at least one non-plan ask in the session | Asks used; proposal acceptance; thread count; usefulness rating |
| 5. Page | Driver + team | When it helps: **New page** (the plan page is the example; other page types are possible) — deterministic or agent-drafted; the page opens as a real Factkeep page with its own view; review/approve on the page; Scout's presence/Activity stay visible | Time to approved page; page quality score; page opens as page; provenance links; output types |
| 6. Tasks | Team | Create at least three tasks with owners and inputs, linked to the page | Time to tasks; links; assignment |
| 7. Present | Team | Use frames/present mode for 2–3 minutes to explain the work to the rest of the team or observer | Presentation completed; issues |
| 8. Follow-up (1 week) | Team + observer | Did the tasks move? Was the page opened/edited? Did a canvas change mark it stale? | Page/task usage; trust; stale check; other outputs |

Before the pilot, each team runs a **baseline session** on a different real planning topic using their current tools (notes, chat, a whiteboard, task tracker). The observer uses the same primary measure: time from start to an approved plan page with at least three tasks/owners. Baseline sessions are not graded for tool proficiency; they establish what the team does today. The plan page is the chosen example for comparison; a team may choose another page type during the pilot and the observer records it.

## 4. What we build for the pilot

| Capability | Pilot implementation | Existing machinery to reuse |
| --- | --- | --- |
| Canvas document | One artifact with a versioned `Body::Canvas` (format 1) and stable element IDs; frames/camera; no per-element facts | Artifacts, versions, `rests_on`, `cites`, files; [artifact.rs, v0.4.0](https://github.com/minhlucvan/factkeep/blob/v0.4.0/crates/contract/src/artifact.rs), [D-commits-add-versions, v0.4.0](https://github.com/minhlucvan/factkeep/blob/v0.4.0/knowledge/decisions/D-commits-add-versions.md) |
| Canvas UI | Native React surface, lazy chunk; sketch/sticky/shape/connector/ink/frame/page-fact cards; select, move, group; pan/zoom; simple present; keyboard/list outline | Design tokens, existing app shell; tldraw 100-day trial behind an adapter |
| Save | Debounced element operations + checkpoint on idle/leave/Save, creating a new version; no per-drag commits | Commit path; no new store |
| Agent presence and Activity | Native presence marker on the canvas plus a compact **Activity drawer**: Scout identity and status (Ready / Working / Waiting / Needs review); live activity ("Reading 6 elements", "Checking linked pages", "Proposing 2 notes") with Now + Stop; pending proposals; open tasks; a short recent-activity history; collapsible. **No composer, message list or chat.** Live work and Stop only for an agent on a harness; an external agent shows comments, tasks and proposals and says Factkeep does not run it. | Existing presence/status patterns; one canvas agent; no new chat system; activity is derived from real agent steps, not fake decoration |
| Handoff → task | A longer ask becomes a task with snapshot PNG/SVG + JSON selection + linked facts at pinned versions; a comment or selection is optional context | Tasks, inputs, runner/claim, MCP/CLI |
| Agent context | `canvas.read` (canvas/selection, outline, snapshot); `canvas.comment` anchored to an element/region and replies in the same thread; `canvas.propose`; no general chat turn | Existing tasks/comments; add canvas tools over MCP/CLI; v0.4.0 MCP image limit must be handled |
| Proposals | `canvas.propose` patch against the seen version; proposed objects visibly distinct; accept/reject/batch; attribution and undo; **proposals stored outside the accepted canvas version**; accept applies/rebases to the current version or refuses | Existing proposals/approval patterns; `_review` comments; provenance; shape to be specified |
| Page model | **Canvas and Page are separate primitives.** A page created from the canvas is an ordinary page (artifact) at the normal page route/tab with page chrome, history, comments, links, search and permissions — not a modal over the canvas and not a new plan body | Pages, artifacts, page views/parts, properties, comments, history; [pages, v0.4.0](https://github.com/minhlucvan/factkeep/blob/v0.4.0/docs/pages.md) |
| Plan page view | The plan page keeps the liked content design (goal, what we know, approach, open questions, sources, tasks, human check) but renders it as a **page view**: extend current page views/parts/Views with a Plan view/template as needed. The page opens as a real page; approvals and “Create tasks” live on the page | Page views/parts, Tiptap, Views looks, page properties; no new plan-specific body/artifact type, no canvas overlay. Element-level citations need a new reference shape; the pilot does not claim them. |
| New page outputs | Topbar/quick **New page** opens a page; the plan page is the example. Deterministic export from a frame/selection or optional agent-drafted page; the page (Markdown/structured) pins the canvas version and lists element IDs used. Summary/decision/brief/free pages are allowed; a template library is out of scope | Pages, artifacts, page views; same path for any page; no canvas-to-plan funnel. |
| Tasks | Create task proposals from the page with owners, inputs and dependencies; task status shown on the canvas and in a page part; playbook/run start and app playbook page are out of pilot | Tasks, inputs; [D-beside-the-teams-tools, v0.4.0](https://github.com/minhlucvan/factkeep/blob/v0.4.0/knowledge/decisions/D-beside-the-teams-tools.md) |
| Feedback | Task status cards on the canvas and page task part; a newer canvas version marks the dependent page stale conservatively (measure false alarms); “page updated”/stale on canvas | Version links, staleness |
| Instrumentation | Timestamped local event log for the pilot (canvas create, comment posted, task handoff, agent reply, proposal accepted, page created/approved/type, task, stale), survey, observer notes | No telemetry service; export locally and delete after analysis |

**Engine and guards.** The pilot uses **tldraw's 100-day trial licence for evaluation** (owner-approved, not distributed) behind a `CanvasEngine` adapter. Its CSS/CSP/asset requirements are isolated to the pilot build; if it cannot load under a documented pilot policy and a keyboard/DOM-outline path within five working days, stop and switch to Tiptap Whiteboard's pilot or a minimal native sketch surface. Do not sink the pilot into a CSP fork. Production licensing is decided at the Phase 2 gate.

**State the pilot's exception exactly.** The tldraw build is expected to need some of: entries for its packages in the app allowlist despite its non-permissive licence; a higher canvas chunk/initial-load budget than 160 KB/200 KB; changes to CSP directives (likely `style-src`, `img-src`, `font-src`) and possibly Trusted Types. A two-day spike in week 0 must list the exact waived checks, including any agent tool/help budgets if dedicated tools are used, before the build starts; the owner signs that list. **The pilot branch will not pass `cargo xtask verify` and must never be merged, released or used as production.** Existing tests and new tests for our code are not waived; the exception is not a precedent and is recorded in the pilot report. If the owner does not accept an exception, choose the open-source engine path before building; do not quietly weaken main.

**Agent and comments.** Scout is a normal Factkeep agent with a handbook, limits and tasks, using the new canvas tools; no new agent runtime and no new chat runtime. It can be a first-party agent in an existing runner or an **external agent (Claude/Codex/your runner) over MCP/CLI**; comments, @mentions and task handoff are the interface. For a harness agent, its live work and Stop are visible in the Activity drawer; for an external agent, the drawer shows its comments, tasks and proposals and says that Factkeep does not run it. Its replies arrive in the anchored thread, not in a chat panel. The pilot budget includes a token/model allowance; if a model cannot read sketches, the structured outline plus user-confirmed text is the fallback, and the UI says so. Scout may ask at most a few questions per task; it must not silently write. The canvas and its threads are a collaboration surface, not a plan wizard: the team should be able to ignore pages/tasks entirely for a session and still find Scout useful.

**Not built for the pilot:** plan overlay/modal; canvas-to-plan funnel; a template library for many page views (one Plan view example + ordinary pages suffice); live Yjs room, plugin surfaces/acts, public plugin marketplace, external tracker connector, playbook/run UI, full import/export, image pipeline, rich text, multi-agent choreography, mobile, an **in-app chat/composer/conversation UI**, channels or DMs, or a chat history product.

## 5. Participants and setup

- **Two teams**, 2–4 people each, with a real planning need in the next two weeks (launch, event, research plan, ops change, client project). One team may be internal, one external; both must consent to the pilot and to notes being kept privately.
- Each team names a driver and a decision-maker; the facilitator/observer does not drive. A second observer (or recording of timestamps) is ideal but optional.
- Each team is a separate Factkeep space in the pilot build. No real client names, secrets or personal data go into the repository; session notes stay private and are sanitised before any report.
- Pre-session setup: a canvas for the real topic, Scout enabled, a short checklist. Setup time is measured and reported separately; the target experience is no more than 2 minutes from opening the canvas to the first stroke.
- Tokens/model cost is recorded per session; the pilot sets a budget ceiling before recruitment. If cost per useful planning session is clearly unacceptable, that is a finding.

## 6. Measures

### Primary measure

**Time to an approved plan page with at least three linked tasks** — the pilot's chosen page example — from the moment the team starts working on the canvas (or baseline topic) to the moment a person approves the page and at least three tasks with owners exist. A task is linked if its input/page names the page or a canvas element and that link resolves. Other page types and sessions without a page are recorded separately as valid outcomes, not as failures.

### Secondary measures

- Full-loop completion: a team finishes sketch, agent asks, at least one accepted proposal, an approved page (plan example) and ≥3 tasks without leaving the canvas except for page review/approvals.
- Output variety: page types created (plan example, summary, decision, brief, free), pages created directly by a person or agent, sessions ending usefully on the canvas without creating a page, and whether a page was forced or unwanted.
- Page behaviour: the plan page opens at its normal page route/tab (not an overlay), with page history, comments, links, search and permissions; view extension renders the plan layout; sources/pin shown.
- Agent as general collaborator: at least two substantive non-plan asks per session (question, grouping, fact lookup, explanation, annotation); users can say what Scout is doing (1–5); users can reach Scout through comments/@mentions or task handoff without wanting chat (1–5); at least one ask answered without forcing a task/proposal/plan.
- Agent proposal acceptance: accepted / (accepted + rejected + abandoned), and accepted-with-edits separately.
- Handoffs: count of manual copy/paste or re-typing steps between the canvas, page and task creation; target ≤1 per session.
- Page quality: 1–5 rubric on usefulness, clarity, traceability and actionability, rated by the team and observer; compare with baseline plan page.
- Would-use-again: 1–5; target ≥4 for at least 60% of participants.
- Follow-up after one week: at least one created task moved or worked on; whether the page was reopened or edited.
- Time to first useful agent response; number of comment threads and replies; task handoffs; clarifying questions; proposal revisions; Stop used/worked on the harness path; token/cost per session.
- Trust: users agree the page is traceable and no agent changed the canvas without their say-so (1–5).

### Guardrails (any failure is a blocker to investigate)

- No lost work; the saved page pins an approved canvas version; the element IDs it lists resolve to that version; new canvas versions stale the page conservatively.
- No silent agent write; every agent change is attributable and reversible; a person approves, and no mandate covers a canvas change in this pilot.
- The stale check works: a newer canvas version with a changed source marks the dependent page stale.
- The plan page is a real page: it opens at its normal page route/tab with page chrome, history, comments, links, search and permissions; it is not a modal over the canvas. The plan layout comes from a page view/parts, not a canvas overlay.
- Canvas is not a plan funnel: other page types are allowed; a session can end usefully on the canvas without a page; no forced plan; the primary plan-page comparison is reported as one chosen example, not a product requirement.
- For an agent on a harness, presence/status/live work match what it is doing and Stop works; for an external agent, the canvas shows no live work or Stop and says so. Comments stay anchored to canvas elements/regions and are not a chat — no composer, message list, inbox or channel; a general ask does not force a plan/proposal.
- The selection snapshot excludes facts the requesting person may not read, and a second space cannot see the canvas or its snapshots. **This is not a wall:** an agent key can read the whole pilot space, and snapshots/files attached to tasks are readable by space members; say so in consent. True selection-level enforcement would be new capability/wall work.
- A keyboard-only participant can select, ask, read the thread, open a page, approve, create/close a task and present; the page view and text/list outline are usable with a screen reader to the extent testable in the pilot; no critical blocker is left unrecorded.
- The app remains responsive at the pilot's expected size (target: 2,000 objects at usable frame rate; no lost pointer events); initial load and canvas chunk size are recorded against the existing budgets.
- No demo/production data contamination; no client names in the repository.

### How data is collected

The pilot build writes a local timestamped event log (canvas created, first stroke, comment posted, task handoff, agent activity/stop, agent reply in thread, proposal accepted/rejected, page created/type, page approved, present started, stale shown). The observer records a short note per session and runs a short survey: usefulness, speed vs current process, page quality, trust in provenance, "I knew what Scout was doing", "I could reach Scout through comments/@mentions or tasks" (1–5), would-use-again. A 15-minute interview after the second session captures what was confusing and what was missing. No telemetry leaves the pilot machine.

## 7. Decision rule

| Result | Decision |
| --- | --- |
| Two teams × two full page/task handoffs; primary target met; Scout useful as a general collaborator (activity legible, comments/task handoff useful, non-plan asks used); plan page is a real page; proposal acceptance ≥50%; ≥60% would use again; guardrails hold | **Go** to production hardening and plugin API v2; choose engine path and build plan with evidence |
| Loop completes and time improves, but Scout feels like a plan wizard or a chat sidebar, the plan page is an overlay/not a real page, plans are forced, or proposals are noisy / the page is weak | **Iterate** one cycle on presence/activity, comments/task protocol, page view and accessibility; do not broaden canvas features |
| Time does not improve, teams prefer their current process, or the loop needs manual multi-step copying | **Stop or narrow** to the deterministic New page slice; no production whiteboard investment |
| Engine cannot meet CSP/security/basic accessibility within the week-0 spike or the five-day timebox | **Pause** and re-decide engine path (Tiptap pilot, BlockSuite/MPL or owned layer); do not hide the cost |
| A privacy/security guardrail fails | **Stop** and fix before continuing |

## 8. Schedule, roles and deliverables

| When | Work | Output |
| --- | --- | --- |
| Week 0 (prep) | Owner decisions; two-day engine/CSP spike with exact waiver list; recruit two teams; baseline sessions; choose trial use and model budget; review the prepared OpenSpec change and write the owner decision note | Signed scope and waiver list; baseline data; pilot setup |
| Weeks 1–5 | Build the vertical slice: engine adapter, canvas artifact/UI, agent presence/Activity drawer (live work and Stop where Factkeep runs the agent, proposals, tasks, recent activity; no chat), anchored comments/@mentions, handoff→task, Scout/external-agent ops, proposals, **New page** + Plan page view (extend page views; ordinary page route/tab) with review/tasks on the page, tasks, status, simple present, instrumentation | Usable pilot build; internal test script |
| Week 6 | Internal dry run with the invented Fernhill scenario; fix blockers; accessibility pass; security check | Dry-run report; fixed build |
| Weeks 7–8 | Live pilot: each team does two sessions and the one-week follow-up; observer notes; costs | Session data; survey; interview notes |
| Week 9 | Analysis; sanitised pilot report; go/iterate/stop recommendation; production plan | Decision memo for the owner |

**Roles.** Owner: decisions, licence exception, budget, teams. Engineer(s)/agents: build, test, instrumentation. Designer (part-time or owner): canvas chrome/frames/empty states against the design system. Facilitator/observer: sessions and data. Pilot teams: driver + participants. If the owner is the only human engineer, the build weeks are the critical path; use agents for tests, fixtures, docs and engine-adapter work, and keep scope fixed.

**Deliverables.** (1) pilot build in a clearly marked branch/build; (2) this plan and the research brief; (3) dry-run notes; (4) sanitised pilot report with metrics and quotes (no client names); (5) a go/iterate/stop decision memo; (6) if go, production plan and engine/licence decision. The preview mockup is a communication aid, not evidence.

## 9. Risks and mitigations

| Risk | Mitigation |
| --- | --- |
| tldraw trial/CSP/asset requirements eat the build | Two-day spike in week 0 names the waiver list; timebox adapter/CSP to five working days; fallback Tiptap pilot or minimal native surface; production licence is separate |
| Recruiting two real teams with an upcoming plan | Start recruitment in week 0; use one internal team if needed; design tasks to fit their real work, not a lab puzzle |
| Agent cannot read arbitrary sketches or is too slow | Snapshot + structured JSON + text outline; ask user to confirm; non-vision fallback; measure latency and cost; propose-only |
| Agent proposals add clutter | Keep proposals visually separate; limit count; allow batch reject; track acceptance; Scout handbook says ask before proposing; spatial lint |
| Agent presence regresses into a plan wizard, or chat creeps back (composer, message list, inbox, channels) | Test comments/@mentions and task handoff in every session; no required selection or single plan CTA; activity/Stop visible; no composer or message list; owner review of the screen before build |
| Canvas hard-wired to plan / plan page becomes an overlay | Separate Canvas and Page; New page offers other page types; plan page uses normal page route + page view; sessions without a page valid; owner review of the page-vs-canvas screen before build; extend page views, not canvas |
| Extending page views for the plan takes longer than the Plan view example | Keep the page content simple (Markdown + page parts/Views) and cut columns/cards polish; never move layout into the canvas or add a plan overlay |
| Baseline comparison unfair/small N | Same team and similar real topic; record baseline first; report raw times and qualitative reasons; do not overclaim statistical significance |
| Scope creep (more canvas tools, realtime, plugins) | Fixed non-goals; feature freeze at the end of week 5; owner sign-off for additions |
| Data/privacy incident | Separate pilot space; consent; no client names in repo; private notes deleted after sanitisation; two-space access test |
| Build slips because the product is also shipping other changes | Protect the five build weeks; cut scope in this order: present mode → agent-drafted plan (keep deterministic) → image support → agent questions; never cut guardrails |

## 10. Questions for the owner before week 1

1. Are the two-team/ten-week calendar and the metrics above acceptable, or should the pilot be narrower (one team, one session) or longer?
2. Approve **tldraw's 100-day trial licence** and a named pilot-only waiver list (allowlist, bundle budget, CSP, and any agent tool/help budgets if dedicated tools are used) for the pilot, with production licensing deferred? The pilot build will not pass `cargo xtask verify` and will not be merged or released. Or choose Tiptap Whiteboard's pilot/alpha or an open-source route now?
3. Confirm the pilot uses a **first-party canvas agent** and/or an **external Claude/Codex/runner agent over MCP/CLI**, with **agent presence + Activity drawer** (live work and Stop only where Factkeep runs the agent; pending proposals, open tasks, recent activity; comments/tasks for an external agent), anchored comments/@mentions and optional selection context — and **no in-app chat UI**; internal canvas operations only (no plugin UI/v2 yet), with plugin API v2 surfaces/acts following after the loop proves out. Pages/tasks remain outputs, not the agent's identity; **New page** may produce a plan, summary, decision, brief or free page, with the plan page as the chosen example.
4. Which model/agent budget and which two teams? Any constraints on recording/observation?
5. Do you approve the narrow Vision/Foundation amendment described in [research.md §2.4](research.md#24-the-conflict-with-accepted-non-goals), or should the canvas be a separate product instead?
6. Confirm the **plan page is a real page** rendered by an extended page view (normal page route/tab, page features), not a canvas overlay, and that the pilot may choose the plan page as its one comparison example while counting other page types and no-page sessions as valid.
7. Confirm **no in-app chat or conversation UI** in the pilot: comments/@mentions, task handoff, proposals and the Activity drawer are the interface; an agent may run from Claude/Codex/a runner outside the app or be first-party; the existing agent-page Message stays outside the canvas. Chat can be reconsidered later only if the evidence asks for it. If “no chat now” also covers the in-flight universal conversation box (`talk-to-agents-anywhere`), pause that separately.
8. Review the prepared [`add-canvas` proposal](../../../knowledge/changes/add-canvas/proposal.md#the-owner-decides): its owner decisions include the agent tool/help budgets, person-only canvas proposal acceptance, harness-only live work/Stop and the no-chat scope. Confirm or change them before week 1.
