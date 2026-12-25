# Verification

Run on 25 December 2026, on macOS with an Apple processor. All data is invented.

## Red

`cargo test -p factkeep --no-fail-fast --test command_line --test mcp check`, before the change:

```text
test a_check_of_plain_pages_does_not_look_clean ... FAILED
test an_empty_check_does_not_look_clean ... FAILED
test a_clean_check_says_how_much_it_looked_at ... FAILED
["check"]: nothing needs attention
test result: FAILED. 2 passed; 3 failed; 0 ignored; 0 measured; 24 filtered out; finished in 0.53s
test an_empty_check_does_not_look_clean ... FAILED
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 37 filtered out; finished in 0.15s
```

The part of the second test about a fact that cannot be read was added after the change. Only a break shows that it can fail.

## Green

The code was broken on purpose in seven places, in a copy. The unbroken copy passed.

| Break | Caught by |
| --- | --- |
| Facts are never counted | `a_clean_check_says_how_much_it_looked_at` and one more |
| The count ignores the scope | `an_empty_check_does_not_look_clean` and two more |
| Only facts that need attention are counted | `a_clean_check_says_how_much_it_looked_at` |
| Facts that cannot be read are not counted | `a_check_of_plain_pages_does_not_look_clean` |
| Nothing is said beside a problem in a page | `a_check_of_plain_pages_does_not_look_clean` |
| The MCP server does not notice an empty store | `an_empty_check_does_not_look_clean` for MCP |
| The MCP server takes notes that cannot be read for an empty store | `a_check_of_bad_notes_is_not_clean` |

The test of the guides failed on two examples that now print more. Both were corrected in the guides.

`cargo xtask verify`: passed, as part of `cargo xtask archive`.

## Not run

- Linux and Windows.
- With an agent, to see whether the words help.
