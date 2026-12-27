# Verification

Each task adds its own `###` below these headings.

## Red

### The fixed rules and the days of a policy, from 1.2

The tests ran against functions that gave nothing.

```text
$ cargo test -p factkeep-core --lib -- fixed:: power:: holds::
Handbook has no words
test result: FAILED. 8 passed; 8 failed
```

### Refused in the words of the rule, from 1.2

An agent whose key says `manage` tried each rule. Moving was refused before too, but in words that no list has.

```text
$ cargo test -p factkeep-team --test fixed
MoveApproved is refused in other words: this is not allowed: `yes` has the yes of a person, so an agent does not move it.
Handbook is refused in other words: this is not allowed: `free` would leave or enter `handbook/a`, a place that agents work by
test result: FAILED. 2 passed; 4 failed; 3 ignored
```

The two that passed at once show what was so before: a newer version of an agent counts only after a yes.

## Green

### Core and team, from 1.2

```text
$ cargo test -p factkeep-core
test result: ok. 284 passed; 0 failed
$ cargo test -p factkeep-team --test fixed
test result: ok. 6 passed; 0 failed; 3 ignored
```

All 25 test files of the team passed. The ignored ones run over a vault, and were not run.

A rule without words does not compile, because the words come from a match without a default. One with empty words fails `each_rule_has_words_of_its_own`, which names it.

## Not run

- The server and the page: they wait for a build slot.
- The wall, 1.5: it waits for 5.5 of `keep-one-tree`.
