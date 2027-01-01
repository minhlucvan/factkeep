# Pilot slice: the native canvas that can be tried now

**1 January 2027 · Pilot status and evidence · Worktree `add-canvas-pilot`, base `v0.4.0`**

This is the first experience slice of the [Agent–Human Canvas](README.md). It is a separate, non-mergeable pilot build. It is not the production change and it does not complete any production task in [`add-canvas`](../../../knowledge/changes/add-canvas/tasks.md).

The owner's decisions are in [D-a-canvas-over-the-ledger](../../../knowledge/decisions/D-a-canvas-over-the-ledger.md). The owner approved the narrow Vision/Foundation amendment, tldraw's 100-day trial and pilot waivers, the tool/help budgets, person-only proposals and pausing `talk-to-agents-anywhere`.

## What can be tried

Open a canvas at `/w/<key>` in the team app. The clean example is `canvases/launch`.

- See frames, sticky notes, text, shapes, connectors, ink and cards from the stored canvas.
- Add a sticky note, text, shape or frame. A new thing goes into the frame under the centre when there is room; otherwise it stands beside it, and the view fits if it would be off screen.
- Pick an element, drag it, move it with the arrow keys (Shift for one unit), delete it with Delete/Backspace or the button.
- Edit an element's words, or a frame's title, in the selected-element panel. Words after adding a sticky take the keyboard at once.
- Connect two elements by pressing **Connect two** and picking the start and the end. Lines end on the element edge, so the arrow is visible.
- Edit the canvas title and **Save canvas**. Every save is a checked checkpoint: `saw` is the version that was read, and a moved base is refused, never silently rebased.
- Read an older version with `?v=<version>`: it has no toolbar edits and no Save.
- Comment on the whole canvas through the existing **Comment** button, or pick an element and write in **Comment on this element**. The thread is anchored to the stable element ID; a removed element keeps the thread with its old words and says it is no longer on the canvas. Comments, history and the yes/no decision remain below the canvas.
- An agent or a person with a shell can add an anchored comment with the existing CLI: `factkeep thread begin <canvas>@<version> 'words' --element <id>`. Only a person may name an agent, resolve a thread or open it again; the role rules are the existing thread rules.
- Create a new, empty canvas from **New canvas** in the side of the app and save it.

The surface is React and SVG inside the existing app shell. It uses the existing `/v1/page/content?all=true` read and `/v1/team/push` save, and the existing CSP and Trusted Types rules. No tldraw code is loaded and no pilot waiver is exercised by this slice. tldraw's trial remains approved for a parallel spike, not for this slice.

## What is not in this slice

Agent presence, Activity and Stop; @mentions and replies in threads; canvas proposals (accept, reject, undo); dedicated `canvas_read`/`canvas_comment`/`canvas_propose` tools on `/mcp` and the `canvas` CLI commands; task handoff and snapshots; New page / Plan view; present mode; tldraw; a 375 px and screen-reader audit; a 2,000-element test. The production tasks for these remain open.

## Evidence

### Automated

- `web/app/canvas/model.test.ts`: 10 passed. Covers a new canvas, stable IDs, text, frames, connectors, invalid canvases, placement, frame picking, connector edges and wrapping.
- `pnpm --dir web run types`: passed.
- `cargo xtask app` in the pilot worktree: exit 0. Web tests: 206 files, 1269 tests passed. App types of the app and the views passed. First load: 199,662 bytes packed, of 200,000. No later part was over its budget. The app was embedded into `crates/review/built`.
- `cargo test -p factkeep-contract --test canvas`: 8 passed, including an empty canvas still writing `elements: []`.
- `cargo test -p factkeep-core --test canvas`: 5 passed, including finding a canvas element or frame by its stable ID and refusing a removed ID.
- `cargo test -p factkeep-team --test talking a_thread_on_a_canvas_element`: memory and sqlite passed; the vault run is ignored as with the other thread tests. A thread stays on `s1` after the sticky moves to a new version, and a removed ID cannot anchor a new comment.
- `cargo test -p factkeep --test server a_thread_on_a_canvas_element_from_the_command_line`: passed. It seeds a canvas and begins a thread with `--element s1`.
- `web/app/thing/comments.test.tsx`: 2 passed, including the old words and the removed-element note of a canvas anchor.
- `cargo test -p factkeep-app --test document_checks a_key_in_a_canvas_is_found`: passed. A canvas is scanned as JSON for keys; a clean canvas passes.

