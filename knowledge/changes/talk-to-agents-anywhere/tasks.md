# Tasks

Nothing begins before the owner's word. Each part begins with its failing tests.

## 1. Read what was said

- [ ] 1.1 The shape of an entry and of the part, in `crates/team/src/shapes`
- [ ] 1.2 `GET /v1/conversation`: threads, messages, tasks and reviews of one agent and one person, and "Everyone". The scenarios for two people first, on each address
- [ ] 1.3 Measured with 10,000 entries, and only then the screen
- [ ] 1.4 The tab "Conversation" at an agent, with a reply that stands under its page

## 2. Ask from anywhere

- [ ] 2.1 Whether an agent may read a page: before sending, and at the write of `thread_begin` and `thread_reply`
- [ ] 2.2 The box: ask or give, in this order by the question mark, and who worked on it last
- [ ] 2.3 What "this" means, as one function with a test for each line of the table
- [ ] 2.4 A question without a page, for agents with and without a harness
- [ ] 2.5 `H` on a task gives it to someone
- [ ] 2.6 A reply without a name goes on with the agent that spoke last, and one can take the name out

## 3. What is new

- [ ] 3.1 Up to where a person read, and the number at Agents
- [ ] 3.2 What was said can be found, with the search of tasks from `use-by-keyboard` 2.1

## 4. Teams

- [ ] 4.1 The kind "Team" with its agents and its lead, from the approved version
- [ ] 4.2 A question to all of them in one thread, and a job for the lead
- [ ] 4.3 The conversation of a team

## 5. Proof

- [ ] 5.1 A walk with keys only: ask on two pages, give a job, refuse the result with a reason, and find all of it in one conversation
- [ ] 5.2 The same with two people, one of whom may not read one of the pages
- [ ] 5.3 `docs/comments.md`, `docs/for-agents.md`, the Glossary with "Conversation" and "Team", and `cargo xtask verify`
