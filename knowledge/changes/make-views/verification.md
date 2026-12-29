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

## Green

```text
$ cargo test -p factkeep-core -p factkeep-contract
test result: ok. 95 passed; 0 failed     (contract)
test result: ok. 417 passed; 0 failed    (core)
```

The other tests of both crates passed too, and one that was ignored before still is.

### The ten screens, 1.1

- **All ten were read as TOML and asked with kinds of an invented shop.** The first time the rule found a mistake of the author: screen 4 read Customer and never used it. After that, none has a fault.
- **Six were broken on purpose,** and each answer named the right line. A program outside the repository did this, because `core` may not use `toml`. The test for it belongs to `crates/app`, in 3.3.
- "No fault" means that a file can be, and not that its screen shows the right thing. Nothing reads or draws yet.

## Not run

- `cargo xtask verify`, `cargo xtask check` and `cargo clippy`. Another session had the machine for builds.
- **"What it needs is gone" has no mark,** although the words for it are tested. That the page opens and somebody is told comes with 3.5 and 4.2.
- 3.3, 3.4 and all after them are not built.
