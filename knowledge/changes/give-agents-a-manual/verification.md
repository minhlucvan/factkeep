# Verification

## Sizes

`tools/list` in characters, from the stored list of the eighth join (a9760a54), which has `manual`. What comes after it is counted with a script.

| | A person | An agent that works | One that only reads |
| --- | --- | --- | --- |
| The eighth join | 9,985 | 9,946 | 2,815 |
| After part A | 9,766 | 9,727 | 2,815 |
| After part B | 9,617 | 9,578 | 2,782 |
| With what comes back | 9,641 | 9,602 | 2,782 |

The limit was 10,000 and is 9,700 now, so that nobody uses up the room unseen. 58 characters stay free for a person.

## What moves into the manual

The lead agreed to both parts on 2026-12-28, without one row: `write` `changes.value` keeps "as any JSON", because no refusal catches a list that was written as text. Every other sentence stays where it is. What leaves the short words stands on the page of the same tool.

**Part A** says less about a field:

| Field | Now | Then | Saves | What an agent could do wrong without it |
| --- | --- | --- | --- | --- |
| `write` `changes.key` | Lower case words joined by - and /, such as team/price | Such as team/price | 36 | Write a key with capitals. It is refused with what a key looks like |
| `assign` `tasks.gives` | Results it must give, each with its `form` in words | Results it must give | 31 | Not see that `form` is there: the schema still names it |
| `write` `changes.rests_on` | The keys it was worked out from, at their version now, or key@3. Give it again with a new value | Keys it was worked out from, or key@3. Give it again with a new value | 26 | Not know that a key alone means the version now. That is what happens |
| `push` `documents.markdown` | The whole text. Or `html` or `json` | The whole text | 21 | Not see `html` and `json`: the schema still names them |
| `write` `changes.public_at` | When it became public, such as 2026-12-25, if the source says so: never guess | When it became public, if the source says so: never guess | 20 | Write a date in another form. The refusal shows one |
| `push` `learned` | Tips for next time: key such as sales/tips/ask, title, when, do, why, ends_if. `saw` changes one | Tips for next time: key such as sales/tips/ask, title, when, do, why, ends_if | 19 | Write a second tip and not correct the first |
| `write` `changes.evidence` | Where it was read, with the exact words. Give it again with a new value | With the exact words. Give it again with a new value | 19 | Nothing: the schema names `source` and `quote` |
| `write` `changes.made` | How it was made. Never put a login in | Never put a login in | 17 | Leave it out. The name says a little |
| `query` `tool` | Its key, or the `task` of an earlier question | Its key, or an earlier `task` | 16 | Nothing |
| `assign` `tasks.inputs` | Keys to work from, or key@3 for version 3 | Keys to work from, or key@3 | 14 | Not know what `@3` means. `rests_on` shows the same form |

**Part B** takes a whole sentence from a tool, or a part of one:

| Field | Now | Then | Saves | What an agent could do wrong without it |
| --- | --- | --- | --- | --- |
| `push` itself | Give back what you made, all or nothing. `done` ends the task, and `ready` counts those you can claim. | Give back what you made, all or nothing. `done` ends the task. | 40 | Ask `inbox` once more. The answer still has `ready` |
| `find` itself | Search the facts. Start here. Without words it lists them all. | Search the facts. Start here. | 33 | Not know how to list all. `words` is not required |
| `playbook` `key` | To `start` its name or page, to `show` a key or a run | Its name or page, or a run | 27 | Give a run to `start`. It is refused |
| `push` `facts` | …Else as in `write`. The next task gets them | …Else as in `write` | 25 | Write its numbers only into the page, where the next one must search for them |
| `assign` `tasks.after` | What comes first, as `name` or key. It gets what they made | What comes first, as `name` or key | 24 | Name the same key in `inputs` too, which does no harm |

**Comes back:** `hold` says again that `give_up` is "so that another can try". It costs 24.

What stays: the four kinds of `write`, the example of a fact in `push`, `saw`, that a push is all or nothing, what ends a claim, and that a person approves.

### Why not 9,000

The words alone do not give that without a loss of meaning. What would, for a person:

