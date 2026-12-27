# Verification

The runs are in the order of the tasks.

## Red

**1.1, shapes of the contract.** With the derived shapes alone, `cargo test -p factkeep-contract --test shapes`:

```text
Key: {"Author":{"additionalProperties":false,…
  left: Null
 right: String("^[a-z0-9][a-z0-9._-]*(/[a-z0-9][a-z0-9._-]*)*$")
Get:
/at/time/ is now "x": it is refused, and the description allows it: {"at":{"time":"x"},"keys":[]}
Member:
/at/ is now "x": it is refused, and the description allows it: {"at":"x","by":"ana","stands":"team"}
test result: FAILED. 0 passed; 6 failed; 0 ignored; 0 measured; 0 filtered out
```

One of the six, `pages_and_what_people_say_about_them`, failed there for a mistake in its own example, and was then mended.

**1.2, shapes of the team.** With the derived shapes alone, `cargo test -p factkeep-team --test shapes`:

```text
Push:
/next/0/scope: it is read, and the description says: `/next/0/scope` does not fit `anyOf`: [{"$ref":"#/$defs/Key"},{"type":"null"}]
TriggerAsk:
/bundles/sys/bundles/shop/ is now "x": it is refused, and the description allows it: {"bundles":{"sys/bundles/shop":"x"}}
test result: FAILED. 3 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out
```

The first was a scope with a slash at its end, `prices/`, which is read and was not described. The second was a hash.

**The three product changes of `measure-every-step` (2.1 to 2.4), taken in after 1.2.** With the fields alone and no behaviour, `cargo test --no-fail-fast -p factkeep-team --test results --test workspace`:

```text
thread 'a_wrong_name::memory' panicked at crates/team/tests/results.rs:95:56:
Ok(Pushed { written: [Dependency { key: Key("east"), version: Version(1) }, …
thread 'outside_of_the_scope::memory' panicked at crates/team/tests/results.rs:41:51:
Ok([Key("sys/tasks/2026-03-01-548efa50e70b/a")])
test result: FAILED. 8 passed; 12 failed; 10 ignored; 0 measured; 0 filtered out
- `outputs/results/east.md`: one line, `ANSWER: ` and then the number is no line of # Write the weekly report
test result: FAILED. 29 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out
```

`none_is_named`, `someone_else_holds_it` and `a_draft_counts` passed there: the first two say what must stay as it is.

A note lets the task end only if it names the missing key. Over MCP each push has a note, such as "Counted", so any note would have made the check empty.

## Green

## Not run
