# Tasks

Filled in as the work lands; see verification.md for red/green evidence and what did not run.

## 1. Change and contract

- [x] 1.1 Change artifacts and the contract between server, desktop and web (this design).

## 2. Server and prompt (WS-A)

- [x] 2.1 A read says which agents will run built-in before their yes (admin included), and whether a desktop is there to start one; start/prompt actions queue fixed requests; the prompt builder names space, agent, join and waiting work with no secret; desktop next/done.

## 3. Runner, CLI and desktop (WS-B)

- [x] 3.1 Non-interactive runner setup for the click (no TTY, key from Vault/model, default 5M limit, privacy/download are the click, walls, LaunchAgent); the advanced command keeps its questions.
- [x] 3.2 Desktop watcher: carries out runner-start and open requests with the bundled CLI and fixed programs; no page can call a shell command.

## 4. Web (WS-C)

- [x] 4.1 One agent page for every agent, admin included: With, Model, one primary action, handbook and click-yes on the page, same tabs.
- [x] 4.2 One-click states: key dialog when needed, Starting…, Works by itself, Needs a DeepSeek key, cannot run here offers Claude; Claude prompt dialog with Copy prompt.
- [x] 4.3 Small add-agent form (Name, what it takes care of, With; presets one-click; admin not added again); first-steps points at admin’s page; the three-step setup page leaves the normal flow.

## 5. Specs, walks, docs and gate (WS-D / lead)

- [x] 5.1 Update in place the owning open changes: built-in-agents, agents-as-pages, agent-page, marketplace, agent-onboarding, web-pages, agent-sessions, agent-wall, desktop-app; retire only with Reason and Migration where a promise is removed.
- [x] 5.2 Walks, docs and the gate: the ignored browser walks and sample were updated (not run except the C3 and tour walks), README/CHANGELOG/docs and the decisions were updated by the lead, `cargo xtask app`, `cargo xtask check` and the full `cargo xtask verify` passed (`verify passed`; server 1019 passed, web 1390 passed, desktop 35 passed, openspec 98 passed).
- [x] 5.3 Stage-2 ignored browser walks and sample updated for the one agent page and one-click setup (WS-D): `walk/{frame,agents,harness,market,news}.rs`, `walk/walk.js` (`agent`, `faces`, the agent row and new-space steps of `spaces` after c3-create-space landed `/home?create-space`), `web/sample/main.tsx`. Walk tests compile; browser runs and the journey walk are not done here (see below).

## Walk verification (WS-D, c4c6-walks)

**Changed.**

