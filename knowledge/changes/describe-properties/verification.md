# Verification

Each task adds its own `###` below these headings.

## Red

### The shapes, 1.1

The tests ran against the new types with empty functions.

```text
$ cargo test -p factkeep-contract --lib collection
test result: FAILED. 1 passed; 7 failed
```

`views_are_no_page` is older and passed. The seven others stopped where `Collection::read` gave nothing.

### The rules without storage, 2.1 to 2.3

The tests ran against the new types with empty functions.

```text
$ cargo test -p factkeep-core --lib
test result: FAILED. 147 passed; 22 failed
```

The 22 are all new tests, and the 147 are all older ones.

## Green

### The shapes, 1.1

```text
$ cargo test -p factkeep-contract
test result: ok. 45 passed; 0 failed
test result: ok. 6 passed; 0 failed
```

The second line is the test that compares what a shape says of itself with what serde reads, now also for `Collection`.

### The rules without storage, 2.1 to 2.3

```text
$ cargo test -p factkeep-core --lib
test result: ok. 169 passed; 0 failed
```

`views_of_the_first_format_show_what_they_showed` compares 3,000 random collections with the code of today: once as they are read, and once after every word has an id. More than half of them have rows. The rows, their order and their groups are the same.

Broken on purpose, each caught by a test: titles that stand alike, a page with two words, a property that is gone, nothing that comes first, an empty text, two values that differ, swapped letters, short words, a quote that ends too early, more than ten hints, large whole numbers. A break that made "about 5" more than 9 was not caught at first. The test got one more line, and catches it. No test notices if a long list is read to its end after ten misfits: that costs only time.

## Not run

- Nothing writes format 2 yet: that is 3.1. Until then the server shows the plain view for such a file, and saving there would replace it. So 3.1 must come before any program writes format 2
- The scenarios speak of a save by a person, by an agent over MCP and by the command line. Here only the rules are tested. The ways in come with 3.1, 3.2 and 4.1
- How long a view of 20,000 pages takes by the new rules: 6.2 measures it
- The random collections hold no `""` and no `null`, because there the answer is new on purpose. A test of its own shows the new answer
- `cargo xtask verify` as a whole: it waits for its turn on this Mac. Its format, lint and checks passed, and the tests of `contract`, `core` and `app`
