# Verification

On 1 January 2027, on the Apple silicon Mac of this session, with Node 24, pnpm 12 and the trial desktop bundle at `/tmp/Factkeep-0.5-trial.app` with data in `/tmp/fk-05-create`. No model or runner was connected to the trial; see **Not run**.

## Red

**The guard for the one thing the walk found failed without its line.** The first real plan did not say where its step writes, so the normal plan parser scoped the step under the task page; the walk below shows the plan-change round that fixed it. The onboarding text now tells the assistant to name every place from the top. Taking that sentence out made the guard fail:

```text
FAIL  app/create-space/space.test.ts > the onboarding task page asks for a plan first and says what to build after the yes
AssertionError: expected '# Set up this space\n\nThis is the on…' to contain 'Name where each step writes, includin…'
Test Files  1 failed (1)
     Tests  1 failed | 7 passed (8)
```

Restored, the same file and its neighbours pass: `Test Files  3 passed (3)`, `Tests  15 passed (15)`.

**In the real app, before that line existed,** plan version 1 was given and the plan page showed: “I found nothing that says when the job is done. There is a note at step 1.”, and under the step “It does not say where it writes, so it may write below the page of this job.” Approving it would have limited admin to pages under `set-up-this-space`. The person used the plan page's own “What should be different?” box, which sent `POST /v1/do/plan.change` (200); admin pulled the job again and gave version 2 with `Writes: Pricing, Suppliers, Invoices, Home, About`. After the walk, the sentence was added to the onboarding page and the guard test above was written and seen red and green as printed.

The custom build page and its tests from the earlier commit were removed by this change; their old runs are in that commit's record. The file-panel focus errors during the walk were the shared desktop, not the app; the app was brought forward and the pick continued.

## Green

**The full gate passed on the tree of this change.** On 1 January 2027, from 12:09 to 12:21, this ran as a managed background job and exited 0:

```text
CARGO_TARGET_DIR=/tmp/fk-05-target CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 cargo xtask verify
```

It used a build folder of its own, built from this worktree, because other sessions were rebuilding the shared `target` with another branch's `factkeep`. The output, shortened to the step lines and counts (the full log has 1,041 lines):

```text
== format
== lint
== checks
ok    desktop      does not prove: what the shell does by itself. The walks of the packed app try a call from a page
ok    boundaries   does not prove: that code sits in the right crate
...
ok    private      does not prove: that no private name or number is mentioned: a person must read for that
== app types
== app types of the views
== app tests
 Test Files  213 passed (213)
      Tests  1301 passed (1301)
== app
the first load: 199297 bytes packed, of 200000
app/create-space/index.tsx: 6828 bytes packed, of 160000
== tests
test result: ok. 86 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.57s
test result: ok. 46 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.26s
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 38.12s
test result: ok. 52 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.42s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.70s
test result: ok. 941 passed; 0 failed; 221 ignored; 0 measured; 0 filtered out; finished in 204.15s
...
== desktop format
== desktop lint
== desktop tests
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
== specs
Totals: 87 passed, 0 failed (87 items)
not run: the walks of the packed desktop app, see desktop/tests/packed.rs
verify passed
```

The boxed agent tests, including `boxed::an_agent_that_uses_too_much_is_stopped` and the 5,120 MB free-disk checks, passed in that run. Earlier in the day an attempt of the same gate failed only that test, after 900 s (the agent was ended by its time limit, not its memory wall), while other sessions were building and the shared disk fell between 0.5 and 3 GB free. The test passed alone in 8.05 s once the disk had room, and passed in this full run. `cargo xtask check`, `pnpm exec openspec validate create-a-space-with-an-assistant --strict --no-interactive` and `git diff --check` were also run green on the tree after the docs were filled in.


## Walkthrough

**Plain path (the form was rewritten, so it was walked again).** From Tea room's space menu, **New space** opened `/create-space`; adding loose `Pricing.md` and `data.csv` showed **2 files in 2 sources.** Naming it **Tea corner** and pressing **Create space** gave **Made “Tea corner” with 2 pages**, no key, with `/s/a9b6770cd7ba216c/home`. The copy code is the same as before; Markdown pages, file pages, folders and collisions are also covered by the unit tests.

**With AI: the space is created first and opens on its onboarding task.** The form got name **Tea room**, folder **Suppliers** (`Invoices.md`, `Suppliers.md`) and loose `Pricing.md` — **3 files in 2 sources.** Start with AI on showed **Assistant: admin — the built-in assistant of the new space.**, the question “What should the space be for?” and the button **Create space and task**; the main button was not “Create space”. The log then showed, in order: `POST /v1/spaces 200` from My space, then in the new space (`73a2954737a4b0c0`) `POST /v1/team/push`, `POST /v1/do/job.begin`, `POST /v1/do/task.change`, all before any hand-over.

