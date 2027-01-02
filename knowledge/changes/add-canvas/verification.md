# Verification

This file is filled while applying, never before. It holds what was actually run in the `add-canvas` worktree (`.claude/worktrees/add-canvas`, branch `add-canvas`, base `v0.4.0`). The change is not complete; the rest is under “Not run”.

## Red

The contract behavior was written before the validation rules. The test run was:

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep-contract --test canvas

running 7 tests
test an_unknown_field_is_refused ... ok
test a_canvas_reads_back ... ok
test a_connector_names_an_element_of_the_canvas ... FAILED
test a_frame_must_be_a_frame ... FAILED
test an_empty_id_is_refused ... FAILED
test an_unknown_format_is_refused ... FAILED
test two_elements_cannot_share_an_id ... FAILED

---- a_connector_names_an_element_of_the_canvas stdout ----
thread 'a_connector_names_an_element_of_the_canvas' panicked at crates/contract/tests/canvas.rs:41:44:
called `Result::unwrap_err()` on an `Ok` value: Artifact { title: "A canvas", body: Canvas(Canvas { format: 1, elements: [CanvasElement { id: "s1", frame: None, at: CanvasAt { x: 0.0, y: 0.0, width: 100.0, height: 40.0 }, kind: Sticky { text: "One" } }, CanvasElement { id: "c1", frame: None, at: CanvasAt { x: 0.0, y: 0.0, width: 100.0, height: 40.0 }, kind: Connector { from: "s1", to: "nope", text: "" } }] }), cites: [], from_file: None, trashed: false, asks: None }

test result: FAILED. 2 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The round-trip and unknown-field tests already passed; the unknown format, empty ID, duplicate ID, connector and frame checks were the five that failed. `Canvas::problem` and its `Artifact::problem` arm were then added.

## Green

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep-contract --test canvas

running 7 tests
test a_frame_must_be_a_frame ... ok
test two_elements_cannot_share_an_id ... ok
test an_empty_id_is_refused ... ok
test a_connector_names_an_element_of_the_canvas ... ok
test an_unknown_format_is_refused ... ok
test an_unknown_field_is_refused ... ok
test a_canvas_reads_back ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep-core --test canvas

running 4 tests
test an_empty_canvas_has_an_empty_outline ... ok
test a_card_whose_fact_is_closed_is_not_readable ... ok
test a_long_outline_is_cut_and_names_the_way_on ... ok
test reads_the_elements_and_their_references ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

`CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep-contract` passed all its suites, and `CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo check --workspace` finished with exit code 0 after the `Body::Canvas` match arms were made exhaustive in `factkeep-app`, `factkeep-core`, `factkeep-review`, `factkeep-team` and `factkeep-contract`.

**Process note, not a precedent.** The four `crates/core/tests/canvas.rs` tests were written after the `canvas_outline` function in this first slice, so they had no red run of their own. The contract validation above did have a real red run. The next behavior must start with its failing test; this shortcut is not a precedent.

## After the owner decisions (1 January 2027)

The owner recorded the five decisions in [D-a-canvas-over-the-ledger](../../decisions/D-a-canvas-over-the-ledger.md) and amended Vision and Foundation. The pilot worktree has a native React/SVG canvas slice; it is a separate, non-mergeable experiment and is not evidence for the production tasks below.

In this production worktree, after those decisions:

- `Body::Canvas` always serializes `elements`, so an empty canvas gives `elements: []` and a reader does not have to guess. Test: `an_empty_canvas_still_names_its_elements`.
- A canvas is looked at for keys and passwords as JSON, not opened as a document of parts; a canvas with a key-looking word is refused, and a clean canvas passes. Test: `a_key_in_a_canvas_is_found` in `crates/app/tests/document_checks.rs`.
- `ArtifactShown.canvas` and the matching `Reviewed.canvas` type carry the canvas to the view; `web/client/shapes.ts` holds the element kinds.
- `Place::Element` finds a canvas element or frame by its stable ID, and a removed element is lost with its old words. The existing thread command accepts `--element <ID>`; a comment on an element stays on that ID when the element moves, and a new comment cannot anchor to an ID that is gone. Test: `a_canvas_element_is_found_by_its_stable_id`, `a_thread_on_a_canvas_element`, `a_thread_on_a_canvas_element_from_the_command_line`.
- `factkeep --help` is still 2,997 characters: `--element` is an option of `thread begin`, not a new top-level command.

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep-contract --test canvas

running 8 tests
test an_empty_canvas_still_names_its_elements ... ok
test a_frame_must_be_a_frame ... ok
test two_elements_cannot_share_an_id ... ok
test a_connector_names_an_element_of_the_canvas ... ok
test an_empty_id_is_refused ... ok
test an_unknown_format_is_refused ... ok
test an_unknown_field_is_refused ... ok
test a_canvas_reads_back ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep-app --test document_checks a_key_in_a_canvas_is_found

running 1 test
test a_key_in_a_canvas_is_found ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 9 filtered out; finished in 0.00s
```

`CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo check --workspace` finished with exit code 0 after the review view and client types were added.

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep-core --test canvas

running 5 tests
test an_empty_canvas_has_an_empty_outline ... ok
test a_long_outline_is_cut_and_names_the_way_on ... ok
test a_canvas_element_is_found_by_its_stable_id ... ok
test a_card_whose_fact_is_closed_is_not_readable ... ok
test reads_the_elements_and_their_references ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep-team --test talking a_thread_on_a_canvas_element

running 3 tests
test a_thread_on_a_canvas_element::vault ... ignored, a vault makes a Git commit each time, so all of them take two minutes
test a_thread_on_a_canvas_element::memory ... ok
test a_thread_on_a_canvas_element::sqlite ... ok

test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 72 filtered out; finished in 0.07s
```

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep --test server a_thread_on_a_canvas_element_from_the_command_line

