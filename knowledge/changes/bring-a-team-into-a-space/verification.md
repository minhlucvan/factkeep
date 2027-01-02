# Verification

Each part adds its own `###` below these four headings.
## Red

### The faults that the video showed

Each ran before its code was there.

```text
$ cargo test -p factkeep --test server holds::
the_words_of_the_program_are_known_and_no_others: left: Null, right: Bool(true)
$ cargo test -p factkeep --test server -- --ignored walk::
yes: 1130 wide, at 2500: the yes ends at 222.296875 and lies on section “Questions”
yes: not: its title stands there once
holds: not: on its own line: Friday <img …
agent: not: it says “Notes/Weekly goes to Weekly, and not to Notes / Weekly any more.”
```

The first form of the walk that scrolls passed without the fix, because everything below the yes fitted in the window. It now uses a low window. The names in "What it was made from" and `names_are_only_those_of_this_space` were not seen red before their code; breaking the code on purpose showed that both notice it.

### The yes on the page, 3.9

Each ran before its code was there.

```text
$ cargo test -p factkeep-team --test day
ones_own_change_is_for_others_to_look_at (memory, sqlite): left: (1, 1), right: (0, 1)
what_came_from_the_folder_is_known (memory, sqlite): left: [], right: [(Version(1), Key("sys/folders/shop")), (Version(3), …)]
test result: FAILED. 34 passed; 4 failed
$ cargo test -p factkeep --test server holds::
test result: FAILED. 7 passed; 4 failed
$ cargo test -p factkeep-core the_fields_above
heading "name: Kale stock: 340 …": 6 passed; 1 failed
$ cargo test -p factkeep-review --test editor
"Pay Eve" is stored and not shown (a cell beyond the last column), then "https://a.example/pay" (a link without words)
```

Later, for a folder kept under the name of a person, and for the yes that is missing:

```text
$ cargo test -p factkeep-team --test day
what_a_folder_or_nobody_known_wrote_is_no_change_of_ones_own (memory, sqlite): left: 0, right: 1: the folder brought this one
$ cargo test -p factkeep --test server holds::
ones_own_change_without_a_yes_is_told_quietly: left: Null, right: Number(1)
what_the_folder_of_a_person_brought_is_not_their_own_change: left: (true, false), right: (false, true)
test result: FAILED. 11 passed; 2 failed
```

The cell and the link of the first runs were real faults of the page before this part: a person could have approved both without seeing them. The walk `yes` was written after the first version of the page.

### Shared shapes, 0.1

`cargo test -p factkeep-contract` before the names were known: `31 passed; 3 failed`. After that, `cargo test -p factkeep-team --test spaces`:

```text
test result: FAILED. 2 passed; 4 failed; 3 ignored
```

- A rule of a folder could not be stored: "holds `_folder` beside something else".
- A page lost its file outside when an agent changed it.

### The invented company, 4.4

`cargo test -p factkeep-example`, with an empty list of files:

```text
test result: FAILED. 3 passed; 6 failed; 0 ignored
```

The three that passed only go through the list of files, which was empty.

### The folder, 1.1 and 1.2

The rules of task 1.1, before they were written. `a_long_text_is_looked_at_quickly` passed, since empty rules are fast:

```text
$ cargo test -p factkeep-core --test folder --no-fail-fast
test files_for_keys_and_hidden_ones_never_leave ... FAILED
test orders_and_programs_are_never_written ... FAILED
test every_case_of_the_table ... FAILED
test result: FAILED. 1 passed; 12 failed
```

The round of task 1.2, with a round that did nothing:

```text
$ cargo test -p factkeep-sync --test round
test a_file_changes ... FAILED
test a_key_stands_in_a_note ... FAILED
test a_name_leads_outside ... FAILED
test a_missing_disk_empties_nothing ... FAILED
test result: FAILED. 2 passed; 21 failed
```

`a_key_that_comes_at_the_last_moment_stays` and `no_saved_text_is_lost_in_a_race` passed, since doing nothing loses nothing. The breaks below stand in for their red run.

### The folder, 1.3

With the shapes of 0.1, and without the new behaviour:

```text
$ cargo test -p factkeep-core --test folder
test result: FAILED. 13 passed; 4 failed
$ cargo test -p factkeep-sync --test round
test result: FAILED. 30 passed; 12 failed
```

This run found a hole in 1.2: a page that changed the file name in itself got its text written into the file of another page.

### The folder, 1.4

The commands were there, and the server did not take the rule of a folder, although `docs/server.md` said so:

```text
$ cargo test -p factkeep --test server folders::
test result: FAILED. 0 passed; 8 failed; 1 ignored
{"code":"forbidden","message":"this is not allowed: `sys/folders/shop` belongs to Factkeep: ..."}
```

Seven failed for this reason. The eighth, with a store on the same computer, failed because the test had no Git repository. So it never had a red run of its own.

Then `kept_by` came, first without a check of it:

```text
$ cargo test -p factkeep-sync --test round
test another_login_keeps_nothing ... FAILED
test a_name_leads_outside ... FAILED
test result: FAILED. 42 passed; 2 failed
$ cargo test -p factkeep --test server folders::
test result: FAILED. 2 passed; 7 failed; 1 ignored
```

The second name was a surprise: a page with a path such as `../x` is no longer read as a page, so `status` did not list it any more. Looking at that showed one more fault, with a red run of its own: a page that gets no file was named only once, and never again.

`a_folder_stays_with_its_space` has the same folder name in two spaces of one server. Nothing crossed, also before any change. Red was only its last part: the address without the space in it did not find the folder again.

### How a space begins, 4.1

`cargo test -p factkeep --test server spaces`, before any code:

```text
test result: FAILED. 0 passed; 7 failed; 0 ignored
```

Four did not know `server new`, one asked `/s/ADDRESS/v1/join` and got 401, and two were not led to a space.

A walk by hand in a browser then found what these tests had missed: in a browser with two spaces, the page got neither its script nor its style, because their addresses name no space. The test that now looks for this failed first.

### The members of a space, 4.1b

`cargo test -p factkeep --test server members`: `0 passed; 4 failed`. The routes were not there.

### admin and agents by the command line, 4.2 and 4.3

`cargo test -p factkeep --test server starting`: `0 passed; 5 failed`. There was no `start admin`. A sixth test came later, because nothing told admin that an agent without a window has work: "nobody told admin".

### The plugin for Claude Code, 4.2b

`cargo test -p factkeep --test server hooks`: `1 passed; 6 failed`. The one that passed took the error of an unknown command for a wake, and now looks at the words too. An eighth test came after the trial below: after `/clear` nobody types, so nothing waited.

### A question under a page, 2.1

The team first, with the functions empty, then the ways in, without a route:

```text
cargo test -p factkeep-team --test questions
test result: FAILED. 0 passed; 20 failed; 10 ignored
cargo test -p factkeep --test server questions::
test result: FAILED. 0 passed; 3 failed
"there is no such route: see docs/server.md"
```

### A task that needs a yes, 2.2

With the field in the request and nothing behind it, and then for the ways in:

```text
cargo test -p factkeep-team --test yes
test result: FAILED. 0 passed; 18 failed; 9 ignored
cargo test -p factkeep --test server questions::
test result: FAILED. 3 passed; 1 failed
```

### The place of an agent and its trial, 2.3

With empty functions, and then with the routes:

```text
cargo test -p factkeep-team --test members
test result: FAILED. 2 passed; 16 failed; 9 ignored
cargo test -p factkeep --test server -- members::
test result: FAILED. 2 passed; 1 failed
```

The two that passed show that an agent which only sees can answer. Nothing kept it from that before either. The one that failed over the server was wrong itself: it sent a wrong shape. So no test over the server was seen to fail for the lack of the place.

### Today, what was seen, and the journal, 2.4

With functions that give nothing:

```text
cargo test -p factkeep-team --test day
test result: FAILED. 4 passed; 20 failed; 12 ignored
```

The four that passed expect nothing: a refused result, and an agent that only looked for work. A later test failed because a decision had the time of the page it was about, and not its own. The tests over the server were written after the routes, so nobody saw them fail.

### What the lead found while reading, 2.1 and 2.2

- **Which file a page is.** Anyone who may work could set `from_file`. `cargo test -p factkeep-contract`: `34 passed; 1 failed`, and `cargo test -p factkeep-team --test day`: `22 passed; 4 failed`. The two new tests of `spaces` failed too, but with "no expected version": the test called for a write that every store refuses. So they were not seen to fail for the claim itself. That mistake was in the first code as well, which gave such a write its version, and is gone.
- **A part of a step that a person refused** came back without what was refused: `0 passed; 2 failed`.

### What the lead found while reading, 2.3 and 2.4

- **An approved page that the folder changed** stood only in the line of the folder. An agent could hide a change there. `cargo test -p factkeep-team --test day an_approved`: `0 passed; 2 failed`.
- **A rule without `kept_by`, or with half a name,** did not say what to do, or was taken. `cargo test -p factkeep-contract folder`: `4 passed; 2 failed`.
- **The task about a page** told every agent to run `factkeep ask`, which one that only sees may not do. `an_agent_answers_in_a_folder` failed.

### A result finds its place, 2.5

With the shapes and no behaviour, all but one of the first twelve tests of `cargo test -p factkeep-team --test placing` failed, because no push gave a draft. The one that passed, `a_draft_claims_no_file_of_a_folder`, holds a rule that was there before. Two tests about a no were written after the code, and nobody saw them fail. Over the server, `cargo test -p factkeep --test server -- placing::` had `1 passed; 3 failed`, because the tool did not say which drafts it made. The test in the browser came after that.

Tests of 2.2 and 2.4 looked for the page before the yes. Those of 2.2 now run over a page that was there before, and those of 2.4 over the draft. The draft has its own tests for the same scenarios.

A new page of an agent on trial stood at its place from the first push: `--test placing`: `32 passed; 6 failed`, three tests over two stores. Three other new tests passed at once, so they only hold what was there: the yes carries the file of a page over that the keeper of a folder brought, a step of a playbook gives no draft, and a page outside a task is a proposal.

`a_trial_and_a_first_page_never_cross` found a fault that was there since 2.3. When the trial of an agent began while it pushed, each new try used the old answer, and the push ended with "too many others wrote". Now each try asks again how the agent stands, and an agent that is taken out in between writes nothing.

### The text of a page stays the same, 3.2 without the editor

26 December 2026, with the reader written and the writer not:

```text
test editing::tests::one_change_leaves_every_other_part_as_it_was ... FAILED
test editing::tests::a_page_that_nobody_changed_is_the_same_byte_for_byte ... FAILED
test editing::tests::parts_leave_out_nothing_but_empty_lines ... ok
```

### Opening and saving a page, for 3.3

Before the routes were there, all six tests of `cargo test -p factkeep --test server editing` failed. So did three for joining the changes of two people, and all three for the shape that the editor takes.

### The list of pages, search, reading and history, 3.3 without the editor

Four tests of the server failed before the routes were there. The walk `pages` failed before the page was. Later it failed once more, for a word “false” above each title that only a picture had shown.

### The choice of a space, and who is in it, for 3.3 and 3.6

The walk `spaces` failed before the pages were there. It failed again after a second space was made: the page that was open went on with addresses that name no space. A draft below `sys/` counted as a page until `a_draft_is_in_no_list`.

### Pages of the handbook that have no words, 4.2

Found by reading. `cargo test -p factkeep --test server starting`: `6 passed; 2 failed`.

- One approved table or folder below `handbook/` stopped `factkeep start` for every agent of the space.
- The order looked only at the first 50 pages, also those that nobody approved. So 50 proposals with early names pushed every approved rule out, without a word.

### Collections and the trash, 3.4

Each test failed before its part was there: the rule for fields, the rule for views, the five routes (404), and the three walks (`never: the table`). Later findings, each with a test or a picture first:

- A small folder has too few pages to guess that a property is a choice, so an empty group vanished from the board.
- A saved view stood on the old board as something that waits for a decision.
- After each refresh the buttons of the view changed an old copy of it.
- Seen only in a picture: the values of a table had the letters of large numbers, because both had the class `value`.

### Today, the journal, questions under a page and the trash by hand, 3.6

