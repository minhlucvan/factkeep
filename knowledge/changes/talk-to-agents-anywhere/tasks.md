# Tasks

Part 0 is built, on the owner's word of 29 December 2026: "Fix the gap now". Nothing else begins before their word. Each part begins with its failing tests.

## 0. An agent hears nothing of a page that is closed to it

First, and by itself. It changes nothing that people see, because no page can be closed yet. It has to be in before the server sets a wall (`keep-one-tree`, part 5).

- [x] 0.1 Four tests, red, in `crates/team/tests/talking.rs`. `cargo test -p factkeep-team --test talking`
- [x] 0.2 A thread, a reply and `question_ask` refuse an agent that may not read the page, with the words for a person. `question_ask` refuses a person who may not read it, as if there were no such page
- [x] 0.3 The inbox and the claim ask `sees`, for each task and not only for questions. Whoever names the task by its key hears the same as if there were none
- [ ] 0.4 The person who asked sees why the question waits, if its page was closed afterwards. People see this, so it comes with the box
- [ ] 0.5 `renew` asks `sees` too, so that a claim that is over gives nothing there either. Red first

## 1. Read what was said

- [ ] 1.1 The shape of an entry and of the part, in `crates/team/src/shapes`
- [ ] 1.2 `GET /v1/conversation`: threads, messages, tasks and reviews of one agent and one person, and "Everyone". The scenarios for two people first, on each address
- [ ] 1.3 Measured with 10,000 entries, and only then the screen
- [ ] 1.4 The tab "Conversation" at an agent, with a reply that stands under its page
- [ ] 1.5 A way back to messages older than the newest 100

## 2. Ask from anywhere

- [ ] 2.1 Whether an agent may read a page, shown in the box before one sends
- [ ] 2.2 The box: ask or give, in this order by the question mark, and who worked on it last
- [ ] 2.3 What "this" means, as one function with a test for each line of the table
- [ ] 2.4 A question without a page, for agents with and without a harness
- [ ] 2.5 `H` on a task gives it to someone
- [ ] 2.6 A reply without a name goes on with the agent that spoke last, and one can take the name out
- [ ] 2.7 What the agent remembers, as one line where one writes, for agents with and without a harness

## 3. What is new

- [ ] 3.1 Up to where a person read, and the number at Agents
- [ ] 3.2 What was said can be found, with the search of tasks from `use-by-keyboard` 2.1

## 4. Proof

- [ ] 4.1 A walk with keys only: ask on two pages, give a job, refuse the result with a reason, and find all of it in one conversation
- [ ] 4.2 The same with two people, one of whom may not read one of the pages
- [ ] 4.3 `docs/comments.md`, `docs/for-agents.md`, the Glossary with "Conversation", and `cargo xtask verify`

## 5. Teams, last

Nothing before needs it, and it can come in a later release.

- [ ] 5.1 The kind "Team" with its agents and its lead, from the approved version
- [ ] 5.2 A question to all of them in one thread, and a job for the lead
- [ ] 5.3 The conversation of a team
- [ ] 5.4 A walk with a team, the docs, and "Team" in the Glossary
