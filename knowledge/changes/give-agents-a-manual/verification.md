# Verification

## Sizes

`tools/list` in characters, from the stored list where the test of the server compares it. It is the same on the seventh join (f6347c7c) as on the branch with work that follows a page (15134976). `manual` and the table are counted with a script. To be measured again from a running server.

| | A person | An agent that works | One that only reads |
| --- | --- | --- | --- |
| The join | 9,910 | 9,871 | 2,704 |
| With work that follows a page | 9,993 | 9,954 | 2,704 |
| With `manual`, which takes 240 | 10,233 | 10,194 | 2,944 |
| After the table below | 9,937 | 9,898 | 2,926 |

The limit is 10,000. After the table, 62 characters stay free for a person.

## What moves into the manual

**Nothing of this is done. The lead decides first.** Every other sentence stays where it is. What leaves the short words stands on the page of the same tool.

| Field | Now | Then | Saves | What an agent could do wrong without it |
| --- | --- | --- | --- | --- |
| `write` `changes.made` | How it was made, such as {"how": "formula", "words": "spend / days"}. Never put a login in | Never put a login in | 78 | Leave the recipe out, or guess its form. The refusal says it |
| `write` `changes.key` | Lower case words joined by - and /, such as team/price | Such as team/price | 36 | Write a key with capitals. It is refused with what a key looks like |
| `assign` `tasks.gives` | Results it must give, each with its `form` in words | Results it must give | 31 | Not see that `form` is there: the schema still names it |
| `write` `changes.rests_on` | The keys it was worked out from, at their version now, or key@3. Give it again with a new value | Keys it was worked out from, or key@3. Give it again with a new value | 26 | Not know that a key alone means the version now. That is what happens |
| `push` `documents.markdown` | The whole text. Or `html` or `json` | The whole text | 21 | Not see `html` and `json`: the schema still names them |
| `write` `changes.public_at` | When anyone could have known it, such as 2026-12-25, if the source says so: never guess | When anyone could have known it, if the source says so: never guess | 20 | Write a date in another form. The refusal shows one |
| `push` `learned` | Tips for next time: {"key": "sales/tips/ask", "title", "when", "do", "why", "ends_if"}. `saw` changes one | Tips for next time: {"key": "sales/tips/ask", "title", "when", "do", "why", "ends_if"} | 19 | Write a second tip and not correct the first. `saw` is on the page `push` |
| `write` `changes.evidence` | Where it was read, with the exact words. Give it again with a new value | With the exact words. Give it again with a new value | 19 | Nothing: the schema names `source` and `quote` |
| `find` `by` | Only by writers whose name has this in it: not proof | Part of a writer's name: not proof | 18 | Nothing |
| `assign` `tasks.inputs` | Keys to work from, or key@3 for version 3 | Keys to work from, or key@3 | 14 | Not know what `@3` means here. `rests_on` shows the same form |
| `push` `suggest` | Words only you try: page, saw, edits [{old, new}], why, in a folder path | Words only you try, in a folder path: see `manual` | 22 | Send edits in a wrong form. The refusal has a whole example |
| `query` `tool` | Its key, or the `task` of an earlier question | Its key, or an earlier `task` | 16 | Nothing |

**Comes back:** `hold` says again that `give_up` is "so that another can try". It costs 24.

What stays: the four kinds of `write`, the example of a fact in `push`, `saw`, that a push is all or nothing, what ends a claim, and that a person approves.

## Red

`cargo test -p factkeep-mcp`, before the tool gave anything:

```text
test manual::tests::each_topic_gives_its_page ... FAILED
test manual::tests::a_wrong_topic_is_refused_with_a_right_one ... FAILED
test manual::tests::the_list_names_each_topic_with_one_line ... FAILED
test manual::tests::a_code_is_a_topic_too ... FAILED
test manual::tests::whoever_lacks_a_tool_hears_so ... FAILED
test manual::tests::a_page_names_each_field_of_its_tool ... FAILED
test manual::tests::each_code_is_explained ... FAILED
`errors` does not explain ["busy", "conflict", "exists", "forbidden", "invalid", "locked", "lost", "moved", "no_key", "no_space", "not_found", "not_ready", "only_sees", "out", "outside_scope", "storage", "taken", "unreadable", "withdrawn", "words_gone"]
test result: FAILED. 4 passed; 7 failed
```

The help in a refusal, with the help switched off:

```text
test calls::tests::only_a_wrong_form_names_its_page ... FAILED
```

## Green

`cargo test -p factkeep-mcp`:

```text
test result: FAILED. 11 passed; 1 failed
the_list_names_each_topic_with_one_line: 1531 characters
```

Lines of the list were shortened after that. The test was not run again, because less than 20 GB were free.

With the seventh join came the page `mandates` and the code `name_taken`. Their tests stand, but the build was stopped at 20 GB before one of them ran, so there is no red output for them. A script that reads the same files says: 21 topics, 1,490 characters in the list, no code without an explanation, and the example of a mandate is the one in `docs/commands.md`.

`cargo xtask check`: 14 ok, before the seventh join. `openspec validate give-agents-a-manual --strict`: valid.

## Not run

Waiting for room on the disk and for a slot:

- `cargo test -p factkeep-mcp` again, clippy, and `cargo xtask check` after the seventh join
- **Everything of the server.** `manual` is connected there, and its tests stand in `crates/cli/tests/server/manual.rs`, but none of it was compiled yet
- `each_word_that_agents_read_is_meant` and `the_tools_are_short` must fail now: the stored list lacks `manual`, and the list is over the limit until the table above is decided
- The trial with real agents, which needs the word of the owner
- `cargo xtask verify`

### In the eighth join, 2026-12-28

On a9760a54, which holds work that follows a page, the manual, what a policy says, the map without held mandates and the mends of mandates: `cargo xtask verify`: passed, 3,436 tests, 0 failed. All walks on a release build: 153 passed, 2 failed.

- `a_policy_says_which_version_holds`: the test looked for `v=1` in the text of the page instead of in its address. The page was right.
- `what_others_wrote_does_nothing`: stood still once for three minutes while other programs were at work, and passed 7 times in a row by itself. Why it stood still is not known.

With the test mended, all walks again: 155 passed, 0 failed, in 186 s.

With `manual`, the tools had 10,194 characters for an agent. The limit of 10,000 stayed, and what the manual says was cut from the tools: 9,946 for an agent, 9,985 for a person.
