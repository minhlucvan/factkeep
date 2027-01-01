# Verification

On 1 January 2027, on the Apple silicon Mac of this session, with Node 24, pnpm 12, a built `factkeep` carrying the embedded app and the trial desktop bundle at `/tmp/Factkeep-0.5-trial.app` with data in `/tmp/fk-05-create`. No model or agent runner was connected to the trial; see **Not run**.

## Red

These are real failing runs met while building the change. The new tests were written just after the first code, so this is not a clean red-first run; the failures below were fixed and rerun.

**The first run of the pure rules failed in five places.** Plans were checked against the scan of different files, file keys kept their ending (`photo-png`), and the scan order check was wrong:

```text
FAIL  app/create-space/space.test.ts > a readable plan is read into pages, new text, and left-out files, and its words for people stay apart
AssertionError: expected 'The plan cannot be used: the page `suppliers/suppliers` brings `Suppliers/Suppliers.md`, which is not one of the input files. …' to be undefined
FAIL  app/create-space/space.test.ts > a plain space gets Markdown pages and file pages, with folders kept and loose files at the top
AssertionError: expected [ 'tea-notes/shop/evening', … ] to deeply equal [ 'tea-notes/shop/evening', 'tea-notes/photo', 'pricing' ]
Test Files  1 failed (1)
     Tests  5 failed | 8 passed (13)
```

**The first run of the page tests failed on an apostrophe escaped by React** (`The assistant's plan…` became `The assistant&#x27;s plan…`), and the copy was changed to a typographic apostrophe:

```text
FAIL  app/create-space/create-space.test.tsx > a plan shows its pages, their sources, a new page and what stays out, with the two answers
AssertionError: expected '<div id="bar">…' to contain 'The assistant's plan in its own words'
Test Files  1 failed | 1 passed (2)
     Tests  1 failed | 21 passed (22)
```

**OpenSpec refused a requirement over 500 characters** after the cleanup wording was made longer; the wording was shortened to 455 characters:

```text
Change 'create-a-space-with-an-assistant' has issues
⚠ [WARNING] create-a-space/spec.md: ADDED "The approved plan becomes the new space": Requirement text is very long (>500 characters). …
exit:1
```

**The first full gate runs failed in existing server tests that only sign in**, at `crates/cli/tests/server/people.rs:10`:

```text
thread 'people_first::a_person_does_not_wait_for_their_own_agents' panicked at crates/cli/tests/server/people.rs:10:5:
assertion `left == right` failed
  left: Some("/today")
 right: Some("/home")
test result: FAILED. 887 passed; 54 failed; 221 ignored; … finished in 241.98s
```

The cause was not this change: the tests spawn `env!("CARGO_BIN_EXE_factkeep")`, which had been compiled as the binary in the shared `target` of the older checkout. That shared target was rebuilt by another session from another checkout whose `/sign-in` lands on `/today`, and a cloned test binary had baked that path in even after `CARGO_TARGET_DIR` was pointed at a private copy. The same server tests passed alone with this checkout's binary (`941 passed; 0 failed; 221 ignored`). After `cargo clean -p factkeep` inside `/tmp/fk-05-target` and rebuilding the package tests there, the gate passed.

**Found in the real app walk, before the fix:** the form showed the two native `Choose Files` controls, because the new page loaded without `bring-in.css`; and the first AI-made space showed **“1 thing waits for you — What this space is for. You wrote this for all agents. Is it right?”**, because the purpose page was written under `handbook/`, which waits for a yes. The shared `bring` styles were copied into `create-space.css`, and the purpose page became an ordinary `about` page; a second build (**Tea counter**) then opened with nothing waiting.

## Green

The final `cargo xtask verify` ran as a managed background job with `CARGO_TARGET_DIR=/tmp/fk-05-target`, `CARGO_INCREMENTAL=0`, `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_PROFILE_TEST_DEBUG=0` and exited 0:

```text
== format
== lint
== checks
== app types
== app types of the views
== app tests
     Test Files  212 passed (212)
          Tests  1310 passed (1310)
== app
the first load: 199290 bytes packed, of 200000
app/create-space/index.tsx: 11977 bytes packed, of 160000
== tests
test result: ok. 941 passed; 0 failed; 221 ignored; 0 measured; 0 filtered out; finished in 237.37s
== desktop format
== desktop lint
== desktop tests
== specs
Totals: 87 passed, 0 failed (87 items)
not run: the walks of the packed desktop app, see desktop/tests/packed.rs
verify passed
```

Other runs behind it:

- `pnpm --dir web run types` — clean.
- `pnpm --dir web exec vitest run app/create-space app/welcome/index.test.tsx` — 3 files, **35 passed** (the pure rules 13, the page 11, Home 11).
- `cargo test -p factkeep --test server app::the_app_has_every_address_and_its_files_are_kept` — passed; the meta lists `/create-space` and not `/clean-space`.
- `cargo test -p factkeep-server listing::tests` — 2 passed, including `a_build_page_is_hidden_but_can_be_saved`.
- `cargo xtask check` — all checks ok; `pnpm exec openspec validate create-a-space-with-an-assistant --strict --no-interactive` — valid.

## Walkthrough

