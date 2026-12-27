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

**1.3, the number of the protocol.** `cargo test -p factkeep --test server protocol::`:

```text
thread 'protocol::a_new_field_disturbs_nobody' panicked at crates/cli/tests/server/protocol.rs:100:5:
error: the answer of http://127.0.0.1:60897 cannot be read: unknown field `new`, expected one of `by`, `instance`, `agent`, `until` at line 1 column 172.
thread 'protocol::each_answer_has_the_number' panicked at crates/cli/tests/server/protocol.rs:54:5:
  left: Object {"ok": Bool(true)}
 right: Object {"ok": Bool(true), "protocol": Number(1)}
test result: FAILED. 0 passed; 3 failed; 0 ignored; 0 measured; 395 filtered out
```

A server that speaks 2 and 3 does not exist yet, so that part is tested on the function that decides, and the real server with the numbers 0 and 2.

**1.4, the table and the description.** `cargo test -p factkeep --test server described::`, and `cargo test -p factkeep-server --lib api::` before the file was written:

```text
assertion `left == right` failed: HTTP/1.1 401 Unauthorized
{"code":"no_key","message":"this needs a good key: send `Authorization: Bearer` and your key. …
test described::a_program_without_a_key_reads_it ... FAILED
docs/openapi.json does not say what the server does. If this change is meant, write it with `cargo xtask openapi`:
test api::openapi::tests::it_is_the_stored_one ... FAILED
```

## Green

## Not run