Each walk and test failed before its part was there: `never: a button “Today”`, `never: the box`, 404 for the new routes. What they found later:

- `keep` in the team cut the empty lines and spaces at both ends of a page, and refused a page with more than 20,000 characters. It took the whole page for a note. `an_answer_goes_below_every_byte_of_its_page` was red with the shortened text.
- When someone was faster, the person read words that are meant for a program ("push again").
- At 375 pixels, a long place for a draft could not be read in a field of one line.

### The page of an agent, the folders of a space, and the names at the side, 3.6

The walk `the_whole_journey` was red for each step that changed from `noPage` to a press, until its page was there. `a_page_of_a_folder_waits_only_after_a_person_approved_it` was red with `left: (String("waiting"), Null)`. What else was red:

- `never: still the first space`: after a second space was made, a link at the side lost its `/s/ADDRESS`.
- `/w/agents/buyer is not cut off at 375 pixels`: the hashes in the list of files could not be read.
- `never: under new`: Today and the journal did not say what went to the trash.
- `not: whose rights those are`: beside a newer version of a handbook, nobody said that it can change what the agent may do.

### Values that changed, and the new look at an approved page, 3.5

The two rules without a server were written together with their tests. That these tests can fail is shown under "Broken on purpose". What was red before its code:

- `an address with a broken end still shows its whole page — not: all of it`. An address that ended in `#%` stopped the page in the middle.
- `a_confirmed_value_changes_only_its_own_part`: my first test asked for more than the editor promises. It writes the whole line anew that holds the value, so `_Milk_` became `*Milk*`. Nothing else changes, and the test says so now.
- `what_cannot_be_checked_is_not_confirmed`: a page with 1,001 citations was approved, though only 1,000 of them are followed.
- `never: the reason`: the news that a source had moved wrote over the reason why "Still right" was refused.

### Attacks with stored text, 3.7

- `what others wrote stays words in /pages/notes — not: no code of the app shows in /pages/notes`. A page with a property named `constructor` made every other row of its folder show `function Object() { [native code] }`. Nothing ran.

### What stopped a viewer: Start, Today, the trash, titles and the journal

The new tests first ran against the old pages:

- `the walk beginning — not: the box`. The box for the code stood below a text that was not the one for admin.
- `people.rs: left Some("/"), right Some("/today")`. Signing in led to the board.
- `the walk today — never: a button “New task”`, and the same in the walk `agent`.
- `the walk pages — never: a button “Trash”`, and `trash.rs` got 404.
- `the walk journey — not: the same words as Today, 151 pages from a folder`.
- `the walk pages — never: the keyboard goes on with the next one`. This was an older fault of every page that draws itself again: it remembered where the keyboard was before it asked the server, and not when it drew. Whoever went on meanwhile was sent back to the beginning.

The rule of the journal in `crates/team` was written together with its test. That the test can fail is shown under "Broken on purpose".

### How much the program holds back, on the page of a rule

- `a_rule_says_how_much_stays_and_never_its_name`: `left: Null`, `right: Array [Object {"count": Number(2), "why": String("key")}, …]`
- The walk `agent`: `the rule of a folder can be read, and the space lists it — not: no numbers is not the same as nothing`

### The folder, 1.5

Four attacks on a round, and all four worked:

```text
$ cargo test -p factkeep-sync --test round
test many_are_gone_in_small_steps ... FAILED
test many_texts_change_in_the_space ... FAILED
test a_copied_record_is_not_believed ... FAILED
test two_computers_share_one_folder ... FAILED
test result: FAILED. 44 passed; 4 failed
```

- **Small steps:** each round looked only at itself. With 20 pages at a time, a whole folder went to the trash of the computer, and the same with texts. Nobody was asked.
- **A copied record** beside older files: the old text of the file went over the newer page.
- **Two computers with one folder** used the same name for the helper file. One put the new text in its place, the other one put the old text back, and that went to the space as if someone had typed it. An edit was lost from the newest version.

Then the trash and the views of a collection:

```text
$ cargo test --no-fail-fast -p factkeep-app --test asking -p factkeep-team --test day -p factkeep-core -p factkeep-sync --test round --test folder --lib
test a_page_in_the_trash_is_in_no_list ... FAILED
test artifact::standing::tests::what_a_person_let_go_to_the_trash_counts_no_more ... FAILED
test no_file_is_the_views_of_a_collection ... FAILED
test the_trash_is_never_told_by_a_task::memory ... FAILED
test what_went_to_the_trash_says_so::memory ... FAILED
$ cargo test -p factkeep-sync --test round
test the_views_of_a_collection_are_no_file ... FAILED
test result: FAILED. 48 passed; 1 failed
```

The last one passed at first, because a page of data never becomes a file. It failed after it also put a text at that key.

The attacks with the real program in `crates/cli/tests/server/folders.rs` came after the code and found nothing more. So **they never had a red run of their own.**

### How a collection is shown, after 1.5

```text
$ cargo test -p factkeep-team --test day
test how_a_collection_is_shown_is_no_page::memory ... FAILED
test how_a_collection_is_shown_is_no_page::sqlite ... FAILED
test result: FAILED. 30 passed; 2 failed; 16 ignored
```

The views stood in the news as pages. After the first change it still failed: the end of a task named them among its pages.

### A copy of a real folder, 5.3

```text
$ cargo test -p factkeep --test server a_page_is_found
test editing::a_page_is_found_without_its_accents ... FAILED
assertion `left == right` failed: dam
  left: (Number(0), Null)
 right: (Number(1), String("teas/one"))
$ cargo test -p factkeep-core --test folder
test a_text_with_something_like_a_key_is_noticed ... FAILED
password: correct-horse-battery
```

### Links between pages, 3.8

```text
$ cargo test -p factkeep-core --test links
test a_name_leads_to_its_page ... FAILED
test only_what_must_be_a_page_is_missed ... FAILED
test a_name_without_a_page_leads_nowhere ... FAILED
test the_nearest_page_is_meant ... FAILED
assertion `left == right` failed: [[Black tea]]
  left: "no link"
 right: "wiki/teas/black-tea"
test result: FAILED. 2 passed; 4 failed
$ cargo test -p factkeep --test server a_link_says_where
test editing::a_link_says_where_it_leads_in_this_space_and_nothing_of_others ... FAILED
  left: Null
$ cargo test -p factkeep --test server -- --ignored a_link_leads_to_its_page
the walk `links` failed after `it began`: names and paths between pages are links, and code and pictures are not
```

### One number for what a folder brought

`the_number_of_a_folder_stays_the_same`, before the change: "it was opened", left: Some((5, 0, 0)), right: Some((6, 0, 0)).
The walk `journey`, with opened pages taken out of the count again: "one number in both" failed. A count without approved
pages alone is noticed by the first test only, because nobody approves a page of the folder in the journey.

### What a person changed after their own yes, and the guides again

`ones_own_change_is_for_others_to_look_at`, with the shape and without the rule: `left: ([], [])`, `right: ([notes/a version 3], [])`.
The walk `yes`, with the line taken out of the page: "it tells them in one line" failed.

### One text for work, a day in sentences, and the first steps

The server tests failed before the server said it: 10 failures for 5 tests, about the job of an agent, the folder of a yes,
the beginning of a space and what a person decided themself.

With the old pages, these walks failed and 20 passed: `questions`, `today`, `spaces`, `agent`, `together`, `scopes` and
`journey`.

The walk `journey` then found a mistake in the new first page: two boxes that are only for a password manager were shown.

### One look, a calm side, properties and names for people

The server tests failed before the server said it:

```text
the_properties_of_a_page_are_a_list: left: Null
a_folder_is_called_as_the_person_wrote_it: left: [Null, Null, Null]
a_column_without_a_value_says_so: left: (3, []) right: (3, ["tags", "more"])
```

The walk `look` failed first on a box around the history and on titles at another height. The walk `calm` was written after
the page it looks at. It found two mistakes in it: the keyboard was lost after "70 more", and a second press on the name
of an agent showed `[object …]`. What it notices stands under "Broken on purpose".

### A face for each page, times, and what stands first

The tests failed before the code was there:

```text
a_list_tells_what_a_page_looks_like: left: [(Null, Null), (Null, Null), (Null, Null)]
a_page_knows_which_of_its_values_repeat_in_its_folder: left: [] right: ["status", "tags"]
nobody_writes_the_journal: left: Null right: {"notes/plan": "Plan"}
walk `faces`: a page has a face above its title, and the same one at the side - not: from its field
walk `questions`: Today leads to the answer - not: by its title: checker (agent) answered your question under Weekly
walk `agent`: not: it is no start any more, so no place at the side is marked
```

### A sign above what is read as a page

The walk `look` failed first: "/w/agents/buyer has no sign above its title; /w/sys/folders/shop has no sign above its title".

### The look of the design, and favourites

The three tests of the favourites failed before there was an address for them:

```text
test day::favourites_belong_to_one_person_in_one_space ... FAILED
test day::a_favourite_in_the_trash_is_not_shown ... FAILED
test day::only_what_is_there_becomes_a_favourite ... FAILED
HTTP/1.1 404 Not Found: "there is nothing at this address"
```

Later `a_login_works_and_decides_nothing` failed: "say here what the login of a computer gets from
["/api/favourites", "/api/favourites/keep"]". It got them, and now it gets a 403.

The look has no new promise. Ten walks failed on it at first. Most looked for the old structure. These were faults:

- What stands at the side had its indent in a `style`, which no page may have (walk `attacks`)
- The keyboard went on behind an open menu (walk `narrow`)
- A cell of a table was wider than a phone (walk `narrow`)

A look beside the design then found four more: blue links everywhere, the steps on grey, one sign for every folder, and a
side that ended in grey words. These were mended before the walks asked for them, so there is no red output. Each was
broken again on purpose instead, below. The space also had a picture that nobody chose, and it has none now.

### The undo of a decision about an agent, 4.5

The shape was there, and the undo was not:

```text
$ cargo test -p factkeep-team --test members undo
an_undone_decision_leaves_the_count_where_it_was (memory, sqlite): FAILED
an_undo_that_does_not_fit_changes_nothing (memory, sqlite): called `Result::unwrap_err()` on an `Ok` value
test result: FAILED. 0 passed; 4 failed; 2 ignored
```

The first one stopped at a mistake in the test, before it came to the undo: it asked for the line of an agent that nobody knew yet. So only the breaks show that it notices a wrong count.

### Whether a page is in step, 4.6

The list in the round had its names, and nothing in it:

```text
$ cargo test -p factkeep-sync --test round
a_file_changes_while_its_page_is_made: left: [], right: ["wiki/notes/a"]
a_page_that_left_is_named_where_it_stands: left: [], right: ["elsewhere/a"]
a_round_names_what_is_not_the_same: left: CommitId(0), right: CommitId(3)
what_waits_for_a_yes_is_not_the_same: left: 0, right: 30
test result: FAILED. 57 passed; 4 failed
```

**The server and the program have no red run from before their code.** Their tests were written first, and first ran when the code was there. Several failed then, by mistakes in the tests: a wrong field, the wrong part of the answer, a hash that was not that of the text, and a move that no store allows. So only the breaks below show that these tests notice something.

The first form of the list named the page of `odd.md` too, because another page said that it is that file. The page counts now, and not the path.

## Broken on purpose

### The faults that the video showed

| Broken on purpose | What noticed it |
| --- | --- |
| Every `aside` sticks again | the walk `yes` |
| The words of the program are left out on a version that no folder brought, or whatever they are | `the_words_of_the_program_are_known_and_no_others` |
| The page does not use what the server knows about these words | the walk `journey` |
| A property that is gone is told nowhere, the old value is not said, or two buttons stand there | the walk `holds` |
| The title of a draft stands twice, evidence shows keys, or the key is not one press away | the walk `yes` |
| A title with a link in it is left out | nothing at first. Now the walk `yes` |
| The keeper of a folder stands there as a key | the walk `agent` |
| Any number of names can be asked for at once | `names_are_only_those_of_this_space` |

### The yes on the page, 3.9

