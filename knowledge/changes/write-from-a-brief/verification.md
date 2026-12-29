# Verification

## Red

`cargo test -p factkeep-team --no-fail-fast --test briefing`, while the six ways into a brief only answered "not built":

```text
test a_brief_gets_its_pages::memory ... FAILED
test a_brief_is_dropped::memory ... FAILED
test a_closed_place::memory ... FAILED
test the_agent_writes_already::memory ... FAILED
test the_agent_writes_elsewhere::memory ... FAILED
test the_person_changes_the_list::memory ... FAILED
test someone_else_lets_it_write::memory ... FAILED
test result: FAILED. 0 passed; 28 failed; 14 ignored; 0 measured; 0 filtered out
```

## Green

The same command: 28 passed, 0 failed, over memory and SQLite. The tests of `factkeep-contract`, `factkeep-core`, `factkeep-team`, `factkeep-app` and `factkeep-review` together: 2259 passed, 0 failed.

## Not run

- The addresses, MCP and the command line (1.3), and with them "The agent is off" and "Any agent does it"
- The vault tests, which are ignored without their flag
