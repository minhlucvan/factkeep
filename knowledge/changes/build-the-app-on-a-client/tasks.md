# Tasks

**The owner said go on 27 December 2026. They allowed the 72 packages of the trial on the same day.** Each task: failing test first, the red run into `verification.md`, faults put in on purpose, then `cargo xtask verify`. "Beside" says what can run at the same time, because no file is shared.

## 0. The trial

- [x] 0.1 Look at each package again, install from a lock, and make a build that is the same twice. Files: `pnpm-workspace.yaml`, `pnpm-lock.yaml`, `web/package.json`, `web/trial/`. `pnpm install --frozen-lockfile`
- [x] 0.2 Serve it with our own headers, and count every broken rule. Files: `crates/cli/tests/server/walk/trial.{rs,js}`, one line in `mod.rs`. `cargo test -p factkeep --test server walk::trial -- --ignored`
- [x] 0.3 The menu and the search box with keys only, at 375 pixels, and what the browser would tell a screen reader. Files: `web/trial/parts*`. The same command
- [x] 0.4 The page: the set for bytes, one part changed, undo, an input method, pasting, leaving with keys. Files: `web/trial/page*`. The same command. **Beside 0.3**
- [x] 0.5 Sizes, and what failed, go into `verification.md`. The budget gets real numbers. **Nobody listened with a screen reader, and nobody tried Safari.** Both moved to 3.5
- [x] 0.6 **Before 2.6:** news, and then a save, while a letter is put together; and cells copied from a spreadsheet, which become a table. Files: `web/trial/page*`, `crates/cli/tests/server/walk/trial.rs`. The same command as 0.4

## 1. The ground. 1.1 first, then the others beside each other

- [x] 1.1 The folders, `cargo xtask app`, the built files in the program, the comparison, and one empty page that no address leads to. Files: `web/*.json`, `web/packages.json`, `xtask/src/{main,app}.rs`, `crates/review/{built/,src/built.rs}`, `.gitattributes`, `.github/workflows/verify.yml`. `cargo xtask verify`. In CI nothing is compared until the owner allows the download there, and the gate says so
- [x] 1.2 The check of the direction, of markup, of classes, of the list of packages, and `scenarios` that also reads the tests below `web/`. Files: `xtask/src/{web,checks,scenarios}.rs`. `cargo test -p xtask`. **Beside 1.3 to 1.6**
- [x] 1.3 Records and answers: only forward, news, forgetting. Tested with answers in 10,000 orders of chance. Files: `web/client/{records,answers,wire,shapes}*`, `crates/cli/tests/server/shapes.rs`. `pnpm --dir web test client`
- [x] 1.4 Acts, conflicts and typed words, with lost and doubled answers. Files: `web/client/{acts,words}*`. The same command. **After the types of 1.3, then beside it**
- [x] 1.5 Views: conditions, order, groups, a missing property that is said, and the address. Files: `web/views/`, `crates/core/tests/views.rs`. `pnpm --dir web test views`
- [x] 1.6 Tokens, themes and parts beside their pictures of the prototype: tile, sign, label, person, row, table, properties, card with steps, yellow line, menu, search box, dialog, button, box. Files: `web/design/`, `web/sample/`. `pnpm --dir web test design`. **app-design judges, the owner decides on differences**
- [x] 1.7 News over one line with its lock, the way back, and forgetting in all tabs. Files: `web/client/{news,access}*`. It uses the line of `save-the-index`, and until then the way of today. `pnpm --dir web test client`. **After 1.4**

## 2. The pages. Group 1 first, then 2 and 3 beside each other, and 4

**They start when part 1 is done and merged.** For each: its walks first look for words on the old page, then the new page, then the line in `web.rs`, then pictures beside the prototype (1130 and 375 pixels, dark).

**Each new page also has a walk for what a program can hold for a screen reader:** the name, role and state of each control, what is announced when a list or a choice changes, the order of the keyboard, and where it returns after something closes. Each of these is broken once on purpose, and the walk must notice.

