# Design

Read from the code of 1c6f9e1. Nothing here is built.

## Addresses

There are four forms, and each can begin with `/s/SPACE` as today.

| Form | For | Number, mark |
| --- | --- | --- |
| `GET /v1/NAME?…` | A read | `ETag` |
| `POST /v1/ask/NAME` | A read whose question is too long for an address | Neither |
| `POST /v1/do/ACTION` | A change | `Idempotency-Key` |
| The rest | The store, files, joining, MCP, health | As today |

One table in Rust, `crates/server/src/api/table.rs`, has a line for each: name, form, role, type of the question, type of the answer, one sentence. The router, the role check, the log, OpenAPI and the unknown-name answer are all made from it. So an address that is not described cannot exist.

An action has an address of its own, and not one address for all with the action in the body. Then OpenAPI has one shape for each, and the log and a proxy can tell them apart.

### Reads

| Read | Replaces | Comes from |
| --- | --- | --- |
| `me`, `spaces` | `/v1/me`, `/v1/spaces` | as today |
| `openapi.json` | nothing | new, without a key |
| `page`: by `id` or `key`, `version`, `since`, `form` | `/api/page`, `/api/artifact` | `editor.rs`, `view.rs` |
| `page/versions`, `page/made` | `/api/made`, and the history in `/api/page` | `editor.rs`, `app.rs` |
| `page/questions` | `/v1/team/under`, `/api/page/under` | `members.rs`, `asking.rs` |
| `page/content`, `page/file` | `/api/content`, `/api/file` | `crates/review` |
| `pages`, `find`, `trash` | `/api/pages`, `/api/pages/find`, `/api/trash` | `listing.rs`, `trash.rs` |
| `rows`, `ask/rows` | `/api/collection` | `collection.rs` |
| `ask/names` | `/api/names` | `app.rs` |
| `today`, `journal`, `beginning` | `/v1/team/today`, `/v1/team/journal`, `/v1/team/beginning` | `day.rs` |
| `waiting` | `/api/home`, `/v1/team/outbox` | `view.rs`, `routes.rs` |
| `news`, the open line, and `ask/news`: `from`, `wait`, the way back | `/api/pulse`, and the waiting in `/v1/team/changed` and `/api/activity` | `save-the-index` |
| `changes`: `since`, `limit`: what changed, by whom | the lists in `/v1/team/changed` and `/api/activity` | `routes.rs`, `app.rs` |
| `links`, `stale`: by `id` or `key` | nothing | `save-the-index` |
| `tasks`, `task`, `inbox` | `/v1/team/board`, `/v1/team/task`, `/api/chain`, `/v1/team/inbox` | `routes.rs`, `app.rs` |
| `agents`, `members` | `/v1/team/agents`, `/api/agents`, `/v1/members` | `members.rs`, `app.rs`. What an agent works on now is in `tasks` with the stage `claimed` |
| `tips`, with `doubted` | `/v1/team/tips`, `/api/tips`, `/api/doubts` | `app.rs`. Whose an agent is stands in `agents`, and a version that waits is read by its number |
| `playbooks`, `playbook`, `runs`, `run` | the same four below `/v1/team/`: `/v1/team/playbooks`, `/v1/team/playbook`, `/v1/team/runs`, `/v1/team/run` | `routes.rs` |
| `plugins`, `tools`, `tool-answer`: `task`, `wait` | `/api/plugins`, `/v1/team/tools`, `/v1/team/queried` | `app.rs`, `routes.rs` |
| `favourites`: only for a person with their own key or browser | `/api/favourites` | `favourites.rs` |
| `keys`, `logins` | `/api/keys`, `/api/logins` | `app.rs`, `login.rs` |
| `ways`, `start-text` | `/api/start`, `/v1/start` | `start.rs`, `app.rs` |

### Actions