running 1 test
test threads::a_thread_on_a_canvas_element_from_the_command_line ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1162 filtered out; finished in 4.31s
```

## Not run


- **Task 0.1 (owner decisions)** is partly recorded: on 1 January 2027 the owner approved the Vision/Foundation amendment, the tldraw trial and waiver list, the tool/help budgets, person-only canvas proposals and pausing universal chat. The pilot outcome and the production engine remain open, so 0.1 is not complete. **Task 0.3 (owner screen/budget review)** is not done.
- **Task 0.2 (sync/archive the prerequisites)**: the base is `v0.4.0` and `openspec validate add-canvas --strict` passes, but the related in-flight changes are not archived; the capability paths have not been re-homed. Not done.
- **Task 1.2**: the `_canvas_proposal` record is not written.
- **Task 2.1**: only the contract and outline tests exist. The remaining `canvas` scenarios and all scenarios of `canvas-threads`, `canvas-agent`, `canvas-proposals`, `canvas-handoff`, `web-canvas`, `mcp-over-http` and `command-line` have no tests yet.
- **Task 3.3**: `Place::Element` now finds a canvas element or frame, and a removed element is lost with its old words; thread anchors and the CLI `--element` option are tested. The rest is not done: outline/search and unshown do not follow a canvas yet, and no copy of an element inherits its thread.
- **Groups 4–7**: thread anchors for canvas elements and the existing CLI are present; no canvas proposal, handoff, app canvas, page, Plan view, dedicated MCP/CLI canvas tool, accessibility, performance or guard work yet.
- **Web and app build, web tests**: not run in this worktree; it has no `node_modules`. The separate pilot worktree has a native canvas slice and its own app tests; that slice is not the production app, and its green runs do not complete `web-canvas` or any production task.
- **`cargo xtask verify`**: not run. It would fail or omit the unfinished work; the change is not complete. No archive, no merge, no push. Nothing is committed.

## Proposal record and apply (tasks 1.2 and 3.2)

### Red

The tests were written before the types and `apply_proposal` existed. They did not compile:

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep-contract --test canvas

error[E0432]: unresolved imports `factkeep_contract::CanvasOp`, `factkeep_contract::CanvasProposal`, `factkeep_contract::CanvasProposalStatus`
  --> crates/contract/tests/canvas.rs:4:66

error[E0433]: cannot find `CanvasProposalAct` in `factkeep_contract`

error[E0422]: cannot find struct, variant or union type `CanvasProposalDecision` in crate `factkeep_contract`

error: could not compile `factkeep-contract` (test "canvas") due to 3 previous errors
```

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep-core --test canvas

error[E0432]: unresolved imports `factkeep_contract::CanvasOp`, `factkeep_contract::CanvasProposal`, `factkeep_contract::CanvasProposalStatus`
  --> crates/core/tests/canvas.rs:4:56

error[E0432]: unresolved imports `factkeep_core::ProposalProblem`, `factkeep_core::apply_proposal`
  --> crates/core/tests/canvas.rs:7:21

error: could not compile `factkeep-core` (test "canvas") due to 2 previous errors
```

This is a compile-time red, not a failing assertion. The validation and the apply behavior are written next.

### Red: team proposals (task 4.3)

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep-team --test canvas_proposals

error[E0432]: unresolved imports ... `CanvasProposalDone`, `DecideCanvasProposal`, `ProposeCanvas`, `UndoCanvasProposal`

error[E0599]: no method named `propose_canvas` found for struct `factkeep_team::Team<S>`

error[E0599]: no method named `decide_canvas_proposal` found for struct `factkeep_team::Team<S>`

error[E0599]: no method named `undo_canvas_proposal` found for struct `factkeep_team::Team<S>`

error: could not compile `factkeep-team` (test "canvas_proposals") due to 4 previous errors
```

This is a compile-time red: the proposal shapes and the three team methods did not exist yet.

### Green: proposal record, apply, and team proposals

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep-contract --test canvas

running 10 tests
test an_empty_canvas_still_names_its_elements ... ok
test a_proposal_names_the_version_it_saw ... ok
test a_proposal_is_a_record_outside_the_canvas ... ok
...
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep-contract canvas

running 1 test
test reserved::tests::a_canvas_proposal_lives_only_in_its_place ... ok
test result: ok. 1 passed; 0 failed
```

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep-core --test canvas

running 9 tests
test a_proposal_applies_all_its_operations_on_its_base ... ok
test a_proposal_on_an_old_version_names_both_versions ... ok
test a_bad_operation_names_its_number_and_writes_nothing ... ok
test a_proposal_that_would_break_the_canvas_is_refused ... ok
...
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep-team --test canvas_proposals

running 7 tests
test an_agent_proposes_and_a_person_accepts_one_version ... ok
test a_proposal_on_an_old_version_is_refused_and_names_both ... ok
test an_agent_cannot_propose_on_a_moved_base ... ok
test a_person_rejects_without_adding_a_version ... ok
test undo_restores_the_earlier_canvas_and_keeps_the_accepted_version ... ok
test only_a_person_who_may_work_decides_or_undoes ... ok
test an_agent_cannot_push_a_canvas_or_write_a_proposal ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

`CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo check --workspace` finished with exit code 0 after the proposal types, team methods and write guards.

What is covered so far: a proposal is a `_canvas_proposal` record at `sys/canvas-proposals/<canvas-id>/<agent>/<n>` and nowhere else; typed add/remove/move/set_text operations apply all or none; a moved base is refused with both versions; only a person who may work accepts, rejects or undoes; an accept writes one canvas version and the proposal decision in one commit; a reject writes none; undo writes a further version and keeps the accepted one; an agent's direct canvas push and direct proposal write are refused. The server routes, MCP/CLI tools, read model and UI for proposals are still open.

### Green: server reads and actions (task 5.1)

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep --test server canvas::

running 4 tests
test canvas::a_canvas_is_read_proposed_and_accepted ... ok
test canvas::only_a_person_who_may_work_accepts_and_a_moved_canvas_is_refused ... ok
test canvas::a_person_rejects_and_undoes_without_erasing_history ... ok
test canvas::a_canvas_outline_is_cut_in_parts ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1163 filtered out; finished in 3.64s
```

`cargo xtask openapi` ran in the production worktree and wrote `docs/openapi.json` with `/v1/canvas`, `/v1/canvas/proposals`, `/v1/do/canvas.propose`, `/v1/do/canvas.accept`, `/v1/do/canvas.reject` and `/v1/do/canvas.undo`. The OpenAPI tests passed (4 passed, 1 ignored). `cargo check --workspace` finished with exit code 0.

The routes are reads, and actions that only write through the team methods. There is no chat or message route. The agent comment uses the existing `thread.begin` with `Place::Element`; there is no separate message store.

### Green: canvas on the command line (task 5.3)

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep --test server canvas::

running 5 tests
test canvas::a_canvas_outline_is_cut_in_parts ... ok
test canvas::a_canvas_is_read_proposed_and_accepted ... ok
test canvas::only_a_person_who_may_work_accepts_and_a_moved_canvas_is_refused ... ok
test canvas::a_person_rejects_and_undoes_without_erasing_history ... ok
test canvas::a_canvas_is_read_commented_and_proposed_from_the_command_line ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1163 filtered out; finished in 9.03s
```

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep --test command_line the_help_is_short_and_whole

running 1 test
test the_help_is_short_and_whole ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 45 filtered out
```

`factkeep --help` is 3,045 characters, under the owner-approved 3,300, and names `canvas`. `factkeep canvas read`, `canvas comment` and `canvas propose` go through the same server routes and the same team rules as the API; the CLI test reads, anchors a comment to `s1`, and proposes an add against version 1 while the canvas stays at version 1. `cargo check --workspace` passed.

### Green: canvas tools on `/mcp` and in the manual (task 5.2)

Red before the manual pages were written:

```
running 4 tests
test manual::each_page_names_the_fields_of_its_tool ... FAILED
...
assertion `left == right` failed: canvas_read: ... the manual has no topic `canvas_read`
```

