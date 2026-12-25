# Verification

## Red

`cargo test -p factkeep-core -p factkeep-review -p factkeep-team --lib --test hardened --test random --no-fail-fast`, with the new arguments and the new field in place but not used:

```text
crates/core: 84 passed; 2 failed (each_version_has_its_own_decision, who_may_approve_approves_by_writing)
crates/team/tests/hardened.rs: 45 passed; 6 failed (a_person_writes, twelve_months, ends_with_nothing)
crates/team/tests/random.rs: 0 passed; 2 failed
```

In two tests of the change before, a person's push did not count. They follow the new rule now, as the owner's lead session decided.

Found later, by running the tests over a vault, with a failing test first in every store: the inbox knew only the newest decision about something. If a person decided about its newest version and then about an older one, the newest waited again. The random test did not see it, because it compared one index with another. It now compares the inbox with the history too.

## Green

`cargo xtask verify` passes with 728 tests. The 23 tests of `hardened.rs` that can run over a vault passed there, and 401 random runs passed. A test in the core checks for each version that a standing and an approval give the same answer.

The code was broken on purpose in 17 places, one after the other. Tests fail for each:

```text
caught writing never approves
caught an agent approves by writing
caught any status a person writes approves
caught writing counts more than a decision
caught a decision about any version counts
caught accepted version is not named
caught what a person wrote waits in the inbox
caught forged status does not wait
caught taken back after writing counts as never
caught no number
caught newest first inside a request
caught ends with nothing
caught earlier results do not count
caught older decisions are never looked up
caught older decisions always count
caught looked up once for ever
caught any author can approve an agent
```

The third and "looked up once for ever" were missed at first. In the test a person now also writes a proposal, and an older decision is looked up twice.

## Not run

- The web app with this engine. Its own rule for the same thing must go when the branches come together.
- The speed was not measured again.
