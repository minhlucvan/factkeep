# Verification

Each task adds its own `###` below these headings.

## Red

### The shapes, 1.1

The tests ran against the new types with empty functions.

```text
$ cargo test -p factkeep-contract --lib collection
test result: FAILED. 1 passed; 7 failed
```

`views_are_no_page` is older and passed. The seven others stopped where `Collection::read` gave nothing.

### The rules without storage, 2.1 to 2.3

The tests ran against the new types with empty functions.

```text
$ cargo test -p factkeep-core --lib
test result: FAILED. 147 passed; 22 failed
```

The 22 are all new tests, and the 147 are all older ones.

### A collection by its properties, 3.1

The new tests ran against the server of `c0e629b`. All ten failed:

```text
$ cargo test -p factkeep --test server properties::
test result: FAILED. 0 passed; 10 failed
```

The first one shows the loss. The page sent back the views that it had got, without any change, and the server replaced the file:

```text
a_save_on_the_second_format_loses_nothing: assertion `left == right` failed
  left: ((2, {"views": [{"layout": "table", "name": "All"}]}), 2)
 right: ((1, {"format": 2, "properties": [{"field": "stock_g", "id": "p-stock", ...
```

### The change as an action, 3.1

The change had an address of the old kind, and moved to `POST /v1/do/collection.change` on top of `e689346`. The tests asked there before it stood:

```text
$ cargo test -p factkeep --test server -- properties:: actions:: logins::
a_collection_is_changed ... FAILED: HTTP/1.1 404 Not Found
a_rename_changes_the_collection_and_no_page ... FAILED: left: (404, "not_found"), right: (403, "forbidden")
test result: FAILED. 26 passed; 9 failed
```

All nine wanted the missing address. The line for the login of a computer passed, because it expected a 404. It now tries a real change.

### Gates, types, numbers, readings and ties, 1.2, 7 and 8

Contract: the new tests ran against a type whose meanings nobody checked.

```text
$ cargo test -p factkeep-contract
a_meaning_is_there_once ... FAILED
a_meaning_needs_a_fitting_kind ... FAILED
test result: FAILED. 60 passed; 2 failed
```

Core: the tests and the code were written together. So each red run is the new tests against the plain answer that stood in its place, and not a run from before the code.

| Rule | Ran against | Failed |
| --- | --- | --- |
| Which gate counts | The approval of an ordinary page, and the newest description | 2 of 5 |
| The type of a page | The first plan: its word, or else its folder | 4 of 9 |
| Its properties, and a move | The folder keeps its own words, and a page with a word is counted | 2 of 9 |
| Numbers | A comma is a point | 4 of 7 |
| Hints | No hint for a unit, a limit, a type, or the value of another page | 4 of the 4 new ones that ask for these |
| Readings | Only a property that goes away counts | 6 of 8 |
| What nobody approved | Nothing is new | 2 of 8 |
| Ties, read | The words are compared as they are written | 3 of 9 |
| Ties, changed | The words stay | 6 of 9 |

### How a page looks, 11.1 to 11.3

The tests of the boxes ran before the code, with the reader and writer of before:

```text
$ cargo test -p factkeep-core --lib editing
a_typed_sign_makes_no_box ... FAILED
a_change_in_a_box_leaves_its_mark_alone ... FAILED
  left: "> \\[!note\\] \\*now\\*…
 right: "> [!note] \\*now\\*…
test result: FAILED. 20 passed; 2 failed
```

So until now an edit with a sign such as `*` in a box took the box away in every other program.

The look and the order were written together with their tests. Their red run is the new tests against the plain answer: every field with these words is the look (2 of 4 failed), and all pages stand by their names (4 of 4 failed).

### Ties to another page, 11.4

Written together with the tests. The red run is the plain answer, in which the newest value counts whether approved or not: `a_proposed_value_is_never_the_one_that_is_shown` and `only_the_places_that_said_the_same_change` failed.

### A reference to a type, the rest of 7.1 and 7.4

```text
$ cargo test -p factkeep-contract
a_folder_gives_a_type_and_a_property_leads_to_one ... FAILED
unknown field `gives`, expected one of `format`, `properties`, `views`, `pages`
```

### The look and the order in the server, 12.1 and 12.2

