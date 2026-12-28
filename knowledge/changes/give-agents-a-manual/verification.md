# Verification

## Sizes

`tools/list` in characters, from the stored list of the tools in the branch that has the shorter words (971ab2c8). To be measured again from a running server.

| | For an agent | For a person |
| --- | --- | --- |
| Now | 9,871 | 9,910 |
| `manual` adds | 246 | 246 |
| With it | 10,117 | 10,156 |
| After the table below | 9,847 | 9,886 |

The limit is 10,000, so `manual` does not fit without this table.

## What moves into the manual

**Nothing of this is done. The lead decides first.** Every other sentence stays where it is. What leaves the short words stands in the manual already, on the page of the same tool.

| Field | Now | Then | Saves |
| --- | --- | --- | --- |
| `write` `changes.made` | How it was made, such as {"how": "formula", "words": "spend / days"}. Never put a login in | Never put a login in | 70 |
| `write` `changes.public_at` | When anyone could have known it, such as 2026-12-25, if the source says so: never guess | When anyone could have known it, if the source says so: never guess | 20 |
| `write` `changes.key` | Lower case words joined by - and /, such as team/price | Such as team/price | 36 |
| `write` `changes.rests_on` | The keys it was worked out from, at their version now, or key@3. Give it again with a new value | The keys it was worked out from, or key@3. Give it again with a new value | 22 |
| `write` `changes.evidence` | Where it was read, with the exact words. Give it again with a new value | With the exact words. Give it again with a new value | 19 |
| `push` `learned` | Tips for next time: {"key": "sales/tips/ask", "title", "when", "do", "why", "ends_if"}. `saw` changes one | Tips for next time: {"key": "sales/tips/ask", "title", "when", "do", "why", "ends_if"} | 19 |
| `assign` `tasks.inputs` | Keys to work from, or key@3 for version 3 | Keys to work from, or key@3 | 14 |
| `assign` `tasks.gives` | Results it must give, each with its `form` in words | Results it must give | 31 |
| `find` `by` | Only by writers whose name has this in it: not proof | Part of a writer's name: not proof | 18 |
| `push` `documents.markdown` | The whole text. Or `html` or `json` | The whole text | 21 |

What stays, although it is long: the four kinds of `write`, the example of a fact in `push`, `saw`, and what ends a claim. Agents need these in a usual call, and each wrong guess costs one.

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

Three lines of the list were shortened after that. The test was not run again, because less than 20 GB were free.

`cargo xtask check`: 14 ok. `openspec validate give-agents-a-manual --strict`: valid.

## Not run

Waiting for room on the disk and for a slot:

- `cargo test -p factkeep-mcp` again, and clippy
- **Everything of the server.** `manual` is connected there, and its tests stand in `crates/cli/tests/server/manual.rs`, but none of it was compiled yet
- `each_word_that_agents_read_is_meant` and `the_tools_are_short` must fail now: the stored list lacks `manual`, and the list is over the limit until the table above is decided
- The trial with real agents, which needs the word of the owner
- `cargo xtask verify`