- [x] 2.1 The list of addresses in the server, the headers for kept and packed files, `type` in `walk.js`, and the frame with its side, bar and search. Files: `crates/server/src/web.rs`, `crates/review/src/api.rs`, `web/app/{main,routes}*`, `web/app/frame/`. Walks `calm`, `faces`, `narrow`, `away`, `restarted`. **Right when:** at 375 pixels each part of the path that does not fit ends in "…", and a screen reader still says all of it; star, history and "···" are whole. The list at the side never ends in half a row without a line above it
- [ ] 2.2 (built; app-design says yes to 4a7faba, and the owner has not looked yet) The page of the space, then People and agents. The first steps stand and work on the page of the space: the text for admin to copy, the code, which computer asks, "Yes, let it in", and the tick. Files: `web/app/{space,people}/`. Walks `spaces`, `frame`. **Stop: app-design judges the pictures of the frame, the space and this list. Then the owner looks at them beside the design**. **Right when:** 23 pixels from the title of a step to its text, and a tick of 14 in its circle
- [ ] 2.3 (built; app-design says yes to e37c30d, and the owner has not looked yet) Today and the journal. Files: `web/app/{today,journal}/`. Walk `today`
- [x] 2.3a The news over the open line of `/v1/news`, one for the whole browser and not one for each space, and `/v1/ask/news` if no `hello` came after 5 seconds. Without locks (no TLS) only the tab in sight has a line. Files: `web/client/{news,wire,space}*`, and the walk `news`. `pnpm --dir web test client`. **After `tell-the-news` is joined**
- [ ] 2.4 (built; app-design says yes to c822717, and the owner has not looked yet) Tasks, a task, New task. New task is an empty page with a title and a text, and no form. Two rows stand on it: "Given to", and below it "Needs your yes". Files: `web/app/tasks/`. Walks `together`, `scopes`, `many`. **Beside 2.3 and 2.5**
- [ ] 2.5 (built; app-design says yes to 7f43091, and the owner has not looked yet) An agent, and Start for the agents that come later, with the parts of 2.2. Files: `web/app/{agents,reading,people}/`. Walks `walk::agents`, `agent`, `beginning`. **Beside 2.3 and 2.4**. **Right when:** the page has this order: the box of the trial, the yellow line, Kind, "Start it" only while it was never started and its handbook has a yes, the whole handbook as the text of the page (the scenario in `web-pages`; this line once said "the first words"), what it works on, what it did last, what it may do with the sentence that this is no lock, "Start it in another window" (open if the agent is quiet), and one quiet line with "Put it on trial" and "Let it go", which asks once more. "New task" stands at the right of the line with the dot. **After 2.3 and `describe-one-interface` are joined**
- [ ] 2.6 (built, with saving, pasting and both texts in a conflict; tried in Chrome against a server made up in the page, and the walk `writing` comes with 2.7, which gives the first address that shows the editor) The editor: parts and their numbers, saving, pasting, marks, both texts in a conflict. Files: `web/app/page/editor/`. A new walk `writing`, and the scenarios of `page-editing`. **After 0.6**
- [ ] 2.7 (a part is built, see "The page around the editor" in `verification.md`) The page around it: properties, the yellow line, the yes, comments, questions, history, trash. Also the rule of a folder, a handbook that waits for a yes, and a draft with its place: they stand under `/w/…` today, and are pages where a person says yes. Files: `web/app/page/` without `editor/`, `web/app/trash/`. Walks `pages`, `yes`, `holds`, `links`, `questions`, `attacks`. **Beside 2.6 after the shape of a part is fixed**. **Right when:** an open page takes a change by itself if nobody writes in it, and if someone does, it offers the change and loses no word. Each control has a name that a script can find. `icon` and `cover` are drawn and are no rows among the properties, and both are still in the saved text. A yes or a no sends `shown`, the `review.shown` of the page on the screen, because the server refuses one from a browser without it. If the answer has a `problem`, the decision counts: the page shows the text and does not send it again. What changed is drawn by `web/app/comparing/`, from the marks of the server. The list "Your yes also covers" stays beside it, because the marks do not name the title of a link or the language of code. A person changes a value above the text on the page itself, with a press on it, and never in a form
- [ ] 2.8 (built at `/pages/<key>`, the only page since df1bcb03; app-design has not judged it) Folders with five views. Files: `web/app/folder/`. Walks `collection`, `many_pages`. **Beside 2.6 and 2.7. The three take their addresses in one merge**. **Right when:** each row has the sign and color that its page has elsewhere, and each heading the sign of its kind; lines of 1 pixel between the columns, at the same place in heading and rows; one row with views, "Filter", "Sort" and "Properties" right above the table, and nothing that one can do today is missing. Where finding and the count go, app-design says first
- [ ] 2.8a (the app has its part; the server does not say these things yet) The server says at the side whether a page is a collection (`is_collection` in `GET /api/pages`), and in a list of work the first line of its text (`about` in `work` of `/v1/runs`), and the same for a page in `GET /api/pages`. It gives the page that comes of a result its quiet ground, and does not find drafts of work for people. The owner said on 28 December 2026 that the design is the truth until the next version. Walk `day`
- [ ] 2.9 What is left under `/w/…`, tips, plugins, activity, keys. Files: `web/app/{review,rest}/`. Walks `output`, `stored`, `warnings`, `tips`, `plugins`, `logins`, `facts`
- [ ] 2.10 The theme of a space: the shape and who may set it, with the owner of `describe-one-interface`. Files: `crates/server/src/look.rs`, `web/app/look/`. `cargo test -p factkeep --test server look::`

