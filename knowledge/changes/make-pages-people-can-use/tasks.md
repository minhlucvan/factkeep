# Tasks

The owner gave the go for the whole design on 29 December 2026. Each part ends with something that a person can use, and with a walk through it.

## 1. A new page

- [x] 1.1 One window from each "New page", with the place, the templates and the alt key. `pnpm test`
- [x] 1.2 The words for an agent, the list of pages that it proposes, and the drafts, when the server can do that. `pnpm test`
- [ ] 1.3 Kinds in the place of the templates. `pnpm test`

## 2. The head of a page and what stands beside it

- [x] 2.1 One line of state, and one box for what waits. `pnpm test`
- [x] 2.2 Properties with who wrote each value at the end of the line, the menu of a name, and the small window of a value. `pnpm test`
- [x] 2.3 The panel: contents, links, history. `pnpm test`
- [x] 2.4 A row opens beside its table, and then as a page. `pnpm test`

## 3. Comments and parts

- [x] 3.1 Threads below the properties and on marked words: answer, resolve, open again, ask somebody. `pnpm test`
- [x] 3.2 Parts in a text: a table, tasks, pages and tabs, from "/" and from "Add to this page". `pnpm test`

## 4. All of it

- [ ] 4.1 The walks for each part, light and dark and on a phone. `cargo test -p factkeep --test server -- --ignored walk`
- [ ] 4.2 A folder that 0.1 made opens as before. `cargo test -p factkeep --test server`
- [ ] 4.3 `cargo xtask verify`
