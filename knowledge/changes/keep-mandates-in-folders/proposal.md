# A mandate is a page with files

## Why

Today a mandate is a hidden fact at `sys/mandates/NAME`, and a page is drawn around it. The owner decided on 28 December 2026 that it is a page or folder itself: with properties, words that an agent can read, and later scripts. Mandates can be nested, and a person, an agent or a plugin can contribute one. It has to come before 0.1, because the place and the form of what is stored are hard to change after a release.

A trial with ten sentences on the same day showed two faults that this mends: the sentence of the person got lost when an agent had several, and a new mandate silently took the name of one that still waited.

## What Changes

- **A mandate is a file set at `mandates/NAME`**, with one version and one yes, as a plugin and an agent are. `mandate.toml` holds the properties, `README.md` the words.
- **A space can have its own** at `<space>/mandates/NAME`. It works only in that space.
- **Mandates can be nested.** An inner one can only be stricter than those around it.
- **Three ways to contribute:** a person, an agent and a plugin. None counts before a person says yes to the mandate itself.
- **`scripts/` is a reserved name.** It is refused until the script engine is there.
- **BREAKING:** `sys/mandates` and the mark `_mandate` go. Neither was ever in a release. Nothing is moved: old ones count no more, and the list says so.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `mandates`: place, form, nesting and contributing. The requirements of `accept-by-mandate` about checks, limits, acceptance, tracing, pausing and taking back stay as they are.
- `trust-page`: a mandate is changed on its page where it stands, and the list shows the tree.

## Impact

- **Owner of the change:** `crates/contract` for the place and the shape, `crates/core` for nesting, `crates/team` for reading the files. No new crate and no new trait.
- **Other plans:** `accept-by-mandate` and `show-policies-and-mandates` name the old place in some texts. `run-scripts-in-a-box` gets `scripts/` in a mandate as a second home beside a plugin.
- **0.1 comes later,** because the code of mandates and of their page is built and has to change. The owner knows this.

## Not in this change

- Running scripts.
- A mandate for several workspaces.
- An inner mandate that allows more than the one around it.
