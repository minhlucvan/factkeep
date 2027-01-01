---
id: D-a-canvas-over-the-ledger
type: decision
date: 2027-01-01
status: active
title: A canvas over the ledger, for thinking together and becoming pages and tasks
---

# A canvas over the ledger, for thinking together and becoming pages and tasks

## Decision

The owner decided this on 1 January 2027. The owner accepted the direction and the decisions in the [`add-canvas` proposal](../changes/add-canvas/proposal.md), and asked to make the feature experienceable as soon as possible.

- **A narrow exception to the non-goals.** Vision's “not a notes editor” and Foundation's “not a visual designer” are amended for a **canvas over the ledger**: thinking and collaboration that can become pages and tasks. It is not a general design tool, a notes editor, a template library, a chat or a canvas-to-plan funnel.
- **The pilot engine.** The app and pilot may use **tldraw's 100-day trial licence** under owner-approved, non-mergeable waivers for the package allowlist, bundle budget, CSP/Trusted Types and tool/help budgets. The production engine and licence are decided later.
- **The first experience slice.** The first slice uses a native React/SVG surface inside the existing app, under the existing CSP and Trusted Types, so it exercises no tldraw waiver. tldraw's trial stays approved for a parallel spike, not for this slice.
- **The agent surface.** Canvas read, comment and propose operations go on `/mcp` and the command line. The measured documented budgets may rise from 10,000 to 12,000 characters for `/mcp` and from 3,000 to 3,300 for `factkeep --help`; if the measured operations cannot fit, they fold into existing tools instead.
- **Proposals.** A canvas proposal is accepted or rejected only by a person; no mandate covers it. A moved base is refused rather than silently rebased. Pending proposals are read on the canvas, not in Today or review.
- **No chat.** The canvas adds no in-app chat. The existing agent-page message stays outside the canvas. The in-flight universal conversation box (`talk-to-agents-anywhere`) is paused and is not built for now.

## Why

A team's thinking begins before a page exists: on a sketch, a whiteboard, a pile of notes. Today that work is written again as pages and tasks, the copies drift, the sources are lost, and the agent that could help is in another window. A native canvas gives people and agents one shared place to look and act, while the fact ledger keeps the versions, permissions and history.

The exception is narrow because the product is not becoming a design tool, a notes app or a chat app. The plan and the pilot are the evidence; the productivity and trust targets are still hypotheses.

## What would reverse it

- A pilot shows no gain in time or trust, or teams prefer their current tools.
- The trial engine cannot meet the app's security, accessibility or performance within the timebox, and no open-source or owned path is viable.
- The canvas needs a page model that is more than a view; then revisit the page model, not the canvas.
- The owner asks for an in-app conversation surface or for a standalone whiteboard product; the no-chat and positioning decisions are revisited separately.
