# Verification

## Red

```text
$ cargo test -p factkeep-core -p factkeep-team --lib --test scopes --no-fail-fast
test scopes::tests::the_newest_approved_version_applies ... FAILED
  left: Some((3, false))
 right: Some((2, false))
test an_agent_asks_without_its_claim::memory ... FAILED
called `Result::unwrap_err()` on an `Ok` value: Assigned { tasks: [Key("sys/tasks/2026-03-01-2a05d766f190/b")], existed: [], held: None }
test an_agent_hands_work_to_itself::memory ... FAILED
test an_agent_hands_work_on_through_a_child::memory ... FAILED
the inbox offers the task: left: (1, 1), right: (0, 0)
```

The same over SQLite. `a_person_refuses_a_page` failed at first for a mistake in the test itself. Its red is the first break below. The random test, whose model still followed the old rule for pages, failed as soon as the new rule was there: `left: []`, `right: [("how-we-work", Version(1), false)]`.

## Green

`cargo xtask verify` passed.

## Broken on purpose

| Change | Noticed by |
| --- | --- |
| Refused pages are given | `a_person_refuses_a_page`, the random test |
| A refusal by an agent counts | `the_newest_approved_version_applies` |
| A program without a name is not asked for its place | `an_agent_asks_without_its_claim` |
| The inbox offers the way out | `an_agent_hands_work_to_itself` |
| A claim that names the task is the way out | the same |
| Only the direct parent counts | `an_agent_hands_work_on_through_a_child` |
| Tasks inside the scope are kept back too | `an_agent_hands_work_to_itself` |

## Not run

- Linux and Windows.
- The one way that stays open is not tested. It stands in `docs/limits.md`.