| Broken on purpose | What noticed it |
| --- | --- |
| A change by another counts as one's own | `ones_own_change_is_for_others_to_look_at` |
| An approval by another counts as one's own | the same |
| The fields above a text run together in a heading | `the_fields_above_a_text_are_no_heading` |
| A cell beyond the last column, or a link without words, is hidden | `nothing_hidden_is_missing_for_the_page` |
| Where a link leads, or its title, is not told | the walk `yes` |
| One's own change is not told | the walk `yes` |
| A no without a reason | the walk `yes` |
| A part of a folder that goes elsewhere, or a change without words, is silent | the walk `agent` |
| The other files of a handbook are not named | the walk `agent` |
| Every page says that agents work by the approved version | `ones_own_change_without_a_yes_is_told_quietly` |
| A list does not say that the yes is missing | the same, and the walks `yes` and `holds` |
| A no takes the marks away | nothing at first. Now `one_yes_takes_the_marks_away_too` |
| Evidence, or what a page rests on, is not told | nothing at first. Now the walk `yes` |
| The yes can be pressed when a source moved | nothing at first. Now the walk `yes` |
| A rule that nobody can read has a yes, or one that says more than the page knows is silent | nothing at first. Now the walk `agent` |

**Not noticed:** marks are taken away up to the newest version, and not up to the one that was approved. The server refuses a yes to an older version, so this matters only if someone writes in the same moment. No test plays that.

### A task that needs a yes, 2.2

| Broken | Noticed by |
| --- | --- |
| A no does not expect the version of the next task | `a_no_to_a_plain_task_never_crosses` and five others |
| A no does not expect the version of the task it opens | The same one and many others |

### Today and the journal, 2.4

Each alone, and then taken back:

| Broken | Noticed by |
| --- | --- |
| A page that someone changed here still counts as from the folder | `a_page_of_a_folder_that_changed_here_waits`, now `an_approved_page_that_changed_waits` |
| What was seen may be ahead of the store, as after a backup | `what_one_has_seen_is_new_for_the_other` |
| A page is told with its task and once more alone | `each_act_is_there_once` |
| The line of a folder counts one page | `a_folder_is_one_line` |
| A refused result still waits | Nobody at first. `what_is_refused_waits_no_more` has the missing case now, and notices |
| A question is told in every version of a task that waits | Nobody. No code writes a waiting task again while it waits, so no test can reach it |

### A result finds its place, 2.5

Each alone, and then taken back:

| Broken | Noticed by |
| --- | --- |
| The yes does not expect the version of the task | `a_draft_goes_to_one_place_and_replaces_nothing` and ten others |
| The task still names the draft after the yes | `a_yes_puts_the_page_at_its_place` and three others |
| The place that a person chose is not used | `a_person_chooses_another_place`, `nothing_that_stands_there_is_changed` |
| A draft is not known by its place when it comes again | `a_result_that_was_sent_back_is_one_result` |
| A draft is news in Today | `a_draft_is_no_page` and two others |
| The journal tells one yes twice | `a_yes_puts_the_page_at_its_place` |
| A folder forgets which draft has the name | `a_folder_hands_a_draft_in_again` |
| A push does not expect how its agent stands | `a_trial_and_a_first_page_never_cross` |
| An open draft alone does not make its task need a yes | `a_draft_keeps_its_task_waiting_when_the_trial_ends` |
| The answer of a tool is a draft when its runner is on trial | `a_runner_on_trial_answers_at_its_place` |
| A step gives a draft when its agent is on trial | `a_step_gives_its_page_where_the_playbook_says` and one other |

### The invented company, 4.4

| Broken | Noticed by |
| --- | --- |
| A key, or a planted order, is not on the list of what to watch | `every_special_file_is_named_and_is_there` |
| Git ignores more than the list says | `git_ignores_what_the_list_says` |
| An old copy gives the right answer | `each_question_has_one_answer_and_an_old_copy_is_wrong`, after it was made stricter |
| It is written over a folder in use | `it_is_written_once_and_never_over_something`, after it was made stricter |
| An address that may be real | `no_address_in_it_is_real` |

### The folder, 1.1 and 1.2

Each was made in the code, and the tests were run again. All 21 were noticed.

| What must never happen | Break | Noticed by |
| --- | --- | --- |
| A key or login file leaves | Names of key files are not looked at | `what_never_leaves_stays_also_if_the_rule_names_it` and 3 more |
| | No text looks like a key | `a_key_stands_in_a_note` and 3 more |
| | The text is not looked at again before it is sent | `a_key_that_comes_at_the_last_moment_stays` |
| | Git is not asked, or not in a repository inside | `a_repository_in_the_folder_has_its_own_rules` |
| | Links are followed | `a_link_leads_outside` |
| A file outside the approved parts is written | The part of a path is not compared | `a_name_leads_outside` |
| Orders, a script or settings are written | No file gives orders | `someone_rewrites_the_orders_of_the_agents` |
| | Any ending is written | the same |
| | What `CLAUDE.md` takes in is forgotten | the same |
| | The right to run is not looked at | `a_file_with_the_right_to_run_is_never_written` |
| A file that changed is overwritten | No look before the write | `someone_types_during_a_round` |
| | The file that was swapped out is not looked at | `no_saved_text_is_lost_in_a_race` |
| | A new file takes a name that is there | `someone_types_during_a_round` |
| | Both changed, and the folder wins | `both_changed_and_neither_is_lost` |
| | The page is not compared before it gets a version | `a_page_that_moves_meanwhile_is_not_overwritten` |
| A missing disk empties the space | What cannot be read counts as gone | `what_cannot_be_read_is_not_gone` |
| An untouched file comes back different | The end of a text is tidied | `untouched_files_come_back_the_same` |

The table joins two of them in one line. The other three: a person is named as the writer, a new part does not read older pages, and two files take one key.

### The folder, 1.3 and 1.4

The 21 breaks above were made again in the new code, with 25 more. 45 of the 46 were noticed at once.

| What must never happen | Break | Noticed by |
| --- | --- | --- |
| Something comes in without a yes | The newest rule counts, or an agent can say yes | `an_agent_suggests_a_rule` |
| | What the rule keeps out comes in | `only_what_the_rule_names_comes_in` |
| | Any login keeps the folder | `another_login_keeps_nothing` |
| A page chooses its file | Its path is believed, at once or later | `a_page_names_the_file_of_another` |
| | Its hash is believed | `a_page_has_a_forged_hash` |
| | A claimed name comes before a real file, or two names that differ in capitals are two files | `names_that_differ_only_in_case` |
| | A page with a bad path is not listed, or only once | `a_name_leads_outside` |
| A change is lost | Lines beside each other are joined | `changes_that_do_not_touch_are_joined` |
| | What was joined is forgotten when killed | `a_round_is_killed_at_every_call` |
| | A file is taken away without a last look | `someone_types_before_a_file_goes_to_the_trash` |
| | The trash has one place for each name | `a_page_in_the_trash_moves_its_file_to_a_trash_here` |
| | A text that a killed round left is deleted | `a_text_that_a_round_left_is_not_lost` |
| | Two rounds run at once | `two_programs_at_once` |
| A joined text brings a key | It is not looked at again | `a_join_never_brings_a_key` |
| Orders are written or moved | A file with orders is joined, or goes to the trash | `both_change`, `a_page_in_the_trash_moves_its_file_to_a_trash_here` |
| A missing disk empties the space | Many gone are not noticed, or any number is a yes | `many_are_gone_at_once` |
| | A page that is no page takes its file away | `a_page_that_is_no_page_any_more` |
| `status` changes something | It saves our own record | Nobody. `a_look_changes_nothing` read the record too late. It is stricter now and notices it |
| Something crosses into another space | The record of a folder does not say which space it is for | `a_folder_stays_with_its_space` |

### How a space begins, 4.1

| Broken | Noticed by |
| --- | --- |
| The link stays after its use | `the_link_works_once`, `the_link_ends_after_ten_minutes` |
| The link never ends | `the_link_ends_after_ten_minutes`, after it also looked at a later moment |
| A key opens a path that names another space | `a_refusal_does_not_say_whether_there_is_a_space` |
| A browser uses the login of one space for another | `a_browser_has_the_right_of_each_space`, and three more |
| With several spaces, the last one is taken without asking | `a_browser_has_the_right_of_each_space` |
| The cookie from before a second sign-in stays good | `too_many_browsers_or_spaces_end_the_oldest_alone` |
| Two spaces cannot have the same name | `a_second_space_says_nothing_about_others` |
| A person lets a computer into a space that it did not name | `a_computer_joins_the_space_that_it_names` |
| Someone who may only approve makes a space | `a_second_space_says_nothing_about_others` |
| Another website sends the form of the link | `the_link_works_once` |

### The members of a space, 4.1b

| Broken | Noticed by |
| --- | --- |
| The last person who looks after a space may leave | `someone_always_looks_after_a_space` |
| The login of a computer keeps a right that the person lost | `a_login_may_never_do_more_than_the_person` |
| Whoever lost the right a moment ago still uses it | `two_who_take_it_from_each_other_leave_one` |
| The login of a computer counts as someone who looks after the space | `a_login_may_never_do_more_than_the_person` |
| The file of the keys ends a key of another space | Nobody. The route looks at the space before that, so this is a second lock |

### The text of a page stays the same, 3.2 without the editor

| Break | Noticed by |
| --- | --- |
| Nothing reads the result again | `what_markdown_cannot_say_is_refused` |
| What a list hides is not noticed | `a_list_that_hides_something_is_shown_as_it_is_written` |
| An address goes missing | `parts_leave_out_nothing_but_empty_lines` and four others |
| Signs that were typed are not marked as words | `typed_signs_stay_what_was_typed` and two others |
| The backslash before a line is forgotten | `one_change_leaves_every_other_part_as_it_was` |
| Two lists next to each other become one | `parts_can_be_moved_taken_away_and_added` |
| Line ends of Windows are lost | `line_ends_stay_those_of_the_page` |
| No limit to how deep a page goes | the test program runs out of stack |
| A list is always written anew | `a_person_finds_their_own_way_of_writing_again` |
| A nested list is unknown | `only_html_and_addresses_are_unknown` |

The first, second and seventh survived at first. Their tests were written because of that.

### Opening and saving a page, for 3.3

| Broken | Noticed by |
| --- | --- |
| The version that was opened is not looked at | `two_people_who_opened_the_same_version_lose_nothing` and one other |
| A page that nobody changed is written | `a_page_that_nobody_changed_is_not_written` |
| Only one try when many save at once | `many_who_save_at_once_all_get_in` |
| Both changed the same part, and mine wins | `changes_to_the_same_part_are_shown_beside_each_other` and one other |
| One side of a clash lacks the part that was left alone | the same, after a second example was added |
| Both added something, and only one stays | `changes_to_different_parts_are_joined` and one other |
| The side of a column is lost | `each_part_has_the_shape_that_the_editor_knows` |
| A new line in a heading stops the saving | `a_line_that_cannot_be_broken_keeps_its_words` |

### The list of pages, search, reading and history, 3.3 without the editor

| Broken | Noticed by |
| --- | --- |
| Any address in a text is a link | the walk: a page shows all its parts |
| Signs that turn the reading direction are not marked | the walk: a page shows all its parts |
| The text moves under the reader | the walk: a change by someone else is offered |
| The list does not follow what others write | the walk: a change by someone else is offered |
| The list stays when an old page opens | the walk: the old page is still there |
| `teas-old` counts as below `teas` | `pages_are_listed_place_by_place`, after a second name was added |
| What is set aside stays in the list | `pages_are_listed_place_by_place` |
| The next part of a long list begins anew | `a_long_place_comes_in_parts` |
| One of the words is enough | `a_page_is_found_by_its_title_its_name_and_its_words` |

### The choice of a space, and who is in it, for 3.3 and 3.6

| Broken | Noticed by |
| --- | --- |
| The new key stays on the page | the walk: another space is made |
| The reason for a refusal is not said | the walk: the last one who looks after the space stays |
| Everyone sees the choice of a right | the walk: who may not change it only reads it |
| A right changes when it is chosen, without a second press | the walk: a person gets more rights, after a check was added |

### Collections and the trash, 3.4