| Action | Replaces |
| --- | --- |
| `page.save`: `saw`, and one of `text`, `parts`, `edits` | `/api/page/save`, and `/v1/team/push` without a task |
| `page.set`: one property, `was` and `now` | `/api/page/field` |
| `page.move`: `to`, `saw`, `from` (the address that was seen, also with `id`), `below` (all below it too), `try` (writes nothing) | nothing. The rules are in `keep-identity`, also what an agent may not move. A move makes no new version, so without `from` two moves at once would both be done. The try tells of `needs_yes` before the move |
| `page.trash`, `page.restore` | `/api/page/trash`, `/api/page/back`, `/api/trash/back` |
| `page.decide`, `page.comment`, `page.settle` | `/v1/team/review`, `/api/decide`, `/api/comment`, `/api/settle` |
| `page.still_right`, `page.seen` | `/api/page/still`, `/api/page/seen`, `/v1/team/seen` |
| `page.show`: a ticket for a closed frame | `/api/frame` |
| `suggestion.decide` | nothing |
| `collection.change`: what the properties are, and the views | `/api/collection/save` |
| `question.ask`, `reply`, `keep`, `make_work`, `close` | `/v1/team/ask_page`, `/v1/team/reply`, `/v1/team/keep`, `/api/page/keep`, `/v1/team/make_work`, `/v1/team/close` |
| `task.assign`, `claim`, `renew`, `hand_in`, `ask`, `answer`, `give_up` | `/v1/team/assign`, `/v1/team/claim`, `/v1/team/renew`, `/v1/team/push`, `/v1/team/ask`, `/v1/team/answer`, `/v1/team/give_up` |
| `run.start`, `run.skip`, `run.stop` | `/v1/team/start`, `/v1/team/skip`, `/v1/team/stop` |
| `tool.ask`, `tool.trigger` | `/v1/team/query`, `/v1/team/trigger` |
| `member.place`, `member.role` | `/v1/team/member`, `/v1/members/role` |
| `key.add`, `key.end`, `login.end` | `/api/keys/add`, `/api/keys/end`, `/api/logins/end` |
| `login.computer`, `login.agent` | `/v1/login/computer`, `/v1/login/agent` |
| `join.look`, `join.allow`, `join.refuse` | `/api/join`, `/api/join/allow`, `/api/join/refuse` |
| `favourite.keep`: only for a person with their own key or browser. It names the page by `id`, so it follows a move | `/api/favourites/keep` |
| `space.add` | the `POST` of `/v1/spaces` |

`join.look` is an action, because each wrong code counts. The types of the actions lie in `crates/team/src/shapes`, where most of them are today, so that the command line uses the very same ones.

**What stays as it is:** `/v1/store/get`, `/v1/store/history`, `/v1/store/scan`, `/v1/store/changed` and `/v1/store/commit`, because the client for a store on a server uses them, 1,000 keys do not fit into an address, and all stores pass one suite. Also `/v1/files/{sha}`, `/v1/join`, `/v1/join/wait`, `/healthz`, `/mcp`, and the pages. They come into the table too.

### Which old addresses can go

Nothing is released, so no old one has to live on for strangers. What decides is who uses it here.

| When | Which |
| --- | --- |
| As soon as the command line uses the actions | 24: the 22 below `/v1/team/` that no page uses, and the two of `/v1/login/` |
| With the old app | The other 15 below `/v1/team/`, the old forms of `/v1/members`, `/v1/members/role`, `/v1/start` and `POST /v1/spaces`, and all 43 below `/api` |

It is not worth moving the scripts of the old app, because `build-the-app-on-a-client` replaces them. Until then an old address calls the same function as the new one, in one file marked `not a precedent`. A check has the list of them, and it may only get shorter. The program is not released with one of them.

`factkeep review` has a small server of its own with nine of these addresses. Its page is a part of the old app. See the open points.

## Answers