Green:

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep --test server canvas::

running 6 tests
test canvas::a_canvas_outline_is_cut_in_parts ... ok
test canvas::a_canvas_is_read_proposed_and_accepted ... ok
test canvas::only_a_person_who_may_work_accepts_and_a_moved_canvas_is_refused ... ok
test canvas::a_person_rejects_and_undoes_without_erasing_history ... ok
test canvas::a_canvas_is_read_commented_and_proposed_from_the_command_line ... ok
test canvas::agents_read_comment_and_propose_over_mcp_with_a_version_guard ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1163 filtered out
```

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep --test server tools:: -- --skip agent_tools --skip bundles

running 16 tests
...
test tools::a_reader_sees_no_tool_that_writes ... ok
test tools::a_name_that_no_tool_has_is_refused_with_the_nearest ... ok
test tools::each_word_that_agents_read_is_meant ... ok
test tools::the_tools_are_short ... ok
...
test result: ok. 15 passed; 0 failed; 1 ignored; 0 measured; 1153 filtered out
```

The ignored test is `tools::write`, which writes `tests/server/tools.json`; it was run and its output is the stored list. The project has 19 tools for an agent, and the per-tool strings in the stored list measure 572 (`canvas_read`), 572 (`canvas_comment`) and 526 (`canvas_propose`) characters; the whole agent list is about 11,315 compact characters, and `the_tools_are_short` passes for both an agent and a person (under 12,000). The shares in `crates/cli/tests/server/tools.rs` are updated for all three.

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep --test server manual::

running 4 tests
test manual::each_page_names_the_fields_of_its_tool ... ok
test manual::a_wrong_form_names_the_topic ... ok
test manual::the_manual_fits_the_key_and_nothing_stored_changes_it ... ok
test manual::each_example_is_taken ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1165 filtered out
```

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep-mcp --lib manual::

running 8 tests
...
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out
```

`cargo check --workspace` finished with exit code 0.

What this covers: `canvas_read` is offered to a read-only key, and `canvas_comment` and `canvas_propose` are neither listed nor callable for it (the call is refused with "no tool"). A comment over `/mcp` is an ordinary thread anchored to the element (`at: {"element": "s1"}`) and writes no canvas version. A proposal over `/mcp` waits outside the canvas; when the canvas moved from version 1 to 2, proposing against version 1 was refused with `conflict` and `canvases/launch` at 2, not 1, stored nothing, and a fresh read at version 2 allowed a new proposal. No canvas decision tool exists on `/mcp`; accepting, rejecting and undoing are person-only, as tested in 5.1. A comment from the command line with `--as-of` is refused with `past_view`; `/mcp` serves the latest view only, and the local stdio server has no canvas tool. The three canvas tools have manual pages with matching fields, a wrong form names the topic, and their examples are taken by `each_example_is_taken`.

Known unrelated failures: `agent_tools::an_agent_ends_at_its_time_limit` and `agent_tools::an_agent_ends_with_its_runner` fail on this machine at the runner's child-process beat file (`what it started goes on`). They also failed in the earlier run of `tools::` while 5.2 was in progress. They do not call the canvas routes or MCP tools, and this change does not touch the runner. They are left open and noted here.

### Green: an agent does not write or decide a canvas (task 4.6)

The guards were added with the proposal rules in 4.3; this task records them in `crates/team/tests/canvas_agent.rs` with the scenario markers.

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep-team --test canvas_agent

running 3 tests
test only_the_canvas_tool_makes_a_proposal ... ok
test an_agent_does_not_decide_a_page_or_a_proposal ... ok
test a_mandate_does_not_accept_a_canvas_proposal ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

What it covers: an agent's push of a canvas and direct `Team::write` of a canvas are refused and tell it to propose the change; a hand-written `_canvas_proposal` record is refused and nothing is stored; `propose_canvas` is the one way, and its proposal writes no canvas version. An agent cannot approve a page (`Forbidden`, saying that a person decides), cannot accept or reject a proposal, and cannot undo an accepted one (`OnlyPeople`); the accepted version stays. A mandate covering what agents write below `canvases` still leaves the proposal pending and the canvas at version 1 until a person accepts.

### Green: the Activity drawer's read model (task 5.4)

This is a new read, so its test was written with it. Its first runs failed on the test's own query name (`key` instead of `canvas`) and on comparing an agent's name with its key string; both were fixed before the green below. The endpoint is `GET /v1/canvas/activity?canvas=canvases%2Flaunch`; `docs/openapi.json` was written with the route.

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep --test server canvas_agent::

running 1 test
test canvas_agent::the_activity_drawer_shows_work_proposals_and_tasks_without_messages ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1169 filtered out
```

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep --test server canvas::

running 6 tests
...
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1164 filtered out
```

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep-server --lib api::openapi

running 5 tests
...
test result: ok. 4 passed; 0 failed; 1 ignored; 0 measured; 166 filtered out
```

`cargo check --workspace` finished with exit code 0.

What it covers: the drawer reads pending proposals, an open task that names the canvas in its inputs, and recent entries from comments, tasks and proposals, the newest first, and it has no `messages` field and no new write route. A comment entry carries its anchored element and thread. The harness agent (`agents/builder`, whose approved handbook says `runs = "plugins/dsh"`) has `harness: true` and its runner's live work (`runs: true`, its step), while the external agent has `harness: false` and no `work`. A reader may read the drawer but cannot stop the agent (403 from the existing `message.write` action); a person who may work stops it, and the drawer reports `halted.arrived: false` until the runner confirms. Stop is the existing message route, not a canvas write.

### Green: handoff from a canvas as an ordinary task (task 4.4)

The first handoff tests were red: the linked facts came back empty (`assertion left == right failed: left: Array [], right: Array [{"key": "sales/may", "version": 1}]`). The cause was that `read_canvas` and the new handoff looked a card's key up only among pages, while a card may name a plain fact. Both now use `a_fact_for`, the existing rule that the nearest page above a fact says who may know of it.

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep-team --test canvas_agent

running 5 tests
test only_the_canvas_tool_makes_a_proposal ... ok
test an_agent_does_not_decide_a_page_or_a_proposal ... ok
test a_person_gives_work_from_a_selection_with_pinned_inputs ... ok
test a_whole_canvas_hands_over_what_the_requester_may_read ... ok
test a_mandate_does_not_accept_a_canvas_proposal ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep --test server canvas::

running 6 tests
...
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1164 filtered out
```

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep-team --test canvas_proposals

running 7 tests
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

`cargo check --workspace` finished with exit code 0.

