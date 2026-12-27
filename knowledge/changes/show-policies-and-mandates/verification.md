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

### The answer for the page, from 1.1 and 1.3

Against the server of before, which has no such address.

```text
$ cargo test -p factkeep --test server -- trust:: shapes::
test result: FAILED. 0 passed; 9 failed
  left: 404
 right: 200
```

With the answer, an agent was still refused in other words, because the look at the role comes before the action:

```text
/v1/do/key.add is refused in other words: your key may only work, and this needs manage: ask for a key that may manage
```

### The words of the page, from 1.4

```text
$ pnpm exec vitest run app/trust
Tests  7 failed (7)
```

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

### Server and page, from 1.1, 1.3 and 1.4

```text
$ cargo test -p factkeep --test server -- trust:: actions:: shapes:: map::
trust: 8 passed, actions: 27 passed, map: 8 passed
$ pnpm test
Test Files  36 passed (36)
Tests  191 passed (191)
```

Each action that needs a person names its rule: `each_action_that_needs_a_person_names_its_rule`.

Under a high load a list sometimes answered `behind`, which asks to try again. The same tests passed alone.

A look in a browser, with invented pages: what waits, the three views, all rules, and the width of a phone.

## Not run

- The whole suite with this page.
- The wall, 1.5: it waits for 5.5 of `keep-one-tree`.