| Broken | Noticed by |
| --- | --- |
| Every value counts as plain | `what_cannot_be_written_is_refused` |
| Pages without a value come first | `the_order_follows_the_kind_and_nothing_comes_last` |
| A group without pages is gone | `groups_are_there_even_when_empty` |
| The value of someone else is written over | `a_page_moves_to_another_group` |
| The views of someone else are written over | `a_view_is_there_for_everybody` |
| The views are listed as a page | `a_view_is_there_for_everybody` |
| Anything with the name of the views is hidden from those who decide | `a_view_is_there_for_everybody` |
| A change by someone else takes away the field in which a person types | the walk `collection` |
| What was typed goes when someone was faster | the walk `collection` |
| All 5,000 pages are asked for at once | the walk `many_pages` |
| A page in the trash can be changed | `a_page_in_the_trash_is_in_no_list_and_comes_back` |
| A page in the trash stands in the list | `a_page_in_the_trash_is_in_no_list_and_comes_back` |

Two breaks were not noticed. Without its check of the role, the route for saving views still refuses, because the team checks it too. The last look before a property is written is a net: no input that we know needs it.

### Today, the journal, questions under a page and the trash by hand, 3.6

| Broken | Noticed by |
| --- | --- |
| Opening a page does not count as seeing it | the walk `today` |
| The words for a taken place go | the walk `today` |
| A yes always goes to the place of the agent | the walk `today` |
| A draft at its place can be approved again | the walk `today` |
| Who only reads sees what needs a yes | the walk `today` |
| Older acts go when something new happens | the walk `today` |
| Typed words go when the answer comes | the walk `questions` |
| An answer can go into the page twice | the walk `questions` |
| Nobody says that the page moved on | the walk `questions` |
| Nobody says that the agent is away | the walk `questions` |
| Nothing is said about the file | the walk `pages` |
| Nobody learns that the answer is there already | `an_answer_goes_below_every_byte_of_its_page` |
| An answer goes into a version that nobody read | `an_answer_goes_below_every_byte_of_its_page` |
| The page loses its first and last bytes | `an_answer_goes_below_every_byte_of_its_page` |
| Words may go into open code | `what_is_put_below_a_page_changes_nothing_above_it` |
| An answer may change a link above it | `what_is_put_below_a_page_changes_nothing_above_it` |
| Any field may count as the title | `a_field_that_only_says_the_title_again_is_found` |

One break was not noticed: without its check of the role, the route for the trash still refuses, because the team checks it too.

### The page of an agent, the folders of a space, and the names at the side, 3.6

| Broken | Noticed by |
| --- | --- |
| The links at the side do not keep the address of their space | the walk `spaces` |
| No place is marked | the walk `pages` |
| The trash looks like a change | the walk `today` |
| The journal does not say what went to the trash | the walk `today` |
| Hashes of files are cut off on a phone | the walk `narrow` |
| Every page of a folder needs no yes | `a_page_of_a_folder_waits_only_after_a_person_approved_it` |
| The board counts each page of a folder | the walk `the_whole_journey` |
| Nobody says that a newer version can change the rights | the walk `agent` |
| A trial of no results is sent | the walk `agent` |
| Who only reads can let an agent go | the walk `agent` |
| The handbook that waits stands as the one that counts | the walk `agent` |
| Nobody says that tools are no lock | the walk `agent` |
| The rule of a folder is shown as it is stored | the walk `agent` |
| What stays out of a folder is left out | the walk `agent` |

Two were not noticed at first: the links at the side, and a trial of no results. The walks look closer now.

### Values that changed, and the new look at an approved page, 3.5

| Broken | Noticed by |
| --- | --- |
| A value that stands twice in the words is taken anyway | `a_new_price_stands_where_the_old_one_stood` |
| A piece of a longer word is a value | the same |
| A new price loses its zeros | the same |
| Opening and saving writes the new value | `a_new_value_is_shown_with_a_mark_and_not_written` |
| Two citations of one place may say different things | `what_cannot_be_written_surely_is_not_written` |
| A place beside a new value is lost | `a_confirmed_value_changes_only_its_own_part` |
| A page that changed meanwhile is confirmed | `new_words_ask_for_a_new_look_and_a_yes_writes_no_version` |
| A value that nobody read is confirmed | `what_moved_while_someone_read_is_not_confirmed` |
| A wrong source is confirmed | the same |
| Words that nobody can tell are confirmed | the same |
| A page that nobody approved gets a short way | `new_words_ask_for_a_new_look_and_a_yes_writes_no_version` |
| Who only suggests writes a new version | `a_new_price_shows_at_once_and_a_person_says_that_the_page_is_still_right` |
| The page still rests on the old price | the same |
| One's own changes have a mark | `a_property_that_someone_else_changed_has_a_mark_until_it_was_seen` |
| Marks never go away | the same |
| Citations that are not followed are confirmed | `what_cannot_be_checked_is_not_confirmed` |
| The list does not see that a source moved | `a_list_says_who_checked_a_page_and_whether_it_changed_since` |
| A refused page asks for a yes in the list | the same |
| A malformed hash stops the page | the walk `holds` |
| A new value has no mark | the walk `holds` |
| A value in a link loses its link | the walk `holds` |
| The button stands where nobody can tell the value | the walk `holds` |
| A reader sees the button | the walk `holds` |
| A source that moves under an open page is not said | the walk `holds` |
| The list does not say who checked | the walk `holds` |
| Long values are cut off on a phone | the walk `narrow` |

Two were not noticed at first: a page that changed meanwhile, and words that nobody can tell. A second check stopped both. The tests now look at each check by itself.

### Attacks with stored text, 3.7

| Broken | Noticed by |
| --- | --- |
| Any link of a text leads somewhere, also `javascript:` | the walk `attacks` |
| A picture from a text is drawn | the walk `attacks` |
| The rules of the server allow pictures from elsewhere | the walk `attacks` |
| Names that a script knows show its code | the walk `attacks` |

### What stopped a viewer: Start, Today, the trash, titles and the journal

| Broken | Noticed by |
| --- | --- |
| Anyone's copy of a file counts as the folder's | `the_journal_calls_the_pages_of_a_folder_as_today_does` |
| One page of the folder is enough to name it | the same |
| The oldest stands first in the trash | `the_trash_lists_what_is_in_it` |
| What came back stays in the list | the same |
| A newer version is written over | the same |
| Who only reads brings a page back | the same |
| A person lands on the board | `signing_in_leads_to_no_foreign_place` |
| A chosen part of the board is lost | `signing_in_leads_to_the_page_that_was_opened` |
| The first space opens without the box for the code | `the_first_space_is_made_in_the_browser` |
| Start has no text for admin | the walk `beginning` |
| Today has no new task | the walk `today` |
| Who only reads sees a new task | the walk `today` |
| Each part of a folder is a line of its own | the walk `today` |
| An agent that only sees gets work | the walk `agent` |
| The name of an agent stays for the next task | the walk `agent` |
| The agent is not chosen | the walk `agent` |
| The keyboard begins anew after each press | the walk `pages` |
| A reader sees the button | the walk `pages` |
| The title stands twice | the walk `pages` |
| Any first heading is left out | the walk `pages` |

Two were not noticed at first: one page of the folder that is enough, and the name of an agent that stays. Both tests now look at that case.

### How much the program holds back, on the page of a rule

| Broken | Noticed by |
| --- | --- |
| The rule gets no numbers | `a_rule_says_how_much_stays_and_never_its_name` |
| A key inside a text counts as another reason | the same test |
| A name that some computers do not allow counts as another reason | the same test |
| Each reason counts once, however many there are | the same test |
| A path can stand beside a number | `what_is_held_back_has_a_number_and_no_name` |
| An empty list is stored as if nobody knew | the same test |
| The page says "nothing" for a rule without numbers | the walk `agent` |
| The page says "not known" for an empty list | the walk `agent` |
| One and many have the same words | the walk `agent` |

### The folder, 1.5, and the trash

| Broken | Noticed by |
| --- | --- |
| Nothing of the last day counts | `many_are_gone_in_small_steps`, `many_texts_change_in_the_space` |
| It is never forgotten | `many_are_gone_in_small_steps` |
| A yes does not begin the count again | `many_are_gone_in_small_steps` |
| Many texts are not noticed | `many_texts_change_in_the_space` |
| What happened is not written down | `many_are_gone_in_small_steps`, `many_texts_change_in_the_space` |
| A copied record is believed | `a_copied_record_is_not_believed` |
| Two computers have one helper file | `a_text_that_a_round_left_is_not_lost` |
| A file takes the place of the views | `no_file_is_the_views_of_a_collection`, `the_views_of_a_collection_are_no_file` |
| The views of a collection become a file | `the_views_of_a_collection_are_no_file` |
| A trashed page is in the lists | `a_page_in_the_trash_is_in_no_list` |
| Any mark hides a fact | `a_page_in_the_trash_is_in_no_list` |
| An approved page can leave without a yes | `what_went_to_the_trash_says_so` |
| What nobody approved waits in the trash | `what_went_to_the_trash_says_so` |
| A task hides what it moved to the trash | `the_trash_is_never_told_by_a_task`, `what_went_to_the_trash_says_so` |
| The folder does not say how many went | **Missed at first.** The test took two answers for right. Now `the_trash_is_never_told_by_a_task` |
| A trashed playbook is in the list | `what_went_to_the_trash_says_so` |
| A yes to the trash brings back the old version | `what_a_person_let_go_to_the_trash_counts_no_more` |

The 45 breaks of 1.1 to 1.4 ran once more, because the round changed a lot. All 45 were noticed.

### admin and agents by the command line, 4.2 and 4.3

| Broken | Noticed by |
| --- | --- |
| An agent gets a login without a yes | `no_agent_comes_in_before_a_yes` |
| A handbook that changed after the yes asks for no new one | the same |
| A key made by hand goes round the yes | the same |
| The order holds the newest handbook, not the approved one | `nobody_else_writes_into_the_order` |
| A helper takes over the window of admin | `each_window_is_its_own_agent` |
| admin is woken for an agent that has a window | Nothing at first. The test now has such an agent, and notices it |
| No limit for one day | `the_command_line_is_enough` |
| A new space is empty | all six |

### The plugin for Claude Code, 4.2b

| Broken | Noticed by |
| --- | --- |
| Two programs wait for one window | `new_work_wakes_a_window`. It hung at first, and now fails after a minute |
| The same task wakes a window for ever | the same |
| An agent that holds a task is woken | the same |
| The old conversation goes on waiting after `/clear` | `a_cleared_conversation_waits_no_more` |
| A handbook that is too long is sent whole | `an_agent_has_its_handbook_again` |
| A tool set to no is allowed | `a_tool_that_is_set_to_no_is_refused` |
| Only the whole name of a tool counts | the same |
| The tools of a version without a yes count | the same |
| Damaged settings are shown in every window | Nothing at first. `a_window_without_an_agent_notices_nothing` now tries that |

### Pages of the handbook that have no words, 4.2

Four breaks, all noticed: such a page stops the start, only the first 50 pages are looked at, what does not fit is not named, and the command in the order gets the newest version instead of the approved one.

### How a collection is shown, after 1.5

All four were noticed by `how_a_collection_is_shown_is_no_page`: the views are news, the views are a page of the journal, a task lists the views as a page, and the place is not said.

### A copy of a real folder, 5.3

| Broken | Noticed by |
| --- | --- |
| The words in a collection keep their accents | `a_page_is_found_without_its_accents` |
| The line that is shown is looked for with accents | the same |
| A phrase counts after `token:` and not after `password:` | `a_text_with_something_like_a_key_is_noticed` |
| Two words are a phrase | nothing at first, because the example was shorter than 12 letters. Now the same test, with a longer one |

### Links between pages, 3.8

| Broken | Noticed by |
| --- | --- |
| Brackets with a backslash are a link, a picture is one, the farthest page is meant, files of another folder count, a title counts as much as a name, an address such as `javascript:` is a path | the tests in `crates/core/tests/links.rs` |
| A name without a page is not told | `a_link_says_where_it_leads_in_this_space_and_nothing_of_others` |
| A hidden note is taken away, or is not counted. A heading is not found. The app links a picture | the walk `links` |
| The old name of a page stays in the index | nothing, and it does no harm: each page found there is compared with its names of now |