What it covers: `Team::give_canvas` requires work and a person. A selection of a frame hands over the frame and its children, plus any frame that holds a chosen element, and not elements outside; no selection hands over the whole canvas. The task pins the canvas at the version that was read, a snapshot file at its version, and each readable linked fact at its version, as exact inputs of the task (checked after a claim). The snapshot is an inline JSON file; it carries the selected IDs, the selected elements and the readable linked facts, and its note says that a selection is context, not a wall. A card on a page the requester may not read is shown as `{"card": {"readable": false}}` with its key and version left out, and no linked input pins it; the requester's member can read the snapshot. A reader is refused and no task is stored. After the canvas moves to version 2, a claim still gets version 1, the snapshot keeps version 1 and its title, and the task's inputs are unchanged.

The snapshot is stored as JSON data and can be rendered from it; the browser-rendered image upload and the Give work surface are in the app tasks (6.2).

### Green: canvas threads (task 4.2)

The existing thread machinery already treats a canvas element or frame as `Place::Element` and keeps the anchor at the version it was made on; no new canvas module was needed. The canvas-specific scenarios are now recorded in `crates/team/tests/canvas_threads.rs`.

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep-team --test canvas_threads

running 4 tests
test a_thread_on_a_sticky_follows_its_id_and_falls_back_when_it_is_gone ... ok
test a_comment_on_a_frame_or_the_whole_canvas ... ok
test a_canvas_thread_names_people_and_agents ... ok
test a_canvas_thread_resolves_by_the_right_people ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep-team --test talking

running 75 tests
test result: ok. 50 passed; 0 failed; 25 ignored; 0 measured; 0 filtered out
```

All 14 scenarios of `canvas-threads` have a marker in the new file: a sticky comment, the element moving, the element removed (the thread keeps its old ID and the old version's words while a copy with the same words gets no thread), a frame or region, the whole canvas, naming an agent and its answer, naming a person in Today, an agent naming an agent (refused), naming someone who may not read (refused, nothing stored), resolve and open again, reader and agent refusals, a closed canvas answering as not there, a reader's reply refused, and a person's reply opening a resolved thread while an agent's reply leaves it resolved.

### Green: a place in a canvas (task 3.3)

The core already had `Place::Element` for a canvas in `crates/core/src/artifact/places.rs`; this task adds the removed-element test and records the behavior.

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep-core --test canvas

running 10 tests
test a_canvas_element_is_found_by_its_stable_id ... ok
test a_removed_element_is_lost_and_a_copy_does_not_take_its_place ... ok
...
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

A canvas element and a frame are found by stable ID; an empty ID is not a place. A removed element is lost in the newer version, and a copied element with the same words does not take its place; the old version still finds it with its old words. `Body::Canvas` yields no Markdown blocks and nothing left out, so outline and unshown follow the canvas body.

### Green: canvas checkpoints and the expected-version path (task 4.1)

The app crate's shared change path needed no canvas-specific branch: a batch is one commit, and a save names the version it read. The editor now checkpoints on an idle pause (1.2 seconds after the last change), on `pagehide`/`visibilitychange`/unmount, and on Save; it never commits per move.

```
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo test -p factkeep-app canvas
...
running 2 tests
test a_canvas_draft_with_many_moves_saves_as_one_version ... ok
test a_canvas_save_from_an_old_version_names_the_newer_version ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

A draft with several moves saved once gives exactly version 2 and no versions in between; a save from version 1 when the canvas is at version 2 is refused with `conflict`, names `canvases/launch` with both versions, stores nothing, and the report carries the current version 2. The waiting browser editor shows the stale-save notice with a reload action; other failures are shown by their message.

```
$ cd web && ./node_modules/.bin/tsc --noEmit
(no output, exit code 0)
$ ./web/node_modules/.bin/vitest run --root web canvas
 ✓ app/canvas/model.test.ts (10 tests)
 Test Files  1 passed (1)
      Tests  10 passed (10)
```

The full web suite also passed after the canvas port (206 test files, 1,269 tests). The editor's idle/leave timers are not covered by a browser automation test; the pagehide checkpoint is best effort, and the server refuses a stale save rather than overwriting.

### Beyond the marked tasks: canvas web editor, Give work, and repository checks

The pilot's native SVG canvas editor was ported into the production app (`web/app/canvas/`), with the app route (`New canvas`), the thing view and the side list changes. The editor saves only on Save, an idle pause (1.2 s), `pagehide`/`visibilitychange` or leaving. The server action `canvas.give` was added and documented in `docs/openapi.json`; a person can give work, and `crates/cli/tests/server/canvas_agent.rs` covers it.

```
$ cargo fmt --all --check
(exit 0)
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo check --workspace
(finished, exit 0)
$ cd web && ./node_modules/.bin/tsc --noEmit
(exit 0)
$ ./web/node_modules/.bin/vitest run --root web
Test Files  206 passed (206)
     Tests  1269 passed (1269)
$ CARGO_TARGET_DIR="$CARGO_TARGET_DIR" cargo run --quiet -p xtask -- check
(every check ok; exit 0)
```

Final backend reruns after formatting: server `canvas::` 6 passed, server `canvas_agent::` 2 passed, team `canvas_agent` 5, `canvas_threads` 4, `canvas_proposals` 7, `talking` 50 passed with 25 ignored, app `canvas` 2, core `canvas` 10, OpenAPI 4 passed with 1 ignored. `openspec validate add-canvas --strict` is valid.

`cargo xtask verify` has not been run: the change is not complete. Its full workspace tests would also hit the two known runner tests (`agent_tools::an_agent_ends_at_its_time_limit` and `agent_tools::an_agent_ends_with_its_runner`), which failed earlier on this machine at the runner's child-process beat file and are unrelated to the canvas code. The app build (`cargo xtask app`) and the desktop walks have not been run.

At the time of that earlier slice, still open in `tasks.md`: 0.1–0.3 (owner/record and start checks), 2.1–2.6 (the recorded red runs), 4.5 (page from the canvas), 6.1–6.5 (the rest of the app: present mode, proposal/activity/thread panels, Give work and page UI, accessibility, guards and budgets), 7.1 (security sweep), 7.3 (remaining docs) and 7.4 (archive after verify). The ported editor was a working first slice, not those tasks; its missing present mode, proposal/activity/thread panels and handoff UI were not claimed then. The section below records the production finish.

## Finishing the production implementation (1 January 2027, evening)

After the owner asked to finish the production implementation, the production worktree gained the rest of the app and the page handoff, and the open tests and docs were closed. Tasks 4.5, 6.1–6.5 and 7.1–7.3 are now marked, 23 of 33. No commit, push, pull request or archive was made.

### Gaps found and fixed

