# Tasks

The owner asked for these pages on 28 December 2026. After the drawing the owner said the same day: "In 0.1". That is all but part 4, scripts, which waits for the engine. If mandates are not green in time, the owner chooses, and part 1 can ship alone. Each part ends with something that works.

## 1. Policies and fixed rules

Waits only for the second join, with `find-and-explore`. It needs nothing of mandates and can ship alone.

- [x] 1.1 Contract of the answer: policies, fixed rules, and who may approve. A failing test for each scenario about policies and fixed rules, with the red run in `verification.md`. `cargo test -p factkeep --test server`
- [x] 1.2 Core: one list of the fixed rules, each beside the code that applies it, and a test that fails if one has no words. `cargo test -p factkeep-core`
- [x] 1.3 Team and server: the policies that the reader may read, and those that wait. `cargo test -p factkeep-team` and `cargo test -p factkeep --test server`
- [x] 1.4 The page in `web/app/trust` with "Waits for you", "Our policies" and "What always needs a person", and the entry below "Handbook", called "Policies". `pnpm test`
- [ ] 1.5 The wall for this part. This part may join before task 5.5 of the wall between spaces, but does not ship before both are green: two servers, one with a policy in a closed space, and the same answers for someone who is no member. `cargo test -p factkeep --test server`
- [ ] 1.6 The page of one policy, after the new page of a page has joined: points 1, 3, 4 and 5 in `design.md`. A walk goes from a policy back to "Policies". `pnpm test` and `cargo test -p factkeep --test server`

## 2. Mandates on the page

Waits for part 1, and for `accept-by-mandate`, parts 1 and 2, with green tests.

- [x] 2.1 Contract of the answer for one mandate, and the list of them. A failing test for each scenario of this part, with the red run in `verification.md`. `cargo test -p factkeep --test server`
- [x] 2.2 Core: a mandate in words, with a test for each kind of check. `cargo test -p factkeep-core`
- [x] 2.3 Team and server: a mandate is seen whole or not at all, and the map with at most three mandates and no limits. `cargo test -p factkeep-team` and `cargo test -p factkeep --test server`
- [x] 2.4 Two additions to the contract of `accept-by-mandate`, each with its failing test first: taking back names the commit that the person saw, and a read gives what one mandate left to a person, with the reasons. `cargo test -p factkeep-team` and `cargo test -p factkeep --test server`
- [x] 2.5 "What counts without asking", the page of one mandate, the way from Today, the page without a mandate, and the name "Policies and mandates". `pnpm test`
- [x] 2.6 Pause one or all, let one go on, and taking back in two steps. `cargo test -p factkeep --test server` and `pnpm test`
- [ ] 2.7 The wall for this part, under the same condition as 1.5: two servers, one with a mandate that covers a closed space, and the same answers for someone who is no member. `cargo test -p factkeep --test server`

## 3. A new one from a sentence

- [x] 3.1 The sentence becomes a task, and its mandate names the task that it came from. A test uses a stand-in for the agent. `cargo test -p factkeep-team -p factkeep`
- [x] 3.2 The page before the yes, with what it would have done. `pnpm test`
- [ ] 3.3 The trial: 10 invented sentences by an agent. Count the mandates that cover more than was said. The rules and a limit for the cost are written first, and the owner says yes to both before a paid run

## 4. Scripts

Waits for parts 2, 3 and 5 of `run-scripts-in-a-box`. Its scenarios are written then, from `upkeep.md` there.

- [ ] 4.1 The list of scripts, and the page of one. The drawing is looked at again first

## 5. The end

- [ ] 5.1 Look: each screen beside the drawing, light and dark, on a phone and with the keyboard. A person looks at it too
- [x] 5.2 A guide in `docs/mandates.md`, and the word mandate in the glossary if it is not there yet. `cargo test -p factkeep --test documents`
- [ ] 5.3 Breaks on purpose, each caught by a test: a check without words that is left out, a policy that nobody approved, a mandate shown to someone who may not read where it works, a limit in the map, and a yes without the changes that were refused. The runs go into `verification.md`
- [ ] 5.4 If part 1 ships alone, what the spec says about mandates moves into a change of its own before this one is archived, so that no spec promises what is not there
- [ ] 5.5 Everything. `cargo xtask verify`