- **An action answers shortly:** `commit`, and for each page `id`, `key`, `version`. Then what this action alone has to say, such as `joined` or `suggested`. The content is read with a read. So an answer stays below 64 KB and can be kept. `commit` is the newest commit of the space, and what the action wrote is in it or before it.
- **One action gives content:** `task.claim` hands over the task with its tips and the instructions of the agent, because no read has these, and a second question would cost each agent a round. With instructions of 40,000 characters it can be larger than 64 KB, so 4.2 must keep it in another way.
- **A page** is always `id`, `key`, and `version` where one is meant. `moved_from` comes only if a read used an older address. A change by an older address is refused, as `keep-identity` says, because the rights hang on the address. The refusal is `moved`, with the `id` and the new `key`. With an `id`, the server finds the address of now first and then checks the rights there. If a new page took the older address, that address means the new page.
- **The text of a page** comes in one `form`: `markdown` as it is stored, which is the default, `editor` for the app, or `blocks` to judge it, with what changed. For the longest page of the example, 249 KB of text, all three together were 1,463 KB. A page that is not in Markdown always comes in blocks.
- **An `id`** looks like `F1042-K9F2A7QX3M`. The capital shows that it is no key. Each fact has one, except an edit in a vault that is not committed yet, so it can be missing. In `rests_on` it is worked out for the answer: only key and version are stored.
- **In a past view,** `key`, `rests_on` and `moved_from` are those of that date. Nothing tells of a later move.
- **An address that another page left** is taken only with an explicit `anew`, in `page.save` and `task.hand_in`.
- **How a version was made** is `made`, in the form of `keep-identity`: `page.save` and `task.hand_in` take it, and `page` gives it.
- **A list** has `complete`, `next`, `upto`, and `unreadable` if there is something. `total` only where it is known without more work.
- **`next`** holds the last entry and a hash of the question, so it fits no other question. It is given back as `cursor`. It has no time limit, and after a change the list goes on behind that entry. A word that does not fit is `wrong_cursor`. The hash is no secret: whoever makes such a word up reads nothing that they could not read anyway.
- **Several lists in one answer,** in `today` and in the groups of `rows`, have a `next` each. The answer is complete if all of them are.
- **`rows`** keeps in `next` the last page as it was, and the kinds of the properties that the view uses. So a page that changes or goes, or a word among numbers, does not move the order half way. If someone saves the view anew, or changes a property that it uses, the word fits no more. `unclear`, the pages of which nobody can say whether they are in the view, has a `next` of its own. If the view asks for something that is gone, there are no rows, `gone` says what, and the answer is not complete.
- **`unreadable`** also names what only may belong to the list, because nobody can say what it was. It stands in the last part. In `changes` each part names its own.
- **`looks`** stands beside `called` in `today` and `journal`: the `icon` of a page and whether it is a `table`, as `pages` says them. A page that is not named there has the plain sign. A draft has none, only the page that it changes. For what a folder brought it is left out, since that can be thousands of pages.
- **`inbox` and `waiting`** are no lists but a glance at several. They keep their totals, and the rest of the inbox is in `tasks`.
- **`X-Factkeep-Min-Commit: 812`** on a read waits at most 2 seconds until the index stands there, and then refuses as `behind`, with 503. A commit that the store never had is `unknown_commit`. It is a header, so the address and its mark stay the same.
- **News are hints:** a space, keys and a commit, and never a title, a text or a name of a person. What they do is in `save-the-index`. One line serves all spaces of a browser, so this address has no space in front.
- **A cut text** has `cut` and `next_from`, as the tools say it today.
- **An unknown name** gives `unknown_name` with `name`, `kind` and `nearest`. Near means: the same after folding capitals and accents, or at most two letters away and at most a third of the word. Two letters that changed places count as one. It is one pure function, `nearest` in `crates/core`, and it comes from `describe-properties`. An unknown field of a request goes the same way, with the fields that the type has.
- A property that a page does not have is a hint, and no refusal: see `describe-properties`.

- **`page` has two parts:** `review` for any fact, with all that a person needs to judge one version, and `text` for a page in Markdown, with its words as they are stored, the form for the editor and what of it still holds. Both are made for the same version. The older pages had an address for each.
- **`waiting`** gives what waits for a person, and in `yours` what became of the work of whoever asks.

### What changed in a page

A line of `today` (in `news`) and of `journal` can have `changed`: `values`, a list of `name`, `was` and `now`, at most three, then `more` with how many others, and `text`, which says whether the title or the text changed. The app makes the words, such as "Price 1.50, was 1.20".

- A line without `changed` has nothing to compare with, or nothing in it changed that this names. A folder that brought many pages, or a task that wrote several, has none: which page a value belongs to would not be clear.
- All versions of the shown pages come in one call of `history`. The part is cut before, so nothing is read for the lines that nobody sees. No sixth call of the store is needed.
- The version of the line is found by its number, never by "the newest one". So a change that comes during the read tells nothing about a later version.

## Marks for reads

The `ETag` is a hash of the answer. The version of the page is not enough: a yes, a comment, a new title of a linked page and a moved source all change the answer and not the version.

So this saves the way over the line and not the work. The hash is made from the answer each time. Nobody remembers it for a commit, because an answer also depends on the role and on the time, such as a day to look again. If measuring shows that this costs too much, we look again.

A read refuses a name behind `?` that it does not have, like an action. Only `me` and `spaces`, which are older than the table, pass over it as before.

`Cache-Control: no-store` stays. The other way, `no-cache`, asks each time too, but lets the browser write the page to its disk. So the client keeps answer and mark in memory, and sends the mark itself.

## Twice is once

The number comes in the header `Idempotency-Key`, 8 to 100 plain characters. Our own client, the command line and the app always send one.

**Where it is kept:** a small SQLite file `actions.db` beside the facts of each space. A line has the name of the asker, the number, a hash of action and content, the commit at which it began, and the answer.

1. The line is written as `begun`, and is on the disk before the action starts.
2. The action is done.
3. The answer is added. A refusal deletes the line, because nothing was done.
4. Lines older than 24 hours are deleted, at the start and once an hour.

