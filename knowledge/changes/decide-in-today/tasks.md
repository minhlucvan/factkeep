# Tasks

- [x] 1.1 `TakeBack` and what stands after it. Files: `crates/contract/src/artifact.rs`, `crates/core/src/artifact/standing.rs`. `cargo test -p factkeep-core standing`
- [x] 1.2 One rule for what waits. Files: `crates/team/src/{team,index}.rs`, `crates/team/tests/day.rs`. `cargo test -p factkeep-team --test day`
- [x] 1.3 Taking back, with each refusal. Files: new `crates/team/src/taking_back.rs`, new `crates/team/tests/taking_back.rs`. `cargo test -p factkeep-team --test taking_back`
- [x] 1.4 One thing that waits, with what changes, the reason and the reach. Files: `crates/team/src/day.rs`, `crates/server/src/api/reads/`. `cargo test -p factkeep-team --test day`
- [x] 1.5 The addresses, with a stranger, a reader and a closed page. Files: `crates/server/src/api/`, `crates/cli/tests/server/todays.rs`. `cargo test -p factkeep --test server`
- [x] 1.6 What takes back is a refusal for a program 0.1. Files: `crates/contract/src/artifact.rs`. `cargo test -p factkeep-contract`
- [x] 1.7 Everything that rests on a yes stops, and a mandate says how many it settled. Files: `crates/team/src/taking_back.rs`, `crates/team/tests/taking_back.rs`
- [x] 1.8 Put aside, and a day that is over. Files: `crates/team/src/{journal,day}.rs`, `crates/server/src/day.rs`, new `crates/team/tests/past_day.rs`
- [x] 1.9 A yes covers what moved below, as it was shown. Files: `crates/core/src/renewed.rs`, `crates/server/src/holds.rs`, `web/app/below.tsx`. `cargo test -p factkeep --test server holds`
- [x] 1.10 Today leads to a new tip. Files: `crates/team/src/team.rs`, `web/app/today/going.ts`. `cargo test -p factkeep-team --test taking_back`
- [x] 1.11 A no outside a task stands in the inbox of the agent. Files: `crates/team/src/{index,team}.rs`. `cargo test -p factkeep-team --test taking_back`
- [x] 1.12 "Nothing waits for you" does not stand above a tip. Files: `web/app/today/{going,today}.ts*`. `web/node_modules/.bin/vitest run --root web app/today/going.test.ts`
- [x] 1.13 What a person may not read is counted and never told, and a page that got no yes still waits. Files: `crates/server/src/holds.rs`, `web/app/below.tsx`. `cargo test -p factkeep-server holds`, `cargo test -p factkeep --test server holds`
- [x] 1.14 A proposed page in the handbook, in the policies or named `how-we-work` waits in Today. Files: `crates/core/src/power.rs`, `crates/team/src/index/day.rs`, `web/app/today/rows.ts`, `crates/cli/src/team/show.rs`, `crates/cli/src/orders`. `cargo test -p factkeep-team --test day`
- [x] 1.15 A comparison of two versions has the properties and the linked pages by name. Files: `crates/core/src/fields.rs`, `crates/review/src/change.rs`, `crates/server/src/comparing.rs`. `cargo test -p factkeep --test server a_comparison_names`
- [x] 1.16 A link in a draft starts at the place where a yes puts it. Files: `crates/team/src/taking_back.rs`, `crates/server/src/listing.rs`. `cargo test -p factkeep --test server a_link_in_a_draft`
- [x] 1.17 Today shows a property with its name and its unit, and a lone value without a name. Files: `crates/server/src/comparing.rs`, `web/app/today`, `web/app/comparing`. `cargo test -p factkeep --test server what_changed_has`