### In the browser (Chrome, signed in as the invented `people/ana`)

- Opened `canvases/launch`: version 1, six elements, title, toolbar, the full outline and no console problems.
- Added a sticky, typed in it, saved: version 2. Dragged an element and saved: version 3. Connected two stickies and saved: version 4. The server held the new positions and connectors.
- Renamed the canvas and saved: the heading changed and the server held the new title.
- Left a draft open, had a second writer push a newer version: the banner offered the newer one; Save was still available and was refused with `409 Conflict`; the server stayed on the newer version and the draft stayed in the box. Loading the newer version showed the other writer's text.
- Opened `?v=1`: shown as version 1, no Save button, no title input, and the read-only message. The newest version was still reachable from the page.
- Added a whole-canvas comment through the existing Comment box: it was saved and shown.
- Anchored a comment to sticky `s1` through **Comment on this element**; the server stored `at: {element: "s1"}` and the blockquote showed `Part s1: Who is it for?`. Removing `s1` in a later version kept the thread with `then: "Who is it for?"`, `lost: true` and the note `(no longer on the canvas)`.
- Posted an anchored comment as `agents/researcher` with `factkeep thread begin canvases/launch@2 'Should the shape say who owns it?' --element s2`; it appeared in `/api/artifact`, `thread list` (`on the part “s2”`) and the canvas page, next to the person's comment.
- `factkeep --help` is still 2,997 characters; `--element` is an option of `thread begin`, not a new top-level command, so the one-page help budget is unchanged.
- No JavaScript exception or console warning occurred. The only network error was the expected `409` from the stale-save test.

## Reproducing

From the `add-canvas-pilot` worktree, start a local team server and seed a canvas. The exact running link and key for the owner's session are given in the session and must not be committed.

```sh
cargo build -p factkeep
factkeep server init team
factkeep server workspace add acme --dir team
factkeep server key add --workspace acme --name people/ana --role manage --dir team
# in another terminal:
factkeep server run team
```

Open the printed address (default `http://127.0.0.1:4600`), sign in with the key, and open `/w/canvases/launch`. The clean demo canvas is pushed through `/v1/team/push`; its title is **Launch sketch**. Use **New canvas** to begin another one.

To add an anchored comment as an agent with a shell, use its key with the existing thread command:

```sh
FACTKEEP_KEY=<agent-key> factkeep --store http://127.0.0.1:4600 thread begin canvases/launch@1 \
  'Should this be a question for the user?' --element s1
```

## State and limits

- **Branch:** `add-canvas-pilot`, base `v0.4.0`; **not mergeable** and **not releasable**. Nothing is committed or pushed.
- **Production worktree:** `add-canvas` has the contract (`Body::Canvas` format 1), the core outline, the canvas view/types, the empty-elements guard, the key scan, `Place::Element` for a canvas element or frame, the thread-anchor and CLI `--element` tests, and the fallback display in comments. It has no canvas UI; task 3.3 is only partly done because outline/search/unshown do not follow a canvas yet. Its full tasks wait for the pilot gate and are not complete.
- **Main branch:** the decision note, the Vision/Foundation amendment, the proposal status and the research/plan updates are uncommitted in the owner's working tree. No product code was added there.
- **tldraw:** approved for a spike under waivers, removed from the pilot's dependencies because this slice does not use it. The trial and production licence decisions are not made by this slice.
- **`cargo xtask verify`:** not run for the pilot; the change is incomplete and the pilot is non-mergeable. The production worktree is also not complete.