- **The page read lost its handoff.** `named()` returned a `Compared` with `handoff: None` on `/v1/page`, while `/api/artifact` already had it. The page handler now sets `handoff` from `handoff_of`; `/v1/page`, `/api/page` and `/api/artifact` carry the same `CanvasPageShown`. `crates/cli/tests/server/canvas_handoff.rs` reads all three.
- **An empty task list was omitted.** `CanvasPageShown.tasks` was skipped when empty, so the page read had no `tasks` and the handoff UI would read an absent list. It is now always a list; the server test asserts `[]` and the web handoff tests render both empty and filled states.
- **An unreadable canvas could be overwritten.** A push of a format-1 canvas over a stored format-2 canvas succeeded and added version 2. `crates/app/src/change.rs` now refuses a value written over a stored canvas whose `Artifact::read` is an error, saying that the reader cannot read it and nothing was saved over it. `crates/team/src/pushing.rs` leaves a plain canvas's sources to the cards of the new version. `a_future_canvas_is_unreadable_and_stays_as_it_is` stores a future-format canvas straight in the store, reads it over the routes, refuses the push, and checks that the stored version 1 and its format are unchanged and no version 2 was added.
- **A card did not follow its fact onto the canvas.** A card's pinned fact was not a source of the canvas. `factkeep_core::canvas_sources` collects the `key@version` of cards; `Facts::plan` adds those to the version's `rests_on` and a plain canvas save drops the sources of the version before, so a card that leaves the canvas leaves its source. `a_canvas_rests_on_the_facts_its_cards_pin_and_is_stale_when_one_moves` checks the pin, that the card keeps version 2 when the fact gets version 3, and that the canvas is marked stale with that source.
- **The first load went over by 197 bytes.** The new canvas panels imported `../threads.ts`, which split a shared `threads` chunk into the first load (200,197 of 200,000). The panels and editor now keep local helpers for the question and mentions; the first load is 199,956 of 200,000.
- **The scenario scanner ignored the build's own tests.** `xtask/src/scenarios.rs` now also reads `xtask/src`. The load-budget test in `xtask/src/app.rs` is marked `web-canvas: The load is over budget`; every one of the 117 scenarios of this change now has a marker and no change-capability marker is unknown.
- **Tests added in this round:** app past-view read and write refusal, card sources and staleness, web save failure and leave checkpoint (`saveCanvas`, `saveNotice`, `watchLeaving`), the server future-format canvas and refused overwrite, the server page handoff/update/approval/tasks and task state, the agent-page message that stays out of canvas threads, roles and closed-space markers, and the remaining scenario markers in `crates/cli/tests/server/canvas.rs` and `canvas_agent.rs`.

### Test runs

```
$ CARGO_TARGET_DIR=target cargo test -p factkeep-contract --test canvas
running 10 tests
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out

$ CARGO_TARGET_DIR=target cargo test -p factkeep-core --test canvas
running 10 tests
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out

$ CARGO_TARGET_DIR=target cargo test -p factkeep-app --test canvas
running 4 tests
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out

$ CARGO_TARGET_DIR=target cargo test -p factkeep-team --test canvas_handoff --test canvas_agent --test canvas_proposals --test canvas_threads
canvas_handoff: test result: ok. 5 passed; 0 failed; 0 ignored
canvas_agent: test result: ok. 5 passed; 0 failed; 0 ignored
canvas_proposals: test result: ok. 7 passed; 0 failed; 0 ignored
canvas_threads: test result: ok. 4 passed; 0 failed; 0 ignored

$ CARGO_TARGET_DIR=target cargo test -p factkeep --test server canvas::
running 11 tests
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 1171 filtered out

$ CARGO_TARGET_DIR=target cargo test -p factkeep --test server canvas_agent::
running 4 tests
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1178 filtered out

$ CARGO_TARGET_DIR=target cargo test -p factkeep --test server canvas_handoff::
running 4 tests
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1178 filtered out

$ CARGO_TARGET_DIR=target cargo test -p factkeep --test documents
running 15 tests
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out

$ CARGO_TARGET_DIR=target cargo test -p factkeep-server --lib api::openapi
test result: ok. 4 passed; 0 failed; 1 ignored; 0 measured; 166 filtered out
```

The ignored OpenAPI test is `api::openapi::tests::write`; it was run first and rewrote `docs/openapi.json` with the four page routes `canvas.page`, `canvas.page_update`, `canvas.page_approve` and `canvas.create_tasks`, then the stored copy matched.

Web, from the worktree:

```
$ cd web && ./node_modules/.bin/tsc --noEmit
(no output, exit 0)
$ cd .. && ./web/node_modules/.bin/vitest run --root web canvas
Test Files  4 passed (4)
     Tests  34 passed (34)
$ ./web/node_modules/.bin/vitest run --root web
Test Files  209 passed (209)
     Tests  1293 passed (1293)
```

The canvas files are `model.test.ts` (13), `access.test.tsx` (13), `handoff.test.tsx` (6) and `size.test.ts` (2). `size.test.ts` measures 2,000 elements of every kind in Node: open/check/fit/outline 0.7–1.0 ms, move all 4.5–6.1 ms, group 500 1.4–1.9 ms, camera pan/zoom 0.1–0.3 ms, and drawing the real `Surface` at fit, pan and zoom 16.7–22.6 ms isolated (34–36 ms in the full suite), with pan and zoom redrawing at 33–40 ms isolated (85–123 ms in the full suite), about 416 KiB of markup. [limits.md](../../../docs/limits.md) records these ranges, the budgets and the limits; there is no browser-level pointer, touch or desktop walk, and the Node test says so.

```
$ cargo xtask app
crates/review/built has 553 files
$ cargo xtask app --check
EXIT 0
== app types / app types of the views: ok
== app tests: 209 files, 1293 tests passed
the first load: 199956 bytes packed, of 200000
app/page/editor/index.tsx: 156248 bytes packed, of 160000
app/page/one.tsx: 114046 bytes packed, of 160000
app/today/index.tsx: 93350 bytes packed, of 160000
app/pdf/index.tsx: 515673 bytes packed, of 530000
(all other later groups under 160000; no budget changed)
```

```
$ cargo test -p xtask
test result: ok. 54 passed; 0 failed; 0 ignored
$ cargo run --quiet -p xtask -- check
17 checks ok (desktop, boundaries, purity, routes, page links, web, web words, web keys, web hands, packages, scenarios, notes, evidence, links, index, constitution, private)
$ cargo fmt --all --check
(exit 0)
$ cargo clippy --quiet --workspace --all-targets --locked -- -D warnings
(exit 0)
$ ./node_modules/.bin/openspec validate add-canvas --strict
Change 'add-canvas' is valid
```

The guards are unchanged in substance: CSP and Trusted Types are the existing ones, no package was added to `web/packages.json`, the canvas has no stored or plugin code, and the first-load and later budgets are the existing 200,000 and 160,000. `xtask/src/web.rs` gained entries for the present-mode keys and the card double-click, a test-only allowance for `node:fs` in `access.test.tsx`, and a fix for a false import made from the class name `canvas-from`; `xtask/src/scenarios.rs` gained the `xtask/src` scan.

### `cargo xtask verify` (1 January 2027, evening)

The command was run twice more after the first lint-only failure was fixed. The last run passed `format`, `lint`, all 17 `check`s and the app comparison (the same 199,956 bytes), then stopped in `cargo test --quiet --workspace --locked`. It did not reach the desktop check or the archive step.

The three failures are in the runner's wall tests, which need `sandbox-exec` and `ps` in this environment; none touches the canvas:

```
running 86 tests
runner::wall::tests::a_fault_in_the_proxy_gets_no_file_and_no_program ... FAILED
  its own folder must be open
runner::wall::tests::a_fault_in_the_proxy_gets_no_settings_of_other_programs ... FAILED
  sandbox-exec: sandbox_apply: Operation not permitted
runner::wall::tests::a_number_that_was_given_again_is_another_program ... FAILED
  `ps` failed: Operation not permitted (os error 1)
test result: FAILED. 83 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.51s
error: test failed, to rerun pass `-p factkeep --bin factkeep`
tests failed
```

Earlier verify attempts also hit the machine's disk limit during the all-workspace test build (the build cache was cleaned and the last run was made with incremental and debug info off). The two runner tests recorded in the earlier section (`agent_tools::an_agent_ends_at_its_time_limit` and `agent_tools::an_agent_ends_with_its_runner`) were not reached in the last run; they failed on this machine before. `cargo xtask check`, `cargo xtask app --check`, `cargo test -p xtask` and the canvas, server, documents and OpenAPI tests above all pass separately. The desktop walks and `cargo xtask archive add-canvas` were not run.

### Remote machine (1 January 2027, late evening)

The committed canvas work was moved to the remote machine in direct mode: local `add-canvas` at `77d36a83` was sent to the remote bare repository, and a task worktree on `rd/<id>/whiteboard` was created at that commit. The local build cache was cleaned afterwards (17.8 GiB freed). The local active state stayed clear; the task was selected explicitly because the sandbox did not allow writing the local active-state file.

On the remote worktree, after `pnpm install --frozen-lockfile`:

```
$ ./target/debug/xtask check
17 checks ok (desktop, boundaries, purity, routes, page links, web, web words, web keys, web hands, packages, scenarios, notes, evidence, links, index, constitution, private)
$ ./target/debug/xtask app --check
EXIT 0
the first load: 199956 bytes packed, of 200000
app/page/editor/index.tsx: 156248 bytes packed, of 160000
app/page/one.tsx: 114046 bytes packed, of 160000
app/today/index.tsx: 93350 bytes packed, of 160000
app/pdf/index.tsx: 515673 bytes packed, of 530000
$ ./target/debug/deps/canvas-86103dc46ce6559a   # contract
test result: ok. 10 passed; 0 failed
$ ./target/debug/deps/canvas-97de7b0fdd27a941   # app
test result: ok. 4 passed; 0 failed
$ ./target/debug/deps/canvas-c6446b7215b4f46b   # core
test result: ok. 10 passed; 0 failed
$ ./target/debug/deps/documents-77686a8966daca1c
test result: ok. 19 passed; 0 failed
```

A full `cargo xtask verify` was started on the remote too, but its all-workspace test build raised the shared machine's load above 20 on 6 CPUs. It was stopped at the owner's request before it finished; it did not produce a test result, and it was not resumed. The checks above ran from the already built `xtask`, not through a fresh full workspace build. The remote worktree is clean at the commit that carries this record.

## Merging onto release/0.5 (1 January 2027, night)

The owner asked to finish the feature and open a pull request into the appropriate release. The
release line `release/0.5` was at `a62712af` when the feature branch `add-canvas` (`f56b2c45`)
was merged into it on `canvas-0.5` at `a52c1099`; it is a descendant of `v0.4.0` and was not
yet on `origin`. It then moved one commit to `afe48338` (Set the release version to 0.5.0),
which was merged into `canvas-0.5` at `c5ec5683` with no conflict; the base was pushed to
`origin` for the pull request. Only generated files conflicted: `docs/openapi.json`,
`knowledge/00 Index.md` and `crates/review/built`; the first two were taken from release/0.5 and
regenerated on the merged tree, and the built app was regenerated by `cargo xtask app`.

The first merged build was 200,060 of 200,000 first-load bytes (60 over). The **New canvas**
entry was moved from the side list into the lazy **New page** window, so the first load no longer
carries the canvas loader; `web/app/new-page-window.tsx` uses the canvas front file
`./canvas/index.ts`, as the web guard requires. Final merged numbers:

```
the first load: 199563 bytes packed, of 200000
app/page/editor/index.tsx: 156501 bytes packed, of 160000
app/page/one.tsx: 114218 bytes packed, of 160000
app/today/index.tsx: 93576 bytes packed, of 160000
app/pdf/index.tsx: 515673 bytes packed, of 530000
crates/review/built has 569 files
```

On the merged remote worktree, `cargo xtask app --check` and `cargo xtask check` (18 checks) both
pass, and `openspec validate add-canvas --strict` is valid. The full `cargo xtask verify` is run
by the pull request's CI (below). The entry in the New page window is documented in
`docs/pages.md` (`A blank canvas`). The open process records remain 0.1–0.3, 2.1–2.6 and 7.4.

The integration branch was pushed to `origin` as `canvas-0.5` and opened as pull request #4 into
`release/0.5` (the base commit was pushed too, since the release line was not yet on `origin`).
Its first CI run failed on `ubuntu-latest` in the lint step of `cargo xtask verify`, before any
test ran. Both errors are in `release/0.5` itself and not in the canvas: `KEYCHAIN_SERVICE` and
`Where::Keychain` in `crates/server/src/access/seal.rs` are used only on macOS, and the two fields
of `Seeded` in `crates/cli/tests/server/launch.rs` are read only by the macOS-only `set_up`
tests; clippy with `-D warnings` reports them as dead code on Linux. They were fixed on the
integration branch by gating the Keychain items with `#[cfg(target_os = "macos")]` and allowing
the two fields on other platforms with `cfg_attr` and a reason. On the Linux remote,
`cargo clippy --workspace --all-targets --locked -- -D warnings` now passes, as do
`cargo xtask check` (18 checks) and `cargo xtask app --check` (199,563 first-load bytes,
156,501 largest later chunk).

The next CI run passed format, lint, checks and app on `ubuntu-latest`, and the workspace tests
passed except one test of `factkeep-mcp`: `manual::tests::the_list_names_each_topic_with_one_line`
found the `canvas_propose` topic line at 129 characters, over the one-line limit of 90. The first
line of `docs/manual/canvas_propose.md` is now "Proposes typed changes to a canvas against the
version you saw." (63 characters), and "A proposal is not a canvas version, and it is not a chat
message." moved to the next paragraph. `cargo test -p factkeep-mcp --lib manual::tests` passes on
the Linux remote, and `cargo xtask check` still passes.

### Moving the pull request to release/0.6 (1 January 2027, later that night)

The owner then asked for the whiteboard in release 0.6. There was no `release/0.6` branch on
`origin`, locally, or on the remote machine. Following the release lines (`release/0.5` was cut
from `release/0.4.0`), `release/0.6` was created from `release/0.5` at `4167b1e3` (Film the 0.5
first-day and access stories for the README) and pushed to `origin`. That commit had moved
`release/0.5` past `afe48338`; it only adds README and changelog lines, the film sources and
pictures, with no Rust, web or generated app change. It was merged into `canvas-0.5` at
`e268cd88` with no conflict. Pull request #4 was changed to base `release/0.6`; its head branch
keeps the name `canvas-0.5`. `release/0.6` keeps the `0.5.0` version and the dated 0.5 changelog
until the 0.6 release step.