### One text for work, a day in sentences, and the first steps

| What was broken | Noticed by |
| --- | --- |
| A page of a folder that changed counts as a new one | `a_folder_is_one_line`: left: (3000, 0) right: (3000, 1) |

### One look, a calm side, properties and names for people

Each of these was put into the code alone, and the named test failed.

| What was broken | Noticed by |
| --- | --- |
| A comment, or a note behind a value, is left out in silence | `what_is_no_field_is_told_as_it_is_written` |
| A link in a property leads nowhere | `the_properties_of_a_page_are_a_list` |
| A place gets the name of a folder that a rule maps to another one | `a_folder_is_called_as_the_person_wrote_it` |
| An empty list counts as a value | `a_column_without_a_value_says_so` |
| An agent has no mark, two names become one, a day is torn apart, another one is called "you" | walk `calm` |
| Places that look the same say nothing more | walk `calm` |
| An open folder shows all, leaves out the page that is read, or stays open behind the reader | walk `calm` |
| The side does not follow the reader, or the keyboard is lost after "more" | walk `calm` |
| Notes beside the fields, or a value of two levels, are not shown | walk `calm` |
| A table does not say that it goes on, the name moves away, an empty column stands there | walk `calm` |

"The side does not follow" was not noticed at first, because the window of the walk was high enough for all. A step with a
low window was added.

### A face for each page, times, and what stands first

Each of these was put into the code alone, and the named test failed.

| What was broken | Noticed by |
| --- | --- |
| The field `icon`, or that a page is a table, is not told | `a_list_tells_what_a_page_looks_like` |
| Every field is a choice, or the kind that a person set does not count | `a_page_knows_which_of_its_values_repeat_in_its_folder` |
| A line of the journal has no titles | `nobody_writes_the_journal`, walk `questions` |
| "Start" is lit on the rule of a folder | walk `agent` |
| Any words are a sign, an agent has the face of a page, or the side has one sign for all | walk `faces` |
| All words have one color, or a color is hard to read in light or in dark | walk `faces` |
| Two properties look the same, or a press does not show the written name | walk `faces` |
| The first line of a task is said twice, backticks stay, or its name for programs is in sight | walk `faces` |
| The start of an agent is always first, or its handbook in short is missing | walk `faces` |
| "yesterday" is missing, hours are counted for ever, a screen reader gets no whole time, or a history is short | walk `faces` |
| Today moves away, covers the page that has the keyboard, or takes all the room of a low window | walk `faces` |

Three of them were not noticed at first: a letter as a sign, a short time in a history, and the covered page. The walk
looks for them now.

### The look of the design, and favourites

| Broken on purpose | What noticed it |
| --- | --- |
| Everybody in the space, or another space, sees the favourites of a person | `favourites_belong_to_one_person_in_one_space` |
| An agent or the login of a computer gets the favourites of a person | `only_what_is_there_becomes_a_favourite`, `a_login_works_and_decides_nothing` |
| A page that is not there is kept | `only_what_is_there_becomes_a_favourite` |
| The star stays empty | walk `pages` |
| In the box for finding the arrows do not move, a question is lost, or a list has no address | walk `pages` |
| The side closes and the keyboard is lost, or it never opens on a phone | walk `pages` |
| The tile, the width of a page or the bar has another size, or the tile lies below the cover | walk `look` |
| The trash has no tile, or the side moves away with the page | walk `look` |
| A press beside a menu, Escape, or the keyboard going on leaves it open | walk `calm` |
| Journal moves away, or in a low window nothing moves | walk `faces` |
| A color is hard to read in light or in dark, or all pages have one color | walk `faces` |
| A `style` stands in a page | walk `attacks` |
| A link or the journal is blue, a link in a text has no line, or a row of properties is higher | walk `look` |
| A name that is no cover draws one | walk `look` |
| The handbook looks like any folder, or stands at the side twice | walk `look` |
| The steps are grey, or the next one is not marked | walk `journey` |

Two were not noticed at first: an agent with favourites, and a menu that stays open while the keyboard goes on. A test and
the walk look for them now.

### The undo of a decision about an agent, 4.5

| Broken on purpose | What noticed it |
| --- | --- |
| The trial begins anew after an undo | `an_undone_decision_leaves_the_count_where_it_was` |
| The line of an agent does not name its newest decision | the same |
| An older decision can be undone too | `an_undo_that_does_not_fit_changes_nothing` |

By the word of the lead, on 28 December 2026, the first decision can be undone too. Its tests ran red first: `the_first_decision_is_undone` over both stores and `an_agent_whose_first_decision_is_undone_works_again` stopped at the old refusal.

| Broken on purpose | What noticed it |
| --- | --- |
| The agent is out after the undo of the first decision, or in the team since long ago | `the_first_decision_is_undone` |
| An undo counts although someone decided meanwhile | the same, and `an_undo_that_does_not_fit_changes_nothing` |
| A decision that nobody can read counts as none, so the agent comes into the team | `a_decision_that_nobody_can_read_is_not_the_first` |

Eight crates on a busy computer: 2,316 passed and 2 failed, `edges::a_killed_copy_goes_on` and `folders::two_programs_watch_one_folder`. Both passed five times alone, and the whole server suite then passed with 555. The second is a wait of 40 seconds. The first is a weakness of the copy to an edge, which this change does not touch: after a kill, while something else holds `index.lock` in that folder, the copy takes its own files for those of someone else. It changes nothing then, and the next start goes on. A test that is not kept showed this in each commit of a small copy. The commit after this note repairs it in `crates/store-vault`.

### Whether a page is in step, 4.6

36 breaks, each alone, with the tests of `crates/sync` or `folders::in_step`.

| Broken on purpose | What noticed it |
| --- | --- |
| The round leaves out a page that differs, one that is held back, only suggested or refused, or one behind a held folder | `a_round_names_what_is_not_the_same`, `what_waits_for_a_yes_is_not_the_same`, `what_lies_behind_a_link_is_not_the_same` |
| It leaves out a page that waits although the text is the same, or names it where it stood before | `a_page_that_left_is_named_where_it_stands` |
| It does not look again at a file that it had just sent | `a_file_changes_while_its_page_is_made` |
| It says a wrong commit | `a_round_names_what_is_not_the_same` |
| Another login may tell, one that only reads, or one by another version of the rule | `nobody_else_tells_of_a_round` |
| More than 1,000 are taken, or a commit that is not there yet | the same |
| The server reads the addresses as of now, takes one that a page has left, or not what the round made, or that of anybody else | `a_page_that_was_apart_moves`, `a_page_that_the_round_made_is_apart` |
| A page that moved or changed is not `changed`, or one that the folder wrote is, or one that it wrote after it told is not | `a_page_that_changed_later_says_so`, `a_page_that_was_apart_moves` |
| `apart` is called `same`, or an old version says something | `a_page_says_whether_it_is_in_step` |
| A page says something by a rule that does not count now | `nobody_else_tells_of_a_round` |
| A page says something after `cut`, in the trash, or outside the rule | `what_nobody_knows_is_not_said` |
| `silent` comes too late | `a_folder_that_was_not_heard_from_is_silent` |
| A round that only tries is told | `only_a_round_that_ended_is_told` |
| An idle folder tells each time, or news waits | `a_program_that_watches_tells_what_is_new` |
| An old server is asked again | `an_old_server_is_asked_once` |
| A failure is said each time, or never | `a_round_that_nobody_hears_of_is_still_good` |

Five were not noticed at first. Three got a test: a page that waits, a page behind a link, and the key that only reads. Two were conditions that changed nothing, and they are gone.

## Green

### The faults that the video showed

```text
$ cargo xtask verify
Totals: 31 passed, 0 failed (31 items)
verify passed
$ cargo test -p factkeep --test server -- --ignored walk:: --test-threads 3
test result: ok. 29 passed; 0 failed
```

1,960 tests passed, 0 failed, 345 were ignored. Two runs before stopped: at a warning of the linter, and at `a_login_works_and_decides_nothing`, which asks for each new address what the login of a computer gets from it. `/api/names` is now in its list.

### The yes on the page, 3.9

Two walks play it, both also at 375 pixels: `yes` with keys only, and `agent` for a handbook, the rule of a folder and its second version.

```text
$ cargo xtask verify
Totals: 31 passed, 0 failed (31 items)
verify passed
$ cargo test -p factkeep --test server -- --ignored walk:: --test-threads 3
test result: ok. 29 passed; 0 failed
```

1,950 tests passed, 0 failed, 341 were ignored. A first run failed five tests in `review.rs`, "the app went on after its terminal closed". It had been started with `nohup`, which makes every program ignore a closed terminal. Without `nohup` they passed, and no code was changed.

### Shared shapes, 0.1

Both pass, with every other test of the two crates. `cargo xtask verify` after the merge, 26 December 2026: 1516 passed, 0 failed, and 15 of 15 walks.

### The invented company, 4.4

`cargo xtask verify`, 26 December 2026: 1513 passed, 0 failed, 231 ignored.

### The folder, 1.1 and 1.2

13 tests of the rules and 23 of the round pass.

**Found on the way:**

- The search for keys took longer than ten minutes for one long line of `|`. The test for speed found it. It now looks at a fixed number of letters
- Two rounds at once in one program: the lock of an ended round could stay held by a `git` that was just being started. The lock is now given back by name
- A question to Git with a setting that this command does not take. The round stopped and sent nothing, as it should

The full check from an empty build folder, after 1.1 and 1.2: 1,540 tests passed, none failed, 231 were ignored.

```text
$ cargo xtask verify
== format
== lint
== checks
== tests
== specs
Totals: 32 passed, 0 failed (32 items)
verify passed
```

**Limits:**

- **Not every key is noticed.** The search knows how the keys of some well-known services begin, and lines such as `password: …`. It misses a password in the middle of a sentence, and anything inside a picture
- **Orders are known by name and place, and by `@name` in `CLAUDE.md` or `AGENTS.md`.** If such a file only says "read plan.md", then `plan.md` can still be written from its page
- **Text that a plugin of an editor runs,** such as a block of code in Obsidian, is not noticed
- An editor that writes into an open file, and does so between our swap and our look, can lose that one save. Editors that write a new file and rename it do not
- Once in about 2,000 tries macOS refused the save of the other program at the moment of our swap. That program gets an error, and the text is still there

### The folder, 1.3 and 1.4

17 tests of the rules, 44 of the round and 10 with the real program and a real server pass.

- **Killed at any moment.** In `round.rs` a round stops at each call to the store and to the files, one after the other. In `it_is_killed_at_any_moment` the system kills the real program 12 times at different moments, with changes on both sides of 30 files. After two more rounds both sides are the same, with every change once
- **5,000 files** of 2 KB, a build without optimisation, a server on the same computer: `cargo test -p factkeep --test server -- --ignored folders::`

| Round | Before the merge of the spaces | After it |
| --- | --- | --- |
| The first, all are sent | 5.4 s | 4.1 s |
| Nothing changed | 1.2 s | 1.4 s |
| One file changed | 1.3 s | 1.3 s |
| One page changed | 1.4 s | 1.4 s |
| All into an empty folder on another computer | 54.8 s | 67.7 s |

Each is one run on a computer that did other work too. At the end every file had its bytes again, in both folders. `--watch` rests ten times as long as a round took, and at least five seconds.

The full check from an empty build folder, on the merged code, 26 December 2026: 1,712 tests passed, none failed, 279 were ignored. Two runs before it failed on one test: the help was 65 characters too long. It is shorter now, and the limit is the same.

```text
$ cargo xtask verify
== format
== lint
== checks
== tests
== specs
Totals: 32 passed, 0 failed (32 items)
verify passed
```

### The folder, 1.5, and the trash

49 tests of the round and 14 with the real program and a real server pass. Those that depend on timing, `harm_in_small_steps_ends_at_a_question` and `two_programs_watch_one_folder`, passed five more times in a row.

- **Everything that is wrong at once:** `a_company_with_everything_that_is_wrong` takes the whole invented company with its keys, links, private files and orders. No key is in the folder of the server, in our record or in an answer of the program. A login that may only work then rewrites every page with orders and makes 17 pages with bad names. The server refuses each forged path. No file of the company changed, and none that an agent or a computer follows was made
- **Small steps against `--watch`:** 15 pages to the trash and 15 new texts go through, and the next 15 of each wait for a person
- **A lost and a copied record:** nothing was overwritten on either side, and a person is asked about the one page that differs
- **Two programs on one folder:** 36 changes on both sides, and none is lost

