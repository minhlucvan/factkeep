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

## Green

```text
cargo test -p factkeep-team --lib --test editing --test between
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
test result: ok. 28 passed; 0 failed; 14 ignored; 0 measured; 0 filtered out
cargo test -p factkeep-team --test editing -- --ignored
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 28 filtered out
```

The 14 ignored ones are the same tests over a vault, and they ran too.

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
| A cell between two changed ones loses its type | Not at first. A test for it was added, and it is noticed now |
| Someone who was taken out of the team is not stopped before the page is read | No, because `push` stops them earlier. This second check was taken out again |

## MCP: what could go out

This is a decision of the owner, and nothing of it is done. 3 of 10,000 characters are free. The shortest honest way is a field in each document of `push`, which takes 137: "Instead of a text: [{old, new}]. Each old text is there exactly once".

| What goes out | Characters | What is lost |
| --- | --- | --- |
| `html` and `json` as fields of a document. The text beside them still names both | 35 | A client that checks each field sees no type for them |
| "Seconds, at most 50" at `wait` | 36 | An agent learns the limit only from the answer |
| "For `renew`" at `minutes` | 28 | Little: `claim` has the same field |
| "The next task gets them" at `facts` | 24 | A reason to hand in facts |
| "all in words" at `learned` | 14 | Little |

Together with the 3 free ones that is 140, so it just fits, and the next wish finds nothing left. The examples of a key are not touched, because the lead wants those first if there is room.

## Not run

- No real Office file and no Office program. The files in the tests have the right name and a few invented bytes, because nothing here reads them.
- No agent of any maker has used the command yet.
- Windows and Linux.