The next CI run on `ubuntu-latest` passed format, lint, checks, app and the workspace tests up to
one test of `factkeep-server`: `api::table::tests::each_action_that_needs_a_person_names_its_rule`
reported `canvas_page_approve` without a person rule. The route in
`crates/server/src/api/table.rs` now has `rule: Some(OnlyPeople::Decide)`, like `page_decide`, so
only a person who may approve can approve a page made from a canvas, as the canvas-handoff spec
requires. The omission was already on the `add-canvas` branch.

The run on commit `5c039479` then passed `verify` on `ubuntu-latest` (format, lint, checks, app,
all workspace tests and the strict spec check). Its macOS job was still queued when the pull
request base changed and was cancelled; a rerun of that job was queued. The Windows job failed
only in three tests of `launch::tests` in `crates/cli/src/launch.rs`, which assumed Unix names:
`child_env` looked up `NO_PROXY` and `no_proxy` separately (on Windows the two are one
case-insensitive name, so one value was lost twice), the test helper compared variable names with
case, and the whole-path test used `/opt/...`, which is not an absolute path on Windows. Now
`child_env` gathers the proxy names from the entries that are present and keeps one
case-insensitive entry on Windows, the test helper uses the same case rule as the program, and
the test's whole path is a Windows path on Windows. The next CI run tests this on every system.

The run on `923dd996` then passed all four jobs: dependencies, verify on `ubuntu-latest`, verify
on `macos-latest` and `windows`. The macOS job was cancelled by GitHub while queued and passed on
its rerun. The Windows job was retried: three attempts each failed a different load-sensitive
server test (`bytes_once::a_slow_sender_leaves_room_for_others`,
`team::a_thousand_programs_wait_with_one_key` and
`bytes_once::only_the_named_size_comes_in`; 917 of 918 passed each time), and the next attempt
passed all. No canvas test failed.

### Floating the canvas tools inside the board (2 January 2027)

The owner said the toolbar buttons did not match the design and that the toolbar should sit
inside the board. The design preview `docs/research/agent-planning-canvas/preview.html` has one
floating pill inside the board at the bottom centre (`.board-tools`, absolute, 30px icon buttons),
while the editor had a `.canvas-toolbar` row of text buttons above the board.

The editor now wraps `Surface` in `.canvas-board-wrap`, and `.canvas-board-tools` is inside that
wrapper at the bottom centre. The pill has icon buttons from `Sign`: Select (active when not
connecting), Add sticky, Add text, Add shape, Add frame, Connect two (active while connecting),
a separator, Group in frame, Delete, a separator, Present when there are frames, and Save canvas
as the primary button with its label. Each button takes its name as `aria-label` and `title`;
Select and Connect also carry `aria-pressed`. Zoom is a pill inside the board at the top right.
Read-only viewers see the read-only sentence above the board and only Present if there are
frames. Below 620px the buttons shrink and the Save label is hidden. The new signs (`select`,
`sticky`, `shape`, `frame`, `group`, `save`) are in `web/design/signs.tsx`. A new test in
`web/app/canvas/access.test.tsx` checks the pill is inside the board wrapper after `Surface` and
that every icon has a name.

Verified on the Linux remote: `web/node_modules/.bin/vitest run --root web canvas` passed 4
files and 35 tests; `cargo xtask app --check` passed all 226 web test files and 1,389 tests and
rebuilt the app; `cargo xtask check` passed its 18 checks; `openspec validate add-canvas
--strict` is valid. The rebuilt app has the first load at 199,647 bytes (353 spare), the largest
later chunk at 156,503 bytes and 569 built files. The code is commit `4c7b621b` and the refreshed
built app is `dc61f107`; the next CI run on the pull request tests this head.

### A canvas is a page variant (2 January 2027)

The owner said the Sketch page did not need a title, that the canvas should be designed more like a normal
page, that it can have views, and that prose, Accept, Pages, Tasks and Give work were not needed: “canvas là
1 phần của page hoặc 1 page variant là đc, design cho page không design cho mỗi canvas.” The canvas page had
a second Title field, a five-tab canvas app (Comments, Activity, Proposals, Pages, Give work), a bottom
approval with Yes and No, and a page made from a canvas carried a handoff panel with prose, approval and
Create tasks.

The app now treats a canvas as a page variant:

- **One title.** The page heading is the only title; the `.canvas-title` input is gone. The heading, version
  line, page tools (Star, Versions) and “How it is stored” stay from the page shell.
- **Comments on the page.** `ThreadsPanel` is the page’s comment section (`.canvas-comments`) below the
  board; the anchored thread, reply and resolve stay. The generic artifact comment list is hidden for a
  canvas so one comment is not shown twice.
- **No canvas app.** The `.canvas-tabs` bar and the Proposals (Accept/Reject), Pages, Give work and Activity
  panels are gone from the canvas page; `CanvasFromPanel` is no longer rendered on ordinary pages, so the
  plan prose, approval and Create tasks handoff no longer appear. A canvas gets no bottom Yes/No (`Decide`
  skips it for `kind === "canvas"`), and no Activity inspector. The board’s floating tool pill, zoom,
  selection and outline, Present and Save stay.
- **Versions and views.** Version 2 and the page’s Versions control are kept. A normal view, `Sketches`,
  reading the pages below `canvases` lists the canvas page as a row (captured).
- **Backend and guards.** The canvas proposal and handoff server actions, agent tools, specs and their tests
  stay in the tree; the app no longer exposes those panels on the canvas page. Whether the service features
  themselves are removed is an open owner scope decision, recorded under “Still open”.

Verified on the Linux remote at `fbf65594`:

- `web/node_modules/.bin/vitest run --root web canvas`: 4 files, 36 tests passed (one new guard in
  `web/app/canvas/access.test.tsx`: no title input, no tabs, no Proposals/Pages/GiveWork/Activity, comments on
  the page).
- `web/node_modules/.bin/tsc --noEmit --project web`: exit 0.
- `cargo xtask app --check`: 226 test files, 1,390 tests passed; first load 199,647 bytes (353 spare), the
  largest later chunk 156,502 bytes; `page/one` 114,219 bytes; `Today` 90,432 bytes; 569 built files.
- `cargo xtask check`: exit 0. `openspec validate add-canvas --strict`: valid.
- Real-app DOM test (`/tmp/canvas-page-dom-test.mjs` on the rebuilt binary): 10 checks passed — the heading
  is the page title, no title field, no tab bar, no proposal/pages/give-work/activity panel, no
  accept/reject/yes, comments on the page, the Versions control, tools inside the board, and a view lists
  the canvas page as a row; no page errors.