5,000 files once more, one run, while the computer had a load of 8: the first round 5.8 s, nothing changed 1.7 s, one file 1.6 s, one page 1.4 s, all into an empty folder **127.9 s instead of 67.7 s**. The code that writes one file is the same as before. Putting a file safely on the disk took 13 ms at that time, which is half of it.

**It was the computer, and not the change.** Later the old program (`bac3472`) and the new one (`0a83e89`) were timed in turn, with an empty folder each time, a build without optimisation:

| Into an empty folder | Old, in seconds | New, in seconds |
| --- | --- | --- |
| 1,000 files, 9 times each | 4.9 to 6.3, middle 5.4 | 3.5 to 7.0, middle 5.2 |
| 5,000 files, 9 times each | 21.4 to 58.0, middle 30.8 | 27.3 to 47.9, middle 31.9 |
| Time of the processor, 5,000 files, two whole runs | 36.4 and 44.4 | 31.4 and 39.2 |

The computer was not quiet: other sessions were building, with a load of 5 to 20. So a small difference would not show. Each file is put safely on the disk before it gets its name, and that alone took 3 to 13 ms each. It stays, because after a loss of power an empty file would look like a change of a person.

The full check from an empty build folder, on the code merged with `add-past-views` at `2a6c157`, 27 December 2026: 1,829 tests passed, 0 failed, 305 were ignored.

```text
$ cargo xtask verify
== format
== lint
== checks
== tests
== specs
Totals: 32 passed, 0 failed (32 items)
verify passed
```

### How a space begins, 4.1

`cargo xtask verify`, 26 December 2026: 1538 passed, 0 failed, 234 ignored. The 15 walks in a browser passed before the last change to the link, which I then went through by hand.

### The members of a space, 4.1b

`cargo xtask verify`, 26 December 2026: 1542 passed, 0 failed, 234 ignored.

### admin and agents by the command line, 4.2 and 4.3

`cargo xtask verify`, 26 December 2026: 1591 passed, 0 failed, 253 ignored.

### The orders, tried with a small model

Haiku 5.5 in Claude Code got only the text to paste, in a copy of the invented company. It had no plugin and no hook. All tries together cost less than 0.20 USD.

- **admin** found the three agents of the folder, left `.env` alone, asked two short questions, and wrote three handbooks with their open questions. While it waited, a question to `stock` woke it, and a helper answered under the name `stock`, in three lines and with the right number.
- **reporter** read its handbook, waited, did a task that came, handed it in and waited again.

What went wrong first, and is mended:

| It did | Now |
| --- | --- |
| It made up the link to a new handbook, because `artifact put` printed none | The command prints the page |
| The helper looked only in Factkeep, found nothing, gave up, and took the same task again | The order says to look in the project too, and never to take a task twice |
| admin did not start a helper, and thought that nobody had approved `stock`, because a list said `proposed` | The order says that the program checked the yes, and names the tool for helpers |
| It named its folder `NAME` | The order says to choose a name |

### Hooks in real windows, 4.2a

Claude Code 2.1.318 with Haiku 5.5, on macOS. The plugin was loaded with `--plugin-dir` for one window at a time, and nothing was installed.

| Question | Answer |
| --- | --- |
| Does a hook with `asyncRewake` wake a window that is idle? | **Yes.** After 60 seconds without a word it went on by itself. A `Stop` hook of this kind did so three times in a row |
| Can the person type meanwhile? | **Yes.** They are answered at once, and the hook goes on waiting |
| Does a refusal hold? | **Yes** in the modes `dontAsk`, `acceptEdits` and `auto`, also for a tool that was allowed by name. The mode that asks nothing at all, `bypassPermissions`, was not tried |
| What happens at `/clear`? | The window gets a new session, and **the old waiting program goes on, and later wakes the new session.** So we must allow only one for each window |
| For how long can a hook wait? | **At least 25 minutes,** with `timeout` set to a day. Without that it ends after 10 minutes, as the documents say. They name no longest time, and nobody tried more |
| What happens when the window closes? | The waiting program gets a signal and ends |
| What does a wake look like? | It also runs the `UserPromptSubmit` hooks. The person sees "Stop hook feedback" and the text |

### The plugin for Claude Code, 4.2b

`cargo xtask verify` with all of part 4, 26 December 2026: 1599 passed, 0 failed, 253 ignored.

In a real window of Claude Code 2.1.318 with Haiku 5.5, loaded with `--plugin-dir`:

- The agent did a task that came while it waited, and waited again.
- After `/clear`, and before anybody typed, new work woke the window. The agent had its handbook and handed the task in.
- `WebSearch`, which its handbook sets to `no`, was refused, also after the person allowed it in the chat.
- Closing the window ended every program that waited.

The two commands that `factkeep init --plugin` prints were run in a settings folder of their own. They wrote only into the project.

### A question under a page, 2.1

`20 passed` and `3 passed`. The list of every route in `logins.rs` and the attacks on another workspace know the six new routes.

- Two checks of length failed on the way, and the text was made shorter, not the check: the help has 3,000 characters and the tools have 10,000.
- What was taken out of the tools stands elsewhere in the same list: what a key looks like, that `text` holds the unit, and what `get` gives.

### A task that needs a yes, 2.2

`18 passed` and `4 passed`. There is one rule for a yes: `needs_a_yes` in `crates/core/src/runs.rs` says for a step and for any other task what waits, and the same code asks, opens again and refuses.

- `a_no_to_a_plain_task_never_crosses` puts a no, a claim and an end between each call of the others. It was green at once, and noticed both breaks above.
- The tools passed 10,000 characters again. Six short descriptions lost words that said nothing new, and the check stayed as it is.
- Every test of the workspace: 1557 passed, and 2 failed: that length, and a wrong field in a new test. Both are mended, and only the tests of the server were run again: `30 passed`.

### The place of an agent and its trial, 2.3

`18 passed` and `3 passed`. The place is looked at in one function, `may_work`, and each thing that writes calls it. Only `may_answer` gives an agent that only sees more, and it hands back the place, which the caller must look at.

- `an_agent_that_only_sees_writes_nowhere` makes eleven requests to the team, and tries the store, a file, six calls of tools and three commands, and then compares all that is stored.
- Every test of the workspace: 1578 passed, and 3 failed. Two were mistakes of this change, and are mended. The third is `a_kill_at_any_moment_leaves_whole_commits` of the vault, which this change does not touch: alone it passed once and failed once, with "the writers were killed before they wrote", while other work kept the computer busy.

### Today, what was seen, and the journal, 2.4

`24 passed`, the same twelve over a vault, which are ignored by default, `12 passed`, and over the server with the list of every route and the attacks on another workspace `21 passed`.

10,000 tasks and 5,000 pages, with 1,000 results, in a build that is not optimized: `cargo test -p factkeep-team --test speed -- day --ignored --nocapture`

| What | Median | 99% under |
| --- | --- | --- |
| Today | 15 ms | 23 ms |
| The journal, the first time after a start | 484 ms | once |
| The journal after that | 2.4 ms | 4.2 ms |
| A write, and then the journal | 14 ms | 31 ms |

### What the lead found while reading, 2.1 and 2.2

- **Which file a page is.** `cargo test -p factkeep-contract`: `35 passed`. Of the team, `spaces`: `10 passed`, and `day`: `26 passed`.
- **A part of a step that a person refused.** `cargo test -p factkeep-team --test playbooks`: `102 passed`.

### What the lead found while reading, 2.3 and 2.4

`cargo test -p factkeep-contract`: `36 passed`. Every test of `factkeep-team` passed, and over the server those about questions, members, the day and placing: `14 passed`.

### A result finds its place, 2.5

`cargo test -p factkeep-team --test placing`: `38 passed` over memory and SQLite, and over a vault, which is ignored by default, `19 passed`. In `between`, a page, another place, a no, a trial or the end of a membership comes before each call to the store: `24 passed`. Over the server, a folder, the terminal and the browser: `5 passed`.

### The text of a page stays the same, 3.2 without the editor

**How it works.** The server reads a page into parts, with the place of each in the text. An editor sends back, for each part, "the same" or what stands there now. What is the same is copied from the stored text and never goes through the editor. Before a text is stored it is read again, and if it does not say what the person left, nothing is stored.

`cargo test -p factkeep-core editing`: 15 passed. `cargo test -p factkeep-review --test pages_stay`: 2 passed. Each number below is the same on every run.

| What | How many |
| --- | --- |
| Made pages in the habits of many hands, opened and saved | 5,000, not one byte different |
| Every page in `knowledge` and `docs`, opened and saved | more than 200, not one byte different |
| Pieces of junk, opened and saved | 60,000, not one byte different |
| One change of any kind in such a page: words, boxes, items, rows | more than 15,000. Every other part is the same, none was refused |
| A part moved, taken away or added | more than 16,000, none was refused |

Three faults that the first tests could not see:

- An item four spaces in made its whole list unknown, so a person would have seen its source. An unknown part always comes back as it was, so no test failed. Now a test counts what is unknown: in this repository only comments.
- A text such as `7. seven` right below the address of a link is a line of words, and in another place it is a list. It is now written so that it goes on to say the same.
- Code without an end lost a line that held only a tab when it got its end. Other dice in the same test found it.

The limits:

- Within the paragraph, item or cell that a person changes, `_so_` can become `*so*`, and a line end of two spaces can become a backslash.
- A new column writes the whole table anew, and a new item in a numbered list writes that list anew, because its numbers move.
- Lists and quotations more than 12 deep are shown as they are written.
- Some looks cannot be said in Markdown, such as bold that ends in the middle of a word after a bracket. Then nothing is stored, and the message says what to do.

### Opening and saving a page, for 3.3

Six tests against a real server, three for the shape, and three for joining. Every page in `knowledge` and `docs` comes back byte for byte also through the shape that the editor takes. So did every page of the invented company, in one run by hand on 26 December 2026: no crate may use `factkeep-example` in its tests yet, so this is no standing test.

### The list of pages, search, reading and history, 3.3 without the editor

Four tests of the server, and the walk `pages` in a real browser with 12 steps, also at 375 pixels and below `/s/ADDRESS`. That last step failed while the page wrote its addresses without the space.

With the invented company and 5,000 more pages, on a build for tests: the first list took 191 ms, when the server had read nothing yet. After that a list took at most 43 ms, and a search with 5,001 hits 102 ms. That is one run of each on one computer, and no test holds it yet: 3.4 brings one.

### The choice of a space, and who is in it, for 3.3 and 3.6

The walk `spaces` in a real browser with 8 steps, also at 375 pixels, and `a_draft_is_in_no_list`. The test for saving also tries a draft. The server refused that before too, with words that did not fit.

### Collections and the trash, 3.4

The walk `collection` with 11 steps, the walk `many_pages` with 5,000 pages, and one more step in the walk `pages`. In the walk with 5,000 pages the first pages, a search and a board must each come within one second, and they do in a debug build too. `any_words_can_stand_in_any_field` writes 1,056 values in eight fields and reads each back.

### Today, the journal, questions under a page and the trash by hand, 3.6

The walks `today` with 11 steps and `questions` with 8, and two more steps in the walk `pages`. The walk `narrow` now also goes through Today, the journal, the people, a page with questions and a draft, at 375 pixels and with Tab. On the server: `an_answer_goes_below_every_byte_of_its_page`, `a_page_in_the_trash_is_in_no_list_and_comes_back`, `a_property_that_repeats_the_title_is_hidden_at_first`. Two rules without a server: what is put below 2,000 made-up pages leaves each byte above it alone, and which property only repeats the title.

### The page of an agent, the folders of a space, and the names at the side, 3.6

The walk `agent` with 6 steps, and one more step in the walk `today`. The walk `narrow` now also goes through the page of an agent, its folder, the rule of a folder and Start, at 375 pixels and with Tab. `the_whole_journey` calls no route in place of a page any more.

### Values that changed, and the new look at an approved page, 3.5