**What the design has on these pages and group 1 leaves out,** because nothing stands behind it yet. A task is done only when its controls are there.

| Control | Where the design has it | Comes with |
| --- | --- | --- |
| "New page" | At the side, below the pages of a space, and in the box to find | 2.7 |
| "···" | In the bar of each page. The star, the versions and the menu are there as parts (`Star`, `Versions`, `PageMenu`, `Adds` in `web/app/frame/`), and Today uses all of them | 2.7 |
| "Add a cover", "Add a property" | Above the title | 2.7 |
| Asking from the box to find | "Find or ask" | 2.7 |
| Tabs of views, "Filter", "Sort", "Group" and "Properties" | People and agents, and each folder | 2.8 for each folder. People and agents are no pages with properties, so the server has no views for them yet |
| "New" on People and agents | Above the list | 2.5: "Let admin prepare an agent" and "Add a person". "Take in an agent yourself" needs the editor: 2.7 |
| "Skills" | At the side | 2.8: it is a folder with a view |
| The parts of a folder to choose, inside step 2 | The page of a new space | 2.7: the rule of the folder is a page with a yes, and step 2 leads there |

## 3. The end

- [ ] 3.1 The local app of `factkeep review` gets the new page. Files: `crates/review/src/{api,server}.rs`. `cargo test -p factkeep-review`
- [ ] 3.2 The old scripts and styles go: `crates/server/page/`, `crates/review/page/`, `web/trial/`, and what is written about them. `cargo xtask verify` and all walks
- [ ] 3.3 Attacks with stored text, two tabs, a shared computer, the strangest theme, each in a walk. The runs go into `verification.md`
- [ ] 3.4 Guides, `docs/releasing.md` with the licences, the glossary, and the lines in Vision and the README that no longer hold. `cargo test -p factkeep --test documents`
- [ ] 3.5 **An open condition before the first release:** someone who knows a screen reader goes through the app with it, and the app is tried in Safari. Steps: [listening.md](listening.md). A program can only read what Chrome would tell a screen reader, and not whether that makes sense. Until then `docs/limits.md` says that neither was tried

## Who may work side by side

| At the same time | Not at the same time |
| --- | --- |
| 1.2, 1.3, 1.5, 1.6 | 1.3 and 1.4 before the types are fixed |
| 2.3, 2.4, 2.5 | Anyone on `walk.js`, `web.rs`, `routes` or `built/`: one after the other, and the one who merges builds again |
| 2.6, 2.7, 2.8 | 2.1 with anything |
| All of 1 with `keep-identity`, `describe-one-interface` and `save-the-index` | 2.10 with work on the actions of the server |

## Stage 2 — one agent page, one-click setup (C4, C6)

The web half of C4 and C6, in the pages this change owns.

- [x] 4.1 The page of an agent is its handbook, in the new flow: the whole handbook stands on the page without a yes (admin's from `setup.handbook`), the one button is the yes, the "Read it and decide" link leaves; after the yes the handbook is its own page below the agent and what it did last stands on the Overview. Files: `web/app/agents/{front.tsx,own-pages.tsx,yes.tsx}`, `web/app/agents/one-click.ts`. `pnpm --dir web test app/agents`
- [x] 4.2 The first steps point at admin's page for its Start; no Set up admin form, command, code or window link; `/start` stays for `factkeep login` and the advanced path; agents without a yes lead from the steps to their own page. Files: `web/app/space/{first-steps.tsx,first-steps.test.tsx}`, `web/app/agents/{agent.tsx,front.tsx}`, `web/app/market/{index.tsx,market.test.tsx}`. `pnpm --dir web test app/space app/market`
- [x] 4.3 The one-click dialogs of this change: the DeepSeek key dialog writes to Vault (password field, where to get one, Save and start / Save key / Not now, never shown again); the prompt dialog shows the prompt with Copy prompt, says Claude works while its window is open and what it reads goes to Claude's maker, and selects the text if copying is refused. Files: `web/app/agents/{key-dialog.tsx,key-dialog.test.tsx,prompt-dialog.tsx,prompt-dialog.test.tsx}`. `pnpm --dir web test app/agents`
- [ ] 4.4 Walks and pictures: `walk/frame.rs::admin_starts_where_the_steps_are` still walks from the first step to `/start` and expects its tick; update to the page of admin for the one-click Start with `/start` on its own, and refresh the screenshots of the agent page, key dialog and prompt dialog. Owned by lead / WS-D; not run here.