- `crates/cli/tests/server/walk/frame.rs`: `admin_starts_where_the_steps_are` now follows the first step to `/agents/admin`, with the handbook on the page and `Start admin — you agree to this handbook` when a desktop app is present (the presence is set with `GET /v1/desktop/next`), and keeps the computer-join code walk on `/start`; no `Set up admin`, three-step page or `factkeep runner setup` on the page. `each_word_can_be_read` uses the new agent page (and `?setup=window` still lands there; `?setup=read` on the handbook). First-steps rows expect `Start it` for a new agent; a window agent's list row says `Another` beside its state; `pictures_of_the_frame` shoots the admin page and `/start` instead of the old setup page. Added the `web-pages: The first steps point at admin's page` marker. `a_key_is_shown_until_someone_has_it` became `a_new_space_is_made_in_one_form_and_no_key_is_shown` for C3/C7: New space opens the `Create a space` dialog over `/home?create-space`, the name field has the keyboard, `Create space` makes a plain space, `data-create-done` + `Open The garden` leads to `/s/<new>/home`, no `fk_`/key appears, and the side links name the new address.
- `crates/cli/tests/server/walk/agents.rs`: the front page test now expects the handbook on the page with the one yes button above it, the same six tabs, the prompt dialog with `Copy prompt` for a window agent, and a menu with `Put it on trial` instead of `Start one more`; the quiet/readers test reads "Last heard" on Members (where it now stands) and asserts no reader button; `someone_new_comes_in` uses the small add-agent form (Name, What should it take care of?, default With Built-in, `Add agent`) and lands on `/agents/shop-keeper` with `Start shop-keeper — you agree to this handbook` and `runs = "plugins/dsh"`; `a_handbook_is_the_text_of_its_page` reads the approved handbook with a yes, then checks that a newer waiting one stands on the page with "Until then the old one counts."; the pictures walk shoots the small form and the invite dialog and opens the prompt dialog for `agent-start`. Added `agents-as-pages: The handbook is on the page before the yes`, `Open with the yes first` and `The prompt is copied in a browser` markers.
- `crates/cli/tests/server/walk/harness.rs`: a built-in agent with no computer says "Cannot run here", names the Factkeep app and offers `Open Claude Code`; the press makes it a Claude Code window agent and shows the prompt with no key (no `Set up its Mac` / runner command). Added the `agents-as-pages: A built-in agent that cannot run here` marker.
- `crates/cli/tests/server/walk/market.rs`: `Add researcher` lands on `/agents/researcher` with its handbook, With Built-in, `Start researcher — you agree to this handbook` (desktop present) and `Needs a DeepSeek key`; the folder upload still lands on reader/stock-helper. Added the `marketplace: A preset comes built-in` marker.
- `crates/cli/tests/server/walk/news.rs`: typing survives news, a cut line and a server restart in the code box on `/start` (the old setup page has no code box).
- `crates/cli/tests/server/walk/walk.js`: `agent` reads the handbook on the agent page and clicks its one button as the yes, checks the prompt holds no key, checks the trial panel on Settings, reads "On trial, 0 of 5 good" on Members after an undo, checks a newer handbook's words and `Open its program — you agree to this handbook` on the agent page before the `/w` diff, and a reader has no button; `faces` expects `Open its program` / `Ready` then `Here` after the work; the `spaces` agent row expects `Another` and `Ready to start`; the `spaces` New space step now uses the `Create a space` dialog over Home (`input[aria-label="Name of the new space"]`, `Create space`, `data-create-done`, `Open The garden`) with no key shown, opens `/s/<new>/home`, and switches back to acme through the spaces menu (2 members in the new space, none of acme's pages there).
- `web/sample/main.tsx`: the done admin step says "admin works by itself on your Mac."

**Compiled / checked.**

- `node --check crates/cli/tests/server/walk/walk.js`: "walk.js syntax OK".
- `rustfmt --edition 2024 --check` on the five changed walk `.rs` files: clean.
- `cargo test -p factkeep --test server --no-run`: exit 0, `Finished test profile ... Executable tests/server/main.rs` (only the existing linker `__eh_frame` warning; no warning from the walk files).
- `cargo clippy -p factkeep --test server -- -D warnings`: clean (after removing one useless `format!` in `frame.rs`). `cargo fmt --all --check` lists no walk or sample file; `rustfmt --edition 2024 --check` on the five walk files is clean.
- Every `/// Scenario:` marker in `walk/{frame,agents,harness,market,news,parts}.rs` was checked against the scenario headings in the current spec deltas and main specs: none missing.

**Did not run.**

- No browser walk was run. They are `#[ignore = "it needs a browser"]`; Chrome is present, but the app bundle in `crates/review/built` is still the pre-stage-2 build (Jan 1 23:39, before the `web/app/agents` changes on Jan 2 03:32), and rebuilding it is the lead's `cargo xtask app`, not WS-D's. Running them against the old bundle would only test the old page. `pictures_of_*` (need `FACTKEEP_PICTURES`) also did not run.

**Unverified / risky.**

- The exact new-page strings and selectors in the walks come from reading `web/app/agents/*`, `web/app/space/first-steps.tsx` and `/tmp/fk-stage2-contract.md`; no browser run has confirmed them. In particular the `READ` contrast/overflow checks now stand on the new `/agents/admin` page (and still in `each_word_can_be_read`, the harness test and `each_word_about_an_agent_can_be_read`), and the Start labels that need a desktop app rely on `GET /v1/desktop/next` presence lasting the page load (10s TTL).
- `walk/parts.rs` needed no change (only the sample's admin sentence changed).
- The two C3 New-space walks were updated from c3-create-space's final words/selectors (they had been left for C3 until it landed); they are unrun like the rest, and assume the new space lists 2 members (Ana + admin) and that `Open The garden` uses the server's new-space session cookie. The journey walk (`walk.js` `journey`) was not rewritten here (lead/c3 own it), so its admin setup lines (e.g. `Let it work in a window of my own`) are still pre-stage-2.
- [ ] 5.3 Refresh the films (`docs/film/story.mjs`, `guide.mjs`) and the review screenshots (`docs/plans/onboarding-ux*`) after the final screens; the tour pictures were captured with the new `docs/film/tour.mjs`.