The built trial app was driven through CUA. Source folders were read-only copies in `/tmp/fk-05-create-src` and `/tmp/fk-05-create-loose`; their SHA-256 list (10 files) was identical before, after the plain space and after both AI spaces.

**Plain path.** Home showed **Get started** with Take the 3-minute tour, Bring in notes and **Create a space**. `/create-space` was empty of key, account and assistant setup; Start with AI was off. Adding the folder **Tea notes** (Tea.md, Customers.md, Shop/Evening.md, photo.png; `.hidden.md` and `node_modules` skipped) and loose `Pricing.md` and `data.csv` showed **6 files in 3 sources. 1 hidden name stays out.** Naming it **Tea shop** and pressing **Create space** gave **Made “Tea shop” with 6 pages**, no key. The new space held `data.csv` (file page), Pricing, and **Tea notes** with Customers, `photo.png` (file page), Shop/Evening and Tea. Sources unchanged.

**With AI, Supplier desk.** From My space, **Create a space**: folder **Suppliers** (Suppliers.md, Invoices.md) and loose `Pricing.md` — **3 files in 2 sources**. Start with AI on; the chooser offered **admin** (chosen) and the instruction field. Instruction: “Keep the prices at the top. Put the suppliers and their invoices in one folder called Suppliers. Leave out nothing.” **Start with AI** opened `?build=u2a01t4y` and showed **“admin is planning ‘Supplier desk’…”**. The log showed `POST /v1/do/task.assign 200` from `people/mac` and **no** `POST /v1/spaces`; there was still only one space (Tea shop).

No model was connected, so the assistant's side was played by a temporary `agents/admin` work key on this trial and the real CLI task flow: `factkeep pull` claimed `sys/tasks/2027-01-01-a369ba61ca69/space-u2a01t4y`, the task folder contained the folder artifact at `inputs/space-builds/u2a01t4y/sources.folder` with all three files, the plan was written as `outputs/space-builds/u2a01t4y/plan.md`, and `factkeep push --done` sent **`space-builds/u2a01t4y/plan` version 1** from `agents/admin`. The build page then showed **Plan for “Supplier desk”** with Pricing, Suppliers and Invoices under Suppliers, “3 files to bring in”, the assistant's own words, **Create the space** and **Ask for changes**.

**Ask for changes.** Pressing it, typing “Put the invoices in a folder called Billing instead of Suppliers, and add a short overview page for the shop.” and **Send to the assistant** made a second task (`POST /v1/do/task.assign 200`, count 2) and the page said **“The assistant is revising the plan…”**. Pulling the follow-up task (`space-u2a01t4y-wfrl`) and pushing **version 2** from `agents/admin` brought the revised plan: Overview as a new page, Invoices under **Billing**, Suppliers unchanged. No new space existed yet.

**Approval.** **Create the space** made **“Supplier desk” with 6 pages**, no key, at `/s/0b3ccc549da1f55c/home`. The space held Billing/Invoices, Suppliers/Suppliers, Pricing, Overview, the home page **Supplier desk** and an ordinary **What this space is for** page — with the instruction and purpose in it. Sources were unchanged; two spaces existed after (Tea shop, Supplier desk). The plan page (v3) and brief (v2) were in the trash; the hidden folder of files stayed hidden, and the My space list showed no `space-builds` entry.

**Second AI build, Tea counter.** After moving the purpose from `handbook/purpose` to `about`, a short build was walked: loose `Pricing.md`, instruction “Keep the price page at the top of the space.”, build `p5opbhl9`, task pulled and plan version 1 pushed by `agents/admin`, approved → **Made “Tea counter” with 3 pages**. Home showed only **What this space is for**, **Tea counter** and **Pricing**; no “waits for you”, no Team/Company frame. Its plan (v2) and brief (v2) were trashed and the folder artifact stayed hidden.

**Space menu.** With the new build, the space menu's **New space** opened `/s/d9872b476364e7fc/create-space` with no “Your key” dialog; the file inputs were hidden.

Screenshots were saved beside the other walkthrough shots, as `01-first-open-home.webp`, `15-create-space-files.webp`, `16-create-space-ai.webp`, `17-create-space-waiting.webp`, `18-create-space-plan.webp`, `19-create-space-done.webp`, `20-create-space-home.webp` and `21-create-space-plain.webp`.

## Not run

- **No real model wrote the plan.** No model, key or runner was connected to the trial. The task, its inputs, the plan page, the follow-up task, the approval and the creation were real, with `agents/admin` doing the assistant's part through `factkeep pull`/`push`. Running the built-in admin or DeepAgent with a model, and making sure its prompt follows this plan format, is still to do.
- The setup of DeepAgent or a window agent (Claude Code, Codex) and a real `Let it work in a window` connection were not exercised; only the existing task/agent stack was used.
- Read-only and writing members' refusal screens are covered by static tests, not walked with real people of those roles.
- Only Markdown, `.png` and `.csv` were walked. PDF, Office and larger files go through the same file-page path but were not sent.
- Large numbers of files, over the server's file-size limit, and a build where several pages fail were not walked end to end.
- The packed desktop walks were not run: `verify` prints “not run: the walks of the packed desktop app, see desktop/tests/packed.rs”.
- Nothing was pushed, tagged or released; the trial app and its data were temporary.