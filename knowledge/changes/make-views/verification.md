# Verification

Each task adds its own `###` below these headings.

## Red

### What is wrong with a view, 3.2

The tests ran against the new types with an empty rule.

```text
$ cargo test -p factkeep-core --lib views
test result: FAILED. 4 passed; 17 failed; 0 ignored; 0 measured; 396 filtered out
```

Two of the four are older tests that share the word. The other two, `the_views_of_the_design_have_no_fault` and `odd_words_are_answered`, ask for no fault and no crash. **An empty rule passes them, so nobody saw them red.**

Later one more was seen red: a sum of something that is no number was told twice, once at the sum and once where it is shown.

### The shape, 3.1

**No red run.** The types and their three tests were written together.

### The review of the first code, 3.1 and 3.2

A reviewer read b5389162 and named six faults and some smaller ones. All were seen red against the old rules before anything was mended:

```text
$ cargo test -p factkeep-core --lib views
test result: FAILED. 19 passed; 16 failed; 0 ignored; 0 measured; 396 filtered out; finished in 67.05s
```

- 13 of the 16 are new tests. Three older ones failed because the message about `{this}` names `on` now.
- **Most of the 67 seconds was one view with 3,000 reads.** The same tests take about a second now.
- Of the new tests, four had expectations of mine that were wrong, and not the rule. Three looked for `on` in other quotes, and one said that `{this.a{b}` cannot be read, which it can.
- Found while mending, and also seen red: a property with the id `title` on the other page would have taken the place of the title there.
- **Not seen red:** `the_load_of_each_person_stands_beside_their_hours`. It asks for no fault, and was written after the mending.

## Green

```text
$ cargo test -p factkeep-core -p factkeep-contract
test result: ok. 95 passed; 0 failed     (contract)
test result: ok. 417 passed; 0 failed    (core)
```

The other tests of both crates passed too, and one that was ignored before still is.

After the review of the first code:

```text
$ cargo test -p factkeep-core -p factkeep-contract
test result: ok. 95 passed; 0 failed     (contract)
test result: ok. 431 passed; 0 failed    (core)
```

Two tests came after that run, for the title of another page and for the seventh screen. With them only the tests of views ran again, `cargo test -p factkeep-core --lib views`: 37 passed, none failed.

### The rows of a view, the part of 3.3 in `core`

Red, with a rule that gives no rows for any read:

```text
$ cargo test -p factkeep-core --lib reading_tests
test result: FAILED. 1 passed; 8 failed
```

- **The one that passed was too weak.** `a_step_never_reads_another_kind_or_one_of_several` asked something of all rows, and there were none. It counts them now.
- Before that all nine failed for a mistake in the tests: their views had no `show`.
- **Three lines of the rule were broken on purpose, one at a time,** and each time one test failed: the kind of the page that a step leads to, a step to several pages, and a hidden page told as an empty value.

Green, with the rule as it was written:

```text
$ cargo test -p factkeep-core -p factkeep-contract
test result: ok. 95 passed; 0 failed     (contract)
test result: ok. 442 passed; 0 failed    (core)
```

The other tests of both crates passed too, and one that was ignored before still is.

### The ten screens, 1.1

- **All ten of the first design were read as TOML and asked with kinds of an invented shop.** The first time the rule found a mistake of the author: screen 4 read Customer and never used it. After that, none has a fault.
- **Six were broken on purpose,** and each answer named the right line. A program outside the repository did this, because `core` may not use `toml`. The test for it belongs to `crates/app`, in 3.3.
- **Screen 7 changed after that.** Its new form was asked as a test in `core`, and not read as TOML.
- "No fault" means that a file can be, and not that its screen shows the right thing. Nothing reads or draws yet.

## Not run

- `cargo xtask verify`, `cargo xtask check` and `cargo clippy`. Another session had the machine for builds.
- **"What it needs is gone" has no mark,** although the words for it are tested. That the page opens and somebody is told comes with 3.5 and 4.2.
- **The part of 3.3 in `crates/app` is written and was never compiled,** with its tests in `crates/app/tests/views.rs`. So nothing yet shows that the rights of a reader hold from the store to the rows. It has no result of a sum yet, and reads no tasks, no journal and no facts.
- 3.4 and all after it are not built.
