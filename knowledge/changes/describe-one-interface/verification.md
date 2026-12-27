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

## Green

## Not run