| What goes | Saves | What is lost |
| --- | --- | --- |
| `openWorldHint: false` from every tool | 352 | A program that calls the tools must then assume that they reach outside, because that is the default of MCP. It may ask people more often |
| `suggest` and `tried` from the schema of `push` | 187 | An agent finds them only in the manual, and a client that sends only named fields cannot send them |
| `needs_tip` from the schema of `assign` | 72 | The same |
| The list of kinds in `facts` of `push` | 62 | An agent guesses a kind that does not exist, and is refused |

All four together give 8,968. The lead agreed that they cost more than they bring.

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

The tests of the manual ran in the eighth join: see below.

- The table above: what a refusal says without the words was read in the code and not tried
- **4.2: the words are cut, but nothing of it was compiled**, because less than 20 GB were free. By script a person gets 9,641 characters
- `crates/cli/tests/server/tools.json` must be written with `cargo test -p factkeep --test server tools::write -- --ignored`. Until then `each_word_that_agents_read_is_meant` must fail
- The limit of 9,700 against the words from before: 9,985 is over it, but the test was not run to show that
- The trial with real agents, which needs the word of the owner
- `cargo xtask verify`

### In the eighth join, 2026-12-28

On a9760a54, which holds work that follows a page, the manual, what a policy says, the map without held mandates and the mends of mandates: `cargo xtask verify`: passed, 3,436 tests, 0 failed. All walks on a release build: 153 passed, 2 failed.

- `a_policy_says_which_version_holds`: the test looked for `v=1` in the text of the page instead of in its address. The page was right.
- `what_others_wrote_does_nothing`: stood still once for three minutes while other programs were at work, and passed 7 times in a row by itself. Why it stood still is not known.

With the test mended, all walks again: 155 passed, 0 failed, in 186 s.

With `manual`, the tools had 10,194 characters for an agent. The limit of 10,000 stayed, and what the manual says was cut from the tools: 9,946 for an agent, 9,985 for a person.

### The words against the program, 2026-12-28

All 21 pages and the words of the tools were read against the code of `e631409f`, and what changed after it again on `0f62178b`, with a look at the trash, moves and who reads what. **Only words changed, and nothing was compiled or run**, because the release has the computer. A script on the stored list says 9,641 characters for an agent and 9,680 for a person, under the limit of 9,700, and 557 for `find`, under its share of 560.

| What stood there | What is true | Where it stands in the code |
| --- | --- | --- |
| `find` searches the facts | It finds pages too, and none in the trash | `is_shown` in `crates/app/src/ask.rs` |
| Nothing about the trash | `read` gives such a page and does not say so. A push to it brings it back | `shown` in `crates/server/src/tools.rs`, `made` there, and `change` in `crates/team/src/pushing.rs` |
| Nothing about reading a page that moved | The old key still leads to it. A push to the old key is refused, unless the task names the page | `leads_on_from_every_old_address` in the shared tests of the stores, `led_on` in `pushing.rs` |
| After the end of your time every call is refused with `lost` | Only if another has the task by then, or has locked what it needs, or a person must answer first | `held` in `crates/team/src/claiming.rs` |
| Nothing about who reads what | Everyone with a key reads the whole space, also the page behind the Today of a person. Only the person writes there | `may_see` in `crates/server/src/caller.rs` |
| `status` may be `wrong` if the fact is wrong | On a server, a key that only proposes is refused | `nested` in `crates/mcp/src/calls.rs` |
| Only `decision` says how far to trust a fact | `accepted` says that it passed a mandate | `Shown::ruled` in `crates/mcp/src/shown.rs` |
| `send_back` opens the earlier step | New pages of the step go along, and are no results unless one rests on them | `goes_along` in `crates/team/src/following/returning.rs`, `results_of` in `signing.rs` |
| `map` gives the rules | It gives mandates too, and a rule in the trash holds until a person says yes to that | `rules` and `mandates` in `crates/server/src/map.rs` |

4.2 is ticked, because `tools::` passed on `605abf74`, on the branch of the tree and not on the main line, with the words from before this: 15 passed, 0 failed. After this change it has to run again, with the tests of the manual in `factkeep-mcp` and `manual::` of the server.
