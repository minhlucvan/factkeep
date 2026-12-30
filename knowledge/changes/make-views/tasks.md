# Tasks

The owner asked for this in release 0.3 on 29 December 2026. A task that says **Stop** still stops.

## 1. Is the shape right?

- [x] 1.1 Write ten screens that companies would ask for as files, before any code: what to order, a morning screen, a sales pipeline, open invoices by month, a content calendar, the state of all policies, workload by person, a stock chart, three numbers on a page, a project page. Count how many need a script. File: `design.md`
- [x] 1.2 **Stop.** With fewer than six of ten, the shape is wrong. Show the owner. It was eight, so nothing stopped

## 2. The data

- [x] 2.1 A formula: reading, working out, units, missing values, circles. Failing test first, also with random formulas. File: new `crates/core/src/formula.rs`. Test: `cargo test -p factkeep-core formula`
- [x] 2.2a Worked-out properties and checks of a kind, as shapes and as a pure rule. Files: `crates/contract/src/property.rs`, `crates/contract/src/page_kind.rs`, `crates/core/src/formula/kinds.rs`, `crates/core/src/fitting.rs`. Test: `cargo test -p factkeep-core`
- [x] 2.2b The same rule at every way in, in the one function that all of them ask, and the yes to a check. Files: `crates/app/src/kinds.rs`, `crates/team/src/ruling.rs`, `crates/server/src/properties.rs`. Test: `cargo test -p factkeep-app --test kinds` and `cargo test -p factkeep-team --test kind_rules --test kinds`
- [x] 2.2b2 A yes goes along when its kind gets another address, for rules and for checks. First run `a_yes_goes_along_with_its_kind` against 0.2.0 and tell the lead what it printed. Files: `crates/team/src/ruling.rs`. Test: `cargo test -p factkeep-team --test kind_rules a_yes_goes_along`
- [x] 2.2c The actions for a formula, a sum, a check and the yes to it, with the walls of the one interface. Files: `crates/team/src/shapes/collections.rs`, `crates/team/src/shapes/kinds.rs`, `crates/server/src/kinds/changing.rs`, `crates/server/src/api/table.rs`. Test: `cargo test -p factkeep --test server computed::`
- [x] 2.2d An approved check goes on until the changed one has a yes, and only a person who may approve ends it. Files: new `crates/core/src/held_checks.rs`, `crates/app/src/yeses.rs`, `crates/team/src/ruling.rs`. Test: `cargo test -p factkeep-core held_checks`, `cargo test -p factkeep-app --test kinds` and `cargo test -p factkeep --test server computed::`
- [x] 2.2e An approved check rests if what it asks is gone, and the page of the kind says so in one line. Files: `crates/server/src/kinds.rs`, `web/app/kinds/words.ts`. Test: `cargo test -p factkeep --test server computed::` and `pnpm --dir web exec vitest run app/kinds`
- [x] 2.3a The worked-out values of a kind for one reader, by the id of the property, with sums only over pages that this reader may read. Nothing is kept between two questions. The counts of left-out pages, the rounding and the reasons are worked out for that reader too. They stand on the page and in each table, and the page of the kind says where they come from. Failing tests first: two readers in both orders, two worlds with one that never had the hidden pages, and a right that is taken away. In 0.3 only the function itself can have these tests: see verification.md. Files: new `crates/core/src/formula/pages.rs`, `crates/server/src/kinds.rs`, `web/app/page/properties.tsx`. Tests: `cargo test -p factkeep-core formula::pages`, `cargo test -p factkeep --test server computed::` and `pnpm --dir web exec vitest run app`
- [x] 2.3b Rules see a change of such a value. Files: new `crates/core/src/formula/known.rs`, new `crates/team/src/ruling/worked.rs`, `crates/team/src/ruling.rs`. Test: `cargo test -p factkeep-team --test kind_rules`
- [x] 2.3c Checks that wait for a yes stand in the list of what waits for a person, and in Today, one line for each kind. The yes stands on the page of the kind, where the formula is. Files: `crates/team/src/ruling.rs`, `crates/team/src/day.rs`, `crates/team/src/team.rs`, `crates/server/src/api/reads/lists.rs`, `web/app/today/rows.ts`, `web/app/kinds/tabs.tsx`. Test: `cargo test -p factkeep --test server computed::a_check_waits` and `pnpm --dir web exec vitest run app/today app/kinds`

## 3. The view

- [x] 3.1 The shape of `view.toml`. File: new `crates/contract/src/view.rs`. Test: `cargo test -p factkeep-contract --lib`
- [x] 3.2 What is wrong with a view, in words and with its line. Failing test first. File: new `crates/core/src/views.rs`. Test: `cargo test -p factkeep-core views`
- [ ] 3.3 Reading and working out with the rights of the reader. Failing tests first: another account, a hidden place, a kept answer, a past day. File: new `crates/app/src/views.rs`. Test: `cargo test -p factkeep-app --test views`
- [ ] 3.4 **Stop.** Somebody who did not write 3.3 tries to see through a view what they may not read
- [ ] 3.5 The doors: `view.guide`, `view.try`, `view.save`, `view.answer`, `view.approve`, `view.switch`, also over MCP. Test: `cargo test -p factkeep --test server views::`
- [x] 3.6 How a value went over time, after 3.3 and before 3.4. Failing tests first: every case in the design, each point against a past view, and never more than the history of a page shows. File: new `crates/core/src/views/over.rs`. Test: `cargo test -p factkeep-core views::over`
- [x] 3.7 "Only for me", after 3.5. Failing test first: nobody else sees it, and it says "Yours"

## 4. For people

- [ ] 4.1 The looks. Test: `pnpm --dir web test views`
- [ ] 4.2 A block on a page, a layout on a kind, Views under Company
- [ ] 4.3 Say what to change, and the draft in its place
- [x] 4.4 Walks in the real app: a person asks, an agent makes, the person says yes, another person sees it. Test: `cargo test -p factkeep --test server walk::views`

## 5. Does it work?

- [ ] 5.1 Two agents of different makers each build the ten screens of 1.1. At least 8 of 10 are right within three tries. The owner allows the cost first
- [ ] 5.2 Somebody who never saw it puts a view on a page and changes it, without help
- [x] 5.3 10,000 pages: a view answers within 300 ms. Test: `cargo test -p factkeep --test server views_large -- --ignored`
- [ ] 5.4 Everything. Test: `cargo xtask verify`