- Real screenshots and demo rebuilt: 6 captures (New page, canvas page, comments, Version 2, Versions,
  view); 5-step `docs/demo/canvas-flow-real.html` (339 KB, self-contained) and 6-frame
  `docs/demo/canvas-flow-real.webp` (202 KB, about 20 s). The HTML passed its interaction test (5 steps,
  images loaded, lightbox, Next, Play/Pause). `docs/demo` stays untracked.
- The user documents were updated to the page variant: `docs/pages.md`, `docs/comments.md`, `docs/views.md`,
  `docs/tasks.md`, `docs/limits.md`, `docs/for-agents.md`.

The code changes are `4817b390` (title, comments, no panels), `d553311c` (last tab style), `515352c1` (no
Yes/No, no handoff panel) and `fbf65594` (no Activity inspector). The refreshed built app and the documents
follow them. CI on the new head had not finished when this was written.

### Page properties on a canvas page (2 January 2027)

The owner asked “how about page properties”. The canvas page already had the page title, versions, comments and
views, but it was still a `Body::Canvas` artifact and had no page properties. Real properties now work:

- **Contract.** `Canvas` has an optional `properties` string: the front matter of its page, empty when there
  are none. Existing canvases serialize as before; the JSON schema follows.
- **Server.** `editor::field_text` reads a page’s own text or a canvas’s property front matter. `shown`
  computes the ordinary property list; an ordinary `page.set` writes the canvas front matter and keeps the
  body a canvas. A canvas page read has `doc: null` (it is no page of text), skips holds, and `/api/page/save`
  still refuses it. A board save carries the same front matter back. `KnownPage::read`, the core kind
  definitions and `app::kinds::words_of` read canvas properties, so kinds, collections and views see them.
- **App.** `CanvasProperties` renders `WithProperties` under the canvas title. `WithProperties` gained
  `showEmpty`, so a canvas with no property yet still offers **Add a property**. The editor draft keeps
  `properties` across board saves. The demo seeds Status, Owner and Target; the `Sketches` view shows
  Status = Pilot.
- **Field words.** A property named Status is stored under the built-in word `page_status`, as on any page;
  a view that asks for Status needs that property in the collection or kind. The capture adds Status to the
  `canvases` collection through `collection.change`.
- **Tests.** `cargo test -p factkeep --test server canvas::a_canvas_page_holds_page_properties`: pass (page
  read, `page.set`, reader refusal, board push keeps the property, remove). Real-app DOM tests: properties
  (9 checks: Add a property, Text, name Status, value Pilot, reload, board save keeps it, Version 2) and
  board save (5 checks: seeded property, board save keeps it, element added, Version 3) pass; the earlier
  page-variant DOM test (10 checks) still passes. `cargo test -p factkeep-core --lib`: 602 pass;
  `cargo test -p factkeep-app --lib`: 12 pass; web canvas: 36 pass; `tsc --noEmit`: exit 0.
- **App check.** `cargo xtask app --check`: 226 test files, 1,390 tests passed; first load 199,746/200,000
  (254 spare); largest later chunk 156,521 (`page/editor/index`); `page/one` 115,915; `Today` 90,478;
  `page/canvas-properties` 43,100; `new-page-window` 21,845; 577 built files. `cargo xtask check`: exit 0;
  `openspec validate add-canvas --strict`: valid; `cargo test -p factkeep --test documents`: 15 pass after
  the guides changed. The first attempt imported the page property component statically through the page
  front and put the first load at 235,944 bytes, 35,944 over budget. The page front now exposes it as a
  `coming` part, loaded only on a canvas page; `cargo xtask check` also required this boundary and caught the
  first direct import into `app/page/doing.ts`, `with-properties.tsx` and `page.css`. The oversized state was
  not committed to the built app.
- **Commits.** `6928a06a4` (contract, server, app properties), `8e15787d1` (borrow fix), `4271b1eef`
  (server test and draft preservation), `dd8696340` (first property on an empty page), `d2df19d21` (views
  and kinds read canvas properties), `001311441` (OpenAPI schema and the page-front boundary), `5a45c1e1d`
  (lazy canvas-properties part), then the refreshed built app and these documents. CI on the new head had
  not finished when this was written.
- **Demo.** 6 real captures and the 5-step HTML + 6-frame WebP were rebuilt with the property rows and the
  Status column: `docs/demo/canvas-flow-real.html` (330 KB) and `docs/demo/canvas-flow-real.webp` (191 KB).

### Still open, and not run

- **0.1–0.3 stay open.** The owner decisions, date, Vision/Foundation amendment and decision note D-a-canvas-over-the-ledger exist, and `openspec validate add-canvas --strict` is valid; the pilot outcome, the production engine/licence choice and the owner's signed screen and budget record are not in them. The base check `git merge-base --is-ancestor v0.4.0 HEAD` is 0 and `v0.4.0` is an ancestor; the prerequisite changes named in design.md are not archived or synced, so the canvas deltas stay as new capabilities rather than folding into page-threads, page-parts, page-kinds or Views.
- **2.1–2.6 stay open.** The red runs that were kept are the ones recorded above (contract validation, proposal shape, manual pages, handoff linked facts); there is no recorded red run for every scenario of each capability, and this round did not invent them.
- **The scope of the canvas-only services is open.** The owner’s design direction removed the proposal decision, plan handoff, task creation, Give work and Activity panels from the canvas page. Their server actions, agent tools, specs and tests still pass and remain in the tree; removing them from the service, the specs and the agent documents is a larger scope decision for the owner.
- **7.4 stays open.** `cargo xtask verify` has not passed in a run recorded here: the last local run stopped in the workspace tests on the three runner wall tests that need `sandbox-exec` and `ps` (above); earlier runs stopped at lint and at the disk limit; the remote run was stopped before it finished because it raised the shared machine's load. The desktop walks did not run. No archive was made. The work is committed on `canvas-0.5` in pull request #4, now into `release/0.6`; its CI runs the full `cargo xtask verify` on the merged tree. The first ubuntu runs stopped at the two base lint errors, the manual topic line and the missing person rule for `canvas_page_approve`; on commit `5c039479` the ubuntu `verify` passed. On `923dd996` all four CI jobs passed (the macOS job after a queue cancellation and rerun; the Windows job after retries for three different load-sensitive server tests), as recorded above. The toolbar change (`4c7b621b`, built `dc61f107`) was checked with the app and canvas tests and had not yet run in CI when this was written. The page-variant changes (`4817b390` through `fbf65594`, then the built app and these documents) passed the canvas tests, the app check, the real-app DOM test, the document tests and the repository checks; their CI run had not finished when this was written.
- The built app files (`crates/review/built`, 569 files) are part of the commit; `web/node_modules` remains a local ignored symlink for `app --check`.
- The workspace test step of `cargo xtask verify` stopped at the runner wall failures and did not complete; the canvas, server, documents and OpenAPI tests that this change owns passed separately.