**If the server dies between 1 and 3,** nobody knows whether the action was done. Then it is refused as `unsure` with the commit of the beginning, and the sender looks there. This keeps "at most once" without a sixth call and without a new field in every store. The other way was to put the number on the commit, in `Author`. It would close this gap of a few milliseconds. But then every store and every vault keeps the number for ever, for something that matters for a day.

**24 hours** is long enough for a laptop that was closed over night, and at 40 saves a second about 3.5 million lines, or roughly 1 to 2 GB. This is a guess that task 4.4 replaces. If it is too much, the time gets shorter for spaces with that many.

**Over MCP there is no number.** A model would have to make one up and copy it, and the tools have no room for the word. What holds there is what holds today: `saw` and `held` stop a second write of the same thing. `assign` can make a task twice.

## Saving by blocks

`joined` in `crates/core/src/editing/join.rs` does this already, and only the editor of the app uses it. It moves behind one function of the team, `save_page`, that all ways use:

1. Make the whole text from `text`, `parts` or `edits`, always on the version that was read.
2. If there is a newer version, join. If blocks clash, refuse as `both`, with `before`, `mine`, `theirs` and `newest`.
3. Write with the newest version as expected. If someone was faster, begin again at 2, at most 20 times as today.

This changes what `factkeep artifact edit` promises: without a task it joins and no longer refuses. With a task it stays exact, because the result rests on what was read. HTML, tables, files and folders have no blocks, so they stay exact too.

**The reason against it:** nobody has read the joined text as a whole. A number in one paragraph and its explanation in another can come apart. So the answer says `joined`, and the next yes is for the joined version.

## Suggestions

- **Where:** a new place of ours, `sys/suggestions/PAGE_ID/NAME`. Its versions are the history of the suggestion. It holds a whole page and rests on the version of the page that it began from.
- **When:** the page is Markdown, a person approved one of its versions and did not take it back, and the writer has a role below `approve`. A page that nobody approved is changed as today.
- **Not for the program that keeps a folder in step.** There the file is the truth, and the new version waits for a yes as today.
- **Plain writes** would go around it, so `/v1/store/commit` and the tool `write` refuse them for such a page, at the place that guards locks and scopes today. A store on one's own computer has no roles, so nothing changes there.
- **What the living specs say stays true.** An approved page with a newer version that waits still comes from a folder, from HTML and tables, and from before.
- **`suggestion.decide`** takes the version of the suggestion and that of the page, both as they were seen. A yes writes the joined text and its approval in one commit. So a person approves exactly the words that they saw.
- **With a task,** the suggestion counts as its result. `decide` in the task names it, and what comes after begins with the yes.
- **What it costs:** today an agent sees its change in the page at once, and others can build on it. Then it stands only in the suggestion until a person says yes.

## The version of the protocol

`X-Factkeep-Protocol: 1` goes both ways, and `me` and `healthz` have it too. It starts with 1 at the first release. Until then nothing is kept for old programs.

| What changes | Number |
| --- | --- |
| A new address, a new field in an answer, a field in a request that can be left out | stays |
| Something goes away or means something else, a request needs more, a closed list of words gets a new word | goes up |
| A fact, a task or anything else that a program reads and gives back whole gets a new field | goes up, because an old program would lose it |

So whoever reads an answer passes over fields that they do not know. Requests stay strict, because there an unknown field is a mistake. Stored shapes in `crates/contract` are strict in both directions today, and the answer of the store has them. So the client reads every answer twice if it must: strictly, and then without the fields that the type does not know. The types stay strict, and so does everything that a request or a store holds.

The server speaks the newest number, and one before it for at least six months. How long is a decision of the owner. MCP has its own versions, and the SDK handles them.

## From types to the description

| | By hand | `schemars` | `utoipa` |
| --- | --- | --- | --- |
| Version | none | 1.2.3, of 12 October 2026 | 6.0.0, of 22 September 2026 |
| Licence | ours | MIT | MIT or Apache-2.0 |
| Size, packed | none | 92 KB, and 30 KB for the derive | 85 KB, and 157 KB for the derive |
| New crates for us | none | **none** | 2, and a download |
| Needs | a derive of our own | `dyn-clone`, `ref-cast`, `serde`, `serde_json`, and a derive that reads the marks of serde | `indexmap`, `serde`, `serde_json`, and a derive with `syn` 3 |
| Gives | what we write | JSON Schema 2020-12 | whole OpenAPI, with a macro at each handler |

