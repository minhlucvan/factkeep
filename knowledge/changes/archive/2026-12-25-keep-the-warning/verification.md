# Verification

## Red

`cargo test -p factkeep-store-vault --test reading --no-fail-fast`, before the change:

```text
test an_edit_of_the_words_keeps_the_warning ... FAILED
test a_new_link_moves_no_other ... FAILED
test a_mistake_in_between_keeps_the_warning ... FAILED
test a_new_value_takes_the_newest_sources ... FAILED
```

`looking_again_is_said_with_a_version` passed at once, because exact versions already worked.

## Green

The code was broken on purpose in six places, in copies. Unbroken copies passed.

| Break | Caught by |
| --- | --- |
| Any edit moves the links | `an_edit_of_the_words_keeps_the_warning` |
| A new value never moves them | `a_new_value_takes_the_newest_sources` |
| A missing source stays missing | `a_new_link_moves_no_other` |
| Links are mixed up | `a_new_link_moves_no_other` |
| A deleted note goes on where it was | `a_mistake_in_between_keeps_the_warning` |
| A link that leads to another note keeps the old version | nothing at first. `a_link_that_leads_elsewhere_starts_anew` was added and catches it |

The checker wrote its own test for this fault, `careless_edit` in the abuse list, before the correction. It failed on the build before, and passes now without a change to it.

On a copy of a real vault with about 3,300 notes, `check` gave the same 83 findings as before, one of them stale. Few notes there name their sources yet. It took 1.5 s the first time and 0.6 s after that.

`cargo xtask verify`: passed, as part of `cargo xtask archive`.

## Not run

- Linux and Windows.
- A real vault in which many facts rest on links.
