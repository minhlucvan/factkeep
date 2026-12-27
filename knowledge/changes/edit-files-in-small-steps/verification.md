# Verification

All names and numbers in the tests are invented, and every server ran on this computer. 27 December 2026.

## Red

Before any code but the shapes, `cargo test -p factkeep-team --test editing`:

```text
test result: FAILED. 0 passed; 28 failed; 14 ignored; 0 measured; 0 filtered out; finished in 0.38s
```

Before the command and the types, `cargo test -p factkeep --test server small_edits::` and `cargo test -p factkeep-review --test access a_download_has`:

```text
test result: FAILED. 0 passed; 5 failed; 0 ignored; 0 measured; 330 filtered out; finished in 2.26s
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 14 filtered out; finished in 0.01s
```

One of the five, `one_line_of_a_large_page_costs_little`, failed only because its invented page was too small. The route needed no code of its own once `Push` had the field, so that test never saw the route fail. The tests in `between.rs` and inside `editing.rs` were written after the code; the breaks below show what they notice.

Later the same day five points were added. The two that needed code failed first, a look that wrote and an accent that was not named:

```text
test result: FAILED. 32 passed; 4 failed; 18 ignored; 0 measured; 0 filtered out; finished in 0.96s
```

Edits that meet and a draft that was sent back passed at once, because the first part already did both. The break "each edit looks at the page as it was read" shows that the first of these tests can fail.

## Green

```text
cargo test -p factkeep-team --lib --test editing --test between
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
test result: ok. 36 passed; 0 failed; 18 ignored; 0 measured; 0 filtered out
cargo test -p factkeep-team --test editing -- --ignored
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 36 filtered out
```

The 18 ignored ones are the same tests over a vault, and they ran too.

## What one line costs

A page of 202,399 bytes, over HTTP, without the headers. `cargo test -p factkeep --test server costs -- --nocapture` prints it.

| Way | Sent | Got back |
| --- | --- | --- |
| An edit | 141 bytes | 206 bytes |
| The whole page, as today | 206,921 bytes | 59 bytes |

An agent must have read the page in both ways. This does not count that, and no model was asked.

## Breaks on purpose

Each was made in the code, noticed or not, and taken back.

| Break | Noticed |
| --- | --- |
| The first of two equal places is taken | Yes |
| Places that overlap are not seen | Yes |
| An older version is not noticed before the words are looked for | Yes |
| The push is not told which version was read | Yes |
| A page in the trash is edited | Yes |
| The place of a draft is not known | Yes |
| A word that looks like a number becomes one | Yes |
| The answer names the wrong page | Yes |
| A look with `dry_run` writes, or loses the claim | Yes, both |
| An accent that is written in another way is not named | Yes |
| Each edit looks at the page as it was read, not at its turn | Yes |
| A cell between two changed ones loses its type | Not at first. A test for it was added, and it is noticed now |
| Someone who was taken out of the team is not stopped before the page is read | No, because `push` stops them earlier. This second check was taken out again |

## MCP: what could go out

This is a decision of the owner, and nothing of it is done. 3 of 10,000 characters are free. The shortest honest way is a field in each document of `push`, which takes 137: "Instead of a text: [{old, new}]. Each old text is there exactly once".

| What goes out | Characters | Where it is said already |
| --- | --- | --- |
| "What you did, and what is left" at `note` in `push` | 47 | `text` in `hold` says nearly the same, and the answer to `claim` asks for a note |
| `html` and `json` as fields of a document | 35 | The text beside them names both. But a client that checks each field sees no type for them |
| "For `renew`" at `minutes` in `hold` | 28 | `claim` has the same field |
| "The next task gets them" at `facts` | 24 | `after` in `assign` says "It gets what they made" |

These are 134, and with the 3 free ones 137. So it fits exactly, and nothing is left for a dry run or for the examples of a key. The change itself would need a test with a real agent, because each of these words was put there for a reason.

## Not run

- No real Office file and no Office program. The files in the tests have the right name and a few invented bytes, because nothing here reads them.
- No agent of any maker has used the command yet.
- Windows and Linux.