The new space opened at `/s/73a2954737a4b0c0/pages/set-up-this-space` — the ordinary task page. It showed **Who: admin**, **State: Not handed over**, the **Hand over** button, and the page: “Set up this space — This is the onboarding task for the new space ‘Tea room’”, **What I want** (the instruction), **Files I brought** (the three files, “They are the inputs of this task”), and **How to do it, for the assistant** (plan first, then build). The hidden `space-builds/ohw6wffg` folder was not listed.

**Hand over.** Pressing **Hand over** showed the toast “Handed over”, State **To do**, Who admin; the log shows `POST /v1/do/task.give 200` from `people/mac`. No plan was approved by the app and no build page existed.

**The plan in the normal flow.** No model was connected, so the assistant was played by a temporary `agents/admin` work key in Tea room and the real CLI task flow: `factkeep pull` claimed `sys/tasks/2027-01-01-80510a5cb91f/job`, whose TASK.md had the normal plan instructions (“Write no page yet, and only the plan… `factkeep plan give scratch/plan.md`”) and the files under `inputs/space-builds/ohw6wffg/sources.folder/`. Version 1 was given with one step, **Build the Tea room space**. The task page showed **Its plan** linking to `/pages/set-up-this-space/plan`; the plan page was the ordinary one: **Version 1**, the note about writing places, **Approve and start / Later**, **What happens with your yes — One task begins**, and the **What should be different?** comment.

The comment “Please name where the step writes, including every page and folder from the top (pricing, suppliers, home, about), so the task may write them.” was sent in that box; the log shows `POST /v1/do/plan.change 200` from `people/mac`. Admin pulled again, read the comment under “What was said beside the plan”, and gave **version 2** with `Writes: Pricing, Suppliers, Invoices, Home, About` (`plan.give 200`). The plan page refreshed to **Version 2** with the standard “Someone else changed this plan… **I read it**” line; **I read it** was pressed, then **Approve and start** (`plan.start 200`). The toast said **“You said yes. The work begins.”**; the task page said **“The work goes on, 0 of 1 done”**, the plan was shown as **Approved**, and **Tasks from the plan** listed **Build the Tea room space** (`sys/tasks/2027-01-01-39b1160db670/build-the-tea-room-space`).

**Admin builds the space.** Admin pulled that ordinary step task (its inputs included the hidden folder of files and the task page), wrote `outputs/pricing.md`, `outputs/suppliers/suppliers.md`, `outputs/suppliers/invoices.md` (byte-for-byte copies of the inputs), `outputs/home.md` and `outputs/about.md`, and pushed with `--done`. The push produced **five drafts** waiting for a yes, as any agent result does. Today said **5 things wait for you** — What this space is for → About, Tea room → Home, Pricing, Invoices → Suppliers / Invoices, Suppliers → Suppliers / Suppliers. **Go through them** showed each with **Yes / No, and say why**; five **Yes** in turn ended at **“That is all — 5 yes”**.

The space then had **What this space is for** (`about`), **Tea room** (`home`), **Pricing**, and **Suppliers** with **Invoices** and **Suppliers**. The Pricing page read “Spring tea is 2.10. Evening tea is 2.25. Mint is 1.90.”, approved by Mac. The onboarding task and its plan remained as pages under Tasks. The 10 source files were byte-identical before and after; the hidden `space-builds/ohw6wffg/sources` folder was not in the space's page list. No key was shown at any point.

Screenshots, beside the other walkthrough shots: `01-first-open-home.webp`, `15-create-space-ai.webp`, `16-onboarding-task.webp`, `17-task-handed-over.webp`, `18-plan-review.webp`, `19-plan-approved.webp`, `20-results-waiting.webp`, `21-tea-room-home.webp`, `22-tea-room-pricing.webp`, `23-plain-done.webp`.

## Not run

- **No real model wrote the plan or the pages.** No model, key or runner was connected to the trial. Admin was played by a temporary `agents/admin` key with `factkeep pull`, `factkeep plan give` and `factkeep push --done`; the task, hand-over, plan page, comment, approval, step task, drafts and approvals were real. Running the built-in admin or DeepAgent with a model against the onboarding page is still to do; the page now asks it to name every place it writes.
- Setting up DeepAgent or a window agent (Claude Code, Codex) was not exercised, and no other assistant was chosen: a brand-new space has only its built-in admin.
- The AI walk used Markdown attachments only (Suppliers and Pricing). Pictures, CSV and the rest are covered by the plain copy's tests and by the assistant's instructions; an assistant bringing a non-Markdown file in as a file page was not walked.
- Read-only and writing members' refusal screens are static tests, not walked with real people of those roles.
- Large numbers of files, over the server's file-size limit and partial failures were not walked.
- The hidden folder of files is never listed and was not removed after the work; it stays as an input of the task.
- The packed desktop walks were not run: `verify` prints “not run: the walks of the packed desktop app, see desktop/tests/packed.rs”.
- Nothing was pushed, tagged or released.