```text
$ cargo test -p factkeep-server
api::openapi::tests::it_is_the_stored_one ... FAILED
index::same::the_lines_in_memory_are_those_of_the_store ... FAILED
$ cargo test -p factkeep --test server
looks::an_agent_and_a_person_order_at_once ... FAILED: HTTP/1.1 409 Conflict
$ cargo test -p factkeep-contract --test face
add ["find"] from `const PAGES = {` to `Face::SIGNS`
```

The race found a fault: whoever moved a page second was refused, although a move names no version. The other tests of `looks` were written after the code, so breaks on purpose show that they can fail.

## Green

### The shapes, 1.1

```text
$ cargo test -p factkeep-contract
test result: ok. 45 passed; 0 failed
test result: ok. 6 passed; 0 failed
```

The second line is the test that compares what a shape says of itself with what serde reads, now also for `Collection`.

### The rules without storage, 2.1 to 2.3

```text
$ cargo test -p factkeep-core --lib
test result: ok. 169 passed; 0 failed
```

`views_of_the_first_format_show_what_they_showed` compares 3,000 random collections with the code of today: once as they are read, and once after every word has an id. More than half of them have rows. The rows, their order and their groups are the same.

Broken on purpose, each caught by a test: titles that stand alike, a page with two words, a property that is gone, nothing that comes first, an empty text, two values that differ, swapped letters, short words, a quote that ends too early, more than ten hints, large whole numbers. A break that made "about 5" more than 9 was not caught at first. The test got one more line, and catches it. No test notices if a long list is read to its end after ten misfits: that costs only time.

### A collection by its properties, 3.1

```text
$ cargo test -p factkeep --test server
test result: FAILED. 371 passed; 1 failed; 32 ignored
```

The one that failed asks for a line on what the login of a computer gets from the new call. With this line:

```text
$ cargo test -p factkeep --test server -- properties:: collections:: logins::
test result: ok. 37 passed; 0 failed
$ cargo test -p factkeep --test server
test result: ok. 372 passed; 0 failed; 32 ignored
$ cargo test -p factkeep --test server walk::a_person_works_in_a_collection -- --ignored
test result: ok. 1 passed; 0 failed
```

Older tests found two mistakes on the way: rows had lost their key, and the page of what waits for a yes listed each file of format 2.

Twelve breaks on purpose. Eleven were caught at once: a file of a newer program that is replaced, a hidden filter that is dropped, a part that nobody changed and is taken from the page, choices that are forgotten, the wrong person named, a slip that makes a property, a try that writes, the farthest place instead of the nearest, a new word in an old page, a number where a property is gone, an older choice that is shown. The twelfth took away the check that a reader may not change anything. The write refuses a reader too, so only a try went through. Now a test asks for that.

### The change as an action, 3.1

```text
$ cargo test -p factkeep --test server
test result: ok. 404 passed; 0 failed; 43 ignored
$ cargo test -p factkeep --test server walk::a_person_works_in_a_collection -- --ignored
test result: ok. 1 passed; 0 failed
```

Then it came onto `5ed93cd`, where stores give ids and know moves: 406 passed, 0 failed, 49 ignored, and the walk passed again. The refusal `moved` is described since then. No test asks for it here, because the server has no way to move a page yet.

`cargo xtask openapi` added one address and 16 shapes. One older shape, `Property`, got three fields that can be missing. Nothing went away.

Ten breaks on purpose. Seven were caught at once: a try that writes, a try that is not told, a version that nobody looks at, the written collection left out, and three marks that the page of the editor lost. A refusal that the table does not name is caught by the stored description, and by an answer if someone writes that anew. A table that lets a reader in was only caught by the stored description, because the function refuses a reader too. Now a test asks who refused.

### Gates, types, numbers, readings and ties, 1.2, 7 and 8

```text
$ cargo test -p factkeep-contract
test result: ok. 63 passed; 0 failed
test result: ok. 7 passed; 0 failed
$ cargo test -p factkeep-core
test result: ok. 229 passed; 0 failed
test result: ok. 18 passed; 0 failed
test result: ok. 6 passed; 0 failed
```

- **Numbers:** 100,000 random ones in five ways of writing. No false alarm, no wrong number, 375 left to a person. The model had 380.
- **Readings:** 20,000 random pairs of descriptions, each compared with a slow reader that has no table and is written in another way.
- **Ties:** 6,000 random pages with broken Markdown in them. Only the digits of ties differ after a change.

Broken on purpose: 6 breaks for gates, 11 for types, 10 for readings, 6 for numbers, 5 for hints, 10 for ties. Three were not caught at first:

- Two readings of one number that both fit. That cannot happen, so the check for it went away.
- A tie in a part that is only shown as it is written, and code among the words of a tie. Both have a line in a test now, which catches them.

### How a page looks, 11.1 to 11.3

```text
$ cargo test -p factkeep-contract
test result: ok. 66 passed; 0 failed
test result: ok. 8 passed; 0 failed
$ cargo test -p factkeep-core
test result: ok. 244 passed; 0 failed
test result: ok. 18 passed; 0 failed
test result: ok. 6 passed; 0 failed
```

- **Order:** 300 folders with 20 random moves each, compared with a plain list. No order names one page more than it needs.
- **Boxes:** 5,000 random pages. Each box is taken apart and given back, and no byte differs. With another sign, only the sign differs.

Broken on purpose: 7 breaks for the look, 6 for the order, 9 for the boxes. One of the order was not caught at first, a page that loses its place when it goes away. In the test it stood at the same place by its name. Now it does not, and the break is caught.

### Ties to another page, 11.4

```text
$ cargo test -p factkeep-core
test result: ok. 252 passed; 0 failed
test result: ok. 18 passed; 0 failed
test result: ok. 6 passed; 0 failed
```

12 breaks, among them the swap of approved and proposed. Two were not caught at first. One took away a check that another one does too, so it is gone. The other made links to other sites into ties, and has a test now.

### A reference to a type, the rest of 7.1 and 7.4

Six breaks, all caught: any page at the end is right, the address before the id, an unknown id means nothing, a type in the trash is given, a property of numbers leads to pages, any page is a type.

### The look and the order in the server, 12.1 and 12.2

```text
$ cargo test -p factkeep-server --lib
test result: ok. 115 passed; 0 failed; 1 ignored
$ cargo test -p factkeep --test server
507 passed, 0 failed, 95 ignored
```

The disk was nearly full, so this is put together from four runs on the same code, and not from one.

Five breaks: a cursor of an older order, the look as columns, an order over views that cannot be read, a colour that is data, and somebody who was faster. The colour that is data was not caught at first: the page in the test was refused for another reason. It has a case of its own now.

### How a page is shown, and Today, 13.1 to 13.3 without the server

```text
$ cargo test -p factkeep-contract -p factkeep-app -p factkeep-team
1027 passed, 0 failed, 363 ignored
```

19 breaks: 11 for the frame and the place of Today, 8 for the page behind it. One was not caught at first: a team refuses that place twice, so the line for a plain change of a fact had no test. It has one now. Each is caught.

**No red run was kept for 13.1, 13.2 and the place of Today.** The breaks stand for it.

For 13.3 there is one. It found a way in that was open: the sealed decisions of the app on a person's computer.

```text
$ cargo test -p factkeep-team --test todays
thread 'nobody_else_writes_there_in_any_way::sqlite' panicked: people/ben: sealed
test result: FAILED. 6 passed; 2 failed; 4 ignored
```

### How a page is shown, and Today, in the server

The first run of the server found three ways in which others heard of a Today. All were in code from before, so the tests of the team did not see them. Each has a test now, which failed first:

```text
$ cargo test -p factkeep-team --test todays
a_team_asks_nobody_about_it: left: artifacts: [sys/today/people/ana], and it is news for people/ben
$ cargo test -p factkeep --test server todays::
the_first_change_begins_it_and_no_list_shows_it: /v1/changes names sys/today/people/ana
only_its_person_hears_that_it_changed: left: [(1, true), (1, true)], right: [(0, false), (0, false)]
```

- It waited for the yes of everyone who may approve, and was news in the Today of others
- `/v1/changes` named its address, its person and the hour
- The line that stays open told everyone where something changed. Now only its person hears that, because they may have it open in another window

20 breaks in the server, the command line and the team. Three were not caught at first: others who ask the old address of a page, the question for a yes, and the words before the first change. Each has a line of its own in the test now, and is caught.

```text
$ cargo test -p factkeep -p factkeep-server -p factkeep-mcp -p factkeep-team -p factkeep-app -p factkeep-contract -p factkeep-core
2248 passed, 0 failed, 504 ignored
$ cargo test -p factkeep-team --test members --test todays --test frames -- --ignored (the new tests, on a vault)
9 passed, 0 failed
```

### The words of all tools as a whole, 18.1

Counted on 28 December with a script over `crates/cli/tests/server/tools.json`, the list that a test compares with a running server. `playbook` is the one of a person: with `skip`, `stop` and `step` it has 39 characters more than that of an agent.

| Tool | Now | Its share | Free |
| --- | --- | --- | --- |
| `map` | 194 | 200 | 6 |
| `inbox` | 228 | 230 | 2 |
| `claim` | 330 | 330 | 0 |
| `read` | 371 | 380 | 9 |
| `push` | 1,745 | 1,750 | 5 |
| `assign` | 1,290 | 1,290 | 0 |
| `hold` | 792 | 800 | 8 |
| `query` | 316 | 320 | 4 |
| `playbook` | 485 | 490 | 5 |
| `find` | 557 | 560 | 3 |
| `get` | 328 | 330 | 2 |
| `explain` | 244 | 250 | 6 |
| `history` | 303 | 310 | 7 |
| `check` | 347 | 350 | 3 |
| `write` | 1,894 | 1,900 | 6 |
| `manual` | 239 | 240 | 1 |

All together, with the signs between them: 9,680 for a person and 9,641 for an agent. The limit is 9,700, so 19 characters are free for a person. The shares together are more than that, so a tool within its share can still break the limit.

- **Room for what came:** `send_back` with `step` in `hold`, and a start from a page in `playbook`, are in these numbers.
- **`hold`** says again that `give_up` is "so that another can try".

Again looked at, what `map` had shortened. Nothing has to come back beyond `hold`:

| Words | What was lost | Where it stands now |
| --- | --- | --- |
| `hold` | That another can try after `give_up` | In the tool again |
| `assign` `after`, `for`, `goal`, `gives` | Nothing with `map`. Later `gives` lost that `form` is in words, and `after` that it gets what they made | The manual, `assign` |
| `claim` | Nothing | |
| `push` itself, `learned`, `stays` | Nothing with `map`. Later `learned` lost that `saw` changes a tip | The manual, `push` |
| `query` | Nothing | |

What was lost later is in the table that the lead agreed to, in `give-agents-a-manual`. **For the next tool or field there is no room:** whoever adds one says first what goes.

`find` got 6 characters: "Search the facts" is "Search facts and pages" now, because it finds both. No tool lost a word for it.

**The run behind 18.1 and 18.2** was on the branch of the tree and not on the main line: on `605abf74`, all of `tools::` gave 15 passed and 0 failed, with `the_tools_are_short` and `each_word_that_agents_read_is_meant`. `tools::write` is ignored, because it writes the stored list. The session of the tree ran it. The stored list and the tests were the same files as on `e631409f`, and it was before the new words of `find`.

## Not run

- **18:** `tools::` with the new words of `find`. Nobody has seen `the_tools_are_short` name a tool
- **The page behind Today and the lock words in a browser:** the app does not use them yet. The walks were not run
- **The wall for a Today.** On 28 December 2026 a test that is not kept asked the routes as another person and as an agent, by the address and by the id. The Today says nothing private before the wall stands. These still tell of it:
  - Its text: `/v1/store/get`, `/v1/store/history`, `/v1/store/changed`, `/api/artifact`, `/api/content`, `/w/KEY`, and over MCP `get`, `history`, `explain`, `read`, and `find` with a `scope`
  - That it is there, or its version or address: `/v1/store/scan`, `/v1/store/commit` by its refusal, `/v1/ask/names`, `/api/names`, `/api/pulse` and `/api/file` with a key, `/v1/team/review` by its id, and `check` over MCP
  - Not asked: `/api/comment` and `/api/decide` with all that they need, the MCP tools that write, and the login of a computer
- **Two doors that this found are closed:** `/api/page` gave the text to anybody who asked by the id, and `/v1/page/questions` said whether somebody's Today is there. The test had asked the second with a wrong field, so it was refused for that. It failed for both before they were closed: once as found, and once with the fix of `/api/page` taken out
- Ties to other pages in the server, the app, MCP and the command line (12.4). Rights, views of the past, the trash and what is approved are decided there, and handed to the pure part
- **The walks in a browser with 12.1 and 12.2,** and the tests of `web/`, because this folder has no packages for them. The editor with 11.3. In the editor of today the mark of a box is a piece that cannot be typed into, until 12.3

- No way in uses these rules yet, so no person and no agent sees them: 3.2, 4 and 9

- An agent cannot ask for the rows of a view yet, so its refusal has no test. Hints with a save come with 3.2, walls with 4.1
- The page of today shows the word of the files and not the new name. The answer has it as `called`, for the new client
- How long a view of 20,000 pages takes by the new rules: 6.2 measures it
- The random collections hold no `""` and no `null`, because there the answer is new on purpose. A test of its own shows the new answer
- `cargo xtask verify` with 3.1, and the other walks in a browser. The lead ran it for 1.1 and 2.1 to 2.3, after joining them with other work