The walk `holds` with 11 steps, and two more pages in the walk `narrow`, at 375 pixels and with Tab. On the server seven tests in `holds.rs`. Without a server `renewed.rs` (which value moved) and `quoted.rs` (where it stands in the text, and how it gets there). The rule that no artifact is approved whose sources moved is as strict as it was: "Still right" first writes a version that rests on the new values, and then approves that one with the same checks as everywhere.

### Attacks with stored text, 3.7

The walk `attacks` with 53 steps. It stores hostile text wherever words are taken: texts, titles, names and values of properties, names of views, the title and the goal of a task, the title of a draft, a note, a question, an answer, a handbook, the names of its tools, the paths and reasons in the rule of a folder, the name of a computer, and a value that someone confirms. In the texts are scripts, event attributes, `javascript:` links written in eight ways, styles, frames, forms, a new base address, and pictures from elsewhere. Then it opens 27 pages with all that can be opened on them, and 20 hostile addresses.

- **Nothing ran.** Each attack would have sent a message to the walk.
- **No other address was asked.** A second address on this computer counts who comes. The walk first asks it itself, to see that it counts.
- **No page held anything that could act:** no event attribute, no picture, frame, script or style that is not of the app, and no link that leads anywhere but to `http`, `https` and `mailto`.
- Keys, and so the names of agents and the places of drafts, can hold only small letters, digits and `._-`. Paths of a folder cannot hold `<`, `>` or `"`. So there the walk uses `constructor`, a name that every script knows, and signs that only look like the others.

### What stopped a viewer: Start, Today, the trash, titles and the journal

Steps in the walks `beginning`, `today`, `agent`, `pages`, `narrow` and `journey`, and tests in `trash.rs`, `people.rs`, `spaces.rs` and `crates/team/tests/day.rs`.

- **Start** has the box for the code first. Below it stands the text for admin, which is the same text as on the page that made the space, and then the one for any project. Each says what it is for. The page that makes a space now opens Start.
- **Signing in** leads to Today, if no other page was asked for. `/` is still the board, and a program that reads `/` gets the same text as before.
- **A new task** is one press away on Today, and on the page of an agent, where it is for that agent. An agent that only sees has no such link, because it gets no tasks.
- **The trash** has a list, also of files that the editor cannot open. It is worked out from the store.
- **A title** that the text repeats is left out where the page is drawn, and nowhere else. If the heading holds a link or a value from elsewhere, it stays.
- **The journal** says "151 pages from a folder", as Today does. A folder brings its pages in parts of 50, so parts that follow on each other on one day are one line.

### How much the program holds back, on the page of a rule

The rule has a number for each of the eight reasons and none of the names. The walk reads the page at 375 pixels, with numbers, with an empty list and with none. In the walk of long words all eight reasons fit on a phone.

### The whole journey, 5.1

The walk `the_whole_journey` in a real browser, 13 steps in about 28 seconds, with the invented company as the folder and a server that begins with `factkeep server new`. The person is the script in the browser. The agents are stand-ins without a model. A stand-in can run only a command that stands word for word in a text it was given, with its own words where the text names a place for them. So an order that is not enough stops the walk.

It found these faults. Each had a failing test first, or stopped the walk:

| Fault | Now |
| --- | --- |
| The order of admin never said how to bring the folder in, though its handbook says that it does | Steps 3 and 6 of `start admin` |
| `factkeep folder suggest` gave no link for the person, and named a command that their login may not run | It names the page |
| The order for the next task ended a question with `push --done`, which is refused after the answer | It says to leave that out |
| A helper was told to use `factkeep ask`, which an agent that only sees may not | It asks as `TASK.md` says, or says in the answer what is missing |
| admin told the person that the page of an agent has the text to start it. No page has it | admin gives the text itself |
| After "Ask for it", and after a choice on the board, the address lost its `/s/ADDRESS`, and the page did not find itself | Both stay in their space |
| Small files that are no Markdown were each a line of their own in the news, beside the line of their folder | They count to the folder |

Breaks on purpose, each noticed by the walk: the step that keeps the folder in step taken out of the order of admin, small files not counted to their folder, and the sentence about a question taken out of the order for the next task.

**Where the app had no page.** At first the walk called the route for six things: Today, the journal, questions under a page, the text that starts an agent, the trial of an agent, and the yes that a new task needs. Each has a page now (3.6), and the walk presses there. Four pages were not enough: the rule of a folder was JSON, a handbook showed only hashes, a draft did not say where it goes, and the board counted 152 pages of the folder when Today said that nothing waits. The walks `agent` and `the_whole_journey` check all four.

### Pages of the handbook that have no words, 4.2

`cargo xtask verify`, with the mended test below: 1830 passed, 0 failed, 305 ignored. The walks in a browser were not run for this.

### The test that kills a writer at any moment

`a_kill_at_any_moment_leaves_whole_commits` failed in two full runs here, with 24 and 26 commits where it wants more than 30. It now makes up to 60 more turns of the same kind until there are enough. The 30 turns, their waiting times and every check stay.

| Tried | Before | Now |
| --- | --- | --- |
| Three runs at once with the background priority of macOS | 3 failed: 21, 25 and 26 commits | 3 passed: 31 commits each, after 39 to 44 turns |
| Not slowed down | Passes | 91 commits after 30 turns |
| A commit holds only one of the two facts | Not tried | Fails at turn 1 |
| The same, but only after 20 commits | Not tried | Fails at turn 53 |
| The store does not take back what a killed program left | Not tried | Fails at turn 0 |
| The writer writes nothing | Not tried | Fails after 90 turns: "the writers made 0 commits, and more than 30 are needed" |

### A copy of a real folder, 5.3

A copy of a folder of the owner, outside this repository, with a server on the same Mac, no model and no agent. Only knowledge and documents were copied: 4,949 files with 36 MB, 3,763 of them Markdown. Left out before: 16,153 files of one data folder of 4.5 GB, 7,208 hidden files, 309 of data formats, 95 of build output and one `.env`. A listing of the folder with sizes and times was the same before and after. The copy was deleted.

| Step | What happened |
| --- | --- |
| Look, and the rule | 4.7 s, 17 parts. `sync` before the yes is refused |
| First filling | 17.6 s, 4,948 files. The folder was the same byte for byte |
| Nothing changed | 3.4 to 4.0 s |
| One file, one page, both apart in one note | each arrived once |
| Both in the same place | a clash is named, neither side was touched |
| A file gone, a page to the trash | the other side follows. Brought back, it has the same bytes |
| The largest part gone, 3,294 files | nothing moved to the trash, and a person is asked |
| 8 kills with 80 changes on both sides | each change is there once, nothing is left over |
| A second, empty folder | 43.8 s, 3,871 files, all the same. 1,076 are only suggested, because they are orders, scripts, settings or data |
| 3 kills during such a filling | the next round ends it, all 3,871 the same |

**Held back:** one file that is too large. A search for keys, logins, addresses and phone numbers in the copy found none that should have stayed. Because the folder held no key, invented ones were put in: private keys, `id_rsa`, `.env`, a key of Amazon stayed. **`password: correct-horse-battery` went to the server,** because a password had to have a digit or a sign. Now three or more words with hyphens count too after the words for a password. That holds back nothing more in this folder. A single plain word is still not noticed, and [limits](../../../docs/limits.md) says so.

**In the app:** 941 pages were asked for, each opened, in 6 ms in the middle. 63 were drawn in the browser, with 24 tables: no error, nothing wider than its place, no raw Markdown of a table or bold words. **Find did not find words without their accents, though the command does:** for 60 pages with three words each, 57 were found with accents and none without. Now 56 with and 56 without. The rest is below the 50 pages that one search shows.

**Seen and not changed,** because it would be a new promise:

- A link such as `[[Autumn King]]` is shown as words. The notes have 26,707 of them, and 25,582 lead to exactly one page
- 50 notes that an order names in plain words or with `[[...]]`, not with `@`, can be written from their page. The limits say so already
- An HTML comment in a note is shown as it is. There were 1,174 in 941 notes

The full check on this branch, from `add-past-views` at `fc6b5d6`, 27 December 2026: 1,904 tests passed, 0 failed, 330 were ignored.

```text
$ cargo xtask verify
== format
== lint
== checks
== tests
== specs
Totals: 33 passed, 0 failed (33 items)
verify passed
```

### The guides, 5.4

- **Walked by hand on 27 December 2026,** from `factkeep server new` to the journal, in the built-in browser and with an empty home folder, on the invented company. The commands of the two agents were typed, and no model ran. 152 files came in, one result found its place, one question was answered, and a small edit asked for a new yes.
- **Every block of the guides is run by `cargo test -p factkeep --test documents`,** and what it prints is compared. The blocks that it cannot run stand in `NOT_RUN` with the reason.
- **Not checked by a program:** the words between the blocks, and the names of buttons in the guides.

### Links between pages, 3.8

The text and the document of a page stay as they were. Where each link leads stands in a table beside them, so nothing of it can get into the text when a page is saved.

The walk `links` has 6 steps, one of them at 375 pixels with keys only: the hidden notes, a link to a heading, and back.

**The time with 5,000 pages** on this Mac, a build without optimisation, the middle of five. All 5,000 pages had the same name, which is the worst case:

| Links in the page | Before | Now |
| --- | --- | --- |
| None | 2 ms | 2 ms |
| 100 paths | 257 ms | 3 ms |
| 2,000 paths | 5,982 ms | 49 ms |
| 2,000 times a name that is not clear | 9,274 ms | 39 ms |

"Before" is the first version of the same code. It looked at each of the 5,000 pages for each link.

The full check on this branch, 27 December 2026: 1,911 tests passed, 0 failed, 332 were ignored. All 24 walks in a browser passed after it.

```text
$ cargo xtask verify
== format
== lint
== checks
== tests
== specs
Totals: 33 passed, 0 failed (33 items)
verify passed
$ cargo test -p factkeep --test server -- --ignored walk::
test result: ok. 24 passed; 0 failed
```

### A program that waits ends with its window, 27 December 2026

About 60 programs `factkeep start next --wait` and two `factkeep folder sync --watch` were left on one Mac by tests, some for hours.

**What it did before,** tried with the real program and a stand-in for the window:

| What happened | What the program that waited did |
| --- | --- |
| The window was killed with `kill -9` | It went on. The same window, opened again, was told "Another program waits already", so nobody waited for it |
| The server was stopped and started again | It went on, as it should |
| Work came after the window was gone | It printed the order to nobody, and ended. It counts one of the 50 tasks of the day. **It claimed nothing:** the task was still open |
| Its folder was removed | It went on |