**`schemars`.** It is in `Cargo.lock` and in our program today, because `rmcp` uses it. With its four helpers it is about 12,800 lines, and `deny.toml` allows all their licences. It reads the marks of serde that we use: other names, defaults, flattened fields, `deny_unknown_fields`, `try_from`. The shapes in OpenAPI 3.1 are JSON Schema 2020-12, and MCP takes the same. It also tells a type that is read from the same type as it is written, which we need for fields that can be left out.

- **`utoipa`** would describe the addresses too. But our table does that already, and its shapes would be a second kind beside those for MCP.
- **By hand** would need a macro crate of our own that reads serde's marks as serde does. A mistake there would be a wrong description that looks right.

What we write ourselves: about 200 lines that put the table and the shapes into OpenAPI, and a function that takes out for MCP what costs words and says nothing, such as `title` and `$schema`.

`schemars` becomes a direct dependency of `crates/contract`, `crates/team`, `crates/server` and `crates/mcp`. Someone who writes a store uses `crates/contract` and then builds it too. Where serde calls a function of ours (`deserialize_with`, six places), the shape is named by hand, and the check of real answers finds a wrong one.

### The checks

1. **Same as stored:** the description is made anew in a test and compared with `docs/openapi.json`. The failure names the field, and `cargo xtask openapi` writes the file.
2. **Nothing beside the table:** `cargo xtask check` looks for routes below `/v1` and `/api` outside of `table.rs`, and for old addresses that are not on the list.
3. **Real answers fit:** the test helper that all server tests use checks each answer against its shape. The checker is about 100 lines in the tests, for the words that our shapes use. It fails on a word that it does not know.
4. **Nothing breaks in silence:** from the first release on, `docs/openapi-1.json` stays as it was released. A test compares, by the table of the protocol above.
5. **The tools** stay below 10,000 characters, with the test that exists.

## People before agents

Today: 32 places to work in a space, 16 for one name, and 16 for one person with all agents and computers. So two busy people's agents fill a space, and the agents of one person fill the places of that person.

| | Today | Then |
| --- | --- | --- |
| In a space, for whoever comes | 32 | 16 |
| In a space, only for people | 0 | 8 |
| In a space, only for programs | 0 | 8 |
| For one person with all their logins | 16 | 16 |
| For the person alone, on top | 0 | 4 |

So people may take at most 24 of the 32, and so may programs. Without the 8 for programs, a few busy people could fill all places, and the scenario "Many people are busy" would not hold.

A person takes one of their own places first, and else one that everybody may have. The same split is made for the requests inside, today 256 for a person: 16 on top. A person is whoever has their own key or a browser signed in with it. The login of a computer counts as a program, since we cannot tell who types there.

Places do not help while everybody waits for the one writer. At most 24 commits of agents can be before that of a person, so a person waits for 24 short writes. If the benchmark shows more than 250 ms for half of the saves, a second small line for the writers of agents comes, as task 6.3.

## The tools of MCP

All 14 stay with their names and words. Each is a short form of one or more actions or reads:

| Tool | Is |
| --- | --- |
| `find`, `get`, `explain`, `history`, `check`, `write` | Facts, over the store. `write` stays the action of `/v1/store/commit` |
| `inbox`, `claim`, `read`, `push`, `assign` | `inbox`, `task.claim`, `page`, `task.hand_in`, `task.assign` |
| `hold` | `task.renew`, `task.ask`, `task.give_up`, `question.reply` |
| `query` | `tools`, `tool.ask`, `tool-answer` |
| `playbook` | `playbooks`, `playbook`, `run`, `run.start`, `run.skip`, `run.stop` |

`links`, `stale` and the news get no tool of their own: `explain` and `check` answer the first two for an agent. Their answers get better without a word more in the list: the nearest name, `complete`, and `suggested`.

## Risks

- **A mistake in the joining now reaches everybody,** and not only the editor. Before it moves, it gets tests with random pages: whatever only one side changed is there, and nothing else moved.
- **A description can be right and useless.** It says shapes, and not when to use what. The guide stays.
- **The mark of a read shows whether two answers are the same.** So it is made with a secret of the server, else someone could test a guess about a short answer.

## Open points

For the owner:

1. **Suggestions:** an agent's change to an approved page no longer stands in the page before the yes, also with a task. This changes how it works today.
2. **Joining without asking,** also for agents: different blocks are both saved, although nobody read them together.
3. **`schemars`** as a direct dependency, also for people who write a store.
4. **How long an old program is served** after the first release. The proposal is one number back, for at least six months.
5. **24 hours** for the numbers of actions.

For the lead:

6. **`factkeep review`,** the page without a server: does it go with the old app, or does the new one work there too? The plan leaves it alone.
7. **Over MCP agents get no new action,** because there is no room. So small edits and questions to a collection work only on the command line and over HTTP.