**How Claude Code starts it.** A command in the background is a child of a shell, and that is a child of the window. A hook is a child of the window itself. Each has a process group of its own, so a signal to the window does not reach it. Both get `CLAUDE_PID`, the number of the window. [The documents of Claude Code](https://code.claude.com/docs/en/env-vars) promise it from 2.1.214 on. Seen with 2.1.318 for a hook, with `--init-only` and without a model, and with 2.1.358 for a command.

**Red:** `1 passed; 3 failed`, "it still waits, and nobody listens" twice, and "it still watches for a window that is gone". The test that a program goes on through a restart of the server and the early end of its shell passed before and passes now. **Green:** `4 passed`.

| Broken on purpose | What noticed it |
| --- | --- |
| A window counts that is only named, and is not around the program | `what_waits_goes_on_as_long_as_it_can_be_heard` |
| A folder with another name counts as gone | `what_waits_ends_with_its_folder` |

**In a real window** of Claude Code 2.1.318, killed with `kill -9`: the hook that waited was gone when we looked 3 seconds later. A run of the tests that was killed with `kill -9` left no program that waits, but it left its servers.

`cargo xtask verify`: 1907 passed, 0 failed, 330 ignored, and no program was left. A first run failed at `a_refusal_does_not_say_whether_there_is_a_space`: the two answers that it compares were one second apart, so their `Date` differed. Nothing was changed for that.

### One number for what a folder brought

`cargo xtask verify`: 1960 passed, 0 failed, 346 ignored, 31 specs passed. All 29 walks passed.

### What a person changed after their own yes, and the guides again

`cargo xtask verify`: 1958 passed, 0 failed, 345 ignored, 31 specs passed. The ignored ones need a browser or time.

```text
walk:: ok. 29 passed; 0 failed
```

`docs/start.md` was gone through again on the real program, from the first link to the journal, with stand-ins for the
agents and the invented company. The words of each page were written down and held against the guide.

### One text for work, a day in sentences, and the first steps

`cargo xtask verify`: 1944 passed, 0 failed, 341 ignored. The ignored ones need a browser or time.

```text
walk:: ok. 28 passed; 0 failed
```

The whole journey was also played once with stand-ins on the real program, and each page was looked at. In 24 pictures of
the app, light and dark, no words have a contrast below 4.5 to 1. The first pages and the page of the yes were not measured.

### One look, a calm side, properties and names for people

`cargo xtask verify`: 1,936 passed, 0 failed, 337 ignored, 31 specs passed. The ignored ones need a browser or time.

```text
walk:: without "thousand": ok. 26 passed; 0 failed
walk:: with "thousand":    ok. 2 passed; 0 failed
```

In other walks, words that changed were changed too, such as `Ana` for `people/ana`. Where a walk proves who did
something, it still compares the name for programs, which a press shows.

### A face for each page, times, and what stands first

`cargo xtask verify`: 1,960 passed, 0 failed, 346 ignored, 31 specs passed. The ignored ones need a browser or time.

```text
walk:: without "thousand": ok. 28 passed; 0 failed
walk:: with "thousand":    ok. 2 passed; 0 failed
```

In the walk `look`, a page with a face is compared by the place where its face begins, because the face stands where other
pages have their title. All titles below a face must stand at the same height. In the walk `agent`, the rule of a folder
marked "Start" before, and now it must mark nothing.

### The look of the design, and favourites

```text
$ cargo xtask verify
Totals: 31 passed, 0 failed (31 items)
verify passed
$ cargo test -p factkeep --test server walk:: -- --ignored --skip thousand
test result: ok. 28 passed; 0 failed
$ cargo test -p factkeep --test server thousand -- --ignored
test result: ok. 2 passed; 0 failed
```

After the four mended faults and the joined walks, `verify` printed the same, and the 28 ordinary walks passed. Of the two
large walks the one with 10,000 tasks failed once, while other builds used the computer, and then passed three times of
three. It has a limit of one second. The message of the failure was not kept, so the load is likely and not proven.

### The undo of a decision about an agent, 4.5

```text
$ cargo test -p factkeep -p factkeep-server -p factkeep-mcp -p factkeep-team -p factkeep-app -p factkeep-contract -p factkeep-core
2248 passed, 0 failed, 504 ignored
$ cargo test -p factkeep-team --test members --test todays --test frames -- --ignored (the new tests, on a vault)
9 passed, 0 failed
```

### Whether a page is in step, 4.6

```text
$ cargo test -p factkeep -p factkeep-server -p factkeep-mcp -p factkeep-team -p factkeep-app -p factkeep-contract -p factkeep-core -p factkeep-sync
2320 passed, 1 failed, 504 ignored
kept::what_an_older_program_kept_leads_on: it makes a file of keys as an older program left it, and that one had the new table already
$ cargo test -p factkeep --test server (after the test takes that table out too)
554 passed, 0 failed, 100 ignored
```

**Folders between which notes move belong into one part.** Red: `a_page_that_cannot_go_to_another_part_says_what_would_help` got only the place where the page can go, and `a_look_knows_folders_side_by_side` failed. `two_parts_become_one_and_a_note_moves_between_them` was green at its first run: the program could do it, and nobody said so. Green: `cargo test -p factkeep-core -p factkeep-sync`, 512 passed, 0 failed, 1 ignored. The line of `folder look` and the order of admin were not compiled or run then.

## Not run

### The look of the design, and favourites

- **Whether it is the design.** Sizes and colors are measured. Whether a person has to look twice, only a person can say.
- **Another browser than Chrome.** The letters are those of the computer: Inter is used only where it is installed.
- **A star for Today, the Journal and a task.** They have none. They stand at the side already, or go away when they are done.
- **The inside of tables, the lists of people and of the journal, and the card of a task** still look as before.

### One number for what a folder brought

- A server with a very large folder in a vault. The first look at Today after a round asks the store once for each page that
  the folder changed. After that the answer is kept.

### What a person changed after their own yes, and the guides again

- No person has followed the new guides, and no real agent.
- The browser parts of `docs/agent-team.md` were held against the source of the pages, and not pressed one by one.

### The faults that the video showed

- No person has tried the new line of a changed property with a screen reader.
- More than 100 names on one page: the others stay as keys.

### One text for work, a day in sentences, and the first steps

- No person has tried the steps, and no real agent.
- The steps go away after 14 days, or when all is done. The test sets the time. Nobody waited for it.
- "Copy" was pressed in Chrome only. If a browser refuses, the text is selected, and the page says so.

### The yes on the page, 3.9

- No person has tried it with a screen reader.
- A yes in the same moment as a new version.
- Comments on a part of a handbook or a rule: there a comment is about all of it. The view of what is stored takes one on a part.

### One look, a calm side, properties and names for people

- No person has tried the names and the side with a screen reader.
- The list "People and agents", and the page of a decision, still show the names for programs. They belong to other parts
  of this change.
- A very long name of a folder is cut at the side. Its whole name shows when the pointer rests on it, and on its page.

### A face for each page, times, and what stands first

- No person has tried it with a screen reader.
- The handbook of an agent on the page of its yes has no face, and a changed property is called there as it is written.
- A time does not change while a page only stands there. It is right again when the page is drawn.

### Links between pages, 3.8

- "Pages that link here". The place of a link depends on the page that has it, so it does not fall out of this index
- The pictures of `![[...]]`. They stay as words
- The real folder of 5.3 again. Its copy was deleted before this

### What stopped a viewer: Start, Today, the trash, titles and the journal

- **The view of what is stored still shows a title twice.** There a person comments on each part of the stored text, also on its heading.
- **The journal and Today can give different numbers.** Today counts the pages that are new for this person, and the journal those of one day and one login.

### How much the program holds back, on the page of a rule

- **The numbers are the word of the program, not a proof.** Whoever has the key of the agent can write a rule without the program, and put other numbers in it. So the page says who counted.
- **Two names that some computers take for one.** They count as another reason. The test for it runs in `crates/sync` and looks at the names, not at the number.

### Values that changed, and the new look at an approved page, 3.5

- **That a mark goes after a week.** No test turns the clock of the server.
- **A source that moves between the check and the write.** The write names the versions that it expects, and every store must refuse it then (`crates/conformance`). No test here hits that moment.
- **Today does not name an approved page when only a value under it moved.** The page and the list do. It would need a change in `crates/team`.
- **Marks while someone edits.** The editor in the browser is not there yet. That marks do not get into the text is tested without it.

### Attacks with stored text, 3.7

- **Attacks while someone edits, and by paste.** The editor in the browser is not there yet. A property of an attacked folder is changed in the walk.
- **Another browser than Chrome.**

### Today, the journal, questions under a page and the trash by hand, 3.6

- **That the file moves too** when its page goes to the trash in the app. The test of the folder sync shows it for a page that a program put there.
- **Two lists that still differ.** The board also names what an agent proposed outside a task, facts, and results in doubt. Today does not. A page of a folder that a person refused and that then changed waits on the board, and not on Today.

- **The whole journey with a model.** That is 5.2. The stand-ins show that the orders name each command. They do not show that a real agent understands them, or that it does not obey a text that was planted in the folder.
- **Changing a page in the browser, in the whole journey.** The editor is not there yet. The way from the space into the folder is walked with results that found their place.
- **The plugin for Claude Code, in the whole journey.** The stand-ins use the command line alone.

- **A plugin on Windows, and a hook that waits longer than 25 minutes.** The limit in its settings is seven days.
- **A refusal in the mode `bypassPermissions`.**
- **"Pause" on the page of an agent.** There is no such button yet. An agent that is taken out of the team gets no work.
- **An agent program other than Claude Code,** such as Codex. The test for the command line alone goes through the same steps without a session.
- **A walk by a script through a page with two spaces.** I went through the pages by hand in one browser. The 15 walks of the app passed with one space. The pages for several spaces come with part 3.
- **The link behind a proxy with TLS.** The server cannot know its address there, so it prints `https://YOUR.ADDRESS`.
- **The invented company on Windows and Linux.** On Windows it has no links, because not everybody may make them there.

### A program that waits ends with its window

- A command in the background of a real window that is closed. Only its start was seen there, and a stand-in was closed
- A computer that sleeps. The program compares no times, so nothing in it can run out meanwhile
- Windows and Linux. On Windows such a program still stays

### The folder, 1.5, and the trash

- The web app does not know the trash yet. That is another part
- `factkeep check` still names a bad link in a note of a vault if the note is in the trash
- Two real computers. Two programs with a record each ran on one Mac
- A drive in a network. It can lack the swap of two files in one step

### The folder, 1.1 to 1.4

- A real agent that does all of this by itself
- Linux and Windows. Only macOS was tried

- **Tiptap, 3.1 and the rest of 3.2.** It is not on this computer yet. So nobody has shown that it takes the parts of a page and gives them back as they were.
- **Changing a page in a browser,** and what happens there when someone was faster or the connection is lost. That waits for the editor.
- **A page with keys only.** The walk `pages` opens the list on a narrow screen, and presses no key.

### The undo of a decision about an agent, 4.5

- "Undo" in the app. It takes `decided` from the answer, and sends it as `undo`.

### Whether a page is in step, 4.6

- **That an idle folder is told of every five minutes.** The test waits eleven seconds. It shows that nothing is told sooner.
- **The words in the app.** The page gets `round`, and shows nothing of it yet.
- **A page in a closed place.** There are no closed places yet. A test shows that the answer names no other page, and has only the time and the word.
- **Two computers with one folder.** Each tells, and the last one counts.
- **A page without text,** such as a picture from a folder. Like `from_file`, `round` stands only with a text.

## Stage 2 — one click (C4 + C6), the click and the prompt

Through [one-agent-page-one-click-setup](../archive/2027-01-02-one-agent-page-one-click-setup/proposal.md).

### Red and Green

The new tests of `one_click.rs` first failed on `/v1/do/agent.prompt` (404 `not_found`), on missing `builtin` and on the missing `start`. They pass now:

- `one_click::the_prompt_joins_the_space_and_takes_the_waiting_work`: the prompt names the space title and its address `http://.../s/<workspace>`, `agents/scribe`, the exact command `factkeep login <address> --as agents/scribe`, what to do if a code is shown, its handbook first, "Set up this space" before the other task, and the other task's title and key. It holds no `Ana`, no `people/ana`, no FactKeep key (`fk_`), no provider key and no run of 32 or more secret-looking characters. The open request carries the program `claude-code` and the same prompt, and no secret.
- `one_click::the_prompt_of_a_new_space_carries_its_words_and_files`: a task "Set up this space" with a page of its own and a folder of files as input puts the words of the page (cut at 1200 characters, marked with `…`) and the input page's title and file names in the prompt, without the tail and without secrets.
- `one_click::the_desktop_says_why_not_and_a_new_request_clears_it`: a window agent's open request that the desktop app could not carry out reads `start: {state: "failed", says: ...}` until the next prompt.
- `one_click::the_prompt_joins_the_space_and_takes_the_waiting_work`: a built-in agent's prompt is refused `not_window`; an unapproved window agent is refused `needs_yes`; a program Factkeep does not open returns the prompt with `opened:false` and records no request.
- `one_click::admin_is_builtin_before_its_yes_and_the_click_is_the_yes`: the click approves the version that was read (fresh admin 1 → 2), and a stale version is refused `conflict` in `one_click::one_click_starts_an_approved_builtin_agent`.

13 of 13 in `one_click::` pass. `pnpm exec openspec validate bring-a-team-into-a-space --strict` is valid.

### Not run

- `cargo xtask verify` as a whole (the lead runs it at the end); the browser walks that still show the old three-step setup move to the one page in the lead's part.
- A real Claude Code or Cowork window: the desktop tests of WS-B use stand-ins; the server tests use a browser session for the desktop window's cookie.
